//! How the server draws a page of a list it holds whole: the lists of the
//! applications are put together from several contexts, so they are
//! filtered, sorted and cut here rather than in one query.

use std::cmp::Ordering;
use std::str::FromStr;

use sk_kernel::{Page, PageRequest, Sort, SortOrder};

use super::{ListQuery, ListShape, Listing};

/// What a list may be filtered and sorted by.
pub(crate) struct Rules<T, F> {
    /// Its filters and orders.
    pub(crate) shape: ListShape,
    /// Whether a row passes a filter.
    pub(crate) keeps: fn(&T, &str) -> bool,
    /// Whether a row answers the text typed.
    pub(crate) matches: fn(&T, &str) -> bool,
    /// The order when none is asked for, or an unknown one.
    pub(crate) default_sort: Sort<F>,
    /// How two rows compare on a field, ascending.
    pub(crate) compare: fn(&T, &T, F) -> Ordering,
}

impl ListQuery {
    /// The page of `rows` this query asks for, `size` rows long.
    pub(crate) fn serve<T, F>(&self, rows: Vec<T>, rules: &Rules<T, F>, size: u32) -> Listing<T>
    where
        F: FromStr + Copy,
    {
        let text = self.text.trim();
        let filter = rules
            .shape
            .filters
            .iter()
            .find(|filter| **filter == self.filter)
            .or(rules.shape.filters.first())
            .copied()
            .unwrap_or_default();
        let answering: Vec<T> = rows
            .into_iter()
            .filter(|row| (rules.matches)(row, text))
            .collect();
        let counts = rules
            .shape
            .filters
            .iter()
            .map(|value| {
                let count = answering
                    .iter()
                    .filter(|row| (rules.keeps)(row, value))
                    .count();
                ((*value).to_owned(), count)
            })
            .collect();
        let mut kept: Vec<T> = answering
            .into_iter()
            .filter(|row| (rules.keeps)(row, filter))
            .collect();
        let sort = self.sort.parse::<Sort<F>>().unwrap_or(rules.default_sort);
        // Stable: rows equal on the field keep the order they came in.
        kept.sort_by(|a, b| {
            let ascending = (rules.compare)(a, b, sort.field);

            match sort.order {
                SortOrder::Ascending => ascending,
                SortOrder::Descending => ascending.reverse(),
            }
        });
        let total = kept.len();
        let whole = u64::try_from(total).unwrap_or(u64::MAX);
        let pages = Page::<()>::new(Vec::new(), whole, PageRequest::new(1, size)).pages();
        let request = PageRequest::new(self.page.min(pages), size);
        let start = usize::try_from(request.offset()).unwrap_or(usize::MAX);
        let items = kept
            .into_iter()
            .skip(start)
            .take(usize::try_from(request.size()).unwrap_or(usize::MAX))
            .collect();
        let page = Page::new(items, whole, request);
        Listing {
            pages: page.pages(),
            page: request.page(),
            items: page.items,
            total,
            counts,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fmt;

    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Field {
        Given,
        Name,
    }

    impl FromStr for Field {
        type Err = ();

        fn from_str(text: &str) -> Result<Self, ()> {
            match text {
                "name" => Ok(Self::Name),
                _ => Err(()),
            }
        }
    }

    impl fmt::Display for Field {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(if *self == Self::Name { "name" } else { "given" })
        }
    }

    /// A name and whether it is live.
    type Row = (&'static str, bool);

    const RULES: Rules<Row, Field> = Rules {
        shape: ListShape {
            filters: &["live", "all"],
            sorts: &["name", "-name"],
        },
        keeps: |row, filter| filter == "all" || row.1,
        matches: |row, text| row.0.contains(text),
        default_sort: Sort {
            field: Field::Given,
            order: SortOrder::Ascending,
        },
        compare: |a, b, field| match field {
            Field::Given => Ordering::Equal,
            Field::Name => a.0.cmp(b.0),
        },
    };

    fn rows() -> Vec<Row> {
        vec![
            ("dora", true),
            ("ada", false),
            ("cleo", true),
            ("bea", true),
        ]
    }

    fn names(listing: &Listing<Row>) -> Vec<&str> {
        listing.items.iter().map(|row| row.0).collect()
    }

    fn query(text: &str, filter: &str, sort: &str, page: u32) -> ListQuery {
        ListQuery {
            text: text.to_owned(),
            filter: filter.to_owned(),
            sort: sort.to_owned(),
            page,
        }
    }

    #[test]
    fn an_unknown_filter_or_order_falls_back_to_the_default() {
        let listing = query("", "nope", "nope", 1).serve(rows(), &RULES, 20);

        assert_eq!(names(&listing), ["dora", "cleo", "bea"]);
        assert_eq!(
            listing.counts,
            [("live".to_owned(), 3), ("all".to_owned(), 4)]
        );
    }

    #[test]
    fn the_text_narrows_the_rows_and_the_counts() {
        let listing = query("a", "all", "", 1).serve(rows(), &RULES, 20);

        assert_eq!(names(&listing), ["dora", "ada", "bea"]);
        assert_eq!(listing.count("live"), Some(2));
    }

    #[test]
    fn rows_are_sorted_either_way() {
        assert_eq!(
            names(&query("", "all", "name", 1).serve(rows(), &RULES, 20)),
            ["ada", "bea", "cleo", "dora"]
        );
        assert_eq!(
            names(&query("", "all", "-name", 1).serve(rows(), &RULES, 20)),
            ["dora", "cleo", "bea", "ada"]
        );
    }

    #[test]
    fn a_page_is_cut_and_a_page_too_far_gives_the_last() {
        let second = query("", "all", "name", 2).serve(rows(), &RULES, 3);
        assert_eq!(names(&second), ["dora"]);
        assert_eq!((second.page, second.pages, second.total), (2, 2, 4));

        let beyond = query("", "all", "name", 9).serve(rows(), &RULES, 3);
        assert_eq!((names(&beyond), beyond.page), (vec!["dora"], 2));

        let empty = query("zzz", "all", "", 1).serve(rows(), &RULES, 3);
        assert_eq!((empty.total, empty.page, empty.pages), (0, 1, 1));
    }
}
