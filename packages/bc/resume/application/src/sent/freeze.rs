use std::sync::Arc;

use chrono::Utc;
use resume_domain::{
    CatalogueItem, CatalogueRepository, PresentationId, PresentationRepository,
    PresentationSnapshot, SentItem, SentProfile, SentProject, SentSection, SnapshotContent,
    SnapshotId, SnapshotRepository, Subject, Telling,
};
use sk_kernel::{Actor, CommandHandler, Grant, Language};

use crate::ResumeError;
use crate::catalogue::EntryDto;
use crate::presentation::{ProjectCard, ProjectDirectory};

/// Freezes a presentation as it stands, to send it: what the recruiter
/// reads never changes afterwards.
#[derive(Debug, Clone)]
pub struct FreezePresentation {
    pub actor: Actor,
    pub presentation: String,
}

/// A presentation as it was sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SentDto {
    pub id: String,
    pub title: String,
    pub language: Language,
}

#[derive(Debug)]
pub struct FreezePresentationHandler<P, C, D, S> {
    presentations: Arc<P>,
    catalogue: Arc<C>,
    projects: Arc<D>,
    snapshots: Arc<S>,
}

impl<P, C, D, S> FreezePresentationHandler<P, C, D, S> {
    pub fn new(
        presentations: Arc<P>,
        catalogue: Arc<C>,
        projects: Arc<D>,
        snapshots: Arc<S>,
    ) -> Self {
        Self {
            presentations,
            catalogue,
            projects,
            snapshots,
        }
    }
}

impl<P, C, D, S> CommandHandler<FreezePresentation> for FreezePresentationHandler<P, C, D, S>
where
    P: PresentationRepository,
    C: CatalogueRepository,
    D: ProjectDirectory,
    S: SnapshotRepository,
{
    type Output = SentDto;
    type Error = ResumeError;

    async fn handle(&self, command: FreezePresentation) -> Result<SentDto, ResumeError> {
        command.actor.require(Grant::Owner)?;
        let id: PresentationId = command
            .presentation
            .parse()
            .map_err(|_| ResumeError::PresentationNotFound)?;
        let presentation = self
            .presentations
            .find(id)
            .await?
            .ok_or(ResumeError::PresentationNotFound)?;
        let language = presentation.language();
        let items = self.catalogue.items().await?;
        let projects = self.projects.published(language).await?;
        let profile = self.catalogue.profile().await?.map(|profile| {
            let text = profile.text(language);
            SentProfile {
                title: text.title().to_owned(),
                tagline: text.tagline().to_owned(),
                summary: text.summary().to_owned(),
            }
        });
        let sections = presentation
            .selections()
            .iter()
            .map(|selection| {
                let own_text = match selection.telling() {
                    Telling::OwnText(text) => Some(text.as_str()),
                    _ => None,
                };
                match selection.subject() {
                    Subject::Item(slug) => {
                        let angle = match selection.telling() {
                            Telling::Angle(angle) => Some(angle),
                            _ => None,
                        };
                        items.iter().find(|item| item.slug() == slug).map(|item| {
                            SentSection::Item(sent_item(item, language, angle, own_text))
                        })
                    }
                    Subject::Project(slug) => projects
                        .iter()
                        .find(|project| project.slug == slug.as_str())
                        .map(|project| SentSection::Project(sent_project(project, own_text))),
                }
                .ok_or_else(|| ResumeError::UnknownSubject {
                    slug: selection.subject().slug().to_string(),
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let snapshot = PresentationSnapshot {
            id: SnapshotId::generate(),
            presentation: Some(id),
            language,
            title: presentation.title().to_owned(),
            sent_at: Utc::now(),
            content: SnapshotContent {
                version: SnapshotContent::VERSION,
                hook: presentation.hook().map(str::to_owned),
                profile,
                sections,
            },
        };
        self.snapshots.add(&snapshot).await?;
        Ok(SentDto {
            id: snapshot.id.to_string(),
            title: snapshot.title,
            language,
        })
    }
}

/// An item told in `language`, from `angle`, or in the words written for
/// the position, which replace its summary and highlights.
fn sent_item(
    item: &CatalogueItem,
    language: Language,
    angle: Option<&sk_kernel::Slug>,
    own_text: Option<&str>,
) -> SentItem {
    let entry = EntryDto::new(item, language, angle);
    let (summary, highlights) = match own_text {
        Some(text) => (Some(text.to_owned()), Vec::new()),
        None => (entry.summary, entry.highlights),
    };
    SentItem {
        kind: item.kind().code().to_owned(),
        title: entry.title,
        subtitle: entry.subtitle,
        organisation: entry.organisation,
        place: entry.place,
        started: entry.started,
        ended: entry.ended,
        summary,
        highlights,
        technologies: entry.technologies,
    }
}

fn sent_project(project: &ProjectCard, own_text: Option<&str>) -> SentProject {
    SentProject {
        slug: project.slug.clone(),
        title: project.title.clone(),
        tagline: own_text.map_or_else(|| project.tagline.clone(), str::to_owned),
        started: project.started.clone(),
        technologies: project.technologies.clone(),
    }
}
