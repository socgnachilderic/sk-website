//! What the list of presentations keeps while the owner works on it: the
//! filter, the language, the order and the rows taken out while their
//! removal can still be taken back. It outlives a reload of the list.

use leptos::prelude::*;

use crate::features::presentations::PresentationLine;

/// The order of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Order {
    /// The latest changed first, as the server gives them.
    Changed,
    Title,
    /// The latest read first; those never read last.
    Read,
}

/// The list's filter, order and hidden rows.
#[derive(Debug, Clone, Copy)]
pub(super) struct ListState {
    pub(super) query: RwSignal<String>,
    /// `""` for every language, else its code.
    pub(super) language: RwSignal<&'static str>,
    pub(super) order: RwSignal<Order>,
    /// Presentations whose removal waits for its notification to end.
    pub(super) hidden: RwSignal<Vec<String>>,
}

impl ListState {
    pub(super) fn new() -> Self {
        Self {
            query: RwSignal::new(String::new()),
            language: RwSignal::new(""),
            order: RwSignal::new(Order::Changed),
            hidden: RwSignal::new(Vec::new()),
        }
    }
}

/// The lines the list shows, in its order.
pub(super) fn shown(
    lines: &[PresentationLine],
    query: &str,
    language: &str,
    order: Order,
    hidden: &[String],
) -> Vec<PresentationLine> {
    let mut shown: Vec<PresentationLine> = lines
        .iter()
        .filter(|line| !hidden.contains(&line.presentation.id))
        .filter(|line| language.is_empty() || line.presentation.language == language)
        .filter(|line| line.matches(query))
        .cloned()
        .collect();
    match order {
        Order::Changed => {}
        Order::Title => shown.sort_by_key(|line| line.presentation.title.to_lowercase()),
        Order::Read => shown.sort_by(|a, b| b.last_read.cmp(&a.last_read)),
    }
    shown
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::presentations::PresentationView;
    use crate::shared::i18n::Moment;

    fn line(id: &str, title: &str, language: &str, read: Option<i64>) -> PresentationLine {
        PresentationLine {
            presentation: PresentationView {
                id: id.to_owned(),
                language: language.to_owned(),
                title: title.to_owned(),
                hook: None,
                selections: Vec::new(),
            },
            invitations: 0,
            opened: 0,
            live: 0,
            last_read: read.map(|at| (Moment(at), "Ada".to_owned())),
        }
    }

    fn ids(lines: &[PresentationLine]) -> Vec<&str> {
        lines
            .iter()
            .map(|line| line.presentation.id.as_str())
            .collect()
    }

    #[test]
    fn the_list_filters_by_title_and_language_and_hides_what_is_being_removed() {
        let lines = [
            line("a", "Backend at Acme", "en", None),
            line("b", "Backend chez Initech", "fr", Some(2)),
            line("c", "Lead technique", "fr", Some(1)),
        ];

        assert_eq!(
            ids(&shown(&lines, " backend ", "", Order::Changed, &[])),
            ["a", "b"]
        );
        assert_eq!(
            ids(&shown(&lines, "", "fr", Order::Changed, &[])),
            ["b", "c"]
        );
        assert_eq!(
            ids(&shown(&lines, "", "", Order::Changed, &["b".to_owned()])),
            ["a", "c"]
        );
    }

    #[test]
    fn the_list_sorts_by_title_or_by_the_latest_reading() {
        let lines = [
            line("a", "Lead technique", "fr", None),
            line("b", "backend", "fr", Some(1)),
            line("c", "Data", "fr", Some(2)),
        ];

        assert_eq!(
            ids(&shown(&lines, "", "", Order::Title, &[])),
            ["b", "c", "a"]
        );
        assert_eq!(
            ids(&shown(&lines, "", "", Order::Read, &[])),
            ["c", "b", "a"]
        );
        assert_eq!(
            ids(&shown(&lines, "", "", Order::Changed, &[])),
            ["a", "b", "c"]
        );
    }
}
