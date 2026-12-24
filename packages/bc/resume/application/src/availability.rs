use std::sync::Arc;

use chrono::{DateTime, Utc};
use resume_domain::{Availability, AvailabilityKind, AvailabilityRepository, AvailabilityStatus};
use sk_kernel::{Actor, CommandHandler, Grant, QueryHandler};

use crate::ResumeError;

/// An availability as shown to visitors: codes and a date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvailabilityDto {
    /// `position` or `mission`.
    pub kind: &'static str,
    /// `available`, `listening` or `unavailable`.
    pub status: &'static str,
    pub updated_at: DateTime<Utc>,
}

impl From<&Availability> for AvailabilityDto {
    fn from(availability: &Availability) -> Self {
        Self {
            kind: availability.kind.code(),
            status: availability.status.code(),
            updated_at: availability.updated_at,
        }
    }
}

/// Reads the owner's availability, for every visitor.
#[derive(Debug, Clone, Copy, Default)]
pub struct GetAvailabilities;

#[derive(Debug)]
pub struct GetAvailabilitiesHandler<R> {
    availabilities: Arc<R>,
}

impl<R> GetAvailabilitiesHandler<R> {
    pub fn new(availabilities: Arc<R>) -> Self {
        Self { availabilities }
    }
}

impl<R: AvailabilityRepository> QueryHandler<GetAvailabilities> for GetAvailabilitiesHandler<R> {
    type Output = Vec<AvailabilityDto>;
    type Error = ResumeError;

    async fn handle(&self, _query: GetAvailabilities) -> Result<Vec<AvailabilityDto>, ResumeError> {
        let mut availabilities = self.availabilities.all().await?;
        availabilities.sort_by_key(|availability| availability.kind);
        Ok(availabilities.iter().map(AvailabilityDto::from).collect())
    }
}

/// The owner states their availability for one kind of work.
#[derive(Debug, Clone)]
pub struct StateAvailability {
    pub actor: Actor,
    /// A code of [`AvailabilityKind`].
    pub kind: String,
    /// A code of [`AvailabilityStatus`].
    pub status: String,
}

#[derive(Debug)]
pub struct StateAvailabilityHandler<R> {
    availabilities: Arc<R>,
}

impl<R> StateAvailabilityHandler<R> {
    pub fn new(availabilities: Arc<R>) -> Self {
        Self { availabilities }
    }
}

impl<R: AvailabilityRepository> CommandHandler<StateAvailability> for StateAvailabilityHandler<R> {
    type Output = AvailabilityDto;
    type Error = ResumeError;

    async fn handle(&self, command: StateAvailability) -> Result<AvailabilityDto, ResumeError> {
        command.actor.require(Grant::Owner)?;
        let availability = Availability::state(
            command.kind.parse::<AvailabilityKind>()?,
            command.status.parse::<AvailabilityStatus>()?,
            Utc::now(),
        );
        self.availabilities.save(&availability).await?;
        Ok(AvailabilityDto::from(&availability))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::InMemoryAvailabilityRepository;

    fn owner() -> Actor {
        Actor::Account {
            id: uuid::Uuid::new_v4(),
            grants: vec![Grant::Owner],
        }
    }

    fn state(actor: Actor, kind: &str, status: &str) -> StateAvailability {
        StateAvailability {
            actor,
            kind: kind.to_owned(),
            status: status.to_owned(),
        }
    }

    #[tokio::test]
    async fn the_owner_states_and_visitors_read() {
        let repository = Arc::new(InMemoryAvailabilityRepository::default());
        let set = StateAvailabilityHandler::new(repository.clone());
        set.handle(state(owner(), "mission", "listening"))
            .await
            .expect("stated");
        set.handle(state(owner(), "position", "available"))
            .await
            .expect("stated");
        set.handle(state(owner(), "mission", "unavailable"))
            .await
            .expect("restated");

        let read = GetAvailabilitiesHandler::new(repository)
            .handle(GetAvailabilities)
            .await
            .expect("read");

        let summary: Vec<_> = read.iter().map(|a| (a.kind, a.status)).collect();
        assert_eq!(
            summary,
            [("position", "available"), ("mission", "unavailable")]
        );
    }

    #[tokio::test]
    async fn only_the_owner_states_availability() {
        let repository = Arc::new(InMemoryAvailabilityRepository::default());
        let set = StateAvailabilityHandler::new(repository.clone());
        let member = Actor::Account {
            id: uuid::Uuid::new_v4(),
            grants: vec![],
        };

        for actor in [Actor::Visitor, member] {
            let result = set.handle(state(actor, "position", "available")).await;
            assert!(matches!(result, Err(ResumeError::AccessDenied(_))));
        }

        assert_eq!(repository.all().await.expect("read").len(), 0);
    }

    #[tokio::test]
    async fn unknown_codes_are_refused() {
        let set =
            StateAvailabilityHandler::new(Arc::new(InMemoryAvailabilityRepository::default()));

        let result = set.handle(state(owner(), "internship", "available")).await;

        assert!(matches!(result, Err(ResumeError::Invalid(_))));
    }
}
