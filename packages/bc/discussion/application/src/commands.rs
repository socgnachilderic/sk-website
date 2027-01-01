use chrono::{DateTime, TimeDelta, Utc};
use discussion_domain::{
    Author, Comment, CommentText, Commenter, DiscussionRepository, Reason, Report, State, Target,
};
use sk_kernel::{Actor, CommandHandler, Grant, Language};
use uuid::Uuid;

use crate::{
    CommentDto, DiscussionCommandHandler, DiscussionError, DiscussionHost, Notice, NoticeKind,
};

impl<R: DiscussionRepository, H: DiscussionHost> DiscussionCommandHandler<R, H> {
    /// The comment named `id`.
    pub(crate) async fn comment(&self, id: &str) -> Result<Comment, DiscussionError> {
        let id = id.parse().map_err(|_| DiscussionError::UnknownComment)?;
        self.discussions
            .find(id)
            .await?
            .ok_or(DiscussionError::UnknownComment)
    }

    /// How `account` stands, refused when the owner blocked it.
    async fn admitted(&self, account: Uuid) -> Result<Commenter, DiscussionError> {
        let commenter = self.discussions.commenter(account).await?;

        if commenter.is_blocked() {
            return Err(DiscussionError::Blocked);
        }

        Ok(commenter)
    }

    /// A text whose formulas can be drawn.
    fn text(&self, source: &str) -> Result<CommentText, DiscussionError> {
        let text = CommentText::new(source)?;
        self.host.check(text.document())?;
        Ok(text)
    }

    /// Tells the others of a thread that it was answered. The answer is
    /// published whatever happens here: a failure goes to the log.
    pub(crate) async fn tell_answered(&self, answer: &Comment) {
        let Some(answered) = answer.answers() else {
            return;
        };

        let told = async {
            let mut told = Vec::new();

            for comment in self.discussions.about(answer.target()).await? {
                let in_thread = comment.id() == answered || comment.answers() == Some(answered);

                if !in_thread || comment.state() != State::Published {
                    continue;
                }

                let Some(author) = comment.author() else {
                    continue;
                };

                if !answer.is_by(author.account) && !told.contains(&author.account) {
                    told.push(author.account);
                }
            }

            for account in told {
                let commenter = self.discussions.commenter(account).await?;

                if !commenter.refuses_news && !commenter.is_blocked() {
                    self.tell(NoticeKind::Answered { to: account }, answer);
                }
            }

            Ok::<_, DiscussionError>(())
        };

        if let Err(error) = told.await {
            tracing::error!(%error, "cannot tell a thread that it was answered");
        }
    }

    fn tell(&self, kind: NoticeKind, comment: &Comment) {
        self.host.tell(Notice {
            kind,
            comment: comment.id(),
            target: comment.target(),
            by: comment.author().map(|author| author.name.clone()),
            text: comment
                .text()
                .map(|text| text.source().to_owned())
                .unwrap_or_default(),
        });
    }
}

/// Someone signed in comments what is published, or answers a comment.
#[derive(Debug, Clone)]
pub struct WriteComment {
    pub actor: Actor,
    pub target: Target,
    pub answers: Option<String>,
    pub text: String,
    pub language: Language,
}

impl<R: DiscussionRepository, H: DiscussionHost> CommandHandler<WriteComment>
    for DiscussionCommandHandler<R, H>
{
    type Output = CommentDto;
    type Error = DiscussionError;

    async fn handle(&self, command: WriteComment) -> Result<CommentDto, DiscussionError> {
        let account = command.actor.signed_in()?;
        let is_owner = command.actor.holds(Grant::Owner);
        let commenter = self.admitted(account).await?;
        let now = Utc::now();
        self.host
            .published(command.target, command.language)
            .await?
            .ok_or(DiscussionError::UnknownTarget)?;

        let answered = match &command.answers {
            None => None,
            Some(id) => {
                let answered = self.comment(id).await?;

                if answered.target() != command.target || answered.state() != State::Published {
                    return Err(DiscussionError::UnknownComment);
                }

                Some(answered)
            }
        };

        if !is_owner {
            let written = self
                .discussions
                .written_since(account, now - Commenter::WINDOW)
                .await?;

            if let Some(again) = Commenter::may_write_from(&written, now) {
                return Err(DiscussionError::TooMany { again });
            }
        }

        let comment = Comment::write(
            command.target,
            answered.as_ref(),
            Author {
                account,
                name: self.host.name_of(account).await?.unwrap_or_default(),
                is_owner,
            },
            self.text(&command.text)?,
            command.language,
            if is_owner {
                State::Published
            } else {
                commenter.next_state()
            },
            now,
        );
        self.discussions.save(&comment).await?;

        if comment.state() == State::Published {
            self.tell_answered(&comment).await;
        } else {
            self.tell(NoticeKind::Waiting, &comment);
        }

        Ok(CommentDto::read_by(&comment, Some(account), now))
    }
}

