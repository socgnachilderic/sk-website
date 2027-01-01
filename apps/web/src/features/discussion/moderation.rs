//! The comments as the owner judges them. Every use case checks the owner's
//! grant itself.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use super::CommentView;
#[cfg(feature = "ssr")]
use super::api::failure;
use crate::features::listing::{ListQuery, ListShape, Listing};
use crate::i18n::Locale;
use crate::shared::error::AppError;

/// What waits for the owner first; always the latest first.
pub(crate) const MODERATION: ListShape = ListShape {
    filters: &["waiting", "reported", "published", "hidden", "all"],
    sorts: &[],
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum State {
    Waiting,
    Published,
    Hidden,
}

/// What the owner decides about a comment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Verdict {
    Publish,
    Hide,
    /// What was reported stays as it is.
    Keep,
}

/// A comment, and what the owner needs to judge it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ModeratedView {
    pub(crate) comment: CommentView,
    pub(crate) state: State,
    /// The account of its author, unless it is the owner.
    pub(crate) account: Option<String>,
    pub(crate) author_blocked: bool,
    pub(crate) is_answer: bool,
    /// The title and the address of what it is about, while published.
    pub(crate) about: Option<(String, String)>,
    /// Why readers reported it; blank when they did not say.
    pub(crate) reports: Vec<String>,
}

#[cfg(feature = "ssr")]
mod serve {
    use std::cmp::Ordering;
    use std::str::FromStr;

    use discussion_application::ModeratedDto;
    use discussion_domain::State as StateDto;
    use sk_document::{Block, Inline};
    use sk_kernel::Sort;

    use super::{MODERATION, ModeratedView, State};
    use crate::features::listing::Rules;

    /// How many comments a page of the list holds.
    pub(super) const PAGE: u32 = 20;

    /// The list has one order.
    #[derive(Debug, Clone, Copy)]
    pub(super) struct Latest;

    impl FromStr for Latest {
        type Err = ();

        fn from_str(_: &str) -> Result<Self, ()> {
            Err(())
        }
    }

    pub(super) const RULES: Rules<ModeratedDto, Latest> = Rules {
        shape: MODERATION,
        keeps: |line, filter| match filter {
            "waiting" => line.state == StateDto::Waiting,
            "reported" => !line.reports.is_empty(),
            "published" => line.state == StateDto::Published,
            "hidden" => line.state == StateDto::Hidden,
            _ => true,
        },
        matches: |line, text| {
            let text = text.to_lowercase();
            let author = line.comment.author.as_deref().unwrap_or_default();
            text.is_empty() || author.to_lowercase().contains(&text) || said(line).contains(&text)
        },
        default_sort: Sort::ascending(Latest),
        compare: |_, _, Latest| Ordering::Equal,
    };

    /// The words of a comment, in lower case.
    fn said(line: &ModeratedDto) -> String {
        let blocks = line
            .comment
            .body
            .iter()
            .flat_map(sk_document::Document::blocks);
        let words = blocks.map(|block| match block {
            Block::Paragraph { children } | Block::Quote { children } => Inline::plain(children),
            Block::List { items, .. } => items
                .iter()
                .map(|item| Inline::plain(item))
                .collect::<Vec<_>>()
                .join(" "),
            Block::Code { source, .. } | Block::Formula { source, .. } => source.clone(),
            _ => String::new(),
        });
        words.collect::<Vec<_>>().join(" ").to_lowercase()
    }

    impl From<ModeratedDto> for ModeratedView {
        fn from(dto: ModeratedDto) -> Self {
            Self {
                state: match dto.state {
                    StateDto::Waiting => State::Waiting,
                    StateDto::Published => State::Published,
                    // The removed ones are not listed.
                    StateDto::Hidden | StateDto::Removed => State::Hidden,
                },
                account: dto
                    .author
                    .filter(|_| !dto.comment.by_owner)
                    .map(|account| account.to_string()),
                author_blocked: dto.author_blocked,
                is_answer: dto.is_answer,
                about: dto.target.map(|target| (target.title, target.address)),
                reports: dto.reports,
                comment: dto.comment.into(),
            }
        }
    }
}

/// A page of the comments.
// JSON carries the query as one value.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn list_comments(
    query: ListQuery,
    language: Locale,
) -> Result<Listing<ModeratedView>, AppError> {
    use discussion_application::ListComments;
    use sk_kernel::QueryHandler;

    use crate::server::session::{actor, app_state};

    let comments = app_state()?
        .discussions
        .handle(ListComments {
            actor: actor().await?,
            language: language.into(),
        })
        .await
        .map_err(|error| failure(error, "list the comments"))?;
    let Listing {
        items,
        total,
        page,
        pages,
        counts,
    } = query.serve(comments, &serve::RULES, serve::PAGE);
    Ok(Listing {
        items: items.into_iter().map(Into::into).collect(),
        total,
        page,
        pages,
        counts,
    })
}

#[server]
pub(crate) async fn decide_comment(id: String, verdict: Verdict) -> Result<(), AppError> {
    use discussion_application::DecideComment;
    use discussion_domain::Deed;
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    app_state()?
        .discussion_writer
        .handle(DecideComment {
            actor: actor().await?,
            id,
            deed: match verdict {
                Verdict::Publish => Deed::Publish,
                Verdict::Hide => Deed::Hide,
                Verdict::Keep => Deed::Keep,
            },
        })
        .await
        .map(|_| ())
        .map_err(|error| failure(error, "decide about a comment"))
}

/// Erases a comment for good.
#[server]
pub(crate) async fn remove_comment(id: String) -> Result<(), AppError> {
    use discussion_application::RemoveComment;
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    app_state()?
        .discussion_writer
        .handle(RemoveComment {
            actor: actor().await?,
            id,
        })
        .await
        .map(|_| ())
        .map_err(|error| failure(error, "remove a comment"))
}

/// Keeps an account from commenting, hiding all it wrote if asked.
#[server]
pub(crate) async fn block_commenter(account: String, hide_all: bool) -> Result<(), AppError> {
    use discussion_application::BlockCommenter;
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    app_state()?
        .discussion_writer
        .handle(BlockCommenter {
            actor: actor().await?,
            account: account.parse().map_err(|_| AppError::not_found())?,
            hide_all,
        })
        .await
        .map(|_| ())
        .map_err(|error| failure(error, "block a member"))
}

#[server]
pub(crate) async fn unblock_commenter(account: String) -> Result<(), AppError> {
    use discussion_application::UnblockCommenter;
    use sk_kernel::CommandHandler;

    use crate::server::session::{actor, app_state};

    app_state()?
        .discussion_writer
        .handle(UnblockCommenter {
            actor: actor().await?,
            account: account.parse().map_err(|_| AppError::not_found())?,
        })
        .await
        .map(|_| ())
        .map_err(|error| failure(error, "unblock a member"))
}
