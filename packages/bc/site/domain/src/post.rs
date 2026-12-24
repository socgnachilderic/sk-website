use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use sk_kernel::{Language, Slug, YearMonth};

use crate::error::{ValidationError, every_language, non_empty};

/// Where a publication was posted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Network {
    LinkedIn,
    GitHub,
    X,
    Mastodon,
    YouTube,
    Blog,
}

impl Network {
    pub const ALL: [Self; 6] = [
        Self::LinkedIn,
        Self::GitHub,
        Self::X,
        Self::Mastodon,
        Self::YouTube,
        Self::Blog,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::LinkedIn => "linkedin",
            Self::GitHub => "github",
            Self::X => "x",
            Self::Mastodon => "mastodon",
            Self::YouTube => "youtube",
            Self::Blog => "blog",
        }
    }
}

impl FromStr for Network {
    type Err = ValidationError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|network| network.code() == value)
            .ok_or_else(|| ValidationError::UnknownNetwork {
                value: value.to_owned(),
            })
    }
}

impl fmt::Display for Network {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

/// A publication in one language: what it is about, in the owner's words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostText {
    title: String,
    excerpt: String,
}

impl PostText {
    /// # Errors
    ///
    /// [`ValidationError::Empty`] when the title or the excerpt is blank.
    pub fn new(title: &str, excerpt: &str) -> Result<Self, ValidationError> {
        Ok(Self {
            title: non_empty("title", title)?,
            excerpt: non_empty("excerpt", excerpt)?,
        })
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn excerpt(&self) -> &str {
        &self.excerpt
    }
}

/// A publication of the owner's social networks put forward on the home
/// page: a link out, never an embed, so no third-party script runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotablePost {
    slug: Slug,
    network: Network,
    url: String,
    published: YearMonth,
    texts: BTreeMap<Language, PostText>,
}

impl NotablePost {
    /// # Errors
    ///
    /// [`ValidationError::InvalidLink`] when `url` is not an https address,
    /// [`ValidationError::MissingText`] when a language has no text.
    pub fn new(
        slug: Slug,
        network: Network,
        url: &str,
        published: YearMonth,
        texts: BTreeMap<Language, PostText>,
    ) -> Result<Self, ValidationError> {
        let url = url.trim();
        let host = url.strip_prefix("https://").unwrap_or_default();

        if host.is_empty() || host.starts_with('/') || url.chars().any(char::is_whitespace) {
            return Err(ValidationError::InvalidLink {
                href: url.to_owned(),
            });
        }

        every_language(&format!("the post {slug}"), &texts)?;
        Ok(Self {
            slug,
            network,
            url: url.to_owned(),
            published,
            texts,
        })
    }

    pub fn slug(&self) -> &Slug {
        &self.slug
    }

    pub fn network(&self) -> Network {
        self.network
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    pub fn published(&self) -> YearMonth {
        self.published
    }

    /// # Panics
    ///
    /// Never: the constructor checked that every language has a text.
    pub fn text(&self, language: Language) -> &PostText {
        self.texts
            .get(&language)
            .expect("a post has a text in every language")
    }

    pub fn texts(&self) -> &BTreeMap<Language, PostText> {
        &self.texts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn post(url: &str) -> Result<NotablePost, ValidationError> {
        let text = PostText::new("On boundaries", "Why contexts stay apart.").expect("a text");
        NotablePost::new(
            "boundaries".parse().expect("a slug"),
            Network::LinkedIn,
            url,
            "2026-11".parse().expect("a month"),
            Language::ALL
                .into_iter()
                .map(|language| (language, text.clone()))
                .collect(),
        )
    }

    #[test]
    fn a_post_links_out_over_https() {
        assert!(post("https://www.linkedin.com/posts/abc").is_ok());

        for wrong in [
            "http://example.com",
            "javascript:alert(1)",
            "https://",
            "https:///x",
            "https://a b",
        ] {
            assert!(
                matches!(post(wrong), Err(ValidationError::InvalidLink { .. })),
                "{wrong}"
            );
        }
    }

    #[test]
    fn networks_read_back_from_their_code() {
        for network in Network::ALL {
            assert_eq!(network.code().parse::<Network>(), Ok(network));
        }

        assert!("myspace".parse::<Network>().is_err());
    }
}
