//! What a client says about the collaboration, and what they agree to show
//! of it: their words as a testimonial, their project as a case study.

use std::sync::Arc;

use chrono::Utc;
use client_domain::{
    Agreement, Author, Feedback, FeedbackAuthor, FeedbackId, FeedbackRepository, KeptPrivate,
    OrganisationRepository, ProjectId, ProjectRepository, StoryAgreement, StoryAnswer,
    StoryDecision,
};
use sk_kernel::{
    Actor, AuditNote, Audited, CommandHandler, Grant, Language, QueryHandler, Subject,
};
use uuid::Uuid;

use crate::conversation::author;
use crate::projects::{labelled, project_for};
use crate::{ClientError, FeedbackDeskDto, FeedbackDto, StoryDto, TestimonialDto};

/// The feedback, over the projects it is about.
#[derive(Debug)]
pub struct FeedbackHandler<F, P, O> {
    feedback: Arc<F>,
    projects: Arc<P>,
    organisations: Arc<O>,
}

impl<F, P, O> FeedbackHandler<F, P, O> {
    pub fn new(feedback: Arc<F>, projects: Arc<P>, organisations: Arc<O>) -> Self {
        Self {
            feedback,
            projects,
            organisations,
        }
    }
}

impl<F: FeedbackRepository, P, O> FeedbackHandler<F, P, O> {
    /// The feedback `account` gave on `project`.
    async fn by(&self, project: ProjectId, account: Uuid) -> Result<Option<Feedback>, ClientError> {
        Ok(self
            .feedback
            .of_project(project)
            .await?
            .into_iter()
            .find(|feedback| feedback.by().account == account))
    }
}

/// `actor` as a member: the owner has no feedback to give.
fn member(author: Author) -> Result<FeedbackAuthor, ClientError> {
    match author {
        Author::Owner => Err(ClientError::UnknownMember),
        Author::Client { account, name } => Ok(FeedbackAuthor { account, name }),
    }
}

fn note(actor: &Actor, action: &'static str, project: &str) -> AuditNote {
    AuditNote::new(actor, action, Subject::new("project", project))
}

macro_rules! labelled_by_the_project {
    ($command:ty, |$this:ident| $action:expr) => {
        impl Audited<String> for $command {
            fn audit(&self) -> AuditNote {
                let $this = self;
                note(&self.actor, $action, &self.project)
            }

            fn complete(note: &mut AuditNote, output: &String) {
                note.label.clone_from(output);
            }
        }
    };
}

/// A member says what they think of the collaboration, in place of what
/// they had said.
#[derive(Debug, Clone)]
pub struct GiveFeedback {
    pub actor: Actor,
    pub project: String,
    pub text: String,
    pub language: Language,
    /// Whether they agree to it being published.
    pub agrees: bool,
    /// Whether their organisation may appear beside their name.
    pub shows_organisation: bool,
}

labelled_by_the_project!(GiveFeedback, |this| if this.agrees {
    "feedback_agreed"
} else {
    "feedback_given"
});

impl<F, P, O> CommandHandler<GiveFeedback> for FeedbackHandler<F, P, O>
where
    F: FeedbackRepository,
    P: ProjectRepository,
    O: OrganisationRepository,
{
    type Output = String;
    type Error = ClientError;

    async fn handle(&self, command: GiveFeedback) -> Result<String, ClientError> {
        let (project, organisation) = project_for(
            self.projects.as_ref(),
            self.organisations.as_ref(),
            &command.actor,
            &command.project,
        )
        .await?;
        let by = member(author(&command.actor, &organisation)?)?;
        let now = Utc::now();
        let agreement = command.agrees.then(|| Agreement {
            at: now,
            organisation: command
                .shows_organisation
                .then(|| organisation.name().to_owned()),
        });

        let feedback = match self.by(project.id(), by.account).await? {
            Some(mut feedback) => {
                feedback.reword(&command.text, command.language, agreement, now)?;
                feedback
            }
            None => Feedback::give(
                project.id(),
                by,
                &command.text,
                command.language,
                agreement,
                now,
            )?,
        };

        self.feedback.save(&feedback).await?;
        Ok(labelled(&project, &organisation))
    }
}

/// A member takes back what they said.
#[derive(Debug, Clone)]
pub struct RemoveFeedback {
    pub actor: Actor,
    pub project: String,
}

labelled_by_the_project!(RemoveFeedback, |_this| "feedback_removed");

