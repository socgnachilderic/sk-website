/// A value rejected because it breaks a domain invariant.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    #[error("{field} must not be empty")]
    Empty { field: &'static str },

    #[error("{field} must hold in {max} characters")]
    TooLong { field: &'static str, max: usize },

    #[error("`{value}` is not a valid email address")]
    InvalidEmail { value: String },

    #[error("`{value}` is not a valid phone number, expected `+<dial code> <number>`")]
    InvalidPhoneNumber { value: String },

    #[error("`{value}` is not a valid date, expected `YYYY-MM-DD`")]
    InvalidDate { value: String },

    #[error("`{value}` is not a valid account identifier")]
    InvalidAccountId { value: String },

    /// The value itself is not repeated: it may be someone's secret.
    #[error("not a valid secret")]
    InvalidSecret,

    #[error("not a valid recovery code, expected 12 letters and digits")]
    InvalidRecoveryCode,

    #[error("a password needs {min} to {max} characters")]
    WeakPassword { min: usize, max: usize },

    #[error("an access ends after now and within a year")]
    InvalidAccessEnd,
}

/// Trims `value` and rejects it when nothing is left.
pub(crate) fn non_empty(field: &'static str, value: &str) -> Result<String, ValidationError> {
    let trimmed = value.trim();

    if trimmed.is_empty() {
        return Err(ValidationError::Empty { field });
    }

    Ok(trimmed.to_owned())
}

/// As [`non_empty`], and rejects more than `max` characters.
pub(crate) fn short(
    field: &'static str,
    value: &str,
    max: usize,
) -> Result<String, ValidationError> {
    let text = non_empty(field, value)?;

    if text.chars().count() > max {
        return Err(ValidationError::TooLong { field, max });
    }

    Ok(text)
}
