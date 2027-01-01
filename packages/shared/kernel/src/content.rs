use std::fmt;
use std::str::FromStr;

/// The PostgreSQL channel on which a change of published content is
/// announced, so that every process reading it (the web server's cache)
/// forgets what it kept. The payload names a [`ContentTopic`].
pub const CONTENT_CHANNEL: &str = "sk_content";

/// A family of published content that changes together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContentTopic {
    /// Case studies and technologies.
    Portfolio,
    /// The résumé: profile and career catalogue.
    Resume,
    /// Quotes, the reading notebook, notable posts and testimonials.
    Site,
    /// The owner's account.
    Identity,
    /// Articles and their topics.
    Blog,
}

impl ContentTopic {
    pub const ALL: [Self; 5] = [
        Self::Portfolio,
        Self::Resume,
        Self::Site,
        Self::Identity,
        Self::Blog,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::Portfolio => "portfolio",
            Self::Resume => "resume",
            Self::Site => "site",
            Self::Identity => "identity",
            Self::Blog => "blog",
        }
    }
}

impl fmt::Display for ContentTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// A payload that names no topic.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a content topic")]
pub struct UnknownTopic(pub String);

impl FromStr for ContentTopic {
    type Err = UnknownTopic;

    fn from_str(code: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|topic| topic.code() == code)
            .ok_or_else(|| UnknownTopic(code.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_back_every_code() {
        for topic in ContentTopic::ALL {
            assert_eq!(topic.code().parse(), Ok(topic));
        }

        assert!("cities".parse::<ContentTopic>().is_err());
    }
}
