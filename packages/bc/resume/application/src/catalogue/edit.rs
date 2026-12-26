use std::collections::BTreeMap;
use std::sync::Arc;

use resume_domain::{
    Angle, CatalogueItem, CatalogueRepository, ItemFacts, ItemKind, ItemText, OwnerProfile,
    Presentation, PresentationRepository, SkillGroup, Subject as Shown, Telling,
};
use sk_kernel::{Actor, AuditNote, Audited, CommandHandler, Grant, Language, Slug, Subject};

use crate::ResumeError;

/// Which way a thing moves in its list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Towards {
    /// Closer to the top.
    Start,
    /// Closer to the bottom.
    End,
}

/// Replaces the owner's profile.
#[derive(Debug, Clone)]
pub struct SaveProfile {
    pub actor: Actor,
    pub profile: OwnerProfile,
}

impl Audited<()> for SaveProfile {
    fn audit(&self) -> AuditNote {
        AuditNote::new(&self.actor, "written", Subject::new("profile", "owner"))
            .labelled(self.profile.text(Language::French).title())
    }
}

/// Writes an item of the catalogue: a new one, put last, without `slug`,
/// else the one at `slug`. Answers its slug, which never changes.
#[derive(Debug, Clone)]
pub struct SaveItem {
    pub actor: Actor,
    pub slug: Option<Slug>,
    pub kind: ItemKind,
    pub facts: ItemFacts,
    pub texts: BTreeMap<Language, ItemText>,
    pub angles: Vec<Angle>,
}

impl SaveItem {
    fn title(&self) -> &str {
        self.texts.values().next().map_or("", ItemText::title)
    }

    /// What a new item is named after: its organisation, which tells two
    /// roles of the same title apart, then its title.
    fn named(&self) -> String {
        format!(
            "{} {}",
            self.facts.organisation.as_deref().unwrap_or_default(),
            self.title()
        )
    }
}

impl Audited<Slug> for SaveItem {
    fn audit(&self) -> AuditNote {
        let id = self.slug.as_ref().map_or("", Slug::as_str);
        written(
            &self.actor,
            self.slug.is_some(),
            "catalogue_item",
            id,
            self.title(),
        )
    }

    fn complete(note: &mut AuditNote, slug: &Slug) {
        note.subject.id = slug.to_string();
    }
}

/// Removes an item no presentation uses. What was sent keeps it: a sent
/// presentation is frozen.
#[derive(Debug, Clone)]
pub struct RemoveItem {
    pub actor: Actor,
    pub slug: Slug,
}

impl Audited<()> for RemoveItem {
    fn audit(&self) -> AuditNote {
        on(&self.actor, "removed", "catalogue_item", &self.slug)
    }
}

/// Moves an item by one place among those listed with it: the skills of its
/// group, else the items of its kind.
#[derive(Debug, Clone)]
pub struct MoveEntry {
    pub actor: Actor,
    pub slug: Slug,
    pub towards: Towards,
}

impl Audited<()> for MoveEntry {
    fn audit(&self) -> AuditNote {
        on(&self.actor, "moved", "catalogue_item", &self.slug)
    }
}

/// Names a group of skills in every language: a new one, put last, without
/// `slug`, else the one at `slug`.
#[derive(Debug, Clone)]
pub struct SaveSkillGroup {
    pub actor: Actor,
    pub slug: Option<Slug>,
    pub names: BTreeMap<Language, String>,
}

impl SaveSkillGroup {
    fn named(&self) -> &str {
        self.names
            .get(&Language::English)
            .map_or("", String::as_str)
    }
}

impl Audited<Slug> for SaveSkillGroup {
    fn audit(&self) -> AuditNote {
        let id = self.slug.as_ref().map_or("", Slug::as_str);
        written(
            &self.actor,
            self.slug.is_some(),
            "skill_group",
            id,
            self.named(),
        )
    }

