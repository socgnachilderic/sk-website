//! How a line of the journal reads.

use crate::features::journal::Author;
use crate::i18n::{Locale, td_string};

pub(super) fn author(locale: Locale, author: Author) -> &'static str {
    match author {
        Author::You => td_string!(locale, journal.authors.you),
        Author::Site => td_string!(locale, journal.authors.site),
        Author::Other => td_string!(locale, journal.authors.other),
    }
}

/// A filter's name.
pub(super) fn kinds(locale: Locale, filter: &str) -> &'static str {
    match filter {
        "article" => td_string!(locale, journal.kinds.article),
        "topic" => td_string!(locale, journal.kinds.topic),
        "case_study" => td_string!(locale, journal.kinds.case_study),
        "presentation" => td_string!(locale, journal.kinds.presentation),
        _ => td_string!(locale, journal.kinds.all),
    }
}

/// What a line is about.
pub(super) fn kind(locale: Locale, kind: &str) -> &'static str {
    match kind {
        "article" => td_string!(locale, journal.kind.article),
        "topic" => td_string!(locale, journal.kind.topic),
        "case_study" => td_string!(locale, journal.kind.case_study),
        "presentation" => td_string!(locale, journal.kind.presentation),
        _ => td_string!(locale, journal.kind.other),
    }
}

/// What was done; an action an older site wrote reads as stored.
pub(super) fn action(locale: Locale, action: &str) -> String {
    let said = match action {
        "created" => td_string!(locale, journal.actions.created),
        "written" => td_string!(locale, journal.actions.written),
        "published" => td_string!(locale, journal.actions.published),
        "unpublished" => td_string!(locale, journal.actions.unpublished),
        "filed" => td_string!(locale, journal.actions.filed),
        "featured" => td_string!(locale, journal.actions.featured),
        "unfeatured" => td_string!(locale, journal.actions.unfeatured),
        "archived" => td_string!(locale, journal.actions.archived),
        "unarchived" => td_string!(locale, journal.actions.unarchived),
        "trashed" => td_string!(locale, journal.actions.trashed),
        "restored" => td_string!(locale, journal.actions.restored),
        "deleted" => td_string!(locale, journal.actions.deleted),
        "emptied" => td_string!(locale, journal.actions.emptied),
        "purged" => td_string!(locale, journal.actions.purged),
        "renamed" => td_string!(locale, journal.actions.renamed),
        "removed" => td_string!(locale, journal.actions.removed),
        "rewritten" => td_string!(locale, journal.actions.rewritten),
        "saved" => td_string!(locale, journal.actions.saved),
        "duplicated" => td_string!(locale, journal.actions.duplicated),
        other => return other.to_owned(),
    };

    said.to_owned()
}

/// Whether the line's subject is gone, so nothing links to it.
pub(super) fn is_gone(action: &str) -> bool {
    matches!(action, "deleted" | "emptied" | "purged" | "removed")
}
