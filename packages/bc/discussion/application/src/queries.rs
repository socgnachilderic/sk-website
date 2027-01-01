use std::collections::HashMap;
use std::collections::hash_map::Entry;

use chrono::Utc;
use discussion_domain::{Comment, DiscussionRepository, State, Target};
use sk_kernel::{Actor, Grant, Language, QueryHandler};

use crate::{
    CommentDto, DiscussionDto, DiscussionError, DiscussionHost, DiscussionQueryHandler,
    ModeratedDto, Standing, ThreadDto,
};

/// What is said under `target`: the published comments, and the reader's
/// own while they wait.
#[derive(Debug, Clone)]
pub struct ReadDiscussion {
    pub actor: Actor,
    pub target: Target,
}

impl<R: DiscussionRepository, H: DiscussionHost> QueryHandler<ReadDiscussion>
    for DiscussionQueryHandler<R, H>
{
    type Output = DiscussionDto;
    type Error = DiscussionError;

    async fn handle(&self, query: ReadDiscussion) -> Result<DiscussionDto, DiscussionError> {
        let reader = query.actor.signed_in().ok();
        let now = Utc::now();
        let comments = self.discussions.about(query.target).await?;
        let is_read = |comment: &&Comment| match comment.state() {
            State::Published => true,
            State::Waiting => reader.is_some_and(|reader| comment.is_by(reader)),
            State::Hidden | State::Removed => false,
        };
        let threads = comments
            .iter()
            .filter(|comment| comment.answers().is_none())
            .filter_map(|comment| {
                let answers: Vec<_> = comments
                    .iter()
                    .filter(|answer| answer.answers() == Some(comment.id()))
                    .filter(is_read)
                    .map(|answer| CommentDto::read_by(answer, reader, now))
                    .collect();

                if is_read(&comment) {
                    let comment = CommentDto::read_by(comment, reader, now);
                    return Some(ThreadDto { comment, answers });
                }

                // The answers keep the place of what they answered.
                (!answers.is_empty()).then(|| ThreadDto {
                    comment: CommentDto::gone(comment),
                    answers,
                })
            })
            .collect();

        let standing = match reader {
            None => Standing::Visitor,
            Some(_) if query.actor.holds(Grant::Owner) => Standing::Trusted,
            Some(account) => {
                let commenter = self.discussions.commenter(account).await?;

                if commenter.is_blocked() {
                    Standing::Blocked
                } else if commenter.trusted_at.is_some() {
                    Standing::Trusted
                } else {
                    Standing::Newcomer
                }
            }
        };

        Ok(DiscussionDto { threads, standing })
    }
}

/// Every comment, for the owner to judge, the latest first.
#[derive(Debug, Clone)]
pub struct ListComments {
    pub actor: Actor,
    pub language: Language,
}

impl<R: DiscussionRepository, H: DiscussionHost> QueryHandler<ListComments>
    for DiscussionQueryHandler<R, H>
{
    type Output = Vec<ModeratedDto>;
    type Error = DiscussionError;

    async fn handle(&self, query: ListComments) -> Result<Vec<ModeratedDto>, DiscussionError> {
        let owner = query.actor.require(Grant::Owner)?;
        let now = Utc::now();
        let blocked = self.discussions.blocked().await?;
        let reports = self.discussions.reports().await?;
        let mut names = HashMap::new();
        let mut listed = Vec::new();

        for comment in self.discussions.all().await? {
            let target = comment.target();

            if let Entry::Vacant(place) = names.entry(target) {
                place.insert(self.host.published(target, query.language).await?);
            }

            let author = comment.author().map(|author| author.account);
            listed.push(ModeratedDto {
                state: comment.state(),
                author,
                author_blocked: author.is_some_and(|author| blocked.contains(&author)),
                is_answer: comment.answers().is_some(),
                target: names.get(&target).cloned().flatten(),
                reports: reports
                    .iter()
                    .filter(|report| report.comment == comment.id())
                    .map(|report| report.reason.as_str().to_owned())
                    .collect(),
                comment: CommentDto::read_by(&comment, Some(owner), now),
            });
        }

        Ok(listed)
    }
}

/// Whether someone is told by email of the answers they get.
#[derive(Debug, Clone)]
pub struct WantsAnswerNews {
    pub actor: Actor,
}

impl<R: DiscussionRepository, H: DiscussionHost> QueryHandler<WantsAnswerNews>
    for DiscussionQueryHandler<R, H>
{
    type Output = bool;
    type Error = DiscussionError;

    async fn handle(&self, query: WantsAnswerNews) -> Result<bool, DiscussionError> {
        let account = query.actor.signed_in()?;
        Ok(!self.discussions.commenter(account).await?.refuses_news)
    }
}