    fn complete(note: &mut AuditNote, slug: &Slug) {
        note.subject.id = slug.to_string();
    }
}

/// Removes a group no skill is in.
#[derive(Debug, Clone)]
pub struct RemoveSkillGroup {
    pub actor: Actor,
    pub slug: Slug,
}

impl Audited<()> for RemoveSkillGroup {
    fn audit(&self) -> AuditNote {
        on(&self.actor, "removed", "skill_group", &self.slug)
    }
}

/// Moves a group by one place.
#[derive(Debug, Clone)]
pub struct MoveSkillGroup {
    pub actor: Actor,
    pub slug: Slug,
    pub towards: Towards,
}

impl Audited<()> for MoveSkillGroup {
    fn audit(&self) -> AuditNote {
        on(&self.actor, "moved", "skill_group", &self.slug)
    }
}

fn written(actor: &Actor, known: bool, kind: &'static str, id: &str, label: &str) -> AuditNote {
    let action = if known { "written" } else { "created" };
    AuditNote::new(actor, action, Subject::new(kind, id)).labelled(label)
}

fn on(actor: &Actor, action: &'static str, kind: &'static str, slug: &Slug) -> AuditNote {
    AuditNote::new(actor, action, Subject::new(kind, slug)).labelled(slug.to_string())
}

/// The owner's hand on their profile and catalogue. It reads the
/// presentations, so that none is left showing what is gone.
#[derive(Debug)]
pub struct CatalogueCommandHandler<C, P> {
    catalogue: Arc<C>,
    presentations: Arc<P>,
}

impl<C, P> CatalogueCommandHandler<C, P> {
    pub fn new(catalogue: Arc<C>, presentations: Arc<P>) -> Self {
        Self {
            catalogue,
            presentations,
        }
    }
}

impl<C: CatalogueRepository, P: PresentationRepository> CatalogueCommandHandler<C, P> {
    /// Refuses when a presentation shows the item told in a way `goes`
    /// says is no more.
    async fn check_unused(
        &self,
        slug: &Slug,
        goes: impl Fn(&Telling) -> bool,
    ) -> Result<(), ResumeError> {
        let uses = |presentation: &Presentation| {
            presentation.selections().iter().any(|selection| {
                *selection.subject() == Shown::Item(slug.clone()) && goes(selection.telling())
            })
        };

        match self.presentations.all().await?.iter().find(|p| uses(p)) {
            Some(presentation) => Err(ResumeError::EntryInUse {
                presentation: presentation.title().to_owned(),
            }),
            None => Ok(()),
        }
    }
}

/// Where `slug` is among `slugs`.
fn place(slugs: &[Slug], slug: &Slug) -> Result<usize, ResumeError> {
    slugs
        .iter()
        .position(|known| known == slug)
        .ok_or_else(|| ResumeError::UnknownEntry {
            slug: slug.to_string(),
        })
}

fn position(place: usize) -> u16 {
    u16::try_from(place).unwrap_or(u16::MAX)
}

/// The slug and the place of what is written: its own, or free ones at the
/// end for a new thing named `title`.
fn settle(known: &[Slug], slug: Option<Slug>, title: &str) -> Result<(Slug, u16), ResumeError> {
    if let Some(slug) = slug {
        let place = place(known, &slug)?;
        return Ok((slug, position(place)));
    }

    let slug = Slug::from_title(title).ok_or(ResumeError::Nameless)?;
    let mut free = slug.clone();
    let mut number = 2;

    while known.contains(&free) {
        free = slug.numbered(number);
        number += 1;
    }

    let slug = free;
    Ok((slug, position(known.len())))
}

/// `slugs` once the one `at` has traded places with the next of its
/// `fellows` that way; unchanged at the edge.
fn moved(mut slugs: Vec<Slug>, fellows: &[usize], at: usize, towards: Towards) -> Vec<Slug> {
    let other = match towards {
        Towards::Start => fellows.iter().rev().find(|fellow| **fellow < at),
        Towards::End => fellows.iter().find(|fellow| **fellow > at),
    };

    if let Some(other) = other {
        slugs.swap(at, *other);
    }

    slugs
}

