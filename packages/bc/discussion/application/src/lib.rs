//! Discussion bounded context — application layer.
//!
//! Anyone signed in comments what the site publishes, answers, corrects
//! what they just wrote and takes it back; anyone reports. The owner
//! decides about what waits and what is reported, and blocks whoever goes
//! too far. What is commented, who writes and how they are told belong to
//! other contexts, reached through [`DiscussionHost`].

mod commands;
mod dto;
mod error;
mod moderation;
mod ports;
mod queries;
#[cfg(test)]
mod testing;
#[cfg(test)]
mod tests;

use std::sync::Arc;

pub use commands::{
    ChooseAnswerNews, CorrectComment, ReportComment, TidyDiscussions, WithdrawComment, WriteComment,
};
pub use dto::{CommentDto, DiscussionDto, ModeratedDto, Standing, ThreadDto};
pub use error::DiscussionError;
pub use moderation::{BlockCommenter, DecideComment, RemoveComment, UnblockCommenter};
pub use ports::{DiscussionHost, Notice, NoticeKind, TargetName};
pub use queries::{ListComments, ReadDiscussion, WantsAnswerNews};

/// The discussion commands, over the comments and what the rest of the site
/// knows.
#[derive(Debug)]
pub struct DiscussionCommandHandler<R, H> {
    discussions: Arc<R>,
    host: Arc<H>,
}

impl<R, H> DiscussionCommandHandler<R, H> {
    pub fn new(discussions: Arc<R>, host: Arc<H>) -> Self {
        Self { discussions, host }
    }
}

/// The discussion queries.
#[derive(Debug)]
pub struct DiscussionQueryHandler<R, H> {
    discussions: Arc<R>,
    host: Arc<H>,
}

impl<R, H> DiscussionQueryHandler<R, H> {
    pub fn new(discussions: Arc<R>, host: Arc<H>) -> Self {
        Self { discussions, host }
    }
}
