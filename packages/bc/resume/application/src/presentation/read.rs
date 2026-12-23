use resume_domain::{CatalogueRepository, PresentationId, PresentationRepository};
use sk_kernel::{Actor, Grant, Language, QueryHandler};

use super::{ChoiceDto, ComposerDto, PresentationDto, PresentationQueryHandler, ProjectDirectory};
use crate::ResumeError;

/// Every presentation, the latest changed first.
#[derive(Debug, Clone)]
pub struct ListPresentations {
    pub actor: Actor,
}

impl<P, C, D> QueryHandler<ListPresentations> for PresentationQueryHandler<P, C, D>
where
    P: PresentationRepository,
    C: CatalogueRepository,
    D: ProjectDirectory,
{
    type Output = Vec<PresentationDto>;
    type Error = ResumeError;

    async fn handle(&self, query: ListPresentations) -> Result<Vec<PresentationDto>, ResumeError> {
        query.actor.require(Grant::Owner)?;
        let presentations = self.presentations.all().await?;
        Ok(presentations.iter().map(PresentationDto::from).collect())
    }
}

/// One presentation, by its identifier.
#[derive(Debug, Clone)]
pub struct GetPresentation {
    pub actor: Actor,
    pub id: String,
}

impl<P, C, D> QueryHandler<GetPresentation> for PresentationQueryHandler<P, C, D>
where
    P: PresentationRepository,
    C: CatalogueRepository,
    D: ProjectDirectory,
{
    type Output = Option<PresentationDto>;
    type Error = ResumeError;

    async fn handle(&self, query: GetPresentation) -> Result<Option<PresentationDto>, ResumeError> {
        query.actor.require(Grant::Owner)?;

        let Ok(id) = query.id.parse::<PresentationId>() else {
            return Ok(None);
        };

        let presentation = self.presentations.find(id).await?;
        Ok(presentation.as_ref().map(PresentationDto::from))
    }
}

/// What a presentation in `language` can be made of.
#[derive(Debug, Clone)]
pub struct GetComposer {
    pub actor: Actor,
    pub language: Language,
}

impl<P, C, D> QueryHandler<GetComposer> for PresentationQueryHandler<P, C, D>
where
    P: PresentationRepository,
    C: CatalogueRepository,
    D: ProjectDirectory,
{
    type Output = ComposerDto;
    type Error = ResumeError;

    async fn handle(&self, query: GetComposer) -> Result<ComposerDto, ResumeError> {
        query.actor.require(Grant::Owner)?;
        let items = self.catalogue.items().await?;
        let projects = self.projects.published(query.language).await?;
        let items = items.iter().map(|item| ChoiceDto {
            subject: "item",
            slug: item.slug().to_string(),
            kind: item.kind().code(),
            title: item.text(query.language).title().to_owned(),
            detail: item.facts().organisation.clone(),
            angles: item
                .angles()
                .iter()
                .map(|angle| angle.name().to_string())
                .collect(),
        });
        let projects = projects.into_iter().map(|project| ChoiceDto {
            subject: "project",
            slug: project.slug,
            kind: "project",
            title: project.title,
            detail: Some(project.tagline),
            angles: Vec::new(),
        });
        Ok(ComposerDto {
            choices: items.chain(projects).collect(),
        })
    }
}
