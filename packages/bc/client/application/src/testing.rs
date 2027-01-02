//! Test doubles shared by the use case tests.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "the ports are asynchronous; the in-memory doubles have nothing to await"
)]

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use chrono::{DateTime, Utc};
use client_domain::{
    ActivityRepository, Author, Board, BoardRepository, Column, ContactRequest,
    ContactRequestRepository, Document, DocumentRepository, Feedback, FeedbackId,
    FeedbackRepository, FollowingRepository, Member, Message, MessageRepository, News, NewsTopic,
    Organisation, OrganisationId, OrganisationRepository, Person, Project, ProjectId,
    ProjectRepository, Reader, RequestId, RequestState, Saved, StoryAgreement, What,
};
use sk_kernel::{Actor, Language, RepositoryError};
use uuid::Uuid;

use crate::{
    ClientAccountError, ClientAccounts, ClientMailer, DeclinedMessage, DocumentStore,
    DocumentStoreError, MailError, NewsMail,
};

/// A poisoned lock only means another test thread panicked.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Debug, Default)]
pub(crate) struct InMemoryClients {
    requests: Mutex<Vec<ContactRequest>>,
    organisations: Mutex<Vec<Organisation>>,
    projects: Mutex<Vec<Project>>,
    boards: Mutex<Vec<Board>>,
    messages: Mutex<Vec<(ProjectId, Message)>>,
    documents: Mutex<Vec<Document>>,
    files: Mutex<HashMap<String, Vec<u8>>>,
    feedback: Mutex<Vec<Feedback>>,
    stories: Mutex<Vec<StoryAgreement>>,
    read: Mutex<Marks>,
    told: Mutex<Marks>,
    wanted: Mutex<HashMap<Uuid, Vec<NewsTopic>>>,
}

/// Up to when, for each project and account.
type Marks = HashMap<(ProjectId, Uuid), DateTime<Utc>>;

impl InMemoryClients {
    pub(crate) fn requests(&self) -> Vec<ContactRequest> {
        lock(&self.requests).clone()
    }

    pub(crate) fn organisations(&self) -> Vec<Organisation> {
        lock(&self.organisations).clone()
    }

    fn change_members(&self, id: OrganisationId, change: impl Fn(&mut Vec<Member>)) {
        for organisation in lock(&self.organisations).iter_mut() {
            if organisation.id() == id {
                let mut members = organisation.members().to_vec();
                change(&mut members);
                *organisation = Organisation::restore(
                    id,
                    organisation.name(),
                    organisation.created_at(),
                    members,
                )
                .expect("a stored organisation");
            }
        }
    }
}

impl ContactRequestRepository for InMemoryClients {
    async fn save(&self, request: &ContactRequest) -> Result<(), RepositoryError> {
        let mut requests = lock(&self.requests);
        requests.retain(|kept| kept.id() != request.id());
        requests.push(request.clone());
        Ok(())
    }

    async fn find(&self, id: RequestId) -> Result<Option<ContactRequest>, RepositoryError> {
        Ok(self
            .requests()
            .into_iter()
            .find(|request| request.id() == id))
    }

    async fn all(&self) -> Result<Vec<ContactRequest>, RepositoryError> {
        Ok(self.requests())
    }

    async fn count_from(
        &self,
        email: &str,
        since: DateTime<Utc>,
    ) -> Result<usize, RepositoryError> {
        Ok(self
            .requests()
            .iter()
            .filter(|request| request.person().email() == email && request.received_at() >= since)
            .count())
    }

    async fn erase_unaccepted(&self, before: DateTime<Utc>) -> Result<u64, RepositoryError> {
        let mut requests = lock(&self.requests);
        let count = requests.len();
        requests.retain(|request| {
            request.received_at() >= before
                || matches!(request.state(), RequestState::Accepted { .. })
        });
        Ok(u64::try_from(count - requests.len()).unwrap_or(u64::MAX))
    }
}

impl OrganisationRepository for InMemoryClients {
    async fn open_for(
        &self,
        organisation: &Organisation,
        request: &ContactRequest,
    ) -> Result<(), RepositoryError> {
        lock(&self.organisations).push(organisation.clone());
        ContactRequestRepository::save(self, request).await
    }

    async fn add_member(
        &self,
        organisation: OrganisationId,
        member: &Member,
    ) -> Result<(), RepositoryError> {
        self.change_members(organisation, |members| members.push(member.clone()));
        Ok(())
    }

    async fn remove_member(
        &self,
        organisation: OrganisationId,
        account: Uuid,
    ) -> Result<(), RepositoryError> {
        self.change_members(organisation, |members| {
            members.retain(|member| member.account != account);
        });
        Ok(())
    }

