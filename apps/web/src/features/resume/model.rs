use serde::{Deserialize, Serialize};

/// The profile at the top of the résumé.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ProfileView {
    pub(crate) title: String,
    pub(crate) tagline: String,
    pub(crate) summary: String,
    pub(crate) location: Option<String>,
    pub(crate) highlights: Vec<String>,
}

/// A technology an entry used; `technology` is set when projects show it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct TagView {
    pub(crate) name: String,
    pub(crate) technology: Option<String>,
}

/// An experience, a course or a certification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct EntryView {
    pub(crate) slug: String,
    pub(crate) organisation: Option<String>,
    pub(crate) started: Option<String>,
    pub(crate) ended: Option<String>,
    pub(crate) title: String,
    pub(crate) subtitle: Option<String>,
    pub(crate) place: Option<String>,
    pub(crate) summary: Option<String>,
    pub(crate) highlights: Vec<String>,
    pub(crate) tags: Vec<TagView>,
    pub(crate) link: Option<String>,
}

/// A skill; `technology` is set when projects show it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SkillView {
    pub(crate) slug: String,
    pub(crate) name: String,
    pub(crate) level: Option<String>,
    pub(crate) technology: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SkillGroupView {
    pub(crate) slug: String,
    pub(crate) name: String,
    pub(crate) skills: Vec<SkillView>,
}

/// The résumé in one language, told from `angle` when it names one of
/// `angles`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub(crate) struct ResumeView {
    pub(crate) profile: Option<ProfileView>,
    pub(crate) experiences: Vec<EntryView>,
    pub(crate) education: Vec<EntryView>,
    pub(crate) certifications: Vec<EntryView>,
    pub(crate) skill_groups: Vec<SkillGroupView>,
    pub(crate) angles: Vec<String>,
    pub(crate) angle: Option<String>,
    /// The owner's phone, for signed-in recruiters only.
    pub(crate) phone: Option<String>,
}

impl ResumeView {
    /// Whether nothing was imported yet.
    pub(crate) fn is_empty(&self) -> bool {
        self.profile.is_none() && self.experiences.is_empty() && self.skill_groups.is_empty()
    }
}

#[cfg(feature = "ssr")]
mod from_dto {
    use std::collections::HashMap;

    use resume_application::catalogue::{EntryDto, ProfileTextDto, ResumeDto};

    use super::{EntryView, ProfileView, ResumeView, SkillGroupView, SkillView, TagView};

    impl From<ProfileTextDto> for ProfileView {
        fn from(text: ProfileTextDto) -> Self {
            Self {
                title: text.title,
                tagline: text.tagline,
                summary: text.summary,
                location: text.location,
                highlights: text.highlights,
            }
        }
    }

    /// Names of technologies, and which of them projects show.
    pub(crate) struct Technologies {
        /// Slug → name, from the portfolio then the skills.
        pub(crate) names: HashMap<String, String>,
        /// Slugs with at least one project the reader may see.
        pub(crate) shown: Vec<String>,
    }

    impl Technologies {
        fn linked(&self, slug: &str) -> Option<String> {
            self.shown
                .iter()
                .any(|shown| shown == slug)
                .then(|| slug.to_owned())
        }

        fn entry(&self, entry: EntryDto) -> EntryView {
            let tags = entry
                .technologies
                .iter()
                .filter_map(|slug| {
                    Some(TagView {
                        name: self.names.get(slug)?.clone(),
                        technology: self.linked(slug),
                    })
                })
                .collect();
            EntryView {
                slug: entry.slug,
                organisation: entry.organisation,
                started: entry.started,
                ended: entry.ended,
                title: entry.title,
                subtitle: entry.subtitle,
                place: entry.place,
                summary: entry.summary,
                highlights: entry.highlights,
                tags,
                link: entry.link,
            }
        }
    }

    impl ResumeView {
        /// The résumé, its technologies linked to the projects that show them.
        pub(crate) fn new(
            resume: ResumeDto,
            mut technologies: Technologies,
            angle: Option<String>,
        ) -> Self {
            for skill in resume.skill_groups.iter().flat_map(|group| &group.skills) {
                if let Some(slug) = &skill.technology {
                    technologies
                        .names
                        .entry(slug.clone())
                        .or_insert_with(|| skill.name.clone());
                }
            }

            let skill_groups = resume
                .skill_groups
                .into_iter()
                .map(|group| SkillGroupView {
                    slug: group.slug,
                    name: group.name,
                    skills: group
                        .skills
                        .into_iter()
                        .map(|skill| SkillView {
                            technology: skill
                                .technology
                                .as_deref()
                                .and_then(|slug| technologies.linked(slug)),
                            slug: skill.slug,
                            name: skill.name,
                            level: skill.level,
                        })
                        .collect(),
                })
                .collect();
            let entries = |entries: Vec<EntryDto>| {
                entries
                    .into_iter()
                    .map(|entry| technologies.entry(entry))
                    .collect()
            };
            Self {
                profile: resume.profile.map(ProfileView::from),
                experiences: entries(resume.experiences),
                education: entries(resume.education),
                certifications: entries(resume.certifications),
                skill_groups,
                angle: angle.filter(|angle| resume.angles.contains(angle)),
                angles: resume.angles,
                phone: None,
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use resume_application::catalogue::{SkillDto, SkillGroupDto};

        use super::*;

        #[test]
        fn only_technologies_with_projects_are_linked() {
            let resume = ResumeDto {
                experiences: vec![EntryDto {
                    slug: "applite".into(),
                    organisation: Some("APPLITE".into()),
                    started: Some("2025-05".into()),
                    ended: None,
                    title: "Engineer".into(),
                    subtitle: None,
                    place: None,
                    summary: None,
                    highlights: vec![],
                    technologies: vec!["kotlin".into(), "azure".into(), "cobol".into()],
                    link: None,
                }],
                skill_groups: vec![SkillGroupDto {
                    slug: "backend".into(),
                    name: "Backend".into(),
                    skills: vec![SkillDto {
                        slug: "kotlin".into(),
                        name: "Kotlin".into(),
                        level: None,
                        technology: Some("kotlin".into()),
                    }],
                }],
                angles: vec!["devops".into()],
                ..ResumeDto::default()
            };
            let technologies = Technologies {
                names: HashMap::from([("azure".into(), "Azure".into())]),
                shown: vec!["kotlin".into()],
            };

            let view = ResumeView::new(resume, technologies, Some("backend".into()));

            let tags = &view.experiences[0].tags;
            assert_eq!(
                tags.iter()
                    .map(|tag| (tag.name.as_str(), tag.technology.as_deref()))
                    .collect::<Vec<_>>(),
                [("Kotlin", Some("kotlin")), ("Azure", None)]
            );
            assert_eq!(
                view.skill_groups[0].skills[0].technology.as_deref(),
                Some("kotlin")
            );
            assert_eq!(view.angle, None, "an angle nobody wrote for is ignored");
        }
    }
}

#[cfg(feature = "ssr")]
pub(crate) use from_dto::Technologies;
