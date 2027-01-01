use serde::{Deserialize, Serialize};

use crate::i18n::{Locale, td_string};
use crate::shared::i18n::Moment;

/// Who did something on a project: the owner, someone of the client, or
/// someone whose account was deleted, who left no name.
pub(crate) fn signed(client: Option<&str>, locale: Locale) -> String {
    match client {
        None => td_string!(locale, client_projects.owner).to_owned(),
        Some("") => td_string!(locale, client_projects.gone).to_owned(),
        Some(name) => name.to_owned(),
    }
}

/// The phases of a project, in their usual order.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Phase {
    #[default]
    Needs,
    Analysis,
    Design,
    Development,
    Tests,
    Deployment,
    Maintenance,
    Support,
    Closure,
}

impl Phase {
    pub(crate) const ALL: [Self; 9] = [
        Self::Needs,
        Self::Analysis,
        Self::Design,
        Self::Development,
        Self::Tests,
        Self::Deployment,
        Self::Maintenance,
        Self::Support,
        Self::Closure,
    ];

    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::Needs => "needs",
            Self::Analysis => "analysis",
            Self::Design => "design",
            Self::Development => "development",
            Self::Tests => "tests",
            Self::Deployment => "deployment",
            Self::Maintenance => "maintenance",
            Self::Support => "support",
            Self::Closure => "closure",
        }
    }

    pub(crate) fn named(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|phase| phase.code() == code)
    }

    pub(crate) fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Needs => td_string!(locale, client_projects.phases.needs),
            Self::Analysis => td_string!(locale, client_projects.phases.analysis),
            Self::Design => td_string!(locale, client_projects.phases.design),
            Self::Development => td_string!(locale, client_projects.phases.development),
            Self::Tests => td_string!(locale, client_projects.phases.tests),
            Self::Deployment => td_string!(locale, client_projects.phases.deployment),
            Self::Maintenance => td_string!(locale, client_projects.phases.maintenance),
            Self::Support => td_string!(locale, client_projects.phases.support),
            Self::Closure => td_string!(locale, client_projects.phases.closure),
        }
    }
}

/// Where a project stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Stage {
    /// One phase was approved, the next has not begun.
    Between,
    Working(Phase),
    /// The deliverables of the phase wait for the client.
    Submitted(Phase),
    Stopped,
    /// The collaboration resumes: what was done meanwhile is reviewed.
    Reviewing,
    Finished,
}

impl Stage {
    pub(crate) fn told(self, locale: Locale) -> String {
        match self {
            Self::Between => td_string!(locale, client_projects.stages.between).to_owned(),
            Self::Working(phase) => td_string!(
                locale,
                client_projects.stages.working,
                phase = phase.label(locale)
            )
            .to_string(),
            Self::Submitted(phase) => td_string!(
                locale,
                client_projects.stages.submitted,
                phase = phase.label(locale)
            )
            .to_string(),
            Self::Stopped => td_string!(locale, client_projects.stages.stopped).to_owned(),
            Self::Reviewing => td_string!(locale, client_projects.stages.reviewing).to_owned(),
            Self::Finished => td_string!(locale, client_projects.stages.finished).to_owned(),
        }
    }
}

/// What a phase has come to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Standing {
    Ahead,
    Current,
    /// Left when the collaboration stopped.
    Interrupted,
    Approved(Moment),
}

/// Something handed over at the end of a phase.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct DeliverableEntry {
    pub(crate) title: String,
    /// Where it is read; blank when it has no address.
    pub(crate) link: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum EventKind {
    Opened,
    Started,
    Submitted,
    ChangesAsked,
    Approved,
    Stopped,
    Resumed,
    Reviewed,
    Renamed,
    /// Messages of a day, by one person, told as one line.
    Messages(usize),
    /// A version of a document; its name is the line's note.
    Document(usize),
    Feedback,
    StoryAsked,
    StoryAgreed,
    StoryDeclined,
}

/// A line of a project's history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct EventView {
    pub(crate) at: Moment,
    /// Who among the client's people; `None` for the owner.
    pub(crate) client: Option<String>,
    pub(crate) kind: EventKind,
    pub(crate) phase: Option<Phase>,
    pub(crate) deliverables: Vec<DeliverableEntry>,
    pub(crate) note: Option<String>,
}

/// A project, as the owner and its organisation follow it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ProjectView {
    pub(crate) id: String,
    pub(crate) organisation: String,
    pub(crate) organisation_name: String,
    pub(crate) name: String,
    pub(crate) summary: Option<String>,
    pub(crate) stage: Stage,
    /// The phase that would naturally begin now.
    pub(crate) suggested: Phase,
    /// What was last handed over for the phase under way.
    pub(crate) deliverables: Vec<DeliverableEntry>,
    pub(crate) phases: Vec<(Phase, Standing)>,
    /// The oldest first.
    pub(crate) history: Vec<EventView>,
    /// How many decisions its history held when it was read: what an answer
    /// was given to.
    pub(crate) seen: usize,
    /// The messages the reader has not read.
    pub(crate) unread: usize,
    pub(crate) removable: bool,
}

/// What the owner fills to open a project, or to tell it otherwise.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ProjectEntry {
    pub(crate) name: String,
    pub(crate) summary: String,
    pub(crate) phase: Phase,
}

