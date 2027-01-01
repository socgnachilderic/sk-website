//! What readers say about what the site publishes: the comments under an
//! article, and what the owner decides about them. Backed by the discussion
//! context, which decides who writes, who reads and until when.

mod api;
mod model;
mod moderation;

#[cfg(feature = "ssr")]
pub(crate) use api::discussion_about;
pub(crate) use api::{
    choose_answer_news, correct_comment, report_comment, wants_answer_news, withdraw_comment,
    write_comment,
};
pub(crate) use model::{CommentView, DiscussionView, Standing};
pub(crate) use moderation::{
    MODERATION, ModeratedView, State, Verdict, block_commenter, decide_comment, list_comments,
    remove_comment, unblock_commenter,
};
