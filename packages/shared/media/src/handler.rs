//! Use cases: keep an image the owner sends, hand one to a page.

use std::sync::Arc;

use sk_document::{ContentKind, ImageName};
use sk_kernel::{AccessDenied, Actor, CommandHandler, Grant, QueryHandler};

use crate::{ImageError, ObjectStore, StorageError, WebImage, key};

/// The owner adds an image to a document they write.
#[derive(Debug, Clone)]
pub struct AddImage {
    pub actor: Actor,
    /// What the document is.
    pub kind: ContentKind,
    /// What the file is called on the owner's machine.
    pub file_name: String,
    /// The file, as sent.
    pub bytes: Vec<u8>,
}

/// The image kept, as a document names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddedImage {
    pub name: ImageName,
    pub width: u32,
    pub height: u32,
}

/// An image read back, for a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadImage {
    pub kind: ContentKind,
    pub name: ImageName,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredImage {
    pub bytes: Vec<u8>,
    pub content_type: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MediaError {
    #[error(transparent)]
    Denied(#[from] AccessDenied),

    #[error(transparent)]
    Image(#[from] ImageError),

    #[error(transparent)]
    Storage(#[from] StorageError),
}

/// Keeps the owner's images.
#[derive(Debug)]
pub struct AddImageHandler<S> {
    store: Arc<S>,
}

impl<S: ObjectStore> AddImageHandler<S> {
    pub fn new(store: Arc<S>) -> Self {
        Self { store }
    }
}

/// Hands the images to the pages.
#[derive(Debug)]
pub struct ReadImageHandler<S> {
    store: Arc<S>,
}

impl<S: ObjectStore> ReadImageHandler<S> {
    pub fn new(store: Arc<S>) -> Self {
        Self { store }
    }
}

impl<S: ObjectStore> CommandHandler<AddImage> for AddImageHandler<S> {
    type Output = AddedImage;
    type Error = MediaError;

    async fn handle(&self, command: AddImage) -> Result<AddedImage, MediaError> {
        command.actor.require(Grant::Owner)?;
        let image = prepared(command.file_name, command.bytes).await?;
        self.store
            .put(
                &key(command.kind, &image.name),
                image.bytes,
                image.name.content_type(),
            )
            .await?;
        Ok(AddedImage {
            name: image.name,
            width: image.width,
            height: image.height,
        })
    }
}

impl<S: ObjectStore> QueryHandler<ReadImage> for ReadImageHandler<S> {
    type Output = Option<StoredImage>;
    type Error = MediaError;

    /// Anyone may read an image: its name, a hash, is known only from the
    /// documents that show it.
    async fn handle(&self, query: ReadImage) -> Result<Option<StoredImage>, MediaError> {
        let bytes = self.store.get(&key(query.kind, &query.name)).await?;
        Ok(bytes.map(|bytes| StoredImage {
            bytes,
            content_type: query.name.content_type(),
        }))
    }
}

/// Decoding and encoding take a while: on a thread of their own, never on
/// one serving requests.
async fn prepared(file_name: String, bytes: Vec<u8>) -> Result<WebImage, ImageError> {
    match tokio::task::spawn_blocking(move || WebImage::prepare(&file_name, &bytes)).await {
        Ok(prepared) => prepared,
        Err(error) => std::panic::resume_unwind(error.into_panic()),
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use image::{DynamicImage, ImageFormat, RgbImage};
    use uuid::Uuid;

    use super::*;
    use crate::testing::MemoryStore;

    fn photo() -> Vec<u8> {
        let mut bytes = Vec::new();
        DynamicImage::ImageRgb8(RgbImage::new(12, 9))
            .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
            .expect("a PNG is written");
        bytes
    }

    fn owner() -> Actor {
        Actor::Account {
            id: Uuid::new_v4(),
            grants: vec![Grant::Owner],
        }
    }

    #[tokio::test]
    async fn the_owner_adds_an_image_that_reads_back() {
        let store = Arc::new(MemoryStore::default());
        let added = AddImageHandler::new(store.clone())
            .handle(AddImage {
                actor: owner(),
                kind: ContentKind::Articles,
                file_name: "Sunset.png".to_owned(),
                bytes: photo(),
            })
            .await
            .expect("the owner adds an image");
        assert_eq!((added.width, added.height), (12, 9));
        let elsewhere = ReadImageHandler::new(store.clone())
            .handle(ReadImage {
                kind: ContentKind::Projects,
                name: added.name.clone(),
            })
            .await;
        assert_eq!(elsewhere, Ok(None), "each kind has its folder");
        let stored = ReadImageHandler::new(store)
            .handle(ReadImage {
                kind: ContentKind::Articles,
                name: added.name.clone(),
            })
            .await
            .expect("the store answers")
            .expect("the image is kept");
        assert_eq!(stored.content_type, added.name.content_type());
        assert_eq!(
            image::load_from_memory(&stored.bytes)
                .expect("the image reads")
                .width(),
            12
        );
    }

    #[tokio::test]
    async fn nobody_else_adds_an_image() {
        let store = Arc::new(MemoryStore::default());
        let refused = AddImageHandler::new(store.clone())
            .handle(AddImage {
                actor: Actor::Visitor,
                kind: ContentKind::Articles,
                file_name: "Sunset.png".to_owned(),
                bytes: photo(),
            })
            .await;
        assert!(matches!(refused, Err(MediaError::Denied(_))));
        assert!(store.is_empty());
    }

    #[tokio::test]
    async fn a_missing_image_reads_as_none() {
        let handler = ReadImageHandler::new(Arc::new(MemoryStore::default()));
        let name = "sunset-0123456789ab.jpg".parse().expect("a valid name");
        assert_eq!(
            handler
                .handle(ReadImage {
                    kind: ContentKind::Projects,
                    name
                })
                .await,
            Ok(None)
        );
    }
}
