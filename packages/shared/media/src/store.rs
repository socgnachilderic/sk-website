//! The port to the storage that keeps the images.

use std::future::Future;

use sk_document::{ContentKind, ImageName};

/// Storage for files by key, such as an S3 bucket.
pub trait ObjectStore: Send + Sync {
    /// Keeps `bytes` under `key`, replacing what was there.
    fn put(
        &self,
        key: &str,
        bytes: Vec<u8>,
        content_type: &str,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;

    /// The bytes under `key`, if any.
    fn get(&self, key: &str) -> impl Future<Output = Result<Option<Vec<u8>>, StorageError>> + Send;
}

/// The storage failed or could not be reached.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("storage failed: {0}")]
pub struct StorageError(pub String);

/// Where an image lies in the store: `media/content/articles/sunset-51c9aa3bb77d.jpg`.
pub fn key(kind: ContentKind, image: &ImageName) -> String {
    format!("media/content/{}/{image}", kind.folder())
}
