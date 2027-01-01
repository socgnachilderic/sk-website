use chrono::{DateTime, Utc};
use client_domain::{
    Author, Board, Column, ContactRequest, Deliverable, Document, Event, EventKind, Feedback,
    Member, Message, News, Organisation, Project, Reader, RequestState, Standing, StoryAgreement,
    What,
};
use sk_kernel::Language;
use uuid::Uuid;

/// A request as the owner reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContactRequestDto {
    pub id: String,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub company: Option<String>,
    pub need: String,
    pub language: Language,
    pub received_at: DateTime<Utc>,
    /// `received`, `accepted` or `declined`.
    pub state: &'static str,
    pub decided_at: Option<DateTime<Utc>>,
    pub organisation: Option<String>,
}

impl From<&ContactRequest> for ContactRequestDto {
    fn from(request: &ContactRequest) -> Self {
        let (decided_at, organisation) = match request.state() {
            RequestState::Received => (None, None),
            RequestState::Accepted { at, organisation } => {
                (Some(at), organisation.map(|id| id.to_string()))
            }
            RequestState::Declined { at } => (Some(at), None),
        };

        Self {
            id: request.id().to_string(),
            first_name: request.person().first_name().to_owned(),
            last_name: request.person().last_name().to_owned(),
            email: request.person().email().to_owned(),
            company: request.company().map(str::to_owned),
            need: request.need().as_str().to_owned(),
            language: request.language(),
            received_at: request.received_at(),
            state: request.state().code(),
            decided_at,
            organisation,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberDto {
    pub account: Uuid,
    pub name: String,
    pub email: String,
    pub invited_at: DateTime<Utc>,
}

impl From<&Member> for MemberDto {
    fn from(member: &Member) -> Self {
        Self {
            account: member.account,
            name: member.person.full_name(),
            email: member.person.email().to_owned(),
            invited_at: member.invited_at,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrganisationDto {
    pub id: String,
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub members: Vec<MemberDto>,
}

impl From<&Organisation> for OrganisationDto {
    fn from(organisation: &Organisation) -> Self {
        Self {
            id: organisation.id().to_string(),
            name: organisation.name().to_owned(),
            created_at: organisation.created_at(),
            members: organisation.members().iter().map(MemberDto::from).collect(),
        }
    }
}

/// A space opened, and the addresses whose invitation did not leave: they
/// can be sent again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcceptedDto {
    pub organisation: String,
    pub name: String,
    pub undelivered: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeliverableDto {
    pub title: String,
    pub link: Option<String>,
}

impl From<&Deliverable> for DeliverableDto {
    fn from(deliverable: &Deliverable) -> Self {
        Self {
            title: deliverable.title().to_owned(),
            link: deliverable.link().map(str::to_owned),
        }
    }
}

/// A phase of the line, and what it has come to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhaseDto {
    pub phase: &'static str,
    /// `ahead`, `current`, `interrupted` or `approved`.
    pub standing: &'static str,
    pub approved_at: Option<DateTime<Utc>>,
}

/// A line of the project's history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventDto {
    pub at: DateTime<Utc>,
    /// The client's name; `None` for the owner.
    pub client: Option<String>,
    /// `opened`, `started`, `submitted`…, [`EventDto::MESSAGE`] or
    /// [`EventDto::DOCUMENT`].
    pub kind: &'static str,
    /// How many messages the line stands for, or which version of the
    /// document it is; 1 for a decision.
    pub count: usize,
    /// The phase it is about, when it is about one.
    pub phase: Option<&'static str>,
    pub deliverables: Vec<DeliverableDto>,
    pub note: Option<String>,
}

impl EventDto {
    pub const MESSAGE: &'static str = "message";

    pub const DOCUMENT: &'static str = "document";

    /// The line of something exchanged; decisions have their own.
    pub(crate) fn exchanged(news: &News) -> Option<Self> {
        let (kind, count, note) = match &news.what {
            What::Said(_) => (Self::MESSAGE, 1, None),
            What::Deposited { name, version } => (Self::DOCUMENT, *version, Some(name.clone())),
            What::GaveFeedback => ("feedback", 1, None),
            What::StoryAsked => ("story_asked", 1, None),
            What::StoryAgreed => ("story_agreed", 1, None),
            What::StoryDeclined => ("story_declined", 1, None),
            _ => return None,
        };

        Some(Self {
            at: news.at,
            client: client_name(&news.by),
            kind,
            count,
            phase: None,
            deliverables: Vec::new(),
            note,
        })
    }
}

/// The name of the client's person; `None` for the owner.
fn client_name(author: &Author) -> Option<String> {
    match author {
        Author::Owner => None,
        Author::Client { name, .. } => Some(name.clone()),
    }
}

/// A message, as one of the people of the project reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageDto {
    pub id: String,
    pub at: DateTime<Utc>,
    /// The client's name; `None` for the owner.
    pub client: Option<String>,
    /// Whether the reader wrote it.
    pub mine: bool,
    pub text: String,
}

impl MessageDto {
    pub(crate) fn of(message: &Message, reader: Reader) -> Self {
        Self {
            id: message.id().to_string(),
            at: message.at(),
            client: client_name(message.by()),
            mine: reader.is(message.by()),
            text: message.text().to_owned(),
        }
    }
}

/// A document of a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentDto {
    pub id: String,
    pub name: String,
    /// The oldest first.
    pub versions: Vec<VersionDto>,
}

/// A document as it was handed over once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionDto {
    pub at: DateTime<Utc>,
    /// The client's name; `None` for the owner.
    pub client: Option<String>,
    /// `pdf`, `docx`…
    pub format: &'static str,
    /// In bytes.
    pub size: usize,
}

impl DocumentDto {
    pub(crate) fn of(document: &Document) -> Self {
        Self {
            id: document.id().to_string(),
            name: document.name().to_owned(),
            versions: document
                .versions()
                .iter()
                .map(|version| VersionDto {
                    at: version.at,
                    client: client_name(&version.by),
                    format: version.format.extension(),
                    size: version.size,
                })
                .collect(),
        }
    }
}

/// A page of a project's thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadDto {
    /// The oldest first.
    pub messages: Vec<MessageDto>,
    /// Whether there are older ones.
    pub more: bool,
    /// Up to when the reader had read it.
    pub read_until: Option<DateTime<Utc>>,
}