impl<C: CatalogueRepository, P: PresentationRepository> CommandHandler<SaveProfile>
    for CatalogueCommandHandler<C, P>
{
    type Output = ();
    type Error = ResumeError;

    async fn handle(&self, command: SaveProfile) -> Result<(), ResumeError> {
        command.actor.require(Grant::Owner)?;
        self.catalogue.save_profile(&command.profile).await?;
        Ok(())
    }
}

impl<C: CatalogueRepository, P: PresentationRepository> CommandHandler<SaveItem>
    for CatalogueCommandHandler<C, P>
{
    type Output = Slug;
    type Error = ResumeError;

    async fn handle(&self, command: SaveItem) -> Result<Slug, ResumeError> {
        command.actor.require(Grant::Owner)?;

        if let Some(group) = &command.facts.group
            && !self
                .catalogue
                .skill_groups()
                .await?
                .iter()
                .any(|known| known.slug() == group)
        {
            return Err(ResumeError::UnknownGroup {
                skill: command.title().to_owned(),
                group: group.to_string(),
            });
        }

        let items = self.catalogue.items().await?;
        let known: Vec<Slug> = items.iter().map(|item| item.slug().clone()).collect();
        let named = command.named();
        let (slug, position) = settle(&known, command.slug, &named)?;
        let item = CatalogueItem::new(
            slug.clone(),
            command.kind,
            command.facts,
            command.texts,
            command.angles,
        )?;
        self.check_unused(
            &slug,
            |telling| matches!(telling, Telling::Angle(angle) if item.angle(angle).is_none()),
        )
        .await?;
        self.catalogue.save_item(&item, position).await?;
        Ok(slug)
    }
}

impl<C: CatalogueRepository, P: PresentationRepository> CommandHandler<RemoveItem>
    for CatalogueCommandHandler<C, P>
{
    type Output = ();
    type Error = ResumeError;

    async fn handle(&self, command: RemoveItem) -> Result<(), ResumeError> {
        command.actor.require(Grant::Owner)?;
        let items = self.catalogue.items().await?;
        let known: Vec<Slug> = items.iter().map(|item| item.slug().clone()).collect();
        place(&known, &command.slug)?;
        self.check_unused(&command.slug, |_| true).await?;
        self.catalogue.delete_item(&command.slug).await?;
        Ok(())
    }
}

impl<C: CatalogueRepository, P: PresentationRepository> CommandHandler<MoveEntry>
    for CatalogueCommandHandler<C, P>
{
    type Output = ();
    type Error = ResumeError;

    async fn handle(&self, command: MoveEntry) -> Result<(), ResumeError> {
        command.actor.require(Grant::Owner)?;
        let items = self.catalogue.items().await?;
        let known: Vec<Slug> = items.iter().map(|item| item.slug().clone()).collect();
        let at = place(&known, &command.slug)?;
        let fellows: Vec<usize> = (0..items.len())
            .filter(|index| {
                items[*index].kind() == items[at].kind()
                    && items[*index].facts().group == items[at].facts().group
            })
            .collect();
        self.catalogue
            .order_items(&moved(known, &fellows, at, command.towards))
            .await?;
        Ok(())
    }
}

impl<C: CatalogueRepository, P: PresentationRepository> CommandHandler<SaveSkillGroup>
    for CatalogueCommandHandler<C, P>
{
    type Output = Slug;
    type Error = ResumeError;

    async fn handle(&self, command: SaveSkillGroup) -> Result<Slug, ResumeError> {
        command.actor.require(Grant::Owner)?;
        let groups = self.catalogue.skill_groups().await?;
        let known: Vec<Slug> = groups.iter().map(|group| group.slug().clone()).collect();
        let named = command.named().to_owned();
        let (slug, position) = settle(&known, command.slug, &named)?;
        let group = SkillGroup::new(slug.clone(), &command.names)?;
        self.catalogue.save_skill_group(&group, position).await?;
        Ok(slug)
    }
}

