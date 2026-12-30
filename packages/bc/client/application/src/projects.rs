//! The projects of the organisations: the owner opens them and leads them
//! from phase to phase, the members approve what each phase hands over.

use std::sync::Arc;

use chrono::Utc;
use client_domain::{
    ActivityRepository, Author, Deliverable, Note, Organisation, OrganisationRepository, Phase,
    Project, ProjectId, ProjectRepository, Saved, ValidationError,
};
use sk_kernel::{Actor, AuditNote, Audited, CommandHandler, Grant, QueryHandler, Subject};

use crate::conversation::author;
use crate::queries::organisation_for;
use crate::{ClientError, DeliverableDto, EventDto, ProjectDto};

/// What is done on the projects, over the organisations they are done for.
#[derive(Debug)]
pub struct ProjectCommandHandler<P, O, A> {
    projects: Arc<P>,
    organisations: Arc<O>,
    activity: Arc<A>,
}

impl<P, O, A> ProjectCommandHandler<P, O, A> {
    pub fn new(projects: Arc<P>, organisations: Arc<O>, activity: Arc<A>) -> Self {
        Self {
            projects,
            organisations,
            activity,
        }
    }
}

/// How the projects are read.
#[derive(Debug)]
pub struct ProjectQueryHandler<P, O, A> {
    projects: Arc<P>,
    organisations: Arc<O>,
    activity: Arc<A>,
}

impl<P, O, A> ProjectQueryHandler<P, O, A> {
    pub fn new(projects: Arc<P>, organisations: Arc<O>, activity: Arc<A>) -> Self {
        Self {
            projects,
            organisations,
            activity,
        }
    }
}

/// The project `id` and its organisation, when `actor` may see that
/// organisation. Someone else's answers as one that does not exist.
pub(crate) async fn project_for<P: ProjectRepository, O: OrganisationRepository>(
    projects: &P,
    organisations: &O,
    actor: &Actor,
    id: &str,
) -> Result<(Project, Organisation), ClientError> {
    actor.signed_in()?;
    let id: ProjectId = id.parse().map_err(|_| ClientError::UnknownProject)?;
    let project = projects
        .find(id)
        .await?
        .ok_or(ClientError::UnknownProject)?;
    let organisation = organisation_for(organisations, actor, &project.organisation().to_string())
        .await
        .map_err(|error| match error {
            ClientError::UnknownOrganisation => ClientError::UnknownProject,
            error => error,
        })?;
    Ok((project, organisation))
}

impl<P, O, A> ProjectCommandHandler<P, O, A>
where
    P: ProjectRepository,
    O: OrganisationRepository,
    A: ActivityRepository,
{
    /// Changes a project, unless someone else did meanwhile.
    async fn change(
        &self,
        mut project: Project,
        organisation: &Organisation,
        change: impl FnOnce(&mut Project) -> Result<(), ValidationError> + Send,
    ) -> Result<String, ClientError> {
        let known = project.history().len();
        change(&mut project)?;

        match self.projects.save(&project, known).await? {
            Saved::Kept => Ok(labelled(&project, organisation)),
            Saved::Outdated => Err(ValidationError::ChangedSince.into()),
        }
    }
}

/// How the journal names a project.
pub(crate) fn labelled(project: &Project, organisation: &Organisation) -> String {
    format!("{} · {}", organisation.name(), project.name())
}

fn note(actor: &Actor, action: &'static str, project: &str) -> AuditNote {
    AuditNote::new(actor, action, Subject::new("project", project))
}

/// The owner opens a project for an organisation, at its first phase.
#[derive(Debug, Clone)]
pub struct OpenProject {
    pub actor: Actor,
    pub organisation: String,
    pub name: String,
    pub summary: Option<String>,
    pub phase: Phase,
}

impl Audited<ProjectDto> for OpenProject {
    fn audit(&self) -> AuditNote {
        note(&self.actor, "created", "")
    }

    fn complete(note: &mut AuditNote, output: &ProjectDto) {
        note.subject.id.clone_from(&output.id);
        note.label = format!("{} · {}", output.organisation_name, output.name);
    }
}

impl<P, O, A> CommandHandler<OpenProject> for ProjectCommandHandler<P, O, A>
where
    P: ProjectRepository,
    O: OrganisationRepository,
    A: ActivityRepository,
{
    type Output = ProjectDto;
    type Error = ClientError;

    async fn handle(&self, command: OpenProject) -> Result<ProjectDto, ClientError> {
        command.actor.require(Grant::Owner)?;
        let organisation = organisation_for(
            self.organisations.as_ref(),
            &command.actor,
            &command.organisation,
        )
        .await?;
        let project = Project::open(
            organisation.id(),
            &command.name,
            command.summary.as_deref(),
            command.phase,
            Utc::now(),
        )?;
        self.projects.save(&project, 0).await?;
        Ok(ProjectDto::of(&project, &organisation))
    }
}

