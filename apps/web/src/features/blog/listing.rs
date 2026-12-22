//! What the owner's list of articles may be filtered and sorted by, and how
//! the server does it.

use crate::features::listing::ListShape;
use crate::features::shelf::{ARCHIVED, TRASH};

/// Every article in use, those readers have, the drafts, those on the home
/// page, the archive or the trash; the columns sort by title or by when they
/// were last written, the latest first.
pub(crate) const ARTICLE_LIST: ListShape = ListShape {
    filters: &["all", "published", "drafts", "featured", ARCHIVED, TRASH],
    sorts: &["title", "-written"],
};

#[cfg(feature = "ssr")]
pub(crate) use serve::RULES;

#[cfg(feature = "ssr")]
mod serve {
    use std::str::FromStr;

    use sk_kernel::Sort;

    use super::ARTICLE_LIST;
    use crate::features::blog::{ArticleLineView, Standing};
    use crate::features::listing::Rules;

    /// What the list of articles may be sorted by.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum LineField {
        Title,
        Written,
    }

    impl FromStr for LineField {
        type Err = ();

        fn from_str(text: &str) -> Result<Self, ()> {
            match text {
                "title" => Ok(Self::Title),
                "written" => Ok(Self::Written),
                _ => Err(()),
            }
        }
    }

    /// Whether one language of it is published.
    fn is_published(line: &ArticleLineView) -> bool {
        line.languages
            .iter()
            .any(|(_, standing)| *standing != Standing::Draft)
    }

    /// Whether its title holds `text`, case and accents aside.
    fn matches(line: &ArticleLineView, text: &str) -> bool {
        let text = sk_kernel::search_key(text);
        text.is_empty() || sk_kernel::search_key(&line.title).contains(&text)
    }

    pub(crate) const RULES: Rules<ArticleLineView, LineField> = Rules {
        shape: ARTICLE_LIST,
        keeps: |line, filter| {
            line.place.kept_by(filter)
                && match filter {
                    "published" => is_published(line),
                    "drafts" => !is_published(line),
                    "featured" => line.featured,
                    _ => true,
                }
        },
        matches,
        default_sort: Sort::descending(LineField::Written),
        compare: |a, b, field| match field {
            LineField::Title => a.title.to_lowercase().cmp(&b.title.to_lowercase()),
            LineField::Written => a.written.cmp(&b.written),
        },
    };

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::features::listing::ListQuery;
        use crate::features::shelf::ShelfPlace;
        use crate::i18n::Locale;

        fn line(title: &str, standing: Standing, featured: bool, day: u32) -> ArticleLineView {
            ArticleLineView {
                id: title.to_owned(),
                title: title.to_owned(),
                languages: vec![(Locale::fr, standing)],
                written: chrono::TimeZone::with_ymd_and_hms(&chrono::Utc, 2026, 12, day, 9, 0, 0)
                    .single()
                    .expect("a date")
                    .into(),
                featured,
                topics: Vec::new(),
                place: ShelfPlace::Current,
                deleted_at: None,
            }
        }

        fn titles(query: ListQuery) -> Vec<String> {
            let shelved = |title, place| ArticleLineView {
                place,
                ..line(title, Standing::Published, true, 2)
            };
            let lines = vec![
                line("Le cache", Standing::Published, true, 3),
                line("Brouillon", Standing::Draft, false, 5),
                line("Les couches", Standing::Changed, false, 1),
                shelved("Ancien", ShelfPlace::Archived),
                shelved("Raté", ShelfPlace::Trashed),
            ];
            query
                .serve(lines, &RULES, 20)
                .items
                .into_iter()
                .map(|line| line.title)
                .collect()
        }

        #[test]
        fn the_latest_written_come_first() {
            assert_eq!(
                titles(ListQuery::default()),
                ["Brouillon", "Le cache", "Les couches"]
            );
        }

        #[test]
        fn drafts_published_and_featured_are_apart() {
            let filtered = |filter: &str| {
                titles(ListQuery {
                    filter: filter.to_owned(),
                    ..ListQuery::default()
                })
            };
            assert_eq!(filtered("drafts"), ["Brouillon"]);
            assert_eq!(filtered("published"), ["Le cache", "Les couches"]);
            assert_eq!(filtered("featured"), ["Le cache"]);
            assert_eq!(filtered("archived"), ["Ancien"]);
            assert_eq!(filtered("trash"), ["Raté"]);
        }

        #[test]
        fn titles_are_searched_and_sorted() {
            assert_eq!(
                titles(ListQuery {
                    text: "COUCHE".to_owned(),
                    ..ListQuery::default()
                }),
                ["Les couches"]
            );
            assert_eq!(
                titles(ListQuery {
                    sort: "title".to_owned(),
                    ..ListQuery::default()
                }),
                ["Brouillon", "Le cache", "Les couches"]
            );
        }
    }
}