/// What the owner does next on a project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum StepEntry {
    Start(Phase),
    Submit(Vec<DeliverableEntry>),
    Stop(String),
    Resume,
    Review { findings: String, phase: Phase },
}

/// What the client answers to the deliverables of a phase.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum AnswerEntry {
    Approve,
    AskChanges(String),
}

#[cfg(feature = "ssr")]
mod from_the_context {
    use client_application::{Answer, DeliverableDto, EventDto, ProjectDto, Step};

    use super::{
        AnswerEntry, DeliverableEntry, EventKind, EventView, Phase, ProjectView, Stage, Standing,
        StepEntry,
    };

    impl From<Phase> for client_domain::Phase {
        fn from(phase: Phase) -> Self {
            match phase {
                Phase::Needs => Self::Needs,
                Phase::Analysis => Self::Analysis,
                Phase::Design => Self::Design,
                Phase::Development => Self::Development,
                Phase::Tests => Self::Tests,
                Phase::Deployment => Self::Deployment,
                Phase::Maintenance => Self::Maintenance,
                Phase::Support => Self::Support,
                Phase::Closure => Self::Closure,
            }
        }
    }

    impl From<DeliverableDto> for DeliverableEntry {
        fn from(deliverable: DeliverableDto) -> Self {
            Self {
                title: deliverable.title,
                link: deliverable.link.unwrap_or_default(),
            }
        }
    }

    impl From<DeliverableEntry> for DeliverableDto {
        fn from(entry: DeliverableEntry) -> Self {
            Self {
                title: entry.title,
                link: Some(entry.link),
            }
        }
    }

    impl From<StepEntry> for Step {
        fn from(step: StepEntry) -> Self {
            match step {
                StepEntry::Start(phase) => Self::Start(phase.into()),
                StepEntry::Submit(deliverables) => {
                    Self::Submit(deliverables.into_iter().map(Into::into).collect())
                }
                StepEntry::Stop(reason) => Self::Stop(Some(reason)),
                StepEntry::Resume => Self::Resume,
                StepEntry::Review { findings, phase } => Self::Review {
                    findings,
                    phase: phase.into(),
                },
            }
        }
    }

    impl From<AnswerEntry> for Answer {
        fn from(answer: AnswerEntry) -> Self {
            match answer {
                AnswerEntry::Approve => Self::Approve,
                AnswerEntry::AskChanges(note) => Self::AskChanges(note),
            }
        }
    }

    impl From<EventDto> for EventView {
        fn from(event: EventDto) -> Self {
            Self {
                at: event.at.into(),
                client: event.client,
                kind: match event.kind {
                    "started" => EventKind::Started,
                    "submitted" => EventKind::Submitted,
                    "changes_asked" => EventKind::ChangesAsked,
                    "approved" => EventKind::Approved,
                    "stopped" => EventKind::Stopped,
                    "resumed" => EventKind::Resumed,
                    "reviewed" => EventKind::Reviewed,
                    "renamed" => EventKind::Renamed,
                    "feedback" => EventKind::Feedback,
                    "story_asked" => EventKind::StoryAsked,
                    "story_agreed" => EventKind::StoryAgreed,
                    "story_declined" => EventKind::StoryDeclined,
                    EventDto::MESSAGE => EventKind::Messages(event.count),
                    EventDto::DOCUMENT => EventKind::Document(event.count),
                    _ => EventKind::Opened,
                },
                phase: event.phase.and_then(Phase::named),
                deliverables: event.deliverables.into_iter().map(Into::into).collect(),
                note: event.note,
            }
        }
    }

    impl From<ProjectDto> for ProjectView {
        fn from(project: ProjectDto) -> Self {
            let phase = project.phase.and_then(Phase::named).unwrap_or_default();
            Self {
                id: project.id,
                organisation: project.organisation,
                organisation_name: project.organisation_name,
                name: project.name,
                summary: project.summary,
                stage: match project.stage {
                    "working" => Stage::Working(phase),
                    "submitted" => Stage::Submitted(phase),
                    "stopped" => Stage::Stopped,
                    "reviewing" => Stage::Reviewing,
                    "finished" => Stage::Finished,
                    _ => Stage::Between,
                },
                suggested: Phase::named(project.suggested).unwrap_or_default(),
                deliverables: project.deliverables.into_iter().map(Into::into).collect(),
                phases: project
                    .phases
                    .into_iter()
                    .filter_map(|known| {
                        let standing = match (known.standing, known.approved_at) {
                            (_, Some(at)) => Standing::Approved(at.into()),
                            ("current", None) => Standing::Current,
                            ("interrupted", None) => Standing::Interrupted,
                            _ => Standing::Ahead,
                        };

                        Some((Phase::named(known.phase)?, standing))
                    })
                    .collect(),
                seen: project.history.len(),
                unread: 0,
                history: project.history.into_iter().map(Into::into).collect(),
                removable: project.removable,
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn the_pages_and_the_domain_name_the_same_phases() {
            for (shown, known) in Phase::ALL.into_iter().zip(client_domain::Phase::ALL) {
                assert_eq!(client_domain::Phase::from(shown), known);
                assert_eq!(Phase::named(known.code()), Some(shown));
            }
        }
    }
}