/// A project as the owner and its organisation read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectDto {
    pub id: String,
    pub organisation: String,
    pub organisation_name: String,
    pub name: String,
    pub summary: Option<String>,
    /// `between`, `working`, `submitted`, `stopped`, `reviewing` or
    /// `finished`.
    pub stage: &'static str,
    pub phase: Option<&'static str>,
    /// The phase that would naturally begin now.
    pub suggested: &'static str,
    /// What was last handed over for the phase under way.
    pub deliverables: Vec<DeliverableDto>,
    pub phases: Vec<PhaseDto>,
    /// The oldest first.
    pub history: Vec<EventDto>,
    pub removable: bool,
}

impl ProjectDto {
    pub(crate) fn of(project: &Project, organisation: &Organisation) -> Self {
        let mut phase = None;
        let history = project
            .history()
            .iter()
            .map(|event| {
                if let EventKind::Started(started) = event.kind {
                    phase = Some(started.code());
                }

                told(event, phase)
            })
            .collect();
        Self {
            id: project.id().to_string(),
            organisation: organisation.id().to_string(),
            organisation_name: organisation.name().to_owned(),
            name: project.name().to_owned(),
            summary: project.summary().map(str::to_owned),
            stage: project.stage().code(),
            phase: project.stage().phase().map(client_domain::Phase::code),
            suggested: project.suggested().code(),
            deliverables: project
                .deliverables()
                .iter()
                .map(DeliverableDto::from)
                .collect(),
            phases: project
                .phases()
                .into_iter()
                .map(|(phase, standing)| PhaseDto {
                    phase: phase.code(),
                    standing: match standing {
                        Standing::Ahead => "ahead",
                        Standing::Current => "current",
                        Standing::Interrupted => "interrupted",
                        Standing::Approved(_) => "approved",
                    },
                    approved_at: match standing {
                        Standing::Approved(at) => Some(at),
                        _ => None,
                    },
                })
                .collect(),
            history,
            removable: project.check_removable().is_ok(),
        }
    }
}

