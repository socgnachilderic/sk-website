//! What the list of presentations may be filtered and sorted by, and how
//! the server does it.

use crate::features::listing::ListShape;
use crate::features::shelf::{ARCHIVED, TRASH};

/// Every language or one of them, the archive or the trash; the columns
/// sort by title or by the latest reading, the latest first.
pub(crate) const SHAPE: ListShape = ListShape {
    filters: &["all", "fr", "en", ARCHIVED, TRASH],
    sorts: &["title", "-read"],
};

#[cfg(feature = "ssr")]
pub(crate) use serve::RULES;

#[cfg(feature = "ssr")]
mod serve {
    use std::cmp::Ordering;
    use std::str::FromStr;

    use sk_kernel::Sort;

    use super::SHAPE;
    use crate::features::listing::Rules;
    use crate::features::presentations::PresentationLine;
    use crate::i18n::Locale;

    /// What the list of presentations may be sorted by.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum LineField {
        /// The latest changed first, as the presentations come.
        Changed,
        Title,
        /// When it was last read; never read is the earliest.
        Read,
    }

    impl FromStr for LineField {
        type Err = ();

        fn from_str(text: &str) -> Result<Self, ()> {
            match text {
                "title" => Ok(Self::Title),
                "read" => Ok(Self::Read),
                _ => Err(()),
            }
        }
    }

    pub(crate) const RULES: Rules<PresentationLine, LineField> = Rules {
        shape: SHAPE,
        keeps: |line, filter| {
            let in_language = filter
                .parse::<Locale>()
                .ok()
                .is_none_or(|lang| line.presentation.language == lang);
            line.presentation.place.kept_by(filter) && in_language
        },
        matches: |line, text| line.matches(text),
        default_sort: Sort::ascending(LineField::Changed),
        compare: |a, b, field| match field {
            LineField::Changed => Ordering::Equal,
            LineField::Title => a
                .presentation
                .title
                .to_lowercase()
                .cmp(&b.presentation.title.to_lowercase()),
            LineField::Read => {
                let at = |line: &PresentationLine| line.last_read.as_ref().map(|(at, _)| *at);
                at(a).cmp(&at(b))
            }
        },
    };
}
