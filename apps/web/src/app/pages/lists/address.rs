//! A list's state kept in the page's address: `?q=…&filter=…&sort=…&page=…`,
//! so a reload, a shared link or coming back from another page finds the
//! list as it was left; it is replaced, never pushed onto the history.
//! What is typed reaches the address after a pause; choosing another
//! filter, order or text goes back to the first page.

use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::hooks::{use_location, use_query_map};
use leptos_router::params::ParamsMap;
use leptos_use::signal_debounced;

use crate::features::listing::{ListQuery, ListShape};
use crate::shared::components::TYPING_PAUSE_MS;
use crate::shared::navigation::use_navigator;

// How the address spells a list's state: kept beside the address, away
// from the type the server shares.
impl ListShape {
    /// The query the address asks for; anything unknown is the default.
    fn read(self, address: &ParamsMap) -> (String, &'static str, &'static str, u32) {
        let known = |list: &'static [&'static str], key: &str| {
            address
                .get(key)
                .and_then(|value| list.iter().find(|known| **known == value).copied())
        };
        (
            address.get("q").unwrap_or_default(),
            known(self.filters, "filter")
                .or(self.filters.first().copied())
                .unwrap_or_default(),
            known(self.sorts, "sort").unwrap_or_default(),
            address
                .get("page")
                .and_then(|page| page.parse().ok())
                .unwrap_or(1)
                .max(1),
        )
    }

    /// `address` with the list's state written in, defaults left out; the
    /// page's other parameters are kept.
    fn write(
        self,
        address: &ParamsMap,
        text: &str,
        filter: &str,
        sort: &str,
        page: u32,
    ) -> ParamsMap {
        let mut written = address.clone();

        for key in ["q", "filter", "sort", "page"] {
            written.remove(key);
        }

        let text = text.trim();

        if !text.is_empty() {
            written.insert("q", text.to_owned());
        }

        if self.filters.first().is_some_and(|first| *first != filter) {
            written.insert("filter", filter.to_owned());
        }

        if !sort.is_empty() {
            written.insert("sort", sort.to_owned());
        }

        if page > 1 {
            written.insert("page", page.to_string());
        }

        written
    }
}

/// The state of a list, read from and written to the address.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ListAddress {
    /// What is typed in the search field.
    pub(crate) text: RwSignal<String>,
    pub(crate) filter: RwSignal<&'static str>,
    /// `""` for the list's own order.
    pub(crate) sort: RwSignal<&'static str>,
    pub(crate) page: RwSignal<u32>,
    /// What the address asks the server for.
    pub(crate) query: Memo<ListQuery>,
}

impl ListAddress {
    pub(crate) fn new(shape: ListShape) -> Self {
        let address = use_query_map();
        let (text, filter, sort, page) = address.with_untracked(|address| shape.read(address));
        let this = Self {
            text: RwSignal::new(text),
            filter: RwSignal::new(filter),
            sort: RwSignal::new(sort),
            page: RwSignal::new(page),
            query: Memo::new(move |_| {
                let (text, filter, sort, page) = address.with(|address| shape.read(address));
                ListQuery {
                    text,
                    filter: filter.to_owned(),
                    sort: sort.to_owned(),
                    page,
                }
            }),
        };
        this.follow(shape, address);
        this
    }

    /// Keeps the address and the signals in step, both ways.
    fn follow(self, shape: ListShape, address: Memo<ParamsMap>) {
        let navigator = use_navigator();
        let path = use_location().pathname;
        let typed = signal_debounced(self.text, TYPING_PAUSE_MS);
        // The query string this list last wrote: when the address comes
        // back to it, it is the echo of its own change, not a new one.
        let written = StoredValue::new(None::<String>);

        Effect::new(move |_| {
            let (filter, sort, page) = (self.filter.get(), self.sort.get(), self.page.get());
            let typed = typed.get();
            let (text_now, filter_now, sort_now, _) =
                address.with_untracked(|address| shape.read(address));
            // The field may already agree with the address while its
            // debounced copy lags behind, as after a link to this page.
            let agrees = self
                .text
                .with_untracked(|field| field.trim() == text_now.trim());
            let text = if agrees { text_now.clone() } else { typed };
            let moved = text.trim() != text_now.trim() || filter != filter_now || sort != sort_now;

            let page = if moved && page != 1 {
                self.page.set(1);
                1
            } else {
                page
            };

            let next = address
                .with_untracked(|current| shape.write(current, &text, filter, sort, page))
                .to_query_string();
            let unchanged = address.with_untracked(ParamsMap::to_query_string) == next
                || written.with_value(|written| written.as_ref() == Some(&next));

            if !unchanged {
                written.set_value(Some(next.clone()));
                navigator.go(
                    &format!("{}{next}", path.get_untracked()),
                    NavigateOptions {
                        replace: true,
                        scroll: false,
                        ..NavigateOptions::default()
                    },
                );
            }
        });

        Effect::new(move |_| {
            let query = address.with(ParamsMap::to_query_string);

            // The echo of this list's own change: taken once.
            if written.with_value(|written| written.as_ref() == Some(&query)) {
                written.set_value(None);
                return;
            }

            let (text, filter, sort, page) = address.with_untracked(|address| shape.read(address));
            self.text.set(text);
            self.filter.set(filter);
            self.sort.set(sort);
            self.page.set(page);
        });
    }
}

// `ParamsMap` decodes through the browser's API unless the crate is built
// for the server: these tests run with `--features ssr`.
#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;

    const SHAPE: ListShape = ListShape {
        filters: &["live", "ended", "all"],
        sorts: &["recruiter", "-access"],
    };

    fn address(pairs: &[(&'static str, &str)]) -> ParamsMap {
        pairs
            .iter()
            .map(|(key, value)| (*key, (*value).to_owned()))
            .collect()
    }

    #[test]
    fn the_address_is_read_with_defaults_for_what_it_misses_or_spells_wrong() {
        assert_eq!(SHAPE.read(&address(&[])), (String::new(), "live", "", 1));
        assert_eq!(
            SHAPE.read(&address(&[
                ("q", "ada"),
                ("filter", "all"),
                ("sort", "-access"),
                ("page", "3")
            ])),
            ("ada".to_owned(), "all", "-access", 3)
        );
        assert_eq!(
            SHAPE.read(&address(&[("filter", "x"), ("sort", "x"), ("page", "0")])),
            (String::new(), "live", "", 1)
        );
    }

    #[test]
    fn defaults_stay_out_of_the_address_and_other_parameters_stay_in() {
        let current = address(&[("presentation", "p1"), ("page", "4")]);

        assert_eq!(
            SHAPE.write(&current, " ", "live", "", 1).to_query_string(),
            "?presentation=p1"
        );
        let written = SHAPE.write(&current, "ada", "all", "recruiter", 2);
        assert_eq!(
            SHAPE.read(&written),
            ("ada".to_owned(), "all", "recruiter", 2)
        );
        assert_eq!(written.get("presentation").as_deref(), Some("p1"));
    }
}
