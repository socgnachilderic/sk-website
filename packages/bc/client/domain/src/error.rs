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

    #[error("the link is not a web address")]
    InvalidLink,

    #[error("{most} deliverables at most are handed over at once")]
    TooManyDeliverables { most: usize },

    #[error("a project cannot be {event} while it is {stage}")]
    OutOfOrder {
        event: &'static str,
        stage: &'static str,
    },

    #[error("the history does not begin with the opening")]
    NoOpening,

    #[error("the project has moved on since it was read")]
    ChangedSince,

    #[error("no such task")]
    UnknownTask,

    #[error("a board holds {most} tasks at most")]
    TooManyTasks { most: usize },

    #[error("the client was already handed something for this project, or wrote about it")]
    HasHistory,

    #[error("this kind of file is not taken, or the file is not what its name says")]
    FileRefused,

    #[error("the file is too heavy")]
    FileTooHeavy,

    #[error("its author did not agree to it being published")]
    NotAgreed,

    #[error("the words kept private take at least {least} characters")]
    PrivateWordsTooShort { least: usize },

    #[error("{most} words at most are kept private")]
    TooManyPrivateWords { most: usize },

    #[error("a project holds {most} files at most")]
    TooManyFiles { most: usize },
}

/// `value` without the blanks around it, over several lines if need be.
pub(crate) fn words(
    field: &'static str,
    value: &str,
    most: usize,
) -> Result<String, ValidationError> {
    let value = value.trim().replace("\r\n", "\n");

    if value.is_empty() {
        return Err(ValidationError::Empty { field });
    }

    if value.chars().count() > most {
        return Err(ValidationError::TooLong { field, most });
    }

    Ok(value)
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
