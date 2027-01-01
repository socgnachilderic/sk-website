//! The journal of the owner's changes, as the workshop reads it: a page of
//! lines, the latest first, filtered by the kind of thing changed and by
//! its name.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::features::listing::{ListQuery, ListShape, Listing};
use crate::shared::error::AppError;
use crate::shared::i18n::Moment;

/// Every line, or those about one kind of thing; newest first, always.
pub(crate) const JOURNAL: ListShape = ListShape {
    filters: &[
        "all",
        "article",
        "topic",
        "case_study",
        "presentation",
        "page",
        "quote",
        "journey_step",
        "book",
        "post",
        "catalogue_item",
        "skill_group",
        "profile",
        "contact_request",
        "organisation",
        "project",
        "comment",
        "commenter",
    ],
    sorts: &[],
};

/// Who made a change, as the owner reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Author {
    /// The owner reading the journal.
    You,
    /// The site itself (the trash emptied on time).
    Site,
    /// Another account.
    Other,
}

/// A line of the journal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct JournalLineView {
    pub(crate) at: Moment,
    pub(crate) author: Author,
    /// What was done (`trashed`, `published`…).
    pub(crate) action: String,
    /// To what kind of thing (`article`…), and which one.
    pub(crate) kind: String,
    pub(crate) id: String,
    /// The name it bore then.
    pub(crate) label: String,
}

/// A page of the journal.
// JSON carries the query as one value.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn read_journal(query: ListQuery) -> Result<Listing<JournalLineView>, AppError> {
    use sk_audit::{JournalError, ReadJournal};
    use sk_kernel::{JournalQuery, PageRequest, QueryHandler};

    use crate::server::session::{actor, app_state};

    let actor = actor().await?;
    let reader = actor.signed_in().ok();
    let kind = JOURNAL
        .filters
        .iter()
        .skip(1)
        .find(|kind| **kind == query.filter)
        .map(|kind| (*kind).to_owned());
    let size = PageRequest::DEFAULT_SIZE;
    let read = |page| ReadJournal {
        actor: actor.clone(),
        query: JournalQuery {
            kind: kind.clone(),
            text: query.text.clone(),
            page: PageRequest::new(page, size),
        },
    };
    let journal = app_state()?.journal;
    let failure = |error: JournalError| match error {
        JournalError::Denied(_) => AppError::forbidden(),
        JournalError::Storage(error) => AppError::failed(&error, "read the journal"),
    };
    let mut page = journal
        .handle(read(query.page.max(1)))
        .await
        .map_err(failure)?;

    // A page past the end gives the last one.
    if page.entries.items.is_empty() && page.entries.request.page() > page.entries.pages() {
        page = journal
            .handle(read(page.entries.pages()))
            .await
            .map_err(failure)?;
    }

    let count = |value: u64| usize::try_from(value).unwrap_or(usize::MAX);
    let all = page.kinds.iter().map(|(_, n)| *n).sum::<u64>();
    let counts = JOURNAL
        .filters
        .iter()
        .map(|filter| {
            let n = if *filter == "all" {
                all
            } else {
                page.kinds
                    .iter()
                    .find(|(kind, _)| kind == filter)
                    .map_or(0, |(_, n)| *n)
            };

            ((*filter).to_owned(), count(n))
        })
        .collect();
    Ok(Listing {
        total: count(page.entries.total),
        page: page.entries.request.page(),
        pages: page.entries.pages(),
        counts,
        items: page
            .entries
            .items
            .into_iter()
            .map(|line| JournalLineView {
                at: line.occurred.into(),
                author: match line.actor {
                    None => Author::Site,
                    Some(id) if Some(id) == reader => Author::You,
                    Some(_) => Author::Other,
                },
                action: line.action,
                kind: line.kind,
                id: line.id,
                label: line.label,
            })
            .collect(),
    })
}
