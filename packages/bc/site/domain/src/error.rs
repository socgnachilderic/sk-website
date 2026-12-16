use sk_kernel::Language;

/// A value rejected because it breaks a domain invariant.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    #[error("{field} must not be empty")]
    Empty { field: &'static str },

    #[error("`{value}` is not a valid slug: lowercase letters, digits and inner hyphens only")]
    InvalidSlug { value: String },

    #[error("`{value}` is not an ISO 639 language code")]
    InvalidLanguageCode { value: String },

    #[error("`{value}` is not a step of the journey")]
    UnknownJourneyStep { value: String },

    #[error("a quote needs at least one translation")]
    NoTranslation,

    #[error("the quote has two {language} translations")]
    DuplicateTranslation { language: Language },

    #[error("the {language} text is a translation: say so in its translation note")]
    MissingTranslationNote { language: Language },

    #[error("the {language} text is the original: it takes no translation note")]
    UnexpectedTranslationNote { language: Language },
}

/// Trims `value` and rejects it when nothing is left.
pub(crate) fn non_empty(field: &'static str, value: &str) -> Result<String, ValidationError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(ValidationError::Empty { field });
    }
    Ok(trimmed.to_owned())
}

/// Trims `value`; a blank value means the field is absent.
pub(crate) fn optional(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}
