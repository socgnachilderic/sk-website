//! Rich text as a typed document of blocks.
//!
//! Case studies, articles and, later, workshops and site pages are written as
//! one [`Document`]: blocks (headings, paragraphs, lists, code, drawings,
//! images, quotes, callouts, formulas, figures and the blocks of a case study)
//! holding [`Inline`] text with its emphasis and links. It is stored
//! as JSON with the number of its format, rendered by the server, and edited
//! in the browser by the block editor, which uses this very crate: the rules
//! a document must follow are checked in one place, on both sides.

mod document;
mod error;
mod figure;
mod image;
#[cfg(feature = "markdown")]
pub mod markdown;
mod mask;
mod web_address;

pub use document::{Block, Document, Inline, Step, Tone};
pub use error::DocumentError;
pub use figure::{FigureCheck, FigureProblem, MOST_WEIGHT, Unchecked};
pub use image::{ContentKind, ImageFormat, ImageName, InvalidImageName, UnknownContentKind};
pub use mask::Mask;
pub use web_address::{Run, web_runs};
