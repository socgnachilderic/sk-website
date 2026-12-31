//! A project done for an organisation, followed phase by phase.
//!
//! A project is its history: every decision adds a dated line to it, and
//! where the project stands is read from those lines. The history can then
//! never say something else than the project's state.

mod event;
mod phase;

use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use uuid::Uuid;

pub use event::{Author, Deliverable, Event, EventKind, Note};
pub use phase::{Phase, UnknownPhase};

use crate::error::{line, words};
use crate::{OrganisationId, ValidationError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProjectId(Uuid);

impl ProjectId {
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl fmt::Display for ProjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for ProjectId {
    type Err = uuid::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value.parse().map(Self)
    }
}

/// Where a project stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// No phase is under way: one was just approved, the next is to begin.
    Between,
    /// A phase is under way.
    Working(Phase),
    /// Its deliverables wait for the client.
    Submitted(Phase),
    /// The collaboration has stopped.
    Stopped,
    /// It resumes: what was done meanwhile is being reviewed.
    Reviewing,
    /// The closure was approved.
    Finished,
}

impl Stage {
    pub fn code(self) -> &'static str {
        match self {
            Self::Between => "between",
            Self::Working(_) => "working",
            Self::Submitted(_) => "submitted",
            Self::Stopped => "stopped",
            Self::Reviewing => "reviewing",
            Self::Finished => "finished",
        }
    }

    pub fn phase(self) -> Option<Phase> {
        match self {
            Self::Working(phase) | Self::Submitted(phase) => Some(phase),
            _ => None,
        }
    }

    /// Where `kind` leads from here.
    fn after(self, kind: &EventKind) -> Result<Self, ValidationError> {
        let next = match (self, kind) {
            // Told otherwise, a project stays where it stands.
            (stage, EventKind::Renamed(_)) => stage,
            (Self::Between, EventKind::Started(phase)) => Self::Working(*phase),
            // Deliverables may be handed over again until the client answers.
            (Self::Working(phase) | Self::Submitted(phase), EventKind::Submitted(_)) => {
                Self::Submitted(phase)
            }
            (Self::Submitted(phase), EventKind::ChangesAsked(_)) => Self::Working(phase),
            (Self::Submitted(Phase::Closure), EventKind::Approved) => Self::Finished,
            (Self::Submitted(_), EventKind::Approved)
            | (Self::Reviewing, EventKind::Reviewed(_)) => Self::Between,
            (
                Self::Between | Self::Working(_) | Self::Submitted(_) | Self::Reviewing,
                EventKind::Stopped(_),
            ) => Self::Stopped,
            (Self::Stopped, EventKind::Resumed) => Self::Reviewing,
            _ => {
                return Err(ValidationError::OutOfOrder {
                    event: kind.code(),
                    stage: self.code(),
                });
            }
        };

        Ok(next)
    }
}

/// What a phase has come to, for the line of phases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// Not begun.
    Ahead,
    Current,
    /// Left when the collaboration stopped, before the client approved it.
    Interrupted,
    Approved(DateTime<Utc>),
}

/// A project, and all that happened to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    id: ProjectId,
    organisation: OrganisationId,
    name: String,
    summary: Option<String>,
    history: Vec<Event>,
    stage: Stage,
}

impl Project {
    pub const LONGEST_NAME: usize = 120;
    pub const LONGEST_SUMMARY: usize = 1000;
    pub const MOST_DELIVERABLES: usize = 20;

    /// Opens a project at its first phase.
    ///
    /// # Errors
    ///
    /// [`ValidationError`] when the name is blank, or a text too long.
    pub fn open(
        organisation: OrganisationId,
        name: &str,
        summary: Option<&str>,
        first: Phase,
        now: DateTime<Utc>,
    ) -> Result<Self, ValidationError> {
        let event = |kind| Event {
            at: now,
            by: Author::Owner,
            kind,
        };
        Self::restore(
            ProjectId::generate(),
            organisation,
            name,
            summary,
            vec![event(EventKind::Opened), event(EventKind::Started(first))],
        )
    }

