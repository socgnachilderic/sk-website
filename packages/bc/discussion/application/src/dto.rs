use chrono::{DateTime, Utc};
use discussion_domain::{Comment, State};
use sk_document::Document;
use sk_kernel::Language;
use uuid::Uuid;

use crate::TargetName;

/// A comment as one of its readers gets it.
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is a plain fact about the comment, any mix of them may hold"
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentDto {
    pub id: String,
    /// `None` once its author left the site, or when it is not read.
    pub author: Option<String>,
    pub by_owner: bool,
    /// Whether the reader wrote it.
    pub mine: bool,
    /// `None` where a comment stood: hidden or removed, its answers stay.
    pub body: Option<Document>,
    pub language: Language,
    pub written_at: DateTime<Utc>,
    pub edited: bool,
    /// Its author's alone sees it, until the owner accepts it.
    pub waiting: bool,
    /// What its author typed and until when they may correct it, for them
    /// only and in time.
    pub correction: Option<(String, DateTime<Utc>)>,
}

impl CommentDto {
    /// `comment` for `reader`, who may read it.
    pub(crate) fn read_by(comment: &Comment, reader: Option<Uuid>, now: DateTime<Utc>) -> Self {
        let mine = reader.is_some_and(|reader| comment.is_by(reader));
        let correction = comment
            .text()
            .filter(|_| mine && now <= comment.corrected_until())
            .map(|text| (text.source().to_owned(), comment.corrected_until()));
        Self {
            id: comment.id().to_string(),
            author: comment.author().map(|author| author.name.clone()),
            by_owner: comment.author().is_some_and(|author| author.is_owner),
            mine,
            body: comment.text().map(|text| text.document().clone()),
            language: comment.language(),
            written_at: comment.written_at(),
            edited: comment.edited_at().is_some(),
            waiting: comment.state() == State::Waiting,
            correction,
        }
    }

    /// The place of a comment nobody reads any more.
    pub(crate) fn gone(comment: &Comment) -> Self {
        Self {
            id: comment.id().to_string(),
            author: None,
            by_owner: false,
            mine: false,
            body: None,
            language: comment.language(),
            written_at: comment.written_at(),
            edited: false,
            waiting: false,
            correction: None,
        }
    }
}

/// A comment, and the answers it got, the oldest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadDto {
    pub comment: CommentDto,
    pub answers: Vec<CommentDto>,
}

/// What a reader may do in a discussion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// Signed out: reads, and reports.
    Visitor,
    /// Their comments wait for the owner until one is accepted.
    Newcomer,
    /// Their comments are published at once.
    Trusted,
    Blocked,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscussionDto {
    pub threads: Vec<ThreadDto>,
    pub standing: Standing,
}

/// A comment as the owner judges it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModeratedDto {
    pub comment: CommentDto,
    pub state: State,
    pub author: Option<Uuid>,
    pub author_blocked: bool,
    pub is_answer: bool,
    /// What it is about, unless it is no longer published.
    pub target: Option<TargetName>,
    /// Why readers reported it, a line each; blank when they did not say.
    pub reports: Vec<String>,
}
