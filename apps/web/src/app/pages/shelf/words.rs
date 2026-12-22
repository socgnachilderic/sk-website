//! What the shelf says, for each kind of work and each move.

use super::ShelfKind;
use crate::features::shelf::ShelfMove;
use crate::i18n::{Locale, td_string};

/// The button that runs `motion`.
pub(super) fn button(locale: Locale, motion: ShelfMove) -> &'static str {
    match motion {
        ShelfMove::Archive => td_string!(locale, shelf.archive),
        ShelfMove::Unarchive => td_string!(locale, shelf.unarchive),
        ShelfMove::Trash => td_string!(locale, shelf.trash),
        ShelfMove::Restore => td_string!(locale, shelf.restore),
        ShelfMove::Delete => td_string!(locale, shelf.delete),
    }
}

/// The name a row's button reads to assistive technologies.
pub(super) fn named(locale: Locale, motion: ShelfMove, name: &str) -> String {
    match motion {
        ShelfMove::Archive => td_string!(locale, shelf.archive_named, name = name).to_string(),
        ShelfMove::Unarchive => td_string!(locale, shelf.unarchive_named, name = name).to_string(),
        ShelfMove::Trash => td_string!(locale, shelf.trash_named, name = name).to_string(),
        ShelfMove::Restore => td_string!(locale, shelf.restore_named, name = name).to_string(),
        ShelfMove::Delete => td_string!(locale, shelf.delete_named, name = name).to_string(),
    }
}

/// What the notification says once `motion` is done.
pub(super) fn done(locale: Locale, kind: ShelfKind, motion: ShelfMove, name: &str) -> String {
    match (kind, motion) {
        (ShelfKind::Article, ShelfMove::Archive) => {
            td_string!(locale, shelf.article.archived, name = name).to_string()
        }
        (ShelfKind::Article, ShelfMove::Unarchive) => {
            td_string!(locale, shelf.article.unarchived, name = name).to_string()
        }
        (ShelfKind::Article, ShelfMove::Trash) => {
            td_string!(locale, shelf.article.trashed, name = name).to_string()
        }
        (ShelfKind::Article, ShelfMove::Restore) => {
            td_string!(locale, shelf.article.restored, name = name).to_string()
        }
        (ShelfKind::Article, ShelfMove::Delete) => {
            td_string!(locale, shelf.article.deleted, name = name).to_string()
        }
        (ShelfKind::Presentation, ShelfMove::Archive) => {
            td_string!(locale, shelf.presentation.archived, name = name).to_string()
        }
        (ShelfKind::Presentation, ShelfMove::Unarchive) => {
            td_string!(locale, shelf.presentation.unarchived, name = name).to_string()
        }
        (ShelfKind::Presentation, ShelfMove::Trash) => {
            td_string!(locale, shelf.presentation.trashed, name = name).to_string()
        }
        (ShelfKind::Presentation, ShelfMove::Restore) => {
            td_string!(locale, shelf.presentation.restored, name = name).to_string()
        }
        (ShelfKind::Presentation, ShelfMove::Delete) => {
            td_string!(locale, shelf.presentation.deleted, name = name).to_string()
        }
    }
}

/// The question asked before `motion`, which only the trash and a
/// deletion for good ask.
pub(super) fn question(locale: Locale, kind: ShelfKind, motion: ShelfMove, name: &str) -> String {
    match (kind, motion) {
        (ShelfKind::Article, ShelfMove::Delete) => {
            td_string!(locale, shelf.article.delete_title, name = name).to_string()
        }
        (ShelfKind::Article, _) => {
            td_string!(locale, shelf.article.trash_title, name = name).to_string()
        }
        (ShelfKind::Presentation, ShelfMove::Delete) => {
            td_string!(locale, shelf.presentation.delete_title, name = name).to_string()
        }
        (ShelfKind::Presentation, _) => {
            td_string!(locale, shelf.presentation.trash_title, name = name).to_string()
        }
    }
}

/// What the move means, under the question.
pub(super) fn consequence(
    locale: Locale,
    kind: ShelfKind,
    motion: ShelfMove,
    _name: &str,
) -> String {
    match (kind, motion) {
        (ShelfKind::Article, ShelfMove::Delete) => td_string!(locale, shelf.article.delete_body),
        (ShelfKind::Article, _) => td_string!(locale, shelf.article.trash_body),
        (ShelfKind::Presentation, ShelfMove::Delete) => {
            td_string!(locale, shelf.presentation.delete_body)
        }
        (ShelfKind::Presentation, _) => td_string!(locale, shelf.presentation.trash_body),
    }
    .to_owned()
}

/// The question asked before the trash is emptied, and what it means.
pub(super) fn emptying(locale: Locale, kind: ShelfKind, count: usize) -> (String, String) {
    match kind {
        ShelfKind::Article => (
            td_string!(locale, shelf.article.empty_title).to_owned(),
            td_string!(locale, shelf.article.empty_body, count = count).to_string(),
        ),
        ShelfKind::Presentation => (
            td_string!(locale, shelf.presentation.empty_title).to_owned(),
            td_string!(locale, shelf.presentation.empty_body, count = count).to_string(),
        ),
    }
}

/// What the notification says once the trash is emptied.
pub(super) fn emptied(locale: Locale, kind: ShelfKind, count: usize) -> String {
    match kind {
        ShelfKind::Article => td_string!(locale, shelf.article.emptied, count = count).to_string(),
        ShelfKind::Presentation => {
            td_string!(locale, shelf.presentation.emptied, count = count).to_string()
        }
    }
}

pub(super) fn failed(locale: Locale) -> String {
    td_string!(locale, shelf.failed).to_owned()
}
