use sk_document::markdown::MarkdownError;

/// A rule of the discussions broken.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    #[error("a comment says something")]
    Empty,

    #[error("the text is longer than {most} characters")]
    TooLong { most: usize },

    /// An image, HTML, a heading: what a comment does not hold.
    #[error(transparent)]
    Markup(#[from] MarkdownError),

    #[error("a comment can no longer be corrected")]
    TooLate,

    #[error("this cannot be done to a comment in this state")]
    WrongState,
}
