use std::future::Future;

use sk_kernel::{RepositoryError, Slug};

use crate::{
    Availability, CatalogueItem, DownloadEvent, OwnerProfile, Presentation, PresentationId,
    PresentationSnapshot, ReadingEvent, SkillGroup, SnapshotId, SpotReading, ViewEvent,
};

/// Persistence port for the owner's [`Availability`].
pub trait AvailabilityRepository: Send + Sync {
    /// Every availability stated so far, in the order of their kinds.
    fn all(&self) -> impl Future<Output = Result<Vec<Availability>, RepositoryError>> + Send;

    /// Replaces the availability of its kind.
    fn save(
        &self,
        availability: &Availability,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}

/// Persistence port for the owner's profile and catalogue.
pub trait CatalogueRepository: Send + Sync {
    /// The profile, once imported.
    fn profile(&self)
    -> impl Future<Output = Result<Option<OwnerProfile>, RepositoryError>> + Send;

    /// Replaces the profile.
    fn save_profile(
        &self,
        profile: &OwnerProfile,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// The skill groups, in their order.
    fn skill_groups(&self)
    -> impl Future<Output = Result<Vec<SkillGroup>, RepositoryError>> + Send;

    /// Creates or replaces a group, by slug, at `position` among the groups.
    fn save_skill_group(
        &self,
        group: &SkillGroup,
        position: u16,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Every item, in the order given when saved.
    fn items(&self) -> impl Future<Output = Result<Vec<CatalogueItem>, RepositoryError>> + Send;

    /// Creates or replaces an item, by slug, at `position` among the items.
    /// Its group must exist.
    fn save_item(
        &self,
        item: &CatalogueItem,
        position: u16,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn delete_item(&self, slug: &Slug) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Removes a group no skill is in.
    fn delete_skill_group(
        &self,
        slug: &Slug,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Puts the items in the order of `slugs`, which names them all.
    fn order_items(
        &self,
        slugs: &[Slug],
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Puts the skill groups in the order of `slugs`, which names them all.
    fn order_skill_groups(
        &self,
        slugs: &[Slug],
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}

/// Persistence port for the presentations the owner prepares.
pub trait PresentationRepository: Send + Sync {
    /// Every presentation, the latest changed first.
    fn all(&self) -> impl Future<Output = Result<Vec<Presentation>, RepositoryError>> + Send;

    fn find(
        &self,
        id: PresentationId,
    ) -> impl Future<Output = Result<Option<Presentation>, RepositoryError>> + Send;

    /// Creates or replaces a presentation, its selections in their order.
    fn save(
        &self,
        presentation: &Presentation,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Removes a presentation; what was sent from it stays.
    fn delete(
        &self,
        id: PresentationId,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}

/// Persistence port for the presentations as they were sent, and the views
/// and downloads of them: all are only ever added.
pub trait SnapshotRepository: Send + Sync {
    fn add(
        &self,
        snapshot: &PresentationSnapshot,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn find(
        &self,
        id: SnapshotId,
    ) -> impl Future<Output = Result<Option<PresentationSnapshot>, RepositoryError>> + Send;

    /// What was sent from a presentation, the latest first.
    fn of_presentation(
        &self,
        presentation: PresentationId,
    ) -> impl Future<Output = Result<Vec<PresentationSnapshot>, RepositoryError>> + Send;

    fn record_view(
        &self,
        view: ViewEvent,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Every visit of what was sent at `snapshot`, the latest first.
    fn views(
        &self,
        snapshot: SnapshotId,
    ) -> impl Future<Output = Result<Vec<ViewEvent>, RepositoryError>> + Send;

    fn record_download(
        &self,
        download: DownloadEvent,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Every download of what was sent at `snapshot`, the latest first.
    fn downloads(
        &self,
        snapshot: SnapshotId,
    ) -> impl Future<Output = Result<Vec<DownloadEvent>, RepositoryError>> + Send;

    /// Adds some reading to the reader's totals for the spot.
    fn record_reading(
        &self,
        reading: ReadingEvent,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// What each reader did at each spot of `snapshot`.
    fn readings(
        &self,
        snapshot: SnapshotId,
    ) -> impl Future<Output = Result<Vec<SpotReading>, RepositoryError>> + Send;
}
