use std::cmp::Reverse;
use std::collections::BTreeSet;
use std::sync::Arc;

use resume_domain::{CatalogueItem, CatalogueRepository, ItemKind};
use sk_kernel::{Language, QueryHandler, Slug};

use super::{EntryDto, ProfileTextDto, ResumeDto, SkillDto, SkillGroupDto};
use crate::ResumeError;

/// Reads the public résumé in a language, told from an angle (`backend`,
/// `devops`…) when one is given: items told from it use that text.
#[derive(Debug, Clone)]
pub struct GetResume {
    pub language: Language,
    pub angle: Option<Slug>,
}

#[derive(Debug)]
pub struct GetResumeHandler<R> {
    catalogue: Arc<R>,
}

impl<R> GetResumeHandler<R> {
    pub fn new(catalogue: Arc<R>) -> Self {
        Self { catalogue }
    }
}

impl<R: CatalogueRepository> QueryHandler<GetResume> for GetResumeHandler<R> {
    type Output = ResumeDto;
    type Error = ResumeError;

    async fn handle(&self, query: GetResume) -> Result<ResumeDto, ResumeError> {
        let GetResume { language, angle } = query;
        let profile = self.catalogue.profile().await?;
        let groups = self.catalogue.skill_groups().await?;
        let items = self.catalogue.items().await?;

        let entries = |kind: ItemKind| {
            let mut of_kind: Vec<&CatalogueItem> =
                items.iter().filter(|item| item.kind() == kind).collect();
            // A stable sort: items of the same month keep the file's order.
            of_kind.sort_by_key(|item| Reverse(item.facts().period.map(sk_kernel::Period::start)));
            of_kind
                .into_iter()
                .map(|item| EntryDto::new(item, language, angle.as_ref()))
                .collect()
        };
        let skill_groups = groups
            .iter()
            .map(|group| SkillGroupDto {
                slug: group.slug().to_string(),
                name: group.name(language).to_owned(),
                skills: items
                    .iter()
                    .filter(|item| item.kind() == ItemKind::Skill)
                    .filter(|item| item.facts().group.as_ref() == Some(group.slug()))
                    .map(|item| {
                        let text = item.text(language);
                        SkillDto {
                            slug: item.slug().to_string(),
                            name: text.title().to_owned(),
                            level: text.summary().map(str::to_owned),
                            technology: item.facts().technologies.first().map(ToString::to_string),
                        }
                    })
                    .collect(),
            })
            .filter(|group: &SkillGroupDto| !group.skills.is_empty())
            .collect();
        let angles: BTreeSet<String> = items
            .iter()
            .flat_map(CatalogueItem::angles)
            .map(|angle| angle.name().to_string())
            .collect();

        Ok(ResumeDto {
            profile: profile.map(|profile| ProfileTextDto::new(language, profile.text(language))),
            experiences: entries(ItemKind::Experience),
            education: entries(ItemKind::Education),
            certifications: entries(ItemKind::Certification),
            skill_groups,
            angles: angles.into_iter().collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::InMemoryCatalogue;
    use crate::testing::build::{course, experience, group, profile, skill, slug};

    async fn catalogue() -> Arc<InMemoryCatalogue> {
        let catalogue = Arc::new(InMemoryCatalogue::default());
        catalogue
            .save_profile(&profile("Engineer"))
            .await
            .expect("saved");
        catalogue
            .save_skill_group(&group("languages"), 1)
            .await
            .expect("saved");
        catalogue
            .save_skill_group(&group("backend"), 0)
            .await
            .expect("saved");
        catalogue
            .save_skill_group(&group("empty"), 2)
            .await
            .expect("saved");
        let items = [
            experience("smartds", "2021-08", &[]),
            experience("applite", "2025-05", &["devops"]),
            course("utt", "2021-01"),
            skill("french", "languages", None),
            skill("rust", "backend", Some("rust")),
            skill("kotlin", "backend", Some("kotlin")),
        ];

        for (position, item) in (0..).zip(items.iter()) {
            catalogue.save_item(item, position).await.expect("saved");
        }

        catalogue
    }

    #[tokio::test]
    async fn the_resume_lists_the_newest_first_and_skills_by_group() {
        let resume = GetResumeHandler::new(catalogue().await)
            .handle(GetResume {
                language: Language::French,
                angle: None,
            })
            .await
            .expect("read");

        let slugs = |entries: &[EntryDto]| {
            entries
                .iter()
                .map(|entry| entry.slug.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(slugs(&resume.experiences), ["applite", "smartds"]);
        assert_eq!(slugs(&resume.education), ["utt"]);
        assert_eq!(resume.experiences[1].ended, None);
        let groups: Vec<(&str, Vec<&str>)> = resume
            .skill_groups
            .iter()
            .map(|group| {
                (
                    group.slug.as_str(),
                    group
                        .skills
                        .iter()
                        .map(|skill| skill.slug.as_str())
                        .collect(),
                )
            })
            .collect();
        assert_eq!(
            groups,
            [
                ("backend", vec!["rust", "kotlin"]),
                ("languages", vec!["french"])
            ]
        );
        assert_eq!(
            resume.skill_groups[0].skills[0].technology.as_deref(),
            Some("rust")
        );
        assert_eq!(
            resume.profile.map(|profile| profile.title),
            Some("Engineer".to_owned())
        );
        assert_eq!(resume.angles, ["devops"]);
    }

    #[tokio::test]
    async fn an_angle_tells_the_items_it_was_written_for() {
        let resume = GetResumeHandler::new(catalogue().await)
            .handle(GetResume {
                language: Language::English,
                angle: Some(slug("devops")),
            })
            .await
            .expect("read");

        assert_eq!(resume.experiences[0].highlights, ["devops work"]);
        assert_eq!(resume.experiences[1].highlights, ["general work"]);
    }
}
