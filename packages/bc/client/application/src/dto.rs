use chrono::{DateTime, Utc};
use client_domain::{
    Author, Board, Column, ContactRequest, Deliverable, Event, EventKind, Member, Organisation,
    Project, RequestState, Standing,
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
    /// `opened`, `started`, `submitted`…
    pub kind: &'static str,
    /// The phase it is about, when it is about one.
    pub phase: Option<&'static str>,
    pub deliverables: Vec<DeliverableDto>,
    pub note: Option<String>,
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
        _ => (Vec::new(), None),
    };

    EventDto {
        at: event.at,
        client: match &event.by {
            Author::Owner => None,
            Author::Client { name, .. } => Some(name.clone()),
        },
        kind: event.kind.code(),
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
