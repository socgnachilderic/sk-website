use std::collections::HashMap;
use std::future::Future;

use chrono::{DateTime, Utc};
use sk_kernel::RepositoryError;
use uuid::Uuid;

use crate::{
    Board, ContactRequest, Document, Feedback, FeedbackId, Member, Message, News, NewsTopic,
    Organisation, OrganisationId, Project, ProjectId, Reader, RequestId, StoryAgreement,
};

/// Persistence port for the [`ContactRequest`]s.
pub trait ContactRequestRepository: Send + Sync {
    /// Keeps the request, replacing it when it is known.
    fn save(
        &self,
        request: &ContactRequest,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn find(
        &self,
        id: RequestId,
    ) -> impl Future<Output = Result<Option<ContactRequest>, RepositoryError>> + Send;

    /// Every request, the latest first.
    fn all(&self) -> impl Future<Output = Result<Vec<ContactRequest>, RepositoryError>> + Send;

    /// How many requests `email` sent since `since`.
    fn count_from(
        &self,
        email: &str,
        since: DateTime<Utc>,
    ) -> impl Future<Output = Result<usize, RepositoryError>> + Send;

    /// Erases the requests received before `before` that were not accepted,
    /// and says how many.
    fn erase_unaccepted(
        &self,
        before: DateTime<Utc>,
    ) -> impl Future<Output = Result<u64, RepositoryError>> + Send;
}

/// Persistence port for the [`Organisation`]s.
pub trait OrganisationRepository: Send + Sync {
    /// Opens an organisation, with its members, for the request it answers:
    /// both are kept, or neither.
    fn open_for(
        &self,
        organisation: &Organisation,
        request: &ContactRequest,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn add_member(
        &self,
        organisation: OrganisationId,
        member: &Member,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Takes someone out; nothing happens when they were not in.
    fn remove_member(
        &self,
        organisation: OrganisationId,
        account: Uuid,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn find(
        &self,
        id: OrganisationId,
    ) -> impl Future<Output = Result<Option<Organisation>, RepositoryError>> + Send;

    /// The organisations `account` speaks for, by name.
    fn of_account(
        &self,
        account: Uuid,
    ) -> impl Future<Output = Result<Vec<Organisation>, RepositoryError>> + Send;

    /// Every organisation, by name.
    fn all(&self) -> impl Future<Output = Result<Vec<Organisation>, RepositoryError>> + Send;
}

/// What became of a project saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Saved {
    Kept,
    /// Someone else added to its history meanwhile: nothing was kept.
    Outdated,
}

/// Persistence port for the [`Project`]s.
pub trait ProjectRepository: Send + Sync {
    /// Keeps the project. Its history only ever grows: `known` is how many
    /// of its lines were read, and the others are added after them.
    fn save(
        &self,
        project: &Project,
        known: usize,
    ) -> impl Future<Output = Result<Saved, RepositoryError>> + Send;

    fn remove(&self, id: ProjectId) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn find(
        &self,
        id: ProjectId,
    ) -> impl Future<Output = Result<Option<Project>, RepositoryError>> + Send;

    /// The projects of these organisations, the latest opened first.
    fn of_organisations(
        &self,
        organisations: &[OrganisationId],
    ) -> impl Future<Output = Result<Vec<Project>, RepositoryError>> + Send;

    /// The projects something was decided on after `since`.
    fn moved_since(
        &self,
        since: DateTime<Utc>,
    ) -> impl Future<Output = Result<Vec<Project>, RepositoryError>> + Send;
}

/// Persistence port for the threads of [`Message`]s, one per project.
pub trait MessageRepository: Send + Sync {
    fn add(
        &self,
        project: ProjectId,
        message: &Message,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// The `most` messages just before `before`, or the last ones, the
    /// oldest first.
    fn page(
        &self,
        project: ProjectId,
        before: Option<DateTime<Utc>>,
        most: usize,
    ) -> impl Future<Output = Result<Vec<Message>, RepositoryError>> + Send;

    /// How many messages of others `reader` has not read, for the projects
    /// that have some.
    fn unread(
        &self,
        reader: Reader,
    ) -> impl Future<Output = Result<HashMap<ProjectId, usize>, RepositoryError>> + Send;
}

/// Persistence port for the [`Document`]s of the projects; their files are
/// kept elsewhere.
pub trait DocumentRepository: Send + Sync {
    /// Records the last version of a document, and the document itself when
    /// it is the first one.
    fn save(
        &self,
        document: &Document,
    ) -> impl Future<Output = Result<Saved, RepositoryError>> + Send;

    fn of_project(
        &self,
        project: ProjectId,
    ) -> impl Future<Output = Result<Vec<Document>, RepositoryError>> + Send;
}

/// Reads what the people of a project exchange beside its decisions:
/// messages, documents.
pub trait ActivityRepository: Send + Sync {
    /// What was exchanged on a project, the oldest first. Of a message, only
    /// the beginning.
    fn of_project(
        &self,
        project: ProjectId,
    ) -> impl Future<Output = Result<Vec<News>, RepositoryError>> + Send;

    /// What was exchanged on any project after `since`, the oldest first.
    fn since(
        &self,
        since: DateTime<Utc>,
    ) -> impl Future<Output = Result<Vec<(ProjectId, News)>, RepositoryError>> + Send;
}

/// Persistence port for how far everyone follows each project, and what they
/// want to be told of.
pub trait FollowingRepository: Send + Sync {
    /// Up to when the thread was read; never goes back.
    fn read_until(
        &self,
        project: ProjectId,
        account: Uuid,
    ) -> impl Future<Output = Result<Option<DateTime<Utc>>, RepositoryError>> + Send;

    fn mark_read(
        &self,
        project: ProjectId,
        account: Uuid,
        until: DateTime<Utc>,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Up to when what happened was told by email.
    fn told_until(
        &self,
        project: ProjectId,
        account: Uuid,
    ) -> impl Future<Output = Result<Option<DateTime<Utc>>, RepositoryError>> + Send;

    fn mark_told(
        &self,
        project: ProjectId,
        account: Uuid,
        until: DateTime<Utc>,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// What `account` wants to be told of: everything until they choose.
    fn wanted(
        &self,
        account: Uuid,
    ) -> impl Future<Output = Result<Vec<NewsTopic>, RepositoryError>> + Send;

    fn choose(
        &self,
        account: Uuid,
        wanted: &[NewsTopic],
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}

/// Persistence port for the [`Board`]s. Every project has one, empty until
/// a task is added.
pub trait BoardRepository: Send + Sync {
    fn find(
        &self,
        project: ProjectId,
    ) -> impl Future<Output = Result<Board, RepositoryError>> + Send;

    /// Keeps the board, unless it was saved since it was read.
    fn save(&self, board: &Board) -> impl Future<Output = Result<Saved, RepositoryError>> + Send;
}

/// Persistence port for what clients say about the collaboration, and agree
/// to show of it.
pub trait FeedbackRepository: Send + Sync {
    /// Keeps the feedback, replacing its author's on that project.
    fn save(&self, feedback: &Feedback)
    -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn remove(&self, id: FeedbackId) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn find(
        &self,
        id: FeedbackId,
    ) -> impl Future<Output = Result<Option<Feedback>, RepositoryError>> + Send;

    /// What was said about a project, the oldest first.
    fn of_project(
        &self,
        project: ProjectId,
    ) -> impl Future<Output = Result<Vec<Feedback>, RepositoryError>> + Send;

    /// The testimonials: what is published, the latest first.
    fn published(&self) -> impl Future<Output = Result<Vec<Feedback>, RepositoryError>> + Send;

    /// Whether the project may be told, once the owner asked.
    fn story(
        &self,
        project: ProjectId,
    ) -> impl Future<Output = Result<Option<StoryAgreement>, RepositoryError>> + Send;

    fn save_story(
        &self,
        story: &StoryAgreement,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}