    async fn find(&self, id: OrganisationId) -> Result<Option<Organisation>, RepositoryError> {
        Ok(self
            .organisations()
            .into_iter()
            .find(|organisation| organisation.id() == id))
    }

    async fn of_account(&self, account: Uuid) -> Result<Vec<Organisation>, RepositoryError> {
        Ok(self
            .organisations()
            .into_iter()
            .filter(|organisation| organisation.has(account))
            .collect())
    }

    async fn all(&self) -> Result<Vec<Organisation>, RepositoryError> {
        Ok(self.organisations())
    }
}

impl ProjectRepository for InMemoryClients {
    async fn save(&self, project: &Project, known: usize) -> Result<Saved, RepositoryError> {
        let mut projects = lock(&self.projects);
        let kept = projects.iter().position(|kept| kept.id() == project.id());

        if kept.map_or(0, |at| projects[at].history().len()) != known {
            return Ok(Saved::Outdated);
        }

        match kept {
            Some(at) => projects[at] = project.clone(),
            None => projects.push(project.clone()),
        }

        Ok(Saved::Kept)
    }

    async fn remove(&self, id: ProjectId) -> Result<(), RepositoryError> {
        lock(&self.projects).retain(|project| project.id() != id);
        Ok(())
    }

    async fn find(&self, id: ProjectId) -> Result<Option<Project>, RepositoryError> {
        Ok(lock(&self.projects)
            .iter()
            .find(|project| project.id() == id)
            .cloned())
    }

    async fn of_organisations(
        &self,
        organisations: &[OrganisationId],
    ) -> Result<Vec<Project>, RepositoryError> {
        Ok(lock(&self.projects)
            .iter()
            .filter(|project| organisations.contains(&project.organisation()))
            .cloned()
            .collect())
    }

    async fn moved_since(&self, since: DateTime<Utc>) -> Result<Vec<Project>, RepositoryError> {
        Ok(lock(&self.projects)
            .iter()
            .filter(|project| project.history().iter().any(|event| event.at > since))
            .cloned()
            .collect())
    }
}

impl MessageRepository for InMemoryClients {
    async fn add(&self, project: ProjectId, message: &Message) -> Result<(), RepositoryError> {
        lock(&self.messages).push((project, message.clone()));
        Ok(())
    }

    async fn page(
        &self,
        project: ProjectId,
        before: Option<DateTime<Utc>>,
        most: usize,
    ) -> Result<Vec<Message>, RepositoryError> {
        let mut page: Vec<_> = lock(&self.messages)
            .iter()
            .filter(|(of, message)| {
                *of == project && before.is_none_or(|before| message.at() < before)
            })
            .map(|(_, message)| message.clone())
            .collect();
        Ok(page.split_off(page.len().saturating_sub(most)))
    }

    async fn unread(&self, reader: Reader) -> Result<HashMap<ProjectId, usize>, RepositoryError> {
        let read = lock(&self.read);
        let mut unread = HashMap::new();

        for (project, message) in lock(&self.messages).iter() {
            let seen = read
                .get(&(*project, reader.account()))
                .is_some_and(|until| message.at() <= *until);

            if !seen && !reader.is(message.by()) {
                *unread.entry(*project).or_default() += 1;
            }
        }

        Ok(unread)
    }
}

impl ActivityRepository for InMemoryClients {
    async fn of_project(&self, project: ProjectId) -> Result<Vec<News>, RepositoryError> {
        Ok(self
            .since(DateTime::UNIX_EPOCH)
            .await?
            .into_iter()
            .filter(|(of, _)| *of == project)
            .map(|(_, news)| news)
            .collect())
    }

    async fn since(&self, since: DateTime<Utc>) -> Result<Vec<(ProjectId, News)>, RepositoryError> {
        let mut news: Vec<_> = lock(&self.messages)
            .iter()
            .map(|(project, message)| (*project, News::from(message)))
            .collect();
        news.extend(lock(&self.documents).iter().flat_map(|document| {
            document
                .versions()
                .iter()
                .zip(1..)
                .map(|(version, number)| {
                    let what = What::Deposited {
                        name: document.name().to_owned(),
                        version: number,
                    };
                    (
                        document.project(),
                        News {
                            at: version.at,
                            by: version.by.clone(),
                            what,
                        },
                    )
                })
        }));
        news.extend(lock(&self.feedback).iter().map(|feedback| {
            let by = Author::Client {
                account: feedback.by().account,
                name: feedback.by().name.clone(),
            };
            let what = What::GaveFeedback;
            (
                feedback.project(),
                News {
                    at: feedback.written_at(),
                    by,
                    what,
                },
            )
        }));
        news.retain(|(_, news)| news.at > since);
        news.sort_by_key(|(_, news)| news.at);
        Ok(news)
    }
}

