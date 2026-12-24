use std::fmt;
use std::str::FromStr;

/// Where a reader came from, kept by family only: never the address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Source {
    /// A search engine.
    Search,
    /// A social network or a forum.
    Social,
    /// No referrer: an address typed, a bookmark, an application.
    Direct,
    /// Any other site.
    Referral,
    /// Another page of the site: the reader was already here.
    Within,
}

/// Search engines, by a part of their host.
const SEARCH: &[&str] = &[
    "google.",
    "bing.",
    "duckduckgo.",
    "qwant.",
    "ecosia.",
    "yahoo.",
    "yandex.",
    "baidu.",
    "startpage.",
    "search.brave.",
    "kagi.",
    "naver.",
    "seznam.",
];

/// Social networks and forums, by a part of their host.
const SOCIAL: &[&str] = &[
    "linkedin.",
    "lnkd.in",
    "twitter.",
    "x.com",
    "t.co",
    "facebook.",
    "fb.",
    "instagram.",
    "reddit.",
    "news.ycombinator.",
    "mastodon",
    "bsky.",
    "threads.",
    "youtube.",
    "discord",
    "slack.",
    "whatsapp.",
    "telegram.",
    "t.me",
    "dev.to",
    "medium.",
];

impl Source {
    pub const ALL: [Self; 5] = [
        Self::Search,
        Self::Social,
        Self::Direct,
        Self::Referral,
        Self::Within,
    ];

    /// The family of a page read: `within_site` when the reader moved from
    /// another page of the site, else by the referrer's host, which is
    /// forgotten once classified.
    pub fn of(within_site: bool, referrer_host: Option<&str>, own_host: &str) -> Self {
        if within_site {
            return Self::Within;
        }

        let Some(host) = referrer_host
            .map(|host| host.trim().trim_start_matches("www.").to_ascii_lowercase())
            .filter(|host| !host.is_empty())
        else {
            return Self::Direct;
        };

        let own = own_host.trim_start_matches("www.").to_ascii_lowercase();

        if host == own {
            Self::Within
        } else if SEARCH.iter().any(|engine| host.contains(engine)) {
            Self::Search
        } else if SOCIAL.iter().any(|network| {
            host == *network || host.starts_with(network) || host.contains(&format!(".{network}"))
        }) {
            Self::Social
        } else {
            Self::Referral
        }
    }

    /// Whether the reader arrived with this page: a visit starts here.
    pub fn starts_a_visit(self) -> bool {
        self != Self::Within
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Search => "search",
            Self::Social => "social",
            Self::Direct => "direct",
            Self::Referral => "referral",
            Self::Within => "within",
        }
    }
}

impl fmt::Display for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// A code that names no source family.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a source: search, social, direct, referral or within")]
pub struct UnknownSource(pub String);

impl FromStr for Source {
    type Err = UnknownSource;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|source| source.code() == value)
            .ok_or_else(|| UnknownSource(value.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWN: &str = "childeric.dev";

    #[test]
    fn a_referrer_is_kept_by_family() {
        let of = |host: Option<&str>| Source::of(false, host, OWN);
        assert_eq!(of(None), Source::Direct);
        assert_eq!(of(Some("")), Source::Direct);
        assert_eq!(of(Some("www.google.fr")), Source::Search);
        assert_eq!(of(Some("duckduckgo.com")), Source::Search);
        assert_eq!(of(Some("www.linkedin.com")), Source::Social);
        assert_eq!(of(Some("t.co")), Source::Social);
        assert_eq!(of(Some("old.reddit.com")), Source::Social);
        assert_eq!(of(Some("github.com")), Source::Referral);
        assert_eq!(
            of(Some("toco.example")),
            Source::Referral,
            "t.co only as a host"
        );
        assert_eq!(of(Some("www.childeric.dev")), Source::Within);
        assert_eq!(Source::of(true, Some("www.google.fr"), OWN), Source::Within);
    }

    #[test]
    fn only_an_arrival_starts_a_visit() {
        assert!(Source::Direct.starts_a_visit());
        assert!(!Source::Within.starts_a_visit());
    }

    #[test]
    fn a_source_reads_back_from_its_code() {
        for source in Source::ALL {
            assert_eq!(source.code().parse(), Ok(source));
        }

        assert!("email".parse::<Source>().is_err());
    }
}