impl<F, P, O> CommandHandler<RemoveFeedback> for FeedbackHandler<F, P, O>
where
    F: FeedbackRepository,
    P: ProjectRepository,
    O: OrganisationRepository,
{
    type Output = String;
    type Error = ClientError;

    async fn handle(&self, command: RemoveFeedback) -> Result<String, ClientError> {
        let (project, organisation) = project_for(
            self.projects.as_ref(),
            self.organisations.as_ref(),
            &command.actor,
            &command.project,
        )
        .await?;
        let by = member(author(&command.actor, &organisation)?)?;
        let feedback = self
            .by(project.id(), by.account)
            .await?
            .ok_or(ClientError::UnknownFeedback)?;
        self.feedback.remove(feedback.id()).await?;
        Ok(labelled(&project, &organisation))
    }
}

/// The owner publishes a feedback as a testimonial, or takes it off.
#[derive(Debug, Clone)]
pub struct ShowFeedback {
    pub actor: Actor,
    pub project: String,
    pub id: String,
    pub shown: bool,
}

labelled_by_the_project!(ShowFeedback, |this| if this.shown {
    "testimonial_published"
} else {
    "testimonial_removed"
});

impl<F, P, O> CommandHandler<ShowFeedback> for FeedbackHandler<F, P, O>
where
    F: FeedbackRepository,
    P: ProjectRepository,
    O: OrganisationRepository,
{
    type Output = String;
    type Error = ClientError;

    async fn handle(&self, command: ShowFeedback) -> Result<String, ClientError> {
        command.actor.require(Grant::Owner)?;
        let (project, organisation) = project_for(
            self.projects.as_ref(),
            self.organisations.as_ref(),
            &command.actor,
            &command.project,
        )
        .await?;
        let mut feedback = self
            .feedback
            .of_project(project.id())
            .await?
            .into_iter()
            .find(|feedback| feedback.id().to_string() == command.id)
            .ok_or(ClientError::UnknownFeedback)?;
        feedback.show(command.shown, Utc::now())?;
        self.feedback.save(&feedback).await?;
        Ok(labelled(&project, &organisation))
    }
}

/// The owner asks the client whether the project may be told as a case
/// study. Asked again, the client's answer is forgotten.
#[derive(Debug, Clone)]
pub struct AskStory {
    pub actor: Actor,
    pub project: String,
}

labelled_by_the_project!(AskStory, |_this| "story_asked");

impl<F, P, O> CommandHandler<AskStory> for FeedbackHandler<F, P, O>
where
    F: FeedbackRepository,
    P: ProjectRepository,
    O: OrganisationRepository,
{
    type Output = String;
    type Error = ClientError;

    async fn handle(&self, command: AskStory) -> Result<String, ClientError> {
        command.actor.require(Grant::Owner)?;
        let (project, organisation) = project_for(
            self.projects.as_ref(),
            self.organisations.as_ref(),
            &command.actor,
            &command.project,
        )
        .await?;
        let agreed = self
            .feedback
            .story(project.id())
            .await?
            .is_some_and(|story| story.standing().is_some());

        // An agreement is never lost to asking twice.
        if !agreed {
            let story = StoryAgreement::ask(project.id(), Utc::now());
            self.feedback.save_story(&story).await?;
        }

        Ok(labelled(&project, &organisation))
    }
}

/// A member answers, or changes the organisation's answer.
#[derive(Debug, Clone)]
pub struct AnswerStory {
    pub actor: Actor,
    pub project: String,
    pub agrees: bool,
    /// The words to keep out of the case study.
    pub kept_private: Vec<String>,
}

labelled_by_the_project!(AnswerStory, |this| if this.agrees {
    "story_agreed"
} else {
    "story_declined"
});

impl<F, P, O> CommandHandler<AnswerStory> for FeedbackHandler<F, P, O>
where
    F: FeedbackRepository,
    P: ProjectRepository,
    O: OrganisationRepository,
{
    type Output = String;
    type Error = ClientError;

    async fn handle(&self, command: AnswerStory) -> Result<String, ClientError> {
        let (project, organisation) = project_for(
            self.projects.as_ref(),
            self.organisations.as_ref(),
            &command.actor,
            &command.project,
        )
        .await?;
        let by = author(&command.actor, &organisation)?;

        // Only the client agrees for the client.
        if by == Author::Owner {
            return Err(ClientError::UnknownMember);
        }

        // Nothing to answer until the owner asks.
        let mut story = self
            .feedback
            .story(project.id())
            .await?
            .ok_or(ClientError::UnknownProject)?;

        let decision = if command.agrees {
            StoryDecision::Agreed(KeptPrivate::new(command.kept_private)?)
        } else {
            StoryDecision::Declined
        };

        story.answer(StoryAnswer {
            by,
            at: Utc::now(),
            decision,
        });
        self.feedback.save_story(&story).await?;
        Ok(labelled(&project, &organisation))
    }
}

