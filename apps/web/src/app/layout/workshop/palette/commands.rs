//! What the command palette offers, and how what the owner types ranks it.

use icondata_core::Icon;

use super::super::section::Section;
use crate::i18n::{Locale, td_string};

/// Something the palette does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Command {
    /// Opens a delivered section.
    Go(Section),
    NewPresentation,
    /// The invitations' tab of the applications.
    Invitations,
    Invite,
    ViewSite,
    Theme,
    Language,
    Fold,
}

impl Command {
    /// Every command, in the order shown before anything is typed: the
    /// sections first, then the actions, then the preferences.
    pub(crate) fn all() -> Vec<Self> {
        Section::ALL
            .into_iter()
            .filter(|section| section.page().is_some())
            .map(Self::Go)
            .chain([
                Self::Invitations,
                Self::NewPresentation,
                Self::Invite,
                Self::ViewSite,
                Self::Theme,
                Self::Language,
                Self::Fold,
            ])
            .collect()
    }

    pub(crate) fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Go(section) => section.label(locale),
            Self::Invitations => td_string!(locale, admin.sections.invitations),
            Self::NewPresentation => td_string!(locale, admin.palette.new_presentation),
            Self::Invite => td_string!(locale, admin.palette.invite),
            Self::ViewSite => td_string!(locale, admin.to_site),
            Self::Theme => td_string!(locale, admin.palette.theme),
            Self::Language => td_string!(locale, admin.palette.language),
            Self::Fold => td_string!(locale, admin.palette.fold),
        }
    }

    /// What kind of command it is, shown on its right.
    pub(crate) fn kind(self, locale: Locale) -> &'static str {
        match self {
            Self::Go(_) | Self::Invitations => td_string!(locale, admin.palette.go),
            Self::NewPresentation | Self::Invite | Self::ViewSite => {
                td_string!(locale, admin.palette.action)
            }
            Self::Theme | Self::Language | Self::Fold => {
                td_string!(locale, admin.palette.preference)
            }
        }
    }

    pub(crate) fn icon(self) -> Icon {
        match self {
            Self::Go(section) => section.icon(),
            Self::Invitations => icondata_lu::LuMails,
            Self::NewPresentation => icondata_lu::LuPlus,
            Self::Invite => icondata_lu::LuSend,
            Self::ViewSite => icondata_lu::LuArrowUpRight,
            Self::Theme => icondata_lu::LuSunMoon,
            Self::Language => icondata_lu::LuLanguages,
            Self::Fold => icondata_lu::LuPanelLeft,
        }
    }
}

/// The items whose label answers `query`, best first: a label that starts
/// with it, then one with a word that starts with it, then one that holds its
/// letters in order. Case and accents do not count; ties keep their order.
pub(crate) fn rank<T: Copy>(query: &str, items: &[(T, &str)]) -> Vec<T> {
    let query = plain(query.trim());
    let mut scored = items
        .iter()
        .filter_map(|(item, label)| score(&query, &plain(label)).map(|score| (score, *item)))
        .collect::<Vec<_>>();
    scored.sort_by_key(|(score, _)| *score);
    scored.into_iter().map(|(_, item)| item).collect()
}

/// How well `label` answers `query`, lower being better; `None` when it
/// does not.
fn score(query: &str, label: &str) -> Option<u8> {
    if label.starts_with(query) {
        Some(0)
    } else if label
        .split(|c: char| !c.is_alphanumeric())
        .any(|word| word.starts_with(query))
    {
        Some(1)
    } else {
        let mut letters = label.chars();
        query
            .chars()
            .filter(|c| !c.is_whitespace())
            .all(|wanted| letters.any(|c| c == wanted))
            .then_some(2)
    }
}

/// `text` in lower case without the accents of French and English.
fn plain(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ÿ' => 'y',
            other => other,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ITEMS: [(u8, &str); 4] = [
        (1, "Tableau de bord"),
        (2, "Présentations"),
        (3, "Nouvelle présentation"),
        (4, "Thème sombre ou clair"),
    ];

    #[test]
    fn nothing_typed_keeps_every_command_in_order() {
        assert_eq!(rank("", &ITEMS), [1, 2, 3, 4]);
    }

    #[test]
    fn a_label_starting_with_the_query_comes_before_a_word_starting_with_it() {
        assert_eq!(rank("pres", &ITEMS), [2, 3]);
    }

    #[test]
    fn case_and_accents_do_not_count() {
        assert_eq!(rank("THEME", &ITEMS), [4]);
        assert_eq!(rank("présent", &ITEMS), [2, 3]);
    }

    #[test]
    fn letters_in_order_match_last_and_others_are_dropped() {
        assert_eq!(rank("tbd", &ITEMS), [1]);
        assert_eq!(rank("xyz", &ITEMS), Vec::<u8>::new());
    }

    #[test]
    fn every_command_has_a_label_in_both_languages() {
        for locale in Locale::ALL {
            for command in Command::all() {
                assert!(!command.label(locale).is_empty(), "{command:?}");
            }
        }
    }
}