/// The owner names a project otherwise, or tells it otherwise.
#[derive(Debug, Clone)]
pub struct RenameProject {
    pub actor: Actor,
    pub project: String,
    pub name: String,
    pub summary: Option<String>,
}

impl Audited<String> for RenameProject {
    fn audit(&self) -> AuditNote {
        note(&self.actor, "renamed", &self.project)
    }

    fn complete(note: &mut AuditNote, output: &String) {
        note.label.clone_from(output);
    }
}

impl<P, O, A> CommandHandler<RenameProject> for ProjectCommandHandler<P, O, A>
where
    P: ProjectRepository,
    O: OrganisationRepository,
    A: ActivityRepository,
{
    type Output = String;
    type Error = ClientError;

    async fn handle(&self, command: RenameProject) -> Result<String, ClientError> {
        command.actor.require(Grant::Owner)?;
        let (project, organisation) = project_for(
            self.projects.as_ref(),
            self.organisations.as_ref(),
            &command.actor,
            &command.project,
        )
        .await?;
        let now = Utc::now();
        self.change(project, &organisation, |project| {
            project.rename(&command.name, command.summary.as_deref(), now)
        })
        .await
    }
}

/// What the owner does next on a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    Start(Phase),
    /// Hands the deliverables of the phase over to the client.
    Submit(Vec<DeliverableDto>),
    /// Stops the collaboration, and says why if there is something to say.
    Stop(Option<String>),
    /// Resumes it, with a review of what was done meanwhile.
    Resume,
    /// Ends the review: what it found, and where the work goes on.
    Review {
        findings: String,
        phase: Phase,
    },
}

/// The owner leads a project one step further.
#[derive(Debug, Clone)]
pub struct MoveProject {
    pub actor: Actor,
    pub project: String,
    pub step: Step,
}

impl Audited<String> for MoveProject {
    fn audit(&self) -> AuditNote {
        let action = match self.step {
            Step::Start(_) => "phase_started",
            Step::Submit(_) => "submitted",
            Step::Stop(_) => "stopped",
            Step::Resume => "resumed",
            Step::Review { .. } => "reviewed",
        };

        note(&self.actor, action, &self.project)
    }

    fn complete(note: &mut AuditNote, output: &String) {
        note.label.clone_from(output);
    }
}

impl<P, O, A> CommandHandler<MoveProject> for ProjectCommandHandler<P, O, A>
where
    P: ProjectRepository,
    O: OrganisationRepository,
    A: ActivityRepository,
{
    type Output = String;
    type Error = ClientError;

    async fn handle(&self, command: MoveProject) -> Result<String, ClientError> {
        command.actor.require(Grant::Owner)?;
        let (project, organisation) = project_for(
            self.projects.as_ref(),
            self.organisations.as_ref(),
            &command.actor,
            &command.project,
        )
        .await?;
        let now = Utc::now();
        self.change(project, &organisation, |project| match command.step {
            Step::Start(phase) => project.start(phase, now),
            Step::Submit(deliverables) => {
                let deliverables = deliverables
                    .iter()
                    .map(|given| Deliverable::new(&given.title, given.link.as_deref()))
                    .collect::<Result<Vec<_>, _>>()?;
                project.submit(deliverables, now)
            }
            Step::Stop(reason) => project.stop(Note::optional(reason.as_deref())?, now),
            Step::Resume => project.resume(now),
            Step::Review { findings, phase } => project.review(Note::new(&findings)?, phase, now),
        })
        .await
    }
}

/// What the client answers to the deliverables of a phase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    Approve,
    /// Something else is needed first.
    AskChanges(String),
}

/// A member of the organisation answers. The owner cannot do it for them.
#[derive(Debug, Clone)]
pub struct AnswerPhase {
    pub actor: Actor,
    pub project: String,
    pub answer: Answer,
    /// How many lines of history they had read when they answered.
    pub seen: usize,
}

impl Audited<String> for AnswerPhase {
    fn audit(&self) -> AuditNote {
        let action = match self.answer {
            Answer::Approve => "approved",
            Answer::AskChanges(_) => "changes_asked",
        };

        note(&self.actor, action, &self.project)
    }

    fn complete(note: &mut AuditNote, output: &String) {
        note.label.clone_from(output);
    }
}

impl<P, O, A> CommandHandler<AnswerPhase> for ProjectCommandHandler<P, O, A>
where
    P: ProjectRepository,
    O: OrganisationRepository,
    A: ActivityRepository,
{
    type Output = String;
    type Error = ClientError;

    async fn handle(&self, command: AnswerPhase) -> Result<String, ClientError> {
        let (project, organisation) = project_for(
            self.projects.as_ref(),
            self.organisations.as_ref(),
            &command.actor,
            &command.project,
        )
        .await?;
        let by = author(&command.actor, &organisation)?;

        // Only the client closes a phase.
        if by == Author::Owner {
            return Err(ClientError::UnknownMember);
        }

        let now = Utc::now();
        self.change(project, &organisation, |project| match command.answer {
            Answer::Approve => project.approve(by, command.seen, now),
            Answer::AskChanges(note) => {
                project.ask_changes(by, Note::new(&note)?, command.seen, now)
            }
        })
        .await
    }
}

