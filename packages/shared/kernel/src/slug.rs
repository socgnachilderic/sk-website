use std::fmt;
use std::str::FromStr;

use crate::InvalidValue;

/// Names a thing in addresses, content files and across imports:
/// `sk-website`, `rust`, `postgresql`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Slug(String);

impl Slug {
    /// The longest slug, in bytes.
    pub const MAX: usize = 80;

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// A slug made from a title: its words without accents, lowercase,
    /// joined by hyphens and cut at a word within [`Slug::MAX`]. `None` when
    /// the title holds no letter or digit a slug can keep.
    #[must_use]
    pub fn from_title(title: &str) -> Option<Self> {
        let folded = crate::search_key(title);
        let mut slug = String::new();

        for word in folded
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|word| !word.is_empty())
        {
            let needed = word.len() + usize::from(!slug.is_empty());

            if slug.len() + needed > Self::MAX {
                break;
            }

            if !slug.is_empty() {
                slug.push('-');
            }

            slug.push_str(word);
        }

        slug.parse().ok()
    }

    /// The slug with `-n` after it, for the `n`-th thing that would share
    /// it, shortened to stay within [`Slug::MAX`].
    #[must_use]
    pub fn numbered(&self, n: u32) -> Self {
        let suffix = format!("-{n}");
        let room = Self::MAX - suffix.len();

        let base = if self.0.len() > room {
            self.0[..room].trim_end_matches('-')
        } else {
            &self.0
        };

        Self(format!("{base}{suffix}"))
    }
}

impl FromStr for Slug {
    type Err = InvalidValue;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let valid = !value.is_empty()
            && value.len() <= Self::MAX
            && !value.starts_with('-')
            && !value.ends_with('-')
            && !value.contains("--")
            && value
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');

        if valid {
            Ok(Self(value.to_owned()))
        } else {
            Err(InvalidValue::Slug {
                value: value.to_owned(),
            })
        }
    }
}

impl fmt::Display for Slug {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_becomes_a_slug() {
        let slug = |title| Slug::from_title(title).map(|slug| slug.to_string());

        assert_eq!(
            slug("Des « bounded contexts » en crates Rust\u{a0}!").as_deref(),
            Some("des-bounded-contexts-en-crates-rust")
        );
        assert_eq!(slug("L'été à Douala").as_deref(), Some("l-ete-a-douala"));
        assert_eq!(slug("  ¿? "), None);
        let long = Slug::from_title(&"mot ".repeat(40)).expect("a slug");
        assert!(long.as_str().len() <= Slug::MAX);
        assert!(!long.as_str().ends_with('-'));
    }

    #[test]
    fn a_numbered_slug_stays_valid() {
        let slug: Slug = "le-cache".parse().expect("a slug");
        assert_eq!(slug.numbered(2).as_str(), "le-cache-2");
        let long: Slug = "a".repeat(Slug::MAX).parse().expect("a slug");
        assert_eq!(long.numbered(12).as_str().len(), Slug::MAX);
        assert!(long.numbered(12).as_str().parse::<Slug>().is_ok());
    }

    #[test]
    fn accepts_lowercase_words_joined_by_hyphens() {
        for value in ["rust", "sk-website", "c3", "event-storming-2"] {
            assert_eq!(value.parse::<Slug>().expect(value).as_str(), value);
        }
    }

    #[test]
    fn rejects_anything_else() {
        for value in ["", "Rust", "-rust", "rust-", "a--b", "c++", "é", "a b"] {
            assert!(value.parse::<Slug>().is_err(), "{value}");
        }
    }
}