/// Someone corrects what they just wrote.
#[derive(Debug, Clone)]
pub struct CorrectComment {
    pub actor: Actor,
    pub id: String,
    pub text: String,
}

impl<R: DiscussionRepository, H: DiscussionHost> CommandHandler<CorrectComment>
    for DiscussionCommandHandler<R, H>
{
    type Output = CommentDto;
    type Error = DiscussionError;

    async fn handle(&self, command: CorrectComment) -> Result<CommentDto, DiscussionError> {
        let account = command.actor.signed_in()?;
        self.admitted(account).await?;
        let mut comment = self.comment(&command.id).await?;

        if !comment.is_by(account) {
            return Err(DiscussionError::UnknownComment);
        }

        let now = Utc::now();
        comment.correct(self.text(&command.text)?, now)?;
        self.discussions.save(&comment).await?;
        Ok(CommentDto::read_by(&comment, Some(account), now))
    }
}

/// Someone takes back what they wrote: its text is erased, at any time.
#[derive(Debug, Clone)]
pub struct WithdrawComment {
    pub actor: Actor,
    pub id: String,
}

impl<R: DiscussionRepository, H: DiscussionHost> CommandHandler<WithdrawComment>
    for DiscussionCommandHandler<R, H>
{
    type Output = ();
    type Error = DiscussionError;

    async fn handle(&self, command: WithdrawComment) -> Result<(), DiscussionError> {
        let account = command.actor.signed_in()?;
        let mut comment = self.comment(&command.id).await?;

        if !comment.is_by(account) {
            return Err(DiscussionError::UnknownComment);
        }

        comment.remove();
        self.discussions.save(&comment).await?;
        Ok(self.discussions.settle(comment.id()).await?)
    }
}

/// A reader, signed in or not, points a comment out to the owner, who is
/// told the first time.
#[derive(Debug, Clone)]
pub struct ReportComment {
    pub actor: Actor,
    pub id: String,
    pub reason: String,
}

impl<R: DiscussionRepository, H: DiscussionHost> CommandHandler<ReportComment>
    for DiscussionCommandHandler<R, H>
{
    type Output = ();
    type Error = DiscussionError;

    async fn handle(&self, command: ReportComment) -> Result<(), DiscussionError> {
        let comment = self.comment(&command.id).await?;

        if comment.state() != State::Published {
            return Err(DiscussionError::UnknownComment);
        }

        let report = Report {
            comment: comment.id(),
            by: command.actor.signed_in().ok(),
            reason: Reason::new(&command.reason)?,
            at: Utc::now(),
        };

        if self.discussions.report(&report).await? {
            let reason = report.reason.as_str().to_owned();
            self.tell(NoticeKind::Reported(reason), &comment);
        }

        Ok(())
    }
}

/// Someone chooses whether to be told by email of the answers they get.
#[derive(Debug, Clone)]
pub struct ChooseAnswerNews {
    pub actor: Actor,
    pub wanted: bool,
}

impl<R: DiscussionRepository, H: DiscussionHost> CommandHandler<ChooseAnswerNews>
    for DiscussionCommandHandler<R, H>
{
    type Output = ();
    type Error = DiscussionError;

    async fn handle(&self, command: ChooseAnswerNews) -> Result<(), DiscussionError> {
        let account = command.actor.signed_in()?;
        let mut commenter = self.discussions.commenter(account).await?;
        commenter.refuses_news = !command.wanted;
        Ok(self.discussions.save_commenter(&commenter).await?)
    }
}

/// The site erases what no longer serves: the discussions of what was
/// deleted for good, and the places of removed comments nobody answered.
#[derive(Debug, Clone, Copy)]
pub struct TidyDiscussions {
    pub now: DateTime<Utc>,
}

impl<R: DiscussionRepository, H: DiscussionHost> CommandHandler<TidyDiscussions>
    for DiscussionCommandHandler<R, H>
{
    type Output = ();
    type Error = DiscussionError;

    async fn handle(&self, command: TidyDiscussions) -> Result<(), DiscussionError> {
        for target in self.discussions.targets().await? {
            if !self.host.exists(target).await? {
                self.discussions.erase_about(target).await?;
            }
        }

        // A day, so that taking comments back does not make room for more
        // within the hour.
        Ok(self
            .discussions
            .erase_empty(command.now - TimeDelta::days(1))
            .await?)
    }
}
