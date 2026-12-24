use std::collections::BTreeSet;
use std::sync::Arc;

use resume_domain::{CatalogueItem, CatalogueRepository, OwnerProfile, SkillGroup};
use sk_kernel::CommandHandler;

use crate::ResumeError;

/// The content of the catalogue file: everything is checked before anything
/// is written, so a wrong file changes nothing.
#[derive(Debug, Clone)]
pub struct ImportCatalogue {
    /// `None` keeps the stored profile.
    pub profile: Option<OwnerProfile>,
    /// In their order.
    pub skill_groups: Vec<SkillGroup>,
    /// In their order; items with a stored slug are replaced.
    pub items: Vec<CatalogueItem>,
}

/// What an import wrote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImportReport {
    pub profile: bool,
    pub skill_groups: usize,
    pub items: usize,
}

#[derive(Debug)]
pub struct ImportCatalogueHandler<R> {
    catalogue: Arc<R>,
}

impl<R> ImportCatalogueHandler<R> {
    pub fn new(catalogue: Arc<R>) -> Self {
        Self { catalogue }
    }
}

impl<R: CatalogueRepository> CommandHandler<ImportCatalogue> for ImportCatalogueHandler<R> {
    type Output = ImportReport;
    type Error = ResumeError;

    async fn handle(&self, command: ImportCatalogue) -> Result<ImportReport, ResumeError> {
        let mut groups = BTreeSet::new();

        for group in &command.skill_groups {
            if !groups.insert(group.slug().clone()) {
                return Err(ResumeError::DuplicateGroup {
                    slug: group.slug().to_string(),
                });
            }
        }

        for stored in self.catalogue.skill_groups().await? {
            groups.insert(stored.slug().clone());
        }

        let mut items = BTreeSet::new();

        for item in &command.items {
            if !items.insert(item.slug()) {
                return Err(ResumeError::DuplicateItem {
                    slug: item.slug().to_string(),
                });
            }

            if let Some(group) = &item.facts().group
                && !groups.contains(group)
            {
                return Err(ResumeError::UnknownGroup {
                    skill: item.slug().to_string(),
                    group: group.to_string(),
                });
            }
        }

        if let Some(profile) = &command.profile {
            self.catalogue.save_profile(profile).await?;
        }

        for (position, group) in (0..).zip(&command.skill_groups) {
            self.catalogue.save_skill_group(group, position).await?;
        }

        for (position, item) in (0..).zip(&command.items) {
            self.catalogue.save_item(item, position).await?;
        }

        Ok(ImportReport {
            profile: command.profile.is_some(),
            skill_groups: command.skill_groups.len(),
            items: command.items.len(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::InMemoryCatalogue;
    use crate::testing::build::{experience, group, profile, skill};

    #[tokio::test]
    async fn importing_again_replaces_without_duplicates() {
        let catalogue = Arc::new(InMemoryCatalogue::default());
        let import = ImportCatalogueHandler::new(catalogue.clone());
        let command = ImportCatalogue {
            profile: Some(profile("Engineer")),
            skill_groups: vec![group("backend")],
            items: vec![
                experience("applite", "2025-05", &[]),
                skill("rust", "backend", Some("rust")),
            ],
        };

        import.handle(command.clone()).await.expect("imported");
        let report = import
            .handle(ImportCatalogue {
                profile: Some(profile("Architect")),
                ..command
            })
            .await
            .expect("imported again");

        assert_eq!(
            report,
            ImportReport {
                profile: true,
                skill_groups: 1,
                items: 2
            }
        );
        assert_eq!(catalogue.items().await.expect("read").len(), 2);
        let stored = catalogue.profile().await.expect("read").expect("a profile");
        assert_eq!(stored, profile("Architect"));
    }

    #[tokio::test]
    async fn a_skill_of_an_unknown_group_writes_nothing() {
        let catalogue = Arc::new(InMemoryCatalogue::default());
        let result = ImportCatalogueHandler::new(catalogue.clone())
            .handle(ImportCatalogue {
                profile: Some(profile("Engineer")),
                skill_groups: vec![],
                items: vec![skill("rust", "backend", None)],
            })
            .await;

        assert!(matches!(result, Err(ResumeError::UnknownGroup { .. })));
        assert_eq!(catalogue.profile().await.expect("read"), None);
    }

    #[tokio::test]
    async fn a_slug_twice_is_refused() {
        let result = ImportCatalogueHandler::new(Arc::new(InMemoryCatalogue::default()))
            .handle(ImportCatalogue {
                profile: None,
                skill_groups: vec![group("backend"), group("backend")],
                items: vec![],
            })
            .await;

        assert!(matches!(result, Err(ResumeError::DuplicateGroup { .. })));
    }
}
