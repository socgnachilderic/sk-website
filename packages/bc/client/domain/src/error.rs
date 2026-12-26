/// Why a value of the client context is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    #[error("the {field} is missing")]
    Empty { field: &'static str },

    #[error("the {field} is longer than {most} characters")]
    TooLong { field: &'static str, most: usize },

    #[error("the need takes at least {least} characters to be understood")]
    NeedTooShort { least: usize },

    #[error("the email address is not valid")]
    InvalidEmail,

    #[error("the request has already been answered")]
    AlreadyAnswered,

    #[error("this person already belongs to the organisation")]
    AlreadyMember,

    #[error("an organisation holds {most} people at most")]
    TooManyMembers { most: usize },
}

/// `value` without the blanks around it, on a single line.
pub(crate) fn line(
    field: &'static str,
    value: &str,
    most: usize,
) -> Result<String, ValidationError> {
    let value = value.split_whitespace().collect::<Vec<_>>().join(" ");

    if value.is_empty() {
        return Err(ValidationError::Empty { field });
    }

    if value.chars().count() > most {
        return Err(ValidationError::TooLong { field, most });
    }

    Ok(value)
}
