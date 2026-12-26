use std::sync::Arc;

use resume_domain::{CatalogueItem, CatalogueRepository, OwnerProfile, SkillGroup};
use sk_kernel::{Actor, Grant, Language, Period, QueryHandler};

use super::ProfileTextDto;
use crate::ResumeError;

/// The profile and the whole catalogue in every language, as the owner
/// edits them.
#[derive(Debug, Clone)]
pub struct GetCatalogue {
    pub actor: Actor,
}

/// An item in one language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemTextDto {
    pub language: Language,
    pub title: String,
    pub subtitle: Option<String>,
    pub place: Option<String>,
    pub summary: Option<String>,
    pub highlights: Vec<String>,
}

/// An item told from an angle, in one language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AngleTextDto {
    pub language: Language,
    pub summary: Option<String>,
    pub highlights: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AngleDto {
    pub name: String,
    pub texts: Vec<AngleTextDto>,
}

/// An item of the catalogue, whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemDto {
    pub slug: String,
    /// `experience`, `education`, `skill` or `certification`.
    pub kind: String,
    pub organisation: Option<String>,
    /// `YYYY-MM`.
    pub started: Option<String>,
    /// `YYYY-MM`; `None` while it goes on.
    pub ended: Option<String>,
    pub group: Option<String>,
    pub technologies: Vec<String>,
    pub link: Option<String>,
    pub texts: Vec<ItemTextDto>,
    pub angles: Vec<AngleDto>,
}

impl ItemDto {
    fn new(item: &CatalogueItem) -> Self {
        let facts = item.facts();
        Self {
            slug: item.slug().to_string(),
            kind: item.kind().code().to_owned(),
            organisation: facts.organisation.clone(),
            started: facts.period.map(|period| period.start().to_string()),
            ended: facts
                .period
                .and_then(Period::end)
                .map(|end| end.to_string()),
            group: facts.group.as_ref().map(ToString::to_string),
            technologies: facts.technologies.iter().map(ToString::to_string).collect(),
            link: facts.link.clone(),
            texts: item
                .texts()
                .iter()
                .map(|(language, text)| ItemTextDto {
                    language: *language,
                    title: text.title().to_owned(),
                    subtitle: text.subtitle().map(str::to_owned),
                    place: text.place().map(str::to_owned),
                    summary: text.summary().map(str::to_owned),
                    highlights: text.highlights().to_vec(),
                })
                .collect(),
            angles: item
                .angles()
                .iter()
                .map(|angle| AngleDto {
                    name: angle.name().to_string(),
                    texts: Language::ALL
                        .into_iter()
                        .map(|language| {
                            let text = angle.text(language);
                            AngleTextDto {
                                language,
                                summary: text.summary().map(str::to_owned),
                                highlights: text.highlights().to_vec(),
                            }
                        })
                        .collect(),
                })
                .collect(),
        }
    }
}

/// A group of skills, named in every language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnerGroupDto {
    pub slug: String,
    pub names: Vec<(Language, String)>,
}

impl OwnerGroupDto {
    fn new(group: &SkillGroup) -> Self {
        Self {
            slug: group.slug().to_string(),
            names: group
                .names()
                .iter()
                .map(|(language, name)| (*language, name.clone()))
                .collect(),
        }
    }
}

/// All the owner edits of their résumé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogueDto {
    /// The profile in each language; empty until one is written.
    pub profile: Vec<ProfileTextDto>,
    pub groups: Vec<OwnerGroupDto>,
    pub items: Vec<ItemDto>,
}

#[derive(Debug)]
pub struct GetCatalogueHandler<R> {
    catalogue: Arc<R>,
}

impl<R> GetCatalogueHandler<R> {
    pub fn new(catalogue: Arc<R>) -> Self {
        Self { catalogue }
    }
}

impl<R: CatalogueRepository> QueryHandler<GetCatalogue> for GetCatalogueHandler<R> {
    type Output = CatalogueDto;
    type Error = ResumeError;

    async fn handle(&self, query: GetCatalogue) -> Result<CatalogueDto, ResumeError> {
        query.actor.require(Grant::Owner)?;
        let profile = self.catalogue.profile().await?;
        Ok(CatalogueDto {
            profile: profile
                .iter()
                .flat_map(OwnerProfile::texts)
                .map(|(language, text)| ProfileTextDto::new(*language, text))
                .collect(),
            groups: self
                .catalogue
                .skill_groups()
                .await?
                .iter()
                .map(OwnerGroupDto::new)
                .collect(),
            items: self
                .catalogue
                .items()
                .await?
                .iter()
                .map(ItemDto::new)
                .collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::InMemoryCatalogue;
    use crate::testing::build::{experience, profile};

    #[tokio::test]
    async fn the_owner_alone_reads_the_whole_catalogue() {
        let catalogue = Arc::new(InMemoryCatalogue::default());
        catalogue
            .save_profile(&profile("Engineer"))
            .await
            .expect("saved");
        catalogue
            .save_item(&experience("itech", "2022-01", &["backend"]), 0)
            .await
            .expect("saved");
        let handler = GetCatalogueHandler::new(catalogue);
        let owner = Actor::Account {
            id: uuid::Uuid::nil(),
            grants: vec![Grant::Owner],
        };

        let read = handler
            .handle(GetCatalogue { actor: owner })
            .await
            .expect("read");
        let visitor = handler
            .handle(GetCatalogue {
                actor: Actor::Visitor,
            })
            .await;

        assert_eq!(read.profile.len(), Language::ALL.len());
        assert_eq!(read.items[0].started.as_deref(), Some("2022-01"));
        assert_eq!(read.items[0].angles[0].texts.len(), Language::ALL.len());
        assert!(matches!(visitor, Err(ResumeError::AccessDenied(_))));
    }
}