/// `event`, during `phase`: only what is about a phase names it.
fn told(event: &Event, phase: Option<&'static str>) -> EventDto {
    let (deliverables, note) = match &event.kind {
        EventKind::Submitted(deliverables) => (
            deliverables.iter().map(DeliverableDto::from).collect(),
            None,
        ),
        EventKind::ChangesAsked(note) | EventKind::Reviewed(note) => {
            (Vec::new(), Some(note.as_str().to_owned()))
        }
        EventKind::Stopped(note) => (
            Vec::new(),
            note.as_ref().map(|note| note.as_str().to_owned()),
        ),
        EventKind::Renamed(name) => (Vec::new(), name.clone()),
        _ => (Vec::new(), None),
    };

    EventDto {
        at: event.at,
        client: client_name(&event.by),
        kind: event.kind.code(),
        count: 1,
        phase: match event.kind {
            EventKind::Started(_)
            | EventKind::Submitted(_)
            | EventKind::ChangesAsked(_)
            | EventKind::Approved => phase,
            _ => None,
        },
        deliverables,
        note,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskDto {
    pub id: String,
    pub title: String,
    pub note: Option<String>,
}

/// A project's board, for the owner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardDto {
    /// The organisation and the project, as the journal names them.
    pub project: String,
    /// How many times it was changed.
    pub revision: i32,
    /// The tasks in order, in the order of [`Column::ALL`].
    pub columns: [Vec<TaskDto>; 4],
}

impl BoardDto {
    pub(crate) fn of(board: &Board, project: String) -> Self {
        Self {
            project,
            revision: board.revision(),
            columns: Column::ALL.map(|column| {
                board
                    .tasks(column)
                    .iter()
                    .map(|task| TaskDto {
                        id: task.id().to_string(),
                        title: task.title().to_owned(),
                        note: task.note().map(str::to_owned),
                    })
                    .collect()
            }),
        }
    }
}

/// What a client said about the collaboration, for them and the owner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedbackDto {
    pub id: String,
    pub name: String,
    pub text: String,
    pub language: Language,
    pub written_at: DateTime<Utc>,
    /// When its author agreed to it being published.
    pub agreed_at: Option<DateTime<Utc>>,
    /// The organisation they let appear beside their name.
    pub organisation: Option<String>,
    pub published_at: Option<DateTime<Utc>>,
}

impl From<&Feedback> for FeedbackDto {
    fn from(feedback: &Feedback) -> Self {
        let agreement = feedback.agreement();
        Self {
            id: feedback.id().to_string(),
            name: feedback.by().name.clone(),
            text: feedback.text().to_owned(),
            language: feedback.language(),
            written_at: feedback.written_at(),
            agreed_at: agreement.map(|agreement| agreement.at),
            organisation: agreement.and_then(|agreement| agreement.organisation.clone()),
            published_at: feedback.published_at(),
        }
    }
}

/// Whether the project may be told as a case study.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoryDto {
    pub asked_at: DateTime<Utc>,
    /// `None` until the client answers.
    pub agreed: Option<bool>,
    pub answered_at: Option<DateTime<Utc>>,
    /// Who answered.
    pub client: Option<String>,
    pub kept_private: Vec<String>,
}

impl From<&StoryAgreement> for StoryDto {
    fn from(story: &StoryAgreement) -> Self {
        let answer = story.answered();
        Self {
            asked_at: story.asked_at(),
            agreed: answer.map(|_| story.standing().is_some()),
            answered_at: answer.map(|answer| answer.at),
            client: answer.and_then(|answer| match &answer.by {
                Author::Owner => None,
                Author::Client { name, .. } => Some(name.clone()),
            }),
            kept_private: story
                .standing()
                .map(|kept| kept.words().to_vec())
                .unwrap_or_default(),
        }
    }
}

/// What was said about a project: everything for the owner, only their own
/// for a member.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedbackDeskDto {
    pub feedback: Vec<FeedbackDto>,
    pub story: Option<StoryDto>,
}

/// A feedback its author agreed to and the owner published.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestimonialDto {
    pub id: Uuid,
    pub name: String,
    pub organisation: Option<String>,
    pub text: String,
    pub language: Language,
    pub published_at: DateTime<Utc>,
}

impl TestimonialDto {
    /// `None` unless it is published.
    pub(crate) fn of(feedback: &Feedback) -> Option<Self> {
        Some(Self {
            id: feedback.id().as_uuid(),
            name: feedback.by().name.clone(),
            organisation: feedback.agreement()?.organisation.clone(),
            text: feedback.text().to_owned(),
            language: feedback.language(),
            published_at: feedback.published_at()?,
        })
    }
}
