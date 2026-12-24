//! Moving through a list of options from the keyboard, as a listbox does:
//! pure, so the select's behaviour is tested without a browser.

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// `text` lowercase and without accents, as a letter typed is compared.
fn fold(text: &str) -> String {
    text.nfd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .collect()
}

/// Where a key moves the highlight in `len` options, from `active`; `None`
/// when the key does not move it.
pub(super) fn moved(key: &str, active: usize, len: usize) -> Option<usize> {
    let last = len.checked_sub(1)?;

    match key {
        "ArrowDown" => Some((active + 1).min(last)),
        "ArrowUp" => Some(active.saturating_sub(1)),
        "Home" | "PageUp" => Some(0),
        "End" | "PageDown" => Some(last),
        _ => None,
    }
}

/// The next option after `active` whose label starts with `typed` (a
/// letter, accents and case ignored), going round to the first.
pub(super) fn typed_ahead(labels: &[String], active: usize, typed: &str) -> Option<usize> {
    let typed = fold(typed);

    if typed.is_empty() || labels.is_empty() {
        return None;
    }

    (1..=labels.len())
        .map(|step| (active + step) % labels.len())
        .find(|&at| fold(&labels[at]).starts_with(&typed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_stop_at_the_ends() {
        assert_eq!(moved("ArrowDown", 0, 3), Some(1));
        assert_eq!(moved("ArrowDown", 2, 3), Some(2));
        assert_eq!(moved("ArrowUp", 0, 3), Some(0));
        assert_eq!(moved("End", 0, 3), Some(2));
        assert_eq!(moved("Home", 2, 3), Some(0));
        assert_eq!(moved("a", 0, 3), None);
        assert_eq!(moved("ArrowDown", 0, 0), None);
    }

    #[test]
    fn a_letter_finds_the_next_option_it_starts() {
        let labels = [
            "Écrit",
            "Angle : backend",
            "Angle : produit",
            "Tel que catalogué",
        ]
        .map(str::to_owned);

        assert_eq!(typed_ahead(&labels, 0, "a"), Some(1));
        assert_eq!(typed_ahead(&labels, 1, "A"), Some(2));
        assert_eq!(typed_ahead(&labels, 2, "a"), Some(1), "goes round");
        assert_eq!(typed_ahead(&labels, 3, "e"), Some(0), "accents ignored");
        assert_eq!(typed_ahead(&labels, 0, "z"), None);
    }
}
