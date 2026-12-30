use std::fmt;
use std::str::FromStr;

/// The phases of a project, in the order they usually follow. A project may
/// start at any of them, and skip some.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Phase {
    Needs,
    Analysis,
    Design,
    Development,
    Tests,
    Deployment,
    Maintenance,
    Support,
    Closure,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("no phase is called {0}")]
pub struct UnknownPhase(String);

impl Phase {
    pub const ALL: [Self; 9] = [
        Self::Needs,
        Self::Analysis,
        Self::Design,
        Self::Development,
        Self::Tests,
        Self::Deployment,
        Self::Maintenance,
        Self::Support,
        Self::Closure,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::Needs => "needs",
            Self::Analysis => "analysis",
            Self::Design => "design",
            Self::Development => "development",
            Self::Tests => "tests",
            Self::Deployment => "deployment",
            Self::Maintenance => "maintenance",
            Self::Support => "support",
            Self::Closure => "closure",
        }
    }

    /// The one that usually follows.
    pub fn next(self) -> Option<Self> {
        Self::ALL.into_iter().find(|phase| *phase > self)
    }
}

impl fmt::Display for Phase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl FromStr for Phase {
    type Err = UnknownPhase;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|phase| phase.code() == value)
            .ok_or_else(|| UnknownPhase(value.to_owned()))
    }
}
