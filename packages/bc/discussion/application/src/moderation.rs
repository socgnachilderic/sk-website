//! What the owner alone does, each change told to the journal.

use chrono::Utc;
use discussion_domain::{Deed, DiscussionRepository, State};
use sk_kernel::{Actor, AuditNote, Audited, CommandHandler, Grant, Subject};
use uuid::Uuid;

use crate::{DiscussionCommandHandler, DiscussionError, DiscussionHost};

/// The owner accepts a comment, hides it, or finds nothing wrong with what
/// was reported. Accepting one makes its author trusted.
#[derive(Debug, Clone)]
pub struct DecideComment {
    pub actor: Actor,
    pub id: String,
    pub deed: Deed,
}

impl Audited<String> for DecideComment {
    fn audit(&self) -> AuditNote {
        let action = match self.deed {
            Deed::Publish => "published",
            Deed::Hide => "hidden",
            Deed::Keep => "reviewed",
        };

        AuditNote::new(&self.actor, action, Subject::new("comment", &self.id))
    }

    fn complete(note: &mut AuditNote, output: &String) {
        note.label.clone_from(output);
    }
}

impl<R: DiscussionRepository, H: DiscussionHost> CommandHandler<DecideComment>
    for DiscussionCommandHandler<R, H>
{
    /// Whose comment it is.
    type Output = String;
    type Error = DiscussionError;

    async fn handle(&self, command: DecideComment) -> Result<String, DiscussionError> {
        command.actor.require(Grant::Owner)?;
        let mut comment = self.comment(&command.id).await?;
        let waited = comment.state() == State::Waiting;
        comment.decide(command.deed)?;
        self.discussions.save(&comment).await?;
        self.discussions.settle(comment.id()).await?;

        if command.deed == Deed::Publish {
            if let Some(author) = comment.author() {
                let mut commenter = self.discussions.commenter(author.account).await?;

                if commenter.trusted_at.is_none() {
                    commenter.trusted_at = Some(Utc::now());
                    self.discussions.save_commenter(&commenter).await?;
                }
            }

            if waited {
                self.tell_answered(&comment).await;
            }
        }

        Ok(name_of(&comment))
    }
}

/// Whose comment it is, for the journal.
fn name_of(comment: &discussion_domain::Comment) -> String {
    comment
        .author()
        .map(|author| author.name.clone())
        .unwrap_or_default()
}

/// The owner erases the text of a comment, for good.
#[derive(Debug, Clone)]
pub struct RemoveComment {
    pub actor: Actor,
    pub id: String,
}

impl Audited<String> for RemoveComment {
    fn audit(&self) -> AuditNote {
        AuditNote::new(&self.actor, "removed", Subject::new("comment", &self.id))
    }

    fn complete(note: &mut AuditNote, output: &String) {
        note.label.clone_from(output);
    }
}

impl<R: DiscussionRepository, H: DiscussionHost> CommandHandler<RemoveComment>
    for DiscussionCommandHandler<R, H>
{
    type Output = String;
    type Error = DiscussionError;

    async fn handle(&self, command: RemoveComment) -> Result<String, DiscussionError> {
        command.actor.require(Grant::Owner)?;
        let mut comment = self.comment(&command.id).await?;
        comment.remove();
        self.discussions.save(&comment).await?;
        self.discussions.settle(comment.id()).await?;
        Ok(name_of(&comment))
    }
}

/// The owner keeps an account from commenting, and may hide all it wrote.
#[derive(Debug, Clone)]
pub struct BlockCommenter {
    pub actor: Actor,
    pub account: Uuid,
    pub hide_all: bool,
}

impl Audited<String> for BlockCommenter {
    fn audit(&self) -> AuditNote {
        AuditNote::new(
            &self.actor,
            "blocked",
            Subject::new("commenter", &self.account),
        )
    }

    fn complete(note: &mut AuditNote, output: &String) {
        note.label.clone_from(output);
    }
}

impl<R: DiscussionRepository, H: DiscussionHost> CommandHandler<BlockCommenter>
    for DiscussionCommandHandler<R, H>
{
    type Output = String;
    type Error = DiscussionError;

    async fn handle(&self, command: BlockCommenter) -> Result<String, DiscussionError> {
        if command.actor.require(Grant::Owner)? == command.account {
            return Err(DiscussionError::OwnerBlocked);
        }

        let name = self
            .host
            .name_of(command.account)
            .await?
            .ok_or(DiscussionError::UnknownComment)?;
        let mut commenter = self.discussions.commenter(command.account).await?;
        commenter.blocked_at.get_or_insert_with(Utc::now);
        self.discussions.save_commenter(&commenter).await?;

        if command.hide_all {
            self.discussions.hide_all_by(command.account).await?;
        }

        Ok(name)
    }
}

/// The owner lets an account comment again. What was hidden stays so.
#[derive(Debug, Clone)]
pub struct UnblockCommenter {
    pub actor: Actor,
    pub account: Uuid,
}

impl Audited<String> for UnblockCommenter {
    fn audit(&self) -> AuditNote {
        AuditNote::new(
            &self.actor,
            "unblocked",
            Subject::new("commenter", &self.account),
        )
    }

    fn complete(note: &mut AuditNote, output: &String) {
        note.label.clone_from(output);
    }
}

impl<R: DiscussionRepository, H: DiscussionHost> CommandHandler<UnblockCommenter>
    for DiscussionCommandHandler<R, H>
{
    type Output = String;
    type Error = DiscussionError;

    async fn handle(&self, command: UnblockCommenter) -> Result<String, DiscussionError> {
        command.actor.require(Grant::Owner)?;
        let mut commenter = self.discussions.commenter(command.account).await?;
        commenter.blocked_at = None;
        self.discussions.save_commenter(&commenter).await?;
        Ok(self
            .host
            .name_of(command.account)
            .await?
            .unwrap_or_default())
    }
}
