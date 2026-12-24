//! Images of the documents.
//!
//! The owner sends a photo or a screenshot as it comes from a phone or a
//! screen; [`WebImage::prepare`] turns it upright, brings it down to what a
//! page shows, drops its metadata (a photo's place, its camera) by encoding
//! it again, and names it after its file and its content. [`AddImageHandler`] keeps it in an
//! [`ObjectStore`] (RustFS through [`s3::S3Store`] on the server), from where
//! pages read it back by that name.

mod handler;
mod prepare;
mod store;

#[cfg(feature = "s3")]
pub mod s3;
#[cfg(test)]
mod testing;

pub use handler::{
    AddImage, AddImageHandler, AddedImage, MediaError, ReadImage, ReadImageHandler, StoredImage,
};
pub use prepare::{ImageError, WebImage};
pub use store::{ObjectStore, StorageError, key};
