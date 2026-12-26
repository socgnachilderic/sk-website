//! Test doubles shared by the use case tests.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "the repository port is asynchronous; the in-memory double has nothing to await"
)]

use std::sync::Mutex;

use resume_domain::{
    Availability, AvailabilityRepository, CatalogueItem, CatalogueRepository, DownloadEvent,
    OwnerProfile, Presentation, PresentationId, PresentationRepository, PresentationSnapshot,
    ReadingEvent, SkillGroup, SnapshotId, SnapshotRepository, SpotReading, ViewEvent,
};
use sk_kernel::{Language, RepositoryError, Slug};

use crate::presentation::{ProjectCard, ProjectDirectory};
use crate::sent::{
    PresentationTypesetter, ReaderAccess, ReaderAccessCheck, SentPresentationDto, TypesetError,
};

#[derive(Debug, Default)]
pub(crate) struct InMemoryAvailabilityRepository {
    availabilities: Mutex<Vec<Availability>>,
}

impl InMemoryAvailabilityRepository {
    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<Availability>> {
        // A poisoned lock only means another test thread panicked.
        self.availabilities
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl AvailabilityRepository for InMemoryAvailabilityRepository {
    async fn all(&self) -> Result<Vec<Availability>, RepositoryError> {
        Ok(self.lock().clone())
    }

    async fn save(&self, availability: &Availability) -> Result<(), RepositoryError> {
        let mut availabilities = self.lock();
        availabilities.retain(|stored| stored.kind != availability.kind);
        availabilities.push(availability.clone());
        Ok(())
    }
}

#[derive(Debug, Default)]
struct Catalogue {
    profile: Option<OwnerProfile>,
    groups: Vec<(u16, SkillGroup)>,
    items: Vec<(u16, CatalogueItem)>,
}

/// The catalogue, in memory: groups and items kept in their positions.
#[derive(Debug, Default)]
pub(crate) struct InMemoryCatalogue {
    catalogue: Mutex<Catalogue>,
}

impl InMemoryCatalogue {
    fn lock(&self) -> std::sync::MutexGuard<'_, Catalogue> {
        self.catalogue
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl CatalogueRepository for InMemoryCatalogue {
    async fn profile(&self) -> Result<Option<OwnerProfile>, RepositoryError> {
        Ok(self.lock().profile.clone())
    }

    async fn save_profile(&self, profile: &OwnerProfile) -> Result<(), RepositoryError> {
        self.lock().profile = Some(profile.clone());
        Ok(())
    }

    async fn skill_groups(&self) -> Result<Vec<SkillGroup>, RepositoryError> {
        let mut groups = self.lock().groups.clone();
        groups.sort_by_key(|(position, _)| *position);
        Ok(groups.into_iter().map(|(_, group)| group).collect())
    }

    async fn save_skill_group(
        &self,
        group: &SkillGroup,
        position: u16,
    ) -> Result<(), RepositoryError> {
        let mut catalogue = self.lock();
        catalogue
            .groups
            .retain(|(_, stored)| stored.slug() != group.slug());
        catalogue.groups.push((position, group.clone()));
        Ok(())
    }

    async fn items(&self) -> Result<Vec<CatalogueItem>, RepositoryError> {
        let mut items = self.lock().items.clone();
        items.sort_by_key(|(position, _)| *position);
        Ok(items.into_iter().map(|(_, item)| item).collect())
    }

    async fn save_item(&self, item: &CatalogueItem, position: u16) -> Result<(), RepositoryError> {
        let mut catalogue = self.lock();

        if let Some(group) = &item.facts().group
            && !catalogue
                .groups
                .iter()
                .any(|(_, stored)| stored.slug() == group)
        {
            return Err(RepositoryError::CorruptedRecord(format!(
                "no group {group}"
            )));
        }

        catalogue
            .items
            .retain(|(_, stored)| stored.slug() != item.slug());
        catalogue.items.push((position, item.clone()));
        Ok(())
    }

    async fn delete_item(&self, slug: &Slug) -> Result<(), RepositoryError> {
        self.lock().items.retain(|(_, item)| item.slug() != slug);
        Ok(())
    }

    async fn delete_skill_group(&self, slug: &Slug) -> Result<(), RepositoryError> {
        self.lock().groups.retain(|(_, group)| group.slug() != slug);
        Ok(())
    }

    async fn order_items(&self, slugs: &[Slug]) -> Result<(), RepositoryError> {
        for (position, item) in &mut self.lock().items {
            *position = place(slugs, item.slug());
        }

        Ok(())
    }

    async fn order_skill_groups(&self, slugs: &[Slug]) -> Result<(), RepositoryError> {
        for (position, group) in &mut self.lock().groups {
            *position = place(slugs, group.slug());
        }

        Ok(())
    }
}

fn place(slugs: &[Slug], slug: &Slug) -> u16 {
    slugs
        .iter()
        .position(|named| named == slug)
        .and_then(|place| u16::try_from(place).ok())
        .unwrap_or(u16::MAX)
}

/// The presentations, in memory, the latest saved first.
#[derive(Debug, Default)]
pub(crate) struct InMemoryPresentations {
    presentations: Mutex<Vec<Presentation>>,
}

impl InMemoryPresentations {
    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<Presentation>> {
        self.presentations
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl PresentationRepository for InMemoryPresentations {
    async fn all(&self) -> Result<Vec<Presentation>, RepositoryError> {
        Ok(self.lock().clone())
    }

    async fn find(&self, id: PresentationId) -> Result<Option<Presentation>, RepositoryError> {
        Ok(self.lock().iter().find(|stored| stored.id() == id).cloned())
    }

    async fn save(&self, presentation: &Presentation) -> Result<(), RepositoryError> {
        let mut presentations = self.lock();
        presentations.retain(|stored| stored.id() != presentation.id());
        presentations.insert(0, presentation.clone());
        Ok(())
    }

    async fn delete(&self, id: PresentationId) -> Result<(), RepositoryError> {
        self.lock().retain(|stored| stored.id() != id);
        Ok(())
    }
}

/// Published projects named by their slugs, whatever the language.
#[derive(Debug, Default)]
pub(crate) struct FixedProjects(pub(crate) Vec<&'static str>);

impl ProjectDirectory for FixedProjects {
    async fn published(&self, _language: Language) -> Result<Vec<ProjectCard>, RepositoryError> {
        Ok(self
            .0
            .iter()
            .map(|&slug| ProjectCard {
                slug: slug.to_owned(),
                title: slug.to_uppercase(),
                tagline: format!("About {slug}"),
                started: "2024-01".to_owned(),
                technologies: vec!["rust".to_owned()],
            })
            .collect())
    }
}

/// Sent presentations and their views, in memory.
#[derive(Debug, Default)]
pub(crate) struct InMemorySnapshots {
    snapshots: Mutex<Vec<PresentationSnapshot>>,
    pub(crate) views: Mutex<Vec<ViewEvent>>,
    pub(crate) downloads: Mutex<Vec<DownloadEvent>>,
    pub(crate) readings: Mutex<Vec<ReadingEvent>>,
}

impl InMemorySnapshots {
    pub(crate) fn view_count(&self) -> usize {
        self.views
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .len()
    }
}

impl SnapshotRepository for InMemorySnapshots {
    async fn add(&self, snapshot: &PresentationSnapshot) -> Result<(), RepositoryError> {
        self.snapshots
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(snapshot.clone());
        Ok(())
    }

    async fn find(&self, id: SnapshotId) -> Result<Option<PresentationSnapshot>, RepositoryError> {
        Ok(self
            .snapshots
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .find(|snapshot| snapshot.id == id)
            .cloned())
    }

    async fn of_presentation(
        &self,
        presentation: PresentationId,
    ) -> Result<Vec<PresentationSnapshot>, RepositoryError> {
        Ok(self
            .snapshots
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .rev()
            .filter(|snapshot| snapshot.presentation == Some(presentation))
            .cloned()
            .collect())
    }

    async fn record_view(&self, view: ViewEvent) -> Result<(), RepositoryError> {
        self.views
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(view);
        Ok(())
    }

    async fn record_download(&self, download: DownloadEvent) -> Result<(), RepositoryError> {
        self.downloads
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(download);
        Ok(())
    }

    async fn downloads(&self, snapshot: SnapshotId) -> Result<Vec<DownloadEvent>, RepositoryError> {
        Ok(self
            .downloads
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .rev()
            .filter(|download| download.snapshot == snapshot)
            .copied()
            .collect())
    }

    async fn record_reading(&self, reading: ReadingEvent) -> Result<(), RepositoryError> {
        self.readings
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(reading);
        Ok(())
    }

    async fn readings(&self, snapshot: SnapshotId) -> Result<Vec<SpotReading>, RepositoryError> {
        let mut totals: Vec<SpotReading> = Vec::new();

        for event in self
            .readings
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .filter(|event| event.snapshot == snapshot)
        {
            match totals
                .iter_mut()
                .find(|total| total.account == event.account && total.spot == event.spot)
            {
                Some(total) => {
                    total.seconds += event.seconds;
                    total.opens += u32::from(event.opened);
                    total.last_at = total.last_at.max(event.at);
                }
                None => totals.push(SpotReading {
                    account: event.account,
                    spot: event.spot,
                    seconds: event.seconds,
                    opens: u32::from(event.opened),
                    last_at: event.at,
                }),
            }
        }

        Ok(totals)
    }

    async fn views(&self, snapshot: SnapshotId) -> Result<Vec<ViewEvent>, RepositoryError> {
        Ok(self
            .views
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .rev()
            .filter(|view| view.snapshot == snapshot)
            .copied()
            .collect())
    }
}

/// One account's access to every sent presentation; everyone else has none.
#[derive(Debug)]
pub(crate) struct FixedAccess {
    pub(crate) account: uuid::Uuid,
    pub(crate) access: ReaderAccess,
}

impl ReaderAccessCheck for FixedAccess {
    async fn access(
        &self,
        account: uuid::Uuid,
        _snapshot: SnapshotId,
    ) -> Result<ReaderAccess, RepositoryError> {
        Ok(if account == self.account {
            self.access
        } else {
            ReaderAccess::None
        })
    }
}

/// A typesetter that writes the presentation's title as its "PDF", or fails
/// when told to.
#[derive(Debug, Default)]
pub(crate) struct FakeTypesetter {
    pub(crate) broken: bool,
}

impl PresentationTypesetter for FakeTypesetter {
    async fn typeset(&self, presentation: SentPresentationDto) -> Result<Vec<u8>, TypesetError> {
        if self.broken {
            Err(TypesetError("broken".to_owned()))
        } else {
            Ok(presentation.title.into_bytes())
        }
    }
}

/// Builders of valid catalogue values for the tests.
pub(crate) mod build {
    use std::collections::BTreeMap;

    use resume_domain::{
        Angle, AngleText, CatalogueItem, ItemFacts, ItemKind, ItemText, OwnerProfile, ProfileText,
        SkillGroup,
    };
    use sk_kernel::{Language, Period, Slug};

    pub(crate) fn slug(value: &str) -> Slug {
        value.parse().expect("a slug")
    }

    fn in_every_language<T: Clone>(value: &T) -> BTreeMap<Language, T> {
        Language::ALL
            .into_iter()
            .map(|language| (language, value.clone()))
            .collect()
    }

    pub(crate) fn profile(title: &str) -> OwnerProfile {
        let text = ProfileText::new(title, "Business applications", "Summary.", None, &[])
            .expect("a text");
        OwnerProfile::new(in_every_language(&text)).expect("a profile")
    }

    pub(crate) fn group(value: &str) -> SkillGroup {
        SkillGroup::new(slug(value), &in_every_language(&value.to_uppercase())).expect("a group")
    }

    fn period(start: &str, end: Option<&str>) -> Period {
        Period::new(
            start.parse().expect("a month"),
            end.map(|end| end.parse().expect("a month")),
        )
        .expect("a period")
    }

    fn texts(title: &str, highlights: &[&str]) -> BTreeMap<Language, ItemText> {
        let highlights: Vec<String> = highlights.iter().map(|&line| line.to_owned()).collect();
        let text = ItemText::new(title, None, Some("Yaoundé"), None, &highlights).expect("a text");
        in_every_language(&text)
    }

    /// An experience from `start`, told from the `angles` given, each of
    /// which replaces the highlights with « <angle> work ».
    pub(crate) fn experience(value: &str, start: &str, angles: &[&str]) -> CatalogueItem {
        let angles = angles
            .iter()
            .map(|name| {
                let text = AngleText::new(None, &[format!("{name} work")]).expect("a text");
                Angle::new(slug(name), in_every_language(&text)).expect("an angle")
            })
            .collect();
        let facts = ItemFacts {
            organisation: Some(value.to_uppercase()),
            period: Some(period(start, None)),
            technologies: vec![slug("rust")],
            ..ItemFacts::default()
        };
        CatalogueItem::new(
            slug(value),
            ItemKind::Experience,
            facts,
            texts("Engineer", &["general work"]),
            angles,
        )
        .expect("an experience")
    }

    pub(crate) fn course(value: &str, start: &str) -> CatalogueItem {
        let facts = ItemFacts {
            organisation: Some(value.to_uppercase()),
            period: Some(period(start, Some(start))),
            ..ItemFacts::default()
        };
        CatalogueItem::new(
            slug(value),
            ItemKind::Education,
            facts,
            texts("Degree", &[]),
            vec![],
        )
        .expect("a course")
    }

    pub(crate) fn skill(value: &str, group: &str, technology: Option<&str>) -> CatalogueItem {
        let facts = ItemFacts {
            group: Some(slug(group)),
            technologies: technology.map(slug).into_iter().collect(),
            ..ItemFacts::default()
        };
        CatalogueItem::new(
            slug(value),
            ItemKind::Skill,
            facts,
            texts(value, &[]),
            vec![],
        )
        .expect("a skill")
    }
}
