//! What must be drawn before readers see it: formulas and figures are kept
//! as their source, and one that cannot be drawn, or weighs too much, must
//! not reach them. Drawing is the server's work, asked for through a port.

use std::fmt::Debug;

use crate::Document;

/// The most a drawn figure may weigh, in bytes. An ordinary diagram takes a
/// tenth of it; past it, the page would be slow on a phone.
pub const MOST_WEIGHT: usize = 200_000;

/// Why a document cannot be handed to readers as it is.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FigureProblem {
    #[error("a figure weighs {weight} bytes, over the {MOST_WEIGHT} a page can carry")]
    TooHeavy { weight: usize },

    #[error("a formula or a figure cannot be drawn: {0}")]
    Broken(String),
}

/// Checks the formulas and figures of a document about to be published.
pub trait FigureCheck: Debug + Send + Sync {
    /// # Errors
    ///
    /// The [`FigureProblem`] of the first one readers cannot be given.
    fn check(&self, document: &Document) -> Result<(), FigureProblem>;
}

/// Finds every document fit: for what publishes documents that hold no
/// source to draw, and for the use cases' tests.
#[derive(Debug, Clone, Copy, Default)]
pub struct Unchecked;

impl FigureCheck for Unchecked {
    fn check(&self, _document: &Document) -> Result<(), FigureProblem> {
        Ok(())
    }
}
