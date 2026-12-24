//! The YAML file of the owner's profile and catalogue (see
//! `content-example/resume.yaml`).

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::Context;
use resume_application::catalogue::ImportCatalogue;
use resume_domain::{
    Angle, AngleText, CatalogueItem, ItemFacts, ItemKind, ItemText, OwnerProfile, ProfileText,
    SkillGroup,
};
use serde::Deserialize;
use sk_kernel::{Language, Period, Slug};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ResumeFile {
    /// Language code → profile.
    profile: Option<BTreeMap<String, ProfileEntry>>,
    #[serde(default)]
    skill_groups: Vec<GroupEntry>,
    #[serde(default)]
    experiences: Vec<ItemEntry>,
    #[serde(default)]
    education: Vec<ItemEntry>,
    #[serde(default)]
    certifications: Vec<ItemEntry>,
    #[serde(default)]
    skills: Vec<SkillEntry>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProfileEntry {
    title: String,
    tagline: String,
    summary: String,
    location: Option<String>,
    #[serde(default)]
    highlights: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct GroupEntry {
    slug: String,
    /// Language code → name.
    names: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ItemEntry {
    slug: String,
    organisation: String,
    /// `YYYY-MM`.
    started: String,
    /// `YYYY-MM`; left out while it goes on.
    ended: Option<String>,
    #[serde(default)]
    technologies: Vec<String>,
    link: Option<String>,
    /// Language code → text.
    texts: BTreeMap<String, TextEntry>,
    /// Angle → language code → text.
    #[serde(default)]
    angles: BTreeMap<String, BTreeMap<String, AngleEntry>>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TextEntry {
    title: String,
    subtitle: Option<String>,
    place: Option<String>,
    summary: Option<String>,
    #[serde(default)]
    highlights: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AngleEntry {
    summary: Option<String>,
    #[serde(default)]
    highlights: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SkillEntry {
    slug: String,
    group: String,
    /// The same name in every language…
    name: Option<String>,
    /// …or one per language code.
    #[serde(default)]
    names: BTreeMap<String, String>,
    /// Language code → level (« natif », « B1 »).
    #[serde(default)]
    levels: BTreeMap<String, String>,
    /// The portfolio technology it leads to.
    technology: Option<String>,
}

fn slug(value: &str) -> anyhow::Result<Slug> {
    Ok(value.parse()?)
}

fn by_language<T, U>(
    entries: BTreeMap<String, T>,
    build: impl Fn(T) -> anyhow::Result<U>,
) -> anyhow::Result<BTreeMap<Language, U>> {
    entries
        .into_iter()
        .map(|(code, entry)| Ok((code.parse::<Language>()?, build(entry)?)))
        .collect()
}

impl ResumeFile {
    pub(crate) fn read(path: &Path) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read {}", path.display()))?;
        serde_norway::from_str(&content)
            .with_context(|| format!("{} is not a valid résumé file", path.display()))
    }

    /// Validates every entry and turns the file into the import command.
    pub(crate) fn into_command(self) -> anyhow::Result<ImportCatalogue> {
        let profile = self
            .profile
            .map(|texts| {
                let texts = by_language(texts, |entry| {
                    Ok(ProfileText::new(
                        &entry.title,
                        &entry.tagline,
                        &entry.summary,
                        entry.location.as_deref(),
                        &entry.highlights,
                    )?)
                })?;
                Ok::<_, anyhow::Error>(OwnerProfile::new(texts)?)
            })
            .transpose()
            .context("in the profile")?;
        let skill_groups = self
            .skill_groups
            .into_iter()
            .map(|group| {
                let names = by_language(group.names, Ok)?;
                Ok(SkillGroup::new(slug(&group.slug)?, &names)?)
            })
            .collect::<anyhow::Result<Vec<_>>>()?;

        let mut items = Vec::new();

        for (kind, entries) in [
            (ItemKind::Experience, self.experiences),
            (ItemKind::Education, self.education),
            (ItemKind::Certification, self.certifications),
        ] {
            for entry in entries {
                let name = entry.slug.clone();
                items.push(
                    entry
                        .into_item(kind)
                        .with_context(|| format!("in `{name}`"))?,
                );
            }
        }

        for skill in self.skills {
            let name = skill.slug.clone();
            items.push(skill.into_item().with_context(|| format!("in `{name}`"))?);
        }

        Ok(ImportCatalogue {
            profile,
            skill_groups,
            items,
        })
    }
}

impl ItemEntry {
    fn into_item(self, kind: ItemKind) -> anyhow::Result<CatalogueItem> {
        let texts = by_language(self.texts, |text| {
            Ok(ItemText::new(
                &text.title,
                text.subtitle.as_deref(),
                text.place.as_deref(),
                text.summary.as_deref(),
                &text.highlights,
            )?)
        })?;
        let angles = self
            .angles
            .into_iter()
            .map(|(name, texts)| {
                let texts = by_language(texts, |text| {
                    Ok(AngleText::new(text.summary.as_deref(), &text.highlights)?)
                })?;
                Ok(Angle::new(slug(&name)?, texts)?)
            })
            .collect::<anyhow::Result<Vec<_>>>()?;
        let facts = ItemFacts {
            organisation: Some(self.organisation),
            period: Some(Period::new(
                self.started.parse()?,
                self.ended.as_deref().map(str::parse).transpose()?,
            )?),
            group: None,
            technologies: self
                .technologies
                .iter()
                .map(|value| slug(value))
                .collect::<anyhow::Result<_>>()?,
            link: self.link,
        };
        Ok(CatalogueItem::new(
            slug(&self.slug)?,
            kind,
            facts,
            texts,
            angles,
        )?)
    }
}

impl SkillEntry {
    fn into_item(self) -> anyhow::Result<CatalogueItem> {
        let mut texts = BTreeMap::new();

        for language in Language::ALL {
            let name = self
                .names
                .get(language.code())
                .or(self.name.as_ref())
                .with_context(|| format!("no {language} name"))?;
            let level = self.levels.get(language.code()).map(String::as_str);
            texts.insert(language, ItemText::new(name, None, None, level, &[])?);
        }

        let facts = ItemFacts {
            group: Some(slug(&self.group)?),
            technologies: self
                .technology
                .as_deref()
                .map(slug)
                .transpose()?
                .into_iter()
                .collect(),
            ..ItemFacts::default()
        };
        Ok(CatalogueItem::new(
            slug(&self.slug)?,
            ItemKind::Skill,
            facts,
            texts,
            vec![],
        )?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_example_file_is_valid() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content-example/resume.yaml");
        let command = ResumeFile::read(&path)
            .expect("readable")
            .into_command()
            .expect("valid");

        assert!(command.profile.is_some());
        assert!(command.items.iter().any(|item| !item.angles().is_empty()));
    }
}
