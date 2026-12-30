//! Tells the people of a project what happened on it, by email.

use std::collections::HashMap;
use std::sync::Arc;

use chrono::{DateTime, Utc};
use client_domain::{
    ActivityRepository, Following, FollowingRepository, News, Organisation, OrganisationRepository,
    Project, ProjectId, ProjectRepository, Reader,
};
use sk_kernel::CommandHandler;
use uuid::Uuid;

use crate::{ClientAccounts, ClientError, ClientMailer, NewsMail};

/// What the news are read from, and who carries them.
#[derive(Debug)]
pub struct NewsHandler<E, F, P, O, A, C> {
    activity: Arc<E>,
    following: Arc<F>,
    projects: Arc<P>,
    organisations: Arc<O>,
    accounts: Arc<A>,
    mailer: Arc<C>,
}

impl<E, F, P, O, A, C> NewsHandler<E, F, P, O, A, C> {
    pub fn new(
        activity: Arc<E>,
        following: Arc<F>,
        projects: Arc<P>,
        organisations: Arc<O>,
        accounts: Arc<A>,
        mailer: Arc<C>,
    ) -> Self {
        Self {
            activity,
            following,
            projects,
            organisations,
            accounts,
            mailer,
        }
    }
}

/// Sends the emails that are due. The site does it, not a person.
#[derive(Debug, Clone, Copy)]
pub struct SendNews {
    pub now: DateTime<Utc>,
}

/// What a round of emails came to.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NewsSent {
    pub sent: usize,
    /// Those that did not leave: they are tried again next time.
    pub failed: usize,
}

impl<E, F, P, O, A, C> NewsHandler<E, F, P, O, A, C>
where
    E: ActivityRepository,
    F: FollowingRepository,
    P: ProjectRepository,
    O: OrganisationRepository,
    A: ClientAccounts,
    C: ClientMailer,
{
    /// The projects something happened on after `since`, and what, the
    /// oldest first.
    async fn happened(
        &self,
        since: DateTime<Utc>,
    ) -> Result<Vec<(Project, Vec<News>)>, ClientError> {
        let mut exchanged = HashMap::<ProjectId, Vec<News>>::new();

        for (project, news) in self.activity.since(since).await? {
            exchanged.entry(project).or_default().push(news);
        }

        let mut projects = self.projects.moved_since(since).await?;

        for id in exchanged.keys() {
            if projects.iter().all(|project| project.id() != *id) {
                projects.extend(self.projects.find(*id).await?);
            }
        }

        Ok(projects
            .into_iter()
            .map(|project| {
                let mut news = project.news();
                news.extend(exchanged.remove(&project.id()).unwrap_or_default());
                news.retain(|news| news.at > since);
                news.sort_by_key(|news| news.at);
                (project, news)
            })
            .collect())
    }

    /// Tells `reader`, who follows the project since `joined`. Answers
    /// whether an email left.
    async fn tell(
        &self,
        reader: Reader,
        joined: DateTime<Utc>,
        (project, news): (&Project, &[News]),
        organisation: &Organisation,
        now: DateTime<Utc>,
    ) -> Result<bool, ClientError> {
        let account = reader.account();
        let told = self.following.told_until(project.id(), account).await?;
        let following = Following {
            reader,
            told_until: told.unwrap_or(joined).max(now - Following::STALE),
            read_until: self.following.read_until(project.id(), account).await?,
            wanted: self.following.wanted(account).await?,
        };

        let Some(digest) = following.digest(news, now) else {
            return Ok(false);
        };

        let told = !digest.news.is_empty();

        if told {
            self.mailer
                .tell_news(&NewsMail {
                    reader,
                    project: project.id().to_string(),
                    project_name: project.name().to_owned(),
                    organisation_name: organisation.name().to_owned(),
                    news: digest.news,
                })
                .await?;
        }

        // After the email: if the site stops in between, it is sent twice
        // rather than never.
        self.following
            .mark_told(project.id(), account, digest.until)
            .await?;
        Ok(told)
    }
}

impl<E, F, P, O, A, C> CommandHandler<SendNews> for NewsHandler<E, F, P, O, A, C>
where
    E: ActivityRepository,
    F: FollowingRepository,
    P: ProjectRepository,
    O: OrganisationRepository,
    A: ClientAccounts,
    C: ClientMailer,
{
    type Output = NewsSent;
    type Error = ClientError;

    async fn handle(&self, command: SendNews) -> Result<NewsSent, ClientError> {
        let now = command.now;
        let mut round = NewsSent::default();
        let happened = self.happened(now - Following::STALE).await?;

        if happened.is_empty() {
            return Ok(round);
        }

        let owner: Option<Uuid> = self.accounts.owner().await?;

        for (project, news) in &happened {
            let Some(organisation) = self.organisations.find(project.organisation()).await? else {
                continue;
            };

            let owner = owner.map(|owner| (Reader::Owner(owner), organisation.created_at()));
            let members = organisation
                .members()
                .iter()
                .map(|member| (Reader::Client(member.account), member.invited_at));

            for (reader, joined) in owner.into_iter().chain(members) {
                let told = self
                    .tell(reader, joined, (project, news), &organisation, now)
                    .await;

                match told {
                    Ok(told) => round.sent += usize::from(told),
                    Err(ClientError::Undelivered(error)) => {
                        tracing::debug!(%error, "the news of a project did not leave");
                        round.failed += 1;
                    }
                    Err(error) => return Err(error),
                }
            }
        }

        Ok(round)
    }
}