/// What was said about a project, and whether it may be told.
#[derive(Debug, Clone)]
pub struct ReadFeedback {
    pub actor: Actor,
    pub project: String,
}

impl<F, P, O> QueryHandler<ReadFeedback> for FeedbackHandler<F, P, O>
where
    F: FeedbackRepository,
    P: ProjectRepository,
    O: OrganisationRepository,
{
    type Output = FeedbackDeskDto;
    type Error = ClientError;

    async fn handle(&self, query: ReadFeedback) -> Result<FeedbackDeskDto, ClientError> {
        let (project, _) = project_for(
            self.projects.as_ref(),
            self.organisations.as_ref(),
            &query.actor,
            &query.project,
        )
        .await?;
        let reader = query.actor.signed_in()?;
        let is_owner = query.actor.holds(Grant::Owner);
        let feedback = self.feedback.of_project(project.id()).await?;
        Ok(FeedbackDeskDto {
            feedback: feedback
                .iter()
                .filter(|feedback| is_owner || feedback.by().account == reader)
                .map(FeedbackDto::from)
                .collect(),
            story: self
                .feedback
                .story(project.id())
                .await?
                .as_ref()
                .map(StoryDto::from),
        })
    }
}

/// The words a project's case study keeps out, or `None` while the client
/// does not agree to there being one. For the portfolio, whoever reads.
#[derive(Debug, Clone, Copy)]
pub struct ReadStory {
    pub project: Uuid,
}

impl<F, P, O> QueryHandler<ReadStory> for FeedbackHandler<F, P, O>
where
    F: FeedbackRepository,
    P: ProjectRepository,
    O: OrganisationRepository,
{
    type Output = Option<Vec<String>>;
    type Error = ClientError;

    async fn handle(&self, query: ReadStory) -> Result<Option<Vec<String>>, ClientError> {
        let story = self
            .feedback
            .story(ProjectId::from_uuid(query.project))
            .await?;
        Ok(story.and_then(|story| story.standing().map(|kept| kept.words().to_vec())))
    }
}

/// The testimonials, the latest published first: anyone reads them.
#[derive(Debug, Clone, Copy)]
pub struct ListTestimonials;

impl<F, P, O> QueryHandler<ListTestimonials> for FeedbackHandler<F, P, O>
where
    F: FeedbackRepository,
    P: ProjectRepository,
    O: OrganisationRepository,
{
    type Output = Vec<TestimonialDto>;
    type Error = ClientError;

    async fn handle(&self, _: ListTestimonials) -> Result<Vec<TestimonialDto>, ClientError> {
        let published = self.feedback.published().await?;
        Ok(published.iter().filter_map(TestimonialDto::of).collect())
    }
}

/// A testimonial, while it is published.
#[derive(Debug, Clone)]
pub struct GetTestimonial {
    pub id: String,
}

impl<F, P, O> QueryHandler<GetTestimonial> for FeedbackHandler<F, P, O>
where
    F: FeedbackRepository,
    P: ProjectRepository,
    O: OrganisationRepository,
{
    type Output = TestimonialDto;
    type Error = ClientError;

    async fn handle(&self, query: GetTestimonial) -> Result<TestimonialDto, ClientError> {
        let id: FeedbackId = query.id.parse().map_err(|_| ClientError::UnknownFeedback)?;
        self.feedback
            .find(id)
            .await?
            .as_ref()
            .and_then(TestimonialDto::of)
            .ok_or(ClientError::UnknownFeedback)
    }
}

/// What a comment's target is called, whether or not it is still published.
#[derive(Debug, Clone, Copy)]
pub struct NameFeedback {
    pub id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FeedbackName {
    Unknown,
    Unpublished,
    /// By its author's name.
    Published(String),
}

impl<F, P, O> QueryHandler<NameFeedback> for FeedbackHandler<F, P, O>
where
    F: FeedbackRepository,
    P: ProjectRepository,
    O: OrganisationRepository,
{
    type Output = FeedbackName;
    type Error = ClientError;

    async fn handle(&self, query: NameFeedback) -> Result<FeedbackName, ClientError> {
        let found = self.feedback.find(FeedbackId::from_uuid(query.id)).await?;
        Ok(match found {
            None => FeedbackName::Unknown,
            Some(feedback) if feedback.published_at().is_none() => FeedbackName::Unpublished,
            Some(feedback) => FeedbackName::Published(feedback.by().name.clone()),
        })
    }
}
