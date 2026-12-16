use std::fmt;
use std::str::FromStr;

use crate::ValidationError;

/// A step of the journey told by the home page: a request crosses every layer
/// of a system, then the product's long loop, and comes back as a response.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum JourneyStep {
    Interface,
    Api,
    Domain,
    Data,
    Return,
    LongLoop,
    Response,
}

impl JourneyStep {
    /// Every step, in the order the request meets them.
    pub const ALL: [Self; 7] = [
        Self::Interface,
        Self::Api,
        Self::Domain,
        Self::Data,
        Self::Return,
        Self::LongLoop,
        Self::Response,
    ];

    /// The name stored and written in content files.
    pub fn slug(self) -> &'static str {
        match self {
            Self::Interface => "interface",
            Self::Api => "api",
            Self::Domain => "domain",
            Self::Data => "data",
            Self::Return => "return",
            Self::LongLoop => "long-loop",
            Self::Response => "response",
        }
    }
}

impl fmt::Display for JourneyStep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.slug())
    }
}

impl FromStr for JourneyStep {
    type Err = ValidationError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|step| step.slug() == value)
            .ok_or_else(|| ValidationError::UnknownJourneyStep {
                value: value.to_owned(),
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_back_every_step() {
        for step in JourneyStep::ALL {
            assert_eq!(step.slug().parse(), Ok(step));
        }
    }

    #[test]
    fn rejects_an_unknown_step() {
        assert_eq!(
            "lobby".parse::<JourneyStep>(),
            Err(ValidationError::UnknownJourneyStep {
                value: "lobby".into()
            })
        );
    }
}
