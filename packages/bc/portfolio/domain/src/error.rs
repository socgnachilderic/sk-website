use sk_kernel::Language;

/// A value rejected because it breaks a domain invariant.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    #[error("{field} must not be empty")]
    Empty { field: &'static str },

    #[error("`{value}` is not a valid slug: lowercase letters, digits and inner hyphens only")]
    InvalidSlug { value: String },

    #[error("`{value}` is not a month: expected YYYY-MM")]
    InvalidMonth { value: String },

    #[error("the period ends ({end}) before it starts ({start})")]
    PeriodBackwards { start: String, end: String },

    #[error("`{value}` is not a kind of project: personal, client or employer")]
    UnknownKind { value: String },

    #[error("a team counts at least one person")]
    EmptyTeam,

    #[error("a case study shows 3 to 5 main technologies, not {count}")]
    MainTechnologies { count: usize },

    #[error("the technology `{slug}` is listed twice")]
    DuplicateTechnology { slug: String },

    #[error("the case study needs a {language} text")]
    MissingTranslation { language: Language },

    #[error("the {language} text shows {count} key figures: 1 to 4 expected")]
    Figures { language: Language, count: usize },

    #[error("the {language} text and the French one show different numbers of figures")]
    FiguresDiffer { language: Language },

    #[error("the drawing `{name}` is shown but not provided")]
    UnknownDiagram { name: String },

    #[error("two drawings are named `{name}`")]
    DuplicateDiagram { name: String },

    #[error("not a safe SVG drawing: {reason}")]
    UnsafeSvg { reason: &'static str },

    #[error("a heading is of level 2 or 3, not {level}")]
    HeadingLevel { level: u8 },

    #[error("`{href}` is not a link the site follows: http(s), mailto or a path")]
    InvalidLink { href: String },

    #[error("document format {version} is not known: expected {expected}")]
    DocumentVersion { version: u16, expected: u16 },
}

/// Trims `value` and rejects it when nothing is left.
pub(crate) fn non_empty(field: &'static str, value: &str) -> Result<String, ValidationError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(ValidationError::Empty { field });
    }
    Ok(trimmed.to_owned())
}
