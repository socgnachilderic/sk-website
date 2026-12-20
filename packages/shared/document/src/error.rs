/// A document rejected because it breaks a rule of the format.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DocumentError {
    #[error("a document holds at least one block")]
    Empty,

    #[error("a heading is of level 2 or 3, not {level}")]
    HeadingLevel { level: u8 },

    #[error("only a section, under a level 2 heading, can be kept from some readers")]
    SubsectionVisibility,

    #[error("`{href}` is not a link the site follows: http(s), mailto or a path")]
    InvalidLink { href: String },

    #[error("document format {version} is not known: expected {expected}")]
    Version { version: u16, expected: u16 },
}