    /// A project as stored: its history is played again.
    ///
    /// # Errors
    ///
    /// [`ValidationError`] when a text breaks a rule, or when the history
    /// does not hold together.
    pub fn restore(
        id: ProjectId,
        organisation: OrganisationId,
        name: &str,
        summary: Option<&str>,
        history: Vec<Event>,
    ) -> Result<Self, ValidationError> {
        let stage = match history.split_first() {
            Some((first, rest)) if first.kind == EventKind::Opened => rest
                .iter()
                .try_fold(Stage::Between, |stage, event| stage.after(&event.kind))?,
            _ => return Err(ValidationError::NoOpening),
        };

        let (name, summary) = told(name, summary)?;
        Ok(Self {
            id,
            organisation,
            name,
            summary,
            history,
            stage,
        })
    }

    /// Tells the project otherwise.
    ///
    /// # Errors
    ///
    /// [`ValidationError`] when the name is blank, or a text too long.
    pub fn rename(
        &mut self,
        name: &str,
        summary: Option<&str>,
        now: DateTime<Utc>,
    ) -> Result<(), ValidationError> {
        let (name, summary) = told(name, summary)?;

        if name == self.name && summary == self.summary {
            return Ok(());
        }

        let renamed = (name != self.name).then(|| name.clone());
        (self.name, self.summary) = (name, summary);
        self.record(Author::Owner, EventKind::Renamed(renamed), now)
    }

    /// Begins a phase, once the one before is closed.
    ///
    /// # Errors
    ///
    /// [`ValidationError::OutOfOrder`] while a phase is under way, or when
    /// the collaboration has stopped.
    pub fn start(&mut self, phase: Phase, now: DateTime<Utc>) -> Result<(), ValidationError> {
        self.record(Author::Owner, EventKind::Started(phase), now)
    }

    /// Hands the deliverables of the phase over to the client.
    ///
    /// # Errors
    ///
    /// [`ValidationError`] without deliverables or with too many, and when
    /// no phase is under way.
    pub fn submit(
        &mut self,
        deliverables: Vec<Deliverable>,
        now: DateTime<Utc>,
    ) -> Result<(), ValidationError> {
        if deliverables.is_empty() {
            return Err(ValidationError::Empty {
                field: "deliverables",
            });
        }

        if deliverables.len() > Self::MOST_DELIVERABLES {
            return Err(ValidationError::TooManyDeliverables {
                most: Self::MOST_DELIVERABLES,
            });
        }

        self.record(Author::Owner, EventKind::Submitted(deliverables), now)
    }

    /// The client approves the deliverables, which closes the phase: nothing
    /// else does. `seen` is how many lines of history they had read, so that
    /// nobody approves deliverables that changed under their eyes.
    ///
    /// # Errors
    ///
    /// [`ValidationError::ChangedSince`] when the project moved on, and
    /// [`ValidationError::OutOfOrder`] when nothing waits for an approval.
    pub fn approve(
        &mut self,
        by: Author,
        seen: usize,
        now: DateTime<Utc>,
    ) -> Result<(), ValidationError> {
        self.check_seen(seen)?;
        self.record(by, EventKind::Approved, now)
    }

    /// The client asks for something else; the phase goes on.
    ///
    /// # Errors
    ///
    /// As [`Project::approve`].
    pub fn ask_changes(
        &mut self,
        by: Author,
        note: Note,
        seen: usize,
        now: DateTime<Utc>,
    ) -> Result<(), ValidationError> {
        self.check_seen(seen)?;
        self.record(by, EventKind::ChangesAsked(note), now)
    }

    /// Stops the collaboration, at any phase.
    ///
    /// # Errors
    ///
    /// [`ValidationError::OutOfOrder`] when it has stopped or is finished.
    pub fn stop(
        &mut self,
        reason: Option<Note>,
        now: DateTime<Utc>,
    ) -> Result<(), ValidationError> {
        self.record(Author::Owner, EventKind::Stopped(reason), now)
    }

    /// Resumes a stopped collaboration, which begins with a review of what
    /// was done meanwhile.
    ///
    /// # Errors
    ///
    /// [`ValidationError::OutOfOrder`] when it has not stopped.
    pub fn resume(&mut self, now: DateTime<Utc>) -> Result<(), ValidationError> {
        self.record(Author::Owner, EventKind::Resumed, now)
    }

    /// Ends the review: what it found, and the phase the work goes on from.
    ///
    /// # Errors
    ///
    /// [`ValidationError::OutOfOrder`] outside a review.
    pub fn review(
        &mut self,
        findings: Note,
        phase: Phase,
        now: DateTime<Utc>,
    ) -> Result<(), ValidationError> {
        self.record(Author::Owner, EventKind::Reviewed(findings), now)?;
        self.start(phase, now)
    }

