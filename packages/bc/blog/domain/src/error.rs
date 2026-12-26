use sk_kernel::Language;

/// A value rejected because it breaks a rule of the blog.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    #[error("{field} must not be empty")]
    Empty { field: &'static str },

    #[error("{field} holds at most {max} characters")]
    TooLong { field: &'static str, max: usize },

    #[error("the topic needs a {language} name")]
    MissingName { language: Language },

    #[error("an article is told in at least one language")]
    NoVersion,

    #[error("the article is told twice in {language}")]
    DuplicateVersion { language: Language },

    #[error("the article is not told in {language}")]
    UnknownVersion { language: Language },

    #[error("the article is filed twice under `{slug}`")]
    DuplicateTopic { slug: String },

    #[error("`{0}` is no form of writing")]
    UnknownForm(String),

    #[error(transparent)]
    Shelf(#[from] sk_kernel::ShelfError),
    #[error(transparent)]
    Document(#[from] sk_document::DocumentError),
}

/// Trims `value`, and rejects it when nothing is left or it is too long.
pub(crate) fn bounded(
    field: &'static str,
    value: &str,
    max: usize,
) -> Result<String, ValidationError> {
    let trimmed = value.trim();

    if trimmed.is_empty() {
        return Err(ValidationError::Empty { field });
    }

    if trimmed.chars().count() > max {
        return Err(ValidationError::TooLong { field, max });
    }

    Ok(trimmed.to_owned())
}