/// The owner removes a project opened by mistake: refused once the client
/// was handed something, or once anything was exchanged about it.
#[derive(Debug, Clone)]
pub struct RemoveProject {
    pub actor: Actor,
    pub project: String,
}

impl Audited<String> for RemoveProject {
    fn audit(&self) -> AuditNote {
        note(&self.actor, "removed", &self.project)
    }

    fn complete(note: &mut AuditNote, output: &String) {
        note.label.clone_from(output);
    }
}

impl<P, O, A> CommandHandler<RemoveProject> for ProjectCommandHandler<P, O, A>
where
    P: ProjectRepository,
    O: OrganisationRepository,
    A: ActivityRepository,
{
    type Output = String;
    type Error = ClientError;

    async fn handle(&self, command: RemoveProject) -> Result<String, ClientError> {
        command.actor.require(Grant::Owner)?;
        let (project, organisation) = project_for(
            self.projects.as_ref(),
            self.organisations.as_ref(),
            &command.actor,
            &command.project,
        )
        .await?;
        project.check_removable()?;

        if !self.activity.of_project(project.id()).await?.is_empty() {
            return Err(ValidationError::HasHistory.into());
        }

        self.projects.remove(project.id()).await?;
        Ok(labelled(&project, &organisation))
    }
}

/// A project, for the owner and the members of its organisation.
#[derive(Debug, Clone)]
pub struct GetProject {
    pub actor: Actor,
    pub id: String,
}

impl<P, O, A> QueryHandler<GetProject> for ProjectQueryHandler<P, O, A>
where
    P: ProjectRepository,
    O: OrganisationRepository,
    A: ActivityRepository,
{
    type Output = ProjectDto;
    type Error = ClientError;

    async fn handle(&self, query: GetProject) -> Result<ProjectDto, ClientError> {
        let (project, organisation) = project_for(
            self.projects.as_ref(),
            self.organisations.as_ref(),
            &query.actor,
            &query.id,
        )
        .await?;
        Ok(ProjectDto::of(&project, &organisation))
    }
}

/// Every project `actor` follows: all of them for the owner, else those of
/// the organisations they speak for. The latest opened first.
#[derive(Debug, Clone)]
pub struct ListProjects {
    pub actor: Actor,
}

impl<P, O, A> QueryHandler<ListProjects> for ProjectQueryHandler<P, O, A>
where
    P: ProjectRepository,
    O: OrganisationRepository,
    A: ActivityRepository,
{
    type Output = Vec<ProjectDto>;
    type Error = ClientError;

    async fn handle(&self, query: ListProjects) -> Result<Vec<ProjectDto>, ClientError> {
        let account = query.actor.signed_in()?;

        let organisations = if query.actor.holds(Grant::Owner) {
            self.organisations.all().await?
        } else {
            self.organisations.of_account(account).await?
        };

        let ids: Vec<_> = organisations.iter().map(Organisation::id).collect();
        let projects = self.projects.of_organisations(&ids).await?;
        Ok(projects
            .iter()
            .filter_map(|project| {
                let organisation = organisations
                    .iter()
                    .find(|organisation| organisation.id() == project.organisation())?;
                Some(ProjectDto::of(project, organisation))
            })
            .collect())
    }
}

/// All that was done on a project, by whom and when, the oldest first: its
/// decisions, the documents handed over, and the messages sent, those that
/// follow each other told as one line.
#[derive(Debug, Clone)]
pub struct GetHistory {
    pub actor: Actor,
    pub project: String,
}

impl<P, O, A> QueryHandler<GetHistory> for ProjectQueryHandler<P, O, A>
where
    P: ProjectRepository,
    O: OrganisationRepository,
    A: ActivityRepository,
{
    type Output = Vec<EventDto>;
    type Error = ClientError;

    async fn handle(&self, query: GetHistory) -> Result<Vec<EventDto>, ClientError> {
        let (project, organisation) = project_for(
            self.projects.as_ref(),
            self.organisations.as_ref(),
            &query.actor,
            &query.project,
        )
        .await?;
        let exchanged = self.activity.of_project(project.id()).await?;
        let mut history = ProjectDto::of(&project, &organisation).history;
        history.extend(exchanged.iter().filter_map(EventDto::exchanged));
        history.sort_by_key(|event| event.at);
        history.dedup_by(|next, kept| {
            let together = next.kind == EventDto::MESSAGE
                && kept.kind == EventDto::MESSAGE
                && next.client == kept.client
                && next.at.date_naive() == kept.at.date_naive();

            if together {
                kept.at = next.at;
                kept.count += next.count;
            }

            together
        });
        Ok(history)
    }
}