    /// Whether the project may be removed: not once the client was handed
    /// something, whose history belongs to them too.
    ///
    /// # Errors
    ///
    /// [`ValidationError::HasHistory`] when it may not.
    pub fn check_removable(&self) -> Result<(), ValidationError> {
        if self
            .history
            .iter()
            .any(|event| matches!(event.kind, EventKind::Submitted(_)))
        {
            return Err(ValidationError::HasHistory);
        }

        Ok(())
    }

    /// The phases, in order, and what each has come to. One taken again
    /// after a stop counts from its last passage.
    pub fn phases(&self) -> [(Phase, Standing); Phase::ALL.len()] {
        let mut phases = Phase::ALL.map(|phase| (phase, Standing::Ahead));
        let mut under_way = None;

        for event in &self.history {
            let standing = match event.kind {
                EventKind::Started(phase) => {
                    under_way = Some(phase);
                    Standing::Current
                }
                EventKind::Approved => Standing::Approved(event.at),
                EventKind::Stopped(_) => Standing::Interrupted,
                _ => continue,
            };

            if let Some(phase) = under_way {
                for known in &mut phases {
                    if known.0 == phase {
                        known.1 = standing;
                    }
                }
            }

            if standing != Standing::Current {
                under_way = None;
            }
        }

        phases
    }

