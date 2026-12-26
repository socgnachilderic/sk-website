use std::fmt;
use std::str::FromStr;

use crate::ValidationError;

/// What a piece of writing is for: an article to read, or a workshop to do.
/// Both are written, filed and published the same way, each in its own list
/// and at its own address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Form {
    #[default]
    Article,
    /// A programming lesson the reader works through.
    Workshop,
}

impl Form {
    pub const ALL: [Self; 2] = [Self::Article, Self::Workshop];

    pub fn code(self) -> &'static str {
        match self {
            Self::Article => "article",
            Self::Workshop => "workshop",
        }
    }
}

impl fmt::Display for Form {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl FromStr for Form {
    type Err = ValidationError;

    fn from_str(code: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|form| form.code() == code)
            .ok_or_else(|| ValidationError::UnknownForm(code.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_form_is_read_back_from_its_code() {
        for form in Form::ALL {
            assert_eq!(form.code().parse(), Ok(form));
        }

        assert!("poem".parse::<Form>().is_err());
    }
}
