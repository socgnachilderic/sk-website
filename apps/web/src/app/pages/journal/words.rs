//! How a line of the journal reads.

use crate::features::journal::{Author, JournalLineView};
use crate::features::site_pages::{CopyPage, WrittenPage};
use crate::i18n::{Locale, td_string};

pub(super) fn author(locale: Locale, author: Author) -> &'static str {
    match author {
        Author::You => td_string!(locale, journal.authors.you),
        Author::Site => td_string!(locale, journal.authors.site),
        Author::Other => td_string!(locale, journal.authors.other),
    }
}

/// What the line is about. A page goes by its name on the site, not by the
/// one the address carries.
pub(super) fn subject(locale: Locale, line: &JournalLineView) -> String {
    if line.kind != "page" || line.label != line.id {
        return line.label.clone();
    }

    let copy = [CopyPage::Home, CopyPage::Method]
        .into_iter()
        .find(|page| page.code() == line.id)
        .map(|page| page.label(locale));
    let written = WrittenPage::ALL
        .into_iter()
        .find(|page| page.code() == line.id)
        .map(|page| page.label(locale));

    copy.or(written)
        .map_or_else(|| line.label.clone(), str::to_owned)
}

/// A filter's name.
pub(super) fn kinds(locale: Locale, filter: &str) -> &'static str {
    match filter {
        "article" => td_string!(locale, journal.kinds.article),
        "topic" => td_string!(locale, journal.kinds.topic),
        "case_study" => td_string!(locale, journal.kinds.case_study),
        "presentation" => td_string!(locale, journal.kinds.presentation),
        "page" => td_string!(locale, journal.kinds.page),
        "quote" => td_string!(locale, journal.kinds.quote),
        "journey_step" => td_string!(locale, journal.kinds.journey_step),
        "book" => td_string!(locale, journal.kinds.book),
        "post" => td_string!(locale, journal.kinds.post),
        "catalogue_item" => td_string!(locale, journal.kinds.catalogue_item),
        "skill_group" => td_string!(locale, journal.kinds.skill_group),
        "profile" => td_string!(locale, journal.kinds.profile),
        "contact_request" => td_string!(locale, journal.kinds.contact_request),
        "organisation" => td_string!(locale, journal.kinds.organisation),
        "project" => td_string!(locale, journal.kinds.project),
        "comment" => td_string!(locale, journal.kinds.comment),
        "commenter" => td_string!(locale, journal.kinds.commenter),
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
        "page" => td_string!(locale, journal.kind.page),
        "quote" => td_string!(locale, journal.kind.quote),
        "journey_step" => td_string!(locale, journal.kind.journey_step),
        "book" => td_string!(locale, journal.kind.book),
        "post" => td_string!(locale, journal.kind.post),
        "catalogue_item" => td_string!(locale, journal.kind.catalogue_item),
        "skill_group" => td_string!(locale, journal.kind.skill_group),
        "profile" => td_string!(locale, journal.kind.profile),
        "contact_request" => td_string!(locale, journal.kind.contact_request),
        "organisation" => td_string!(locale, journal.kind.organisation),
        "project" => td_string!(locale, journal.kind.project),
        "comment" => td_string!(locale, journal.kind.comment),
        "commenter" => td_string!(locale, journal.kind.commenter),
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
        "illustrated" => td_string!(locale, journal.actions.illustrated),
        "moved" => td_string!(locale, journal.actions.moved),
        "accepted" => td_string!(locale, journal.actions.accepted),
        "declined" => td_string!(locale, journal.actions.declined),
        "invited" => td_string!(locale, journal.actions.invited),
        "resent" => td_string!(locale, journal.actions.resent),
        "member_removed" => td_string!(locale, journal.actions.member_removed),
        "duplicated" => td_string!(locale, journal.actions.duplicated),
        "phase_started" => td_string!(locale, journal.actions.phase_started),
        "submitted" => td_string!(locale, journal.actions.submitted),
        "stopped" => td_string!(locale, journal.actions.stopped),
        "resumed" => td_string!(locale, journal.actions.resumed),
        "reviewed" => td_string!(locale, journal.actions.reviewed),
        "approved" => td_string!(locale, journal.actions.approved),
        "changes_asked" => td_string!(locale, journal.actions.changes_asked),
        "document_deposited" => td_string!(locale, journal.actions.document_deposited),
        "message_sent" => td_string!(locale, journal.actions.message_sent),
        "hidden" => td_string!(locale, journal.actions.hidden),
        "blocked" => td_string!(locale, journal.actions.blocked),
        "unblocked" => td_string!(locale, journal.actions.unblocked),
        "tasks_changed" => td_string!(locale, journal.actions.tasks_changed),
        "restricted" => td_string!(locale, journal.actions.restricted),
        "feedback_given" => td_string!(locale, journal.actions.feedback_given),
        "feedback_agreed" => td_string!(locale, journal.actions.feedback_agreed),
        "feedback_removed" => td_string!(locale, journal.actions.feedback_removed),
        "testimonial_published" => td_string!(locale, journal.actions.testimonial_published),
        "testimonial_removed" => td_string!(locale, journal.actions.testimonial_removed),
        "story_asked" => td_string!(locale, journal.actions.story_asked),
        "story_agreed" => td_string!(locale, journal.actions.story_agreed),
        "story_declined" => td_string!(locale, journal.actions.story_declined),
        other => return other.to_owned(),
    };

    said.to_owned()
}

/// Whether the line's subject is gone, so nothing links to it.
pub(super) fn is_gone(action: &str) -> bool {
    matches!(action, "deleted" | "emptied" | "purged" | "removed")
}
