//! Test doubles shared by the use case tests.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "the ports are asynchronous; the in-memory doubles have nothing to await"
)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use chrono::{DateTime, Utc};
use client_domain::{
    Board, BoardRepository, Column, ContactRequest, ContactRequestRepository, Member, Organisation,
    OrganisationId, OrganisationRepository, Person, Project, ProjectId, ProjectRepository,
    RequestId, RequestState, Saved,
};
use sk_kernel::{Actor, Language, RepositoryError};
use uuid::Uuid;

use crate::{ClientAccountError, ClientAccounts, ClientMailer, DeclinedMessage, MailError};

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
}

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

impl ClientAccounts for InMemoryAccounts {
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
    pub(crate) is_down: AtomicBool,
}

impl RecordingMailer {
    pub(crate) fn told_owner(&self) -> Vec<String> {
        lock(&self.told_owner).clone()
    }

    pub(crate) fn declined(&self) -> Vec<DeclinedMessage> {
        lock(&self.declined).clone()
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
}