impl DocumentRepository for InMemoryClients {
    async fn save(&self, document: &Document) -> Result<Saved, RepositoryError> {
        let mut documents = lock(&self.documents);

        match documents.iter_mut().find(|kept| kept.id() == document.id()) {
            Some(kept) if kept.versions().len() + 1 != document.versions().len() => {
                return Ok(Saved::Outdated);
            }
            Some(kept) => *kept = document.clone(),
            None => documents.push(document.clone()),
        }

        Ok(Saved::Kept)
    }

    async fn of_project(&self, project: ProjectId) -> Result<Vec<Document>, RepositoryError> {
        Ok(lock(&self.documents)
            .iter()
            .filter(|document| document.project() == project)
            .cloned()
            .collect())
    }
}

impl FeedbackRepository for InMemoryClients {
    async fn save(&self, feedback: &Feedback) -> Result<(), RepositoryError> {
        let mut kept = lock(&self.feedback);
        kept.retain(|kept| kept.id() != feedback.id());
        kept.push(feedback.clone());
        Ok(())
    }

    async fn remove(&self, id: FeedbackId) -> Result<(), RepositoryError> {
        lock(&self.feedback).retain(|kept| kept.id() != id);
        Ok(())
    }

    async fn find(&self, id: FeedbackId) -> Result<Option<Feedback>, RepositoryError> {
        Ok(lock(&self.feedback)
            .iter()
            .find(|kept| kept.id() == id)
            .cloned())
    }

    async fn of_project(&self, project: ProjectId) -> Result<Vec<Feedback>, RepositoryError> {
        Ok(lock(&self.feedback)
            .iter()
            .filter(|kept| kept.project() == project)
            .cloned()
            .collect())
    }

    async fn published(&self) -> Result<Vec<Feedback>, RepositoryError> {
        Ok(lock(&self.feedback)
            .iter()
            .filter(|kept| kept.published_at().is_some())
            .cloned()
            .collect())
    }

    async fn story(&self, project: ProjectId) -> Result<Option<StoryAgreement>, RepositoryError> {
        Ok(lock(&self.stories)
            .iter()
            .find(|story| story.project() == project)
            .cloned())
    }

    async fn save_story(&self, story: &StoryAgreement) -> Result<(), RepositoryError> {
        let mut stories = lock(&self.stories);
        stories.retain(|kept| kept.project() != story.project());
        stories.push(story.clone());
        Ok(())
    }
}

impl DocumentStore for InMemoryClients {
    async fn put(&self, key: &str, bytes: Vec<u8>, _: &str) -> Result<(), DocumentStoreError> {
        lock(&self.files).insert(key.to_owned(), bytes);
        Ok(())
    }

    async fn get(&self, key: &str) -> Result<Option<Vec<u8>>, DocumentStoreError> {
        Ok(lock(&self.files).get(key).cloned())
    }
}

impl FollowingRepository for InMemoryClients {
    async fn read_until(
        &self,
        project: ProjectId,
        account: Uuid,
    ) -> Result<Option<DateTime<Utc>>, RepositoryError> {
        Ok(lock(&self.read).get(&(project, account)).copied())
    }

    async fn mark_read(
        &self,
        project: ProjectId,
        account: Uuid,
        until: DateTime<Utc>,
    ) -> Result<(), RepositoryError> {
        lock(&self.read).insert((project, account), until);
        Ok(())
    }

    async fn told_until(
        &self,
        project: ProjectId,
        account: Uuid,
    ) -> Result<Option<DateTime<Utc>>, RepositoryError> {
        Ok(lock(&self.told).get(&(project, account)).copied())
    }

    async fn mark_told(
        &self,
        project: ProjectId,
        account: Uuid,
        until: DateTime<Utc>,
    ) -> Result<(), RepositoryError> {
        lock(&self.told).insert((project, account), until);
        Ok(())
    }

    async fn wanted(&self, account: Uuid) -> Result<Vec<NewsTopic>, RepositoryError> {
        Ok(lock(&self.wanted)
            .get(&account)
            .cloned()
            .unwrap_or_else(|| NewsTopic::ALL.to_vec()))
    }

    async fn choose(&self, account: Uuid, wanted: &[NewsTopic]) -> Result<(), RepositoryError> {
        lock(&self.wanted).insert(account, wanted.to_vec());
        Ok(())
    }
}