    /// The deliverables last handed over, for the phase under way.
    pub fn deliverables(&self) -> &[Deliverable] {
        self.history
            .iter()
            .rev()
            .take_while(|event| !matches!(event.kind, EventKind::Started(_)))
            .find_map(|event| match &event.kind {
                EventKind::Submitted(deliverables) => Some(deliverables.as_slice()),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// The phase that would naturally begin now: the one after the last
    /// approved, or the one the collaboration stopped at.
    pub fn suggested(&self) -> Phase {
        let last = self
            .history
            .iter()
            .rev()
            .find_map(|event| match event.kind {
                EventKind::Started(phase) => Some(phase),
                _ => None,
            });
        let approved = self
            .history
            .iter()
            .rev()
            .find(|event| matches!(event.kind, EventKind::Started(_) | EventKind::Approved))
            .is_some_and(|event| event.kind == EventKind::Approved);

        match last {
            Some(phase) if approved => phase.next().unwrap_or(phase),
            Some(phase) => phase,
            None => Phase::Needs,
        }
    }

    fn check_seen(&self, seen: usize) -> Result<(), ValidationError> {
        if seen == self.history.len() {
            Ok(())
        } else {
            Err(ValidationError::ChangedSince)
        }
    }

    fn record(
        &mut self,
        by: Author,
        kind: EventKind,
        now: DateTime<Utc>,
    ) -> Result<(), ValidationError> {
        self.stage = self.stage.after(&kind)?;
        self.history.push(Event { at: now, by, kind });
        Ok(())
    }

    pub fn id(&self) -> ProjectId {
        self.id
    }

    pub fn organisation(&self) -> OrganisationId {
        self.organisation
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn summary(&self) -> Option<&str> {
        self.summary.as_deref()
    }

    pub fn stage(&self) -> Stage {
        self.stage
    }

    /// All that happened, the oldest first.
    pub fn history(&self) -> &[Event] {
        &self.history
    }
}

fn told(name: &str, summary: Option<&str>) -> Result<(String, Option<String>), ValidationError> {
    Ok((
        line("name", name, Project::LONGEST_NAME)?,
        summary
            .filter(|summary| !summary.trim().is_empty())
            .map(|summary| words("summary", summary, Project::LONGEST_SUMMARY))
            .transpose()?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now() -> DateTime<Utc> {
        Utc::now()
    }

    fn project(first: Phase) -> Project {
        Project::open(OrganisationId::generate(), " Stock ", None, first, now()).expect("a project")
    }

    fn deliverables() -> Vec<Deliverable> {
        vec![Deliverable::new("Specification", Some("https://example.com/doc")).expect("valid")]
    }

    fn grace() -> Author {
        Author::Client {
            account: Uuid::nil(),
            name: "Grace Hopper".to_owned(),
        }
    }

    fn approved(project: &mut Project) {
        project.submit(deliverables(), now()).expect("submitted");
        let seen = project.history().len();
        project.approve(grace(), seen, now()).expect("approved");
    }

    fn standing(project: &Project, phase: Phase) -> Standing {
        project
            .phases()
            .into_iter()
            .find(|(known, _)| *known == phase)
            .expect("every phase is there")
            .1
    }

    #[test]
    fn only_the_client_s_approval_closes_a_phase() {
        let mut project = project(Phase::Needs);
        assert_eq!(project.stage(), Stage::Working(Phase::Needs));
        assert!(project.start(Phase::Analysis, now()).is_err());

        let seen = project.history().len();
        assert!(project.approve(grace(), seen, now()).is_err());
        assert!(project.submit(Vec::new(), now()).is_err());

        approved(&mut project);
        assert_eq!(project.stage(), Stage::Between);
        assert!(matches!(
            standing(&project, Phase::Needs),
            Standing::Approved(_)
        ));
        assert_eq!(project.suggested(), Phase::Analysis);
        assert_eq!(
            project.history().last().map(|event| &event.by),
            Some(&grace())
        );
        project
            .start(Phase::Development, now())
            .expect("some are skipped");
        assert_eq!(standing(&project, Phase::Analysis), Standing::Ahead);
    }

    #[test]
    fn changes_asked_keep_the_phase_open() {
        let mut project = project(Phase::Design);
        project.submit(deliverables(), now()).expect("submitted");
        let seen = project.history().len();
        project
            .ask_changes(grace(), Note::new("The logo").expect("a note"), seen, now())
            .expect("asked");

        assert_eq!(project.stage(), Stage::Working(Phase::Design));
        assert_eq!(project.deliverables(), deliverables());
    }

    #[test]
    fn nobody_approves_what_they_have_not_seen() {
        let mut project = project(Phase::Design);
        project.submit(deliverables(), now()).expect("submitted");
        let seen = project.history().len();
        project.submit(deliverables(), now()).expect("again");

        assert_eq!(
            project.approve(grace(), seen, now()),
            Err(ValidationError::ChangedSince)
        );
    }

    #[test]
    fn a_stopped_project_resumes_with_a_review_at_any_phase() {
        let mut project = project(Phase::Development);
        project.submit(deliverables(), now()).expect("submitted");
        project.stop(None, now()).expect("stopped");
        assert_eq!(project.stage(), Stage::Stopped);
        assert_eq!(
            standing(&project, Phase::Development),
            Standing::Interrupted
        );
        assert!(project.start(Phase::Tests, now()).is_err());
        assert_eq!(project.suggested(), Phase::Development);

        project.resume(now()).expect("resumed");
        assert!(project.start(Phase::Tests, now()).is_err());
        project
            .review(
                Note::new("Someone else added a page").expect("a note"),
                Phase::Analysis,
                now(),
            )
            .expect("reviewed");
        assert_eq!(project.stage(), Stage::Working(Phase::Analysis));
        assert_eq!(project.deliverables(), []);
        assert_eq!(
            standing(&project, Phase::Development),
            Standing::Interrupted
        );
    }

    #[test]
    fn the_closure_ends_the_project() {
        let mut project = project(Phase::Closure);
        approved(&mut project);

        assert_eq!(project.stage(), Stage::Finished);
        assert!(project.stop(None, now()).is_err());
        assert!(project.start(Phase::Support, now()).is_err());
    }

    #[test]
    fn a_project_the_client_was_handed_something_for_stays() {
        let mut project = project(Phase::Needs);
        assert_eq!(project.check_removable(), Ok(()));
        project.submit(deliverables(), now()).expect("submitted");
        assert_eq!(project.check_removable(), Err(ValidationError::HasHistory));
    }

    #[test]
    fn a_history_that_does_not_hold_together_is_refused() {
        let known = project(Phase::Needs);
        let mut history = known.history().to_vec();
        history.push(Event {
            at: now(),
            by: grace(),
            kind: EventKind::Approved,
        });

        for history in [history, Vec::new()] {
            assert!(
                Project::restore(known.id(), known.organisation(), "Stock", None, history).is_err()
            );
        }
    }

    #[test]
    fn a_deliverable_links_to_the_web_only() {
        assert!(Deliverable::new("Mock-ups", Some(" ")).is_ok());
        assert!(Deliverable::new(" ", None).is_err());

        for link in ["javascript:alert(1)", "/fr", "https://a b"] {
            assert_eq!(
                Deliverable::new("Mock-ups", Some(link)),
                Err(ValidationError::InvalidLink),
                "{link}"
            );
        }
    }
}