impl<C: CatalogueRepository, P: PresentationRepository> CommandHandler<RemoveSkillGroup>
    for CatalogueCommandHandler<C, P>
{
    type Output = ();
    type Error = ResumeError;

    async fn handle(&self, command: RemoveSkillGroup) -> Result<(), ResumeError> {
        command.actor.require(Grant::Owner)?;
        let items = self.catalogue.items().await?;

        if items
            .iter()
            .any(|item| item.facts().group.as_ref() == Some(&command.slug))
        {
            return Err(ResumeError::GroupInUse);
        }

        self.catalogue.delete_skill_group(&command.slug).await?;
        Ok(())
    }
}

impl<C: CatalogueRepository, P: PresentationRepository> CommandHandler<MoveSkillGroup>
    for CatalogueCommandHandler<C, P>
{
    type Output = ();
    type Error = ResumeError;

    async fn handle(&self, command: MoveSkillGroup) -> Result<(), ResumeError> {
        command.actor.require(Grant::Owner)?;
        let groups = self.catalogue.skill_groups().await?;
        let known: Vec<Slug> = groups.iter().map(|group| group.slug().clone()).collect();
        let at = place(&known, &command.slug)?;
        let fellows: Vec<usize> = (0..known.len()).collect();
        self.catalogue
            .order_skill_groups(&moved(known, &fellows, at, command.towards))
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use resume_domain::{PresentationId, Selection};

    use super::*;
    use crate::testing::build::{experience, group, profile, skill, slug};
    use crate::testing::{InMemoryCatalogue, InMemoryPresentations};

    struct Desk {
        catalogue: Arc<InMemoryCatalogue>,
        presentations: Arc<InMemoryPresentations>,
        handler: CatalogueCommandHandler<InMemoryCatalogue, InMemoryPresentations>,
    }

    fn owner() -> Actor {
        Actor::Account {
            id: uuid::Uuid::nil(),
            grants: vec![Grant::Owner],
        }
    }

    async fn desk() -> Desk {
        let catalogue = Arc::new(InMemoryCatalogue::default());

        for (at, name) in (0..).zip(["backend", "data"]) {
            catalogue
                .save_skill_group(&group(name), at)
                .await
                .expect("saved");
        }

        for (at, item) in (0..).zip([
            experience("itech", "2022-01", &["backend"]),
            skill("rust", "backend", None),
            skill("sql", "data", None),
            skill("axum", "backend", None),
        ]) {
            catalogue.save_item(&item, at).await.expect("saved");
        }

        let presentations = Arc::new(InMemoryPresentations::default());
        Desk {
            handler: CatalogueCommandHandler::new(catalogue.clone(), presentations.clone()),
            catalogue,
            presentations,
        }
    }

    async fn order(catalogue: &InMemoryCatalogue) -> Vec<String> {
        catalogue
            .items()
            .await
            .expect("read")
            .iter()
            .map(|item| item.slug().to_string())
            .collect()
    }

    fn save(actor: Actor, slug: Option<Slug>, item: &CatalogueItem) -> SaveItem {
        SaveItem {
            actor,
            slug,
            kind: item.kind(),
            facts: item.facts().clone(),
            texts: item.texts().clone(),
            angles: item.angles().to_vec(),
        }
    }

    #[tokio::test]
    async fn an_item_is_added_last_and_rewritten_in_place() {
        let Desk {
            catalogue, handler, ..
        } = desk().await;

        let added = handler
            .handle(save(owner(), None, &skill("any", "data", None)))
            .await
            .expect("added");
        handler
            .handle(save(
                owner(),
                Some(slug("rust")),
                &skill("rust", "data", None),
            ))
            .await
            .expect("rewritten");

        assert_eq!(
            order(&catalogue).await,
            ["itech", "rust", "sql", "axum", added.as_str()]
        );
        let unknown = handler
            .handle(save(
                owner(),
                Some(slug("cobol")),
                &skill("cobol", "data", None),
            ))
            .await;
        assert!(matches!(unknown, Err(ResumeError::UnknownEntry { .. })));
    }

    #[tokio::test]
    async fn a_skill_moves_among_its_group_only() {
        let Desk {
            catalogue, handler, ..
        } = desk().await;
        let up = MoveEntry {
            actor: owner(),
            slug: slug("axum"),
            towards: Towards::Start,
        };

        handler.handle(up.clone()).await.expect("moved");
        assert_eq!(order(&catalogue).await, ["itech", "axum", "sql", "rust"]);
        handler.handle(up).await.expect("stays");
        assert_eq!(order(&catalogue).await, ["itech", "axum", "sql", "rust"]);
    }

    #[tokio::test]
    async fn what_a_presentation_shows_is_neither_removed_nor_untold() {
        let Desk {
            catalogue,
            presentations,
            handler,
        } = desk().await;
        let shown = Selection::new(Shown::Item(slug("itech")), Telling::Angle(slug("backend")))
            .expect("a selection");
        let presentation = Presentation::new(
            PresentationId::generate(),
            Language::French,
            "Pour un poste",
            None,
            vec![shown],
        )
        .expect("a presentation");
        presentations.save(&presentation).await.expect("saved");

        let removed = handler
            .handle(RemoveItem {
                actor: owner(),
                slug: slug("itech"),
            })
            .await;
        let untold = handler
            .handle(save(
                owner(),
                Some(slug("itech")),
                &experience("itech", "2022-01", &[]),
            ))
            .await;
        handler
            .handle(RemoveItem {
                actor: owner(),
                slug: slug("sql"),
            })
            .await
            .expect("removed");

        assert!(matches!(removed, Err(ResumeError::EntryInUse { .. })));
        assert!(matches!(untold, Err(ResumeError::EntryInUse { .. })));
        assert_eq!(order(&catalogue).await, ["itech", "rust", "axum"]);
    }

    #[tokio::test]
    async fn groups_are_named_moved_and_removed_once_empty() {
        let Desk {
            catalogue, handler, ..
        } = desk().await;
        let added = handler
            .handle(SaveSkillGroup {
                actor: owner(),
                slug: None,
                names: Language::ALL
                    .map(|language| (language, "Cloud & DevOps".to_owned()))
                    .into(),
            })
            .await
            .expect("added");
        assert_eq!(added.as_str(), "cloud-devops");
        handler
            .handle(MoveSkillGroup {
                actor: owner(),
                slug: added.clone(),
                towards: Towards::Start,
            })
            .await
            .expect("moved");
        let slugs: Vec<_> = catalogue
            .skill_groups()
            .await
            .expect("read")
            .iter()
            .map(|group| group.slug().to_string())
            .collect();
        assert_eq!(slugs, ["backend", "cloud-devops", "data"]);

        let used = handler
            .handle(RemoveSkillGroup {
                actor: owner(),
                slug: slug("data"),
            })
            .await;
        assert!(matches!(used, Err(ResumeError::GroupInUse)));
        handler
            .handle(RemoveSkillGroup {
                actor: owner(),
                slug: added,
            })
            .await
            .expect("removed");
    }

    #[tokio::test]
    async fn only_the_owner_writes() {
        let Desk { handler, .. } = desk().await;
        let visitor = handler
            .handle(SaveProfile {
                actor: Actor::Visitor,
                profile: profile("Engineer"),
            })
            .await;

        assert!(matches!(visitor, Err(ResumeError::AccessDenied(_))));
    }
}