impl BoardRepository for InMemoryClients {
    async fn find(&self, project: ProjectId) -> Result<Board, RepositoryError> {
        let kept = lock(&self.boards)
            .iter()
            .find(|board| board.project() == project)
            .cloned();
        Ok(kept.unwrap_or_else(|| Board::restore(project, 0, [])))
    }

    async fn save(&self, board: &Board) -> Result<Saved, RepositoryError> {
        let current = BoardRepository::find(self, board.project()).await?;

        if current.revision() != board.revision() {
            return Ok(Saved::Outdated);
        }

        let tasks = Column::ALL.into_iter().flat_map(|column| {
            board
                .tasks(column)
                .iter()
                .map(move |task| (column, task.clone()))
        });
        let kept = Board::restore(board.project(), board.revision() + 1, tasks);
        let mut boards = lock(&self.boards);
        boards.retain(|known| known.project() != board.project());
        boards.push(kept);
        Ok(Saved::Kept)
    }
}

/// The address of the site's owner in these tests: never a client's.
pub(crate) const OWNER_EMAIL: &str = "owner@example.com";

/// Accounts by address, and the invitations sent: to whom, for what.
#[derive(Debug, Default)]
pub(crate) struct InMemoryAccounts {
    accounts: Mutex<Vec<(String, Uuid)>>,
    invited: Mutex<Vec<(String, String)>>,
    pub(crate) mail_is_down: AtomicBool,
}

impl InMemoryAccounts {
    pub(crate) fn invited(&self) -> Vec<(String, String)> {
        lock(&self.invited).clone()
    }

    pub(crate) fn account(&self, email: &str) -> Uuid {
        lock(&self.accounts)
            .iter()
            .find(|(known, _)| known == email)
            .map(|(_, id)| *id)
            .expect("an account")
    }
}

/// The account of the site's owner in these tests.
pub(crate) const OWNER: Uuid = Uuid::nil();

impl ClientAccounts for InMemoryAccounts {
    async fn owner(&self) -> Result<Option<Uuid>, RepositoryError> {
        Ok(Some(OWNER))
    }

    async fn open(
        &self,
        _actor: &Actor,
        person: &Person,
        _language: Language,
    ) -> Result<Uuid, ClientAccountError> {
        if person.email() == OWNER_EMAIL {
            return Err(ClientAccountError::Owner);
        }

        let mut accounts = lock(&self.accounts);

        if let Some((_, id)) = accounts.iter().find(|(email, _)| email == person.email()) {
            return Ok(*id);
        }

        let id = Uuid::new_v4();
        accounts.push((person.email().to_owned(), id));
        Ok(id)
    }

    async fn invite(
        &self,
        _actor: &Actor,
        account: Uuid,
        organisation: &str,
    ) -> Result<(), ClientAccountError> {
        if self.mail_is_down.load(Ordering::Relaxed) {
            return Err(MailError("down".to_owned()).into());
        }

        let email = lock(&self.accounts)
            .iter()
            .find(|(_, id)| *id == account)
            .map(|(email, _)| email.clone())
            .expect("an account");
        lock(&self.invited).push((email, organisation.to_owned()));
        Ok(())
    }
}

#[derive(Debug, Default)]
pub(crate) struct RecordingMailer {
    told_owner: Mutex<Vec<String>>,
    declined: Mutex<Vec<DeclinedMessage>>,
    news: Mutex<Vec<NewsMail>>,
    pub(crate) is_down: AtomicBool,
}

impl RecordingMailer {
    pub(crate) fn told_owner(&self) -> Vec<String> {
        lock(&self.told_owner).clone()
    }

    pub(crate) fn declined(&self) -> Vec<DeclinedMessage> {
        lock(&self.declined).clone()
    }

    /// The news told since the last time they were taken.
    pub(crate) fn take_news(&self) -> Vec<NewsMail> {
        std::mem::take(&mut lock(&self.news))
    }

    fn check(&self) -> Result<(), MailError> {
        if self.is_down.load(Ordering::Relaxed) {
            Err(MailError("down".to_owned()))
        } else {
            Ok(())
        }
    }
}

impl ClientMailer for RecordingMailer {
    async fn tell_owner(&self, request: &ContactRequest) -> Result<(), MailError> {
        self.check()?;
        lock(&self.told_owner).push(request.person().full_name());
        Ok(())
    }

    async fn tell_declined(&self, message: &DeclinedMessage) -> Result<(), MailError> {
        self.check()?;
        lock(&self.declined).push(message.clone());
        Ok(())
    }

    async fn tell_news(&self, mail: &NewsMail) -> Result<(), MailError> {
        self.check()?;
        lock(&self.news).push(mail.clone());
        Ok(())
    }
}
