use sk_kernel::Language;

/// A catalogue value rejected because it breaks a domain invariant.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    #[error(transparent)]
    Value(#[from] sk_kernel::InvalidValue),

    #[error(transparent)]
    Shelf(#[from] sk_kernel::ShelfError),

    #[error("{field} must not be empty")]
    Empty { field: &'static str },

    #[error(
        "`{value}` is not a kind of catalogue item: experience, education, skill or certification"
    )]
    UnknownKind { value: String },

    #[error("{kind} `{slug}` needs {what}")]
    Missing {
        kind: &'static str,
        slug: String,
        what: &'static str,
    },

    #[error("{kind} `{slug}` has no {what}")]
    Unexpected {
        kind: &'static str,
        slug: String,
        what: &'static str,
    },

    #[error("the skill `{slug}` names more than one technology")]
    SkillTechnologies { slug: String },

    #[error("the technology `{slug}` is listed twice")]
    DuplicateTechnology { slug: String },

    #[error("`{name}` needs a {language} text")]
    MissingTranslation { name: String, language: Language },

    #[error("the angle `{name}` is written twice")]
    DuplicateAngle { name: String },

    #[error("`{href}` is not a web address: http or https expected")]
    InvalidLink { href: String },

    #[error("`{value}` is neither a catalogue item nor a project")]
    UnknownSubject { value: String },

    #[error("the project `{slug}` has no angles: only catalogue items do")]
    AngleOfProject { slug: String },

    #[error("`{slug}` is chosen twice")]
    DuplicateSubject { slug: String },
}

/// Trims `value` and rejects it when nothing is left.
pub(crate) fn non_empty(field: &'static str, value: &str) -> Result<String, ValidationError> {
    let trimmed = value.trim();

    if trimmed.is_empty() {
        return Err(ValidationError::Empty { field });
    }

    Ok(trimmed.to_owned())
}

/// Trims an optional text; a blank one is no text.
pub(crate) fn optional(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

/// Every language of the site has a text.
pub(crate) fn every_language<T>(
    name: &str,
    texts: &std::collections::BTreeMap<Language, T>,
) -> Result<(), ValidationError> {
    for language in Language::ALL {
        if !texts.contains_key(&language) {
            return Err(ValidationError::MissingTranslation {
                name: name.to_owned(),
                language,
            });
        }
    }

    Ok(())
}
