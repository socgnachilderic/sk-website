use sk_kernel::{InvalidValue, Language};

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

    #[error(transparent)]
    Value(#[from] InvalidValue),

    #[error("{what} has no {language} text")]
    MissingText { what: String, language: Language },

    #[error("`{value}` is not a year")]
    InvalidYear { value: String },

    #[error("`{href}` is not an https address")]
    InvalidLink { href: String },

    #[error("`{value}` is not a known network: linkedin, github, x, mastodon, youtube or blog")]
    UnknownNetwork { value: String },

    #[error("`{value}` names no spot of the site's copy")]
    InvalidSpot { value: String },

    #[error("{field} is longer than {most} characters")]
    TooLong { field: &'static str, most: usize },

    #[error("`{value}` is not a page the owner writes")]
    UnknownPage { value: String },

    #[error("the drawing `{name}` does not exist")]
    UnknownDrawing { name: String },
}

/// Every language of the site has a value in `texts`.
pub(crate) fn every_language<T>(
    what: &str,
    texts: &std::collections::BTreeMap<Language, T>,
) -> Result<(), ValidationError> {
    match Language::ALL
        .into_iter()
        .find(|language| !texts.contains_key(language))
    {
        Some(language) => Err(ValidationError::MissingText {
            what: what.to_owned(),
            language,
        }),
        None => Ok(()),
    }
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
