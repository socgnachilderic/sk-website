//! Rich text as a typed document of blocks.
//!
//! Case studies, articles and, later, workshops and site pages are written as
//! one [`Document`]: blocks (headings, paragraphs, lists, code, drawings,
//! images, quotes) holding [`Inline`] text with its emphasis and links. It is stored
//! as JSON with the number of its format, rendered by the server, and edited
//! in the browser by the block editor, which uses this very crate: the rules
//! a document must follow are checked in one place, on both sides.

mod document;
mod error;
mod image;
#[cfg(feature = "markdown")]
pub mod markdown;

pub use document::{Block, Document, Inline};
pub use error::DocumentError;
pub use image::{ContentKind, ImageFormat, ImageName, InvalidImageName, UnknownContentKind};
