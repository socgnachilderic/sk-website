/// A value rejected because it breaks a domain invariant.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    #[error("{field} must not be empty")]
    Empty { field: &'static str },

    #[error("`{value}` is not a valid email address")]
    InvalidEmail { value: String },

    #[error("`{value}` is not a valid phone number, expected `+<dial code> <number>`")]
    InvalidPhoneNumber { value: String },

    #[error("`{value}` is not a valid date, expected `YYYY-MM-DD`")]
    InvalidDate { value: String },

    #[error("`{value}` is not a valid user identifier")]
    InvalidUserId { value: String },
}

/// Trims `value` and rejects it when nothing is left.
pub(crate) fn non_empty(field: &'static str, value: &str) -> Result<String, ValidationError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(ValidationError::Empty { field });
    }
    Ok(trimmed.to_owned())
}
