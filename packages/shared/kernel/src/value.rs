/// A shared value object rejected at construction.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InvalidValue {
    #[error("`{value}` is not a valid slug: lowercase letters, digits and inner hyphens only")]
    Slug { value: String },

    #[error("`{value}` is not a month: expected YYYY-MM")]
    Month { value: String },

    #[error("the period ends ({end}) before it starts ({start})")]
    PeriodBackwards { start: String, end: String },
}
