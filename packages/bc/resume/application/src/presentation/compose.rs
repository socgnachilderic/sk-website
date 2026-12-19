use resume_domain::{
    CatalogueItem, CatalogueRepository, Presentation, PresentationId, PresentationRepository,
    Selection, Subject, Telling,
};
use sk_kernel::{Actor, CommandHandler, Grant, Language, Slug};

use super::{
    PresentationCommandHandler, PresentationDto, ProjectCard, ProjectDirectory, SelectionDto,
};
use crate::ResumeError;

/// Creates a presentation, or replaces the one named by `id`. Every subject
/// must exist: a catalogue item (with the angle it is told from) or a
/// published project.
#[derive(Debug, Clone)]
pub struct SavePresentation {
    pub actor: Actor,
    /// `None` creates one.
    pub id: Option<String>,
    pub language: Language,
    pub title: String,
    pub hook: Option<String>,
    pub selections: Vec<SelectionDto>,
}

impl<P, C, D> CommandHandler<SavePresentation> for PresentationCommandHandler<P, C, D>
where
    P: PresentationRepository,
    C: CatalogueRepository,
    D: ProjectDirectory,
{
    type Output = PresentationDto;
    type Error = ResumeError;

    async fn handle(&self, command: SavePresentation) -> Result<PresentationDto, ResumeError> {
        command.actor.require(Grant::Owner)?;
        let id = match &command.id {
            None => PresentationId::generate(),
            Some(id) => {
                let id = parse_id(id)?;
                if self.presentations.find(id).await?.is_none() {
                    return Err(ResumeError::PresentationNotFound);
                }
                id
            }
        };
        let items = self.catalogue.items().await?;
        let projects = self.projects.published(command.language).await?;
        let selections = command
            .selections
            .iter()
            .map(|selection| selection_of(selection, &items, &projects))
            .collect::<Result<Vec<_>, _>>()?;
        let presentation = Presentation::new(
            id,
            command.language,
            &command.title,
            command.hook.as_deref(),
            selections,
        )?;
        self.presentations.save(&presentation).await?;
        Ok(PresentationDto::from(&presentation))
    }
}

/// Copies a presentation under a new title, to prepare a close application.
#[derive(Debug, Clone)]
pub struct DuplicatePresentation {
    pub actor: Actor,
    pub id: String,
    pub title: String,
}

impl<P, C, D> CommandHandler<DuplicatePresentation> for PresentationCommandHandler<P, C, D>
where
    P: PresentationRepository,
    C: CatalogueRepository,
    D: ProjectDirectory,
{
    type Output = PresentationDto;
    type Error = ResumeError;

    async fn handle(&self, command: DuplicatePresentation) -> Result<PresentationDto, ResumeError> {
        command.actor.require(Grant::Owner)?;
        let original = self
            .presentations
            .find(parse_id(&command.id)?)
            .await?
            .ok_or(ResumeError::PresentationNotFound)?;
        let copy = original.duplicate(PresentationId::generate(), &command.title)?;
        self.presentations.save(&copy).await?;
        Ok(PresentationDto::from(&copy))
    }
}

/// Removes a presentation; what was already sent from it stays readable.
#[derive(Debug, Clone)]
pub struct DeletePresentation {
    pub actor: Actor,
    pub id: String,
}

impl<P, C, D> CommandHandler<DeletePresentation> for PresentationCommandHandler<P, C, D>
where
    P: PresentationRepository,
    C: CatalogueRepository,
    D: ProjectDirectory,
{
    type Output = ();
    type Error = ResumeError;

    async fn handle(&self, command: DeletePresentation) -> Result<(), ResumeError> {
        command.actor.require(Grant::Owner)?;
        self.presentations.delete(parse_id(&command.id)?).await?;
        Ok(())
    }
}

fn parse_id(id: &str) -> Result<PresentationId, ResumeError> {
    id.parse().map_err(|_| ResumeError::PresentationNotFound)
}

/// Checks a selection against what exists.
pub(crate) fn selection_of(
    input: &SelectionDto,
    items: &[CatalogueItem],
    projects: &[ProjectCard],
) -> Result<Selection, ResumeError> {
    let unknown = || ResumeError::UnknownSubject {
        slug: input.slug.clone(),
    };
    let slug: Slug = input.slug.parse().map_err(|_| unknown())?;
    let subject = Subject::new(&input.subject, slug)?;
    let item = match &subject {
        Subject::Item(slug) => Some(
            items
                .iter()
                .find(|item| item.slug() == slug)
                .ok_or_else(unknown)?,
        ),
        Subject::Project(slug) => {
            if !projects.iter().any(|project| project.slug == slug.as_str()) {
                return Err(unknown());
            }
            None
        }
    };
    let telling = match (&input.angle, &input.own_text) {
        (Some(angle), _) => {
            let unknown_angle = || ResumeError::UnknownAngle {
                slug: input.slug.clone(),
                angle: angle.clone(),
            };
            let angle: Slug = angle.parse().map_err(|_| unknown_angle())?;
            if let Some(item) = item
                && item.angle(&angle).is_none()
            {
                return Err(unknown_angle());
            }
            Telling::Angle(angle)
        }
        (None, Some(text)) if !text.trim().is_empty() => Telling::OwnText(text.clone()),
        (None, _) => Telling::AsCatalogued,
    };
    Ok(Selection::new(subject, telling)?)
}
