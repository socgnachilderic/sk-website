use std::fmt;
use std::str::FromStr;

use uuid::Uuid;

/// A kind of thing readers comment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TargetKind {
    /// An article or a workshop.
    Article,
    /// What a client said, published.
    Testimonial,
}

impl TargetKind {
    pub const ALL: [Self; 2] = [Self::Article, Self::Testimonial];

    pub fn code(self) -> &'static str {
        match self {
            Self::Article => "article",
            Self::Testimonial => "testimonial",
        }
    }
}

/// What is commented: a thing another context publishes, whatever the
/// language it is read in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Target {
    pub kind: TargetKind,
    pub id: Uuid,
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.kind.code(), self.id)
    }
}

/// A text that names nothing readers comment.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not something to comment")]
pub struct UnknownTarget(pub String);

impl FromStr for Target {
    type Err = UnknownTarget;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let unknown = || UnknownTarget(value.to_owned());
        let (code, id) = value.split_once(':').ok_or_else(unknown)?;
        let kind = TargetKind::ALL
            .into_iter()
            .find(|kind| kind.code() == code)
            .ok_or_else(unknown)?;
        Ok(Self {
            kind,
            id: id.parse().map_err(|_| unknown())?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_target_is_read_back_from_its_name() {
        let target = Target {
            kind: TargetKind::Article,
            id: Uuid::nil(),
        };

        assert_eq!(target.to_string().parse(), Ok(target));

        for unknown in [
            "",
            "article",
            "article:42",
            "house:00000000-0000-0000-0000-000000000000",
        ] {
            assert!(unknown.parse::<Target>().is_err(), "{unknown}");
        }
    }
}
