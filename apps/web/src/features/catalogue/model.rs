use serde::{Deserialize, Serialize};

use crate::i18n::{Locale, td_string};
use crate::shared::i18n::Bilingual;

/// What an item of the catalogue is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Kind {
    #[default]
    Experience,
    Education,
    Certification,
    Skill,
}

impl Kind {
    #[cfg(feature = "ssr")]
    pub(crate) const ALL: [Self; 4] = [
        Self::Experience,
        Self::Education,
        Self::Certification,
        Self::Skill,
    ];

    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::Experience => "experience",
            Self::Education => "education",
            Self::Certification => "certification",
            Self::Skill => "skill",
        }
    }

    /// The items of the kind, as a tab names them.
    pub(crate) fn plural(self, locale: Locale) -> &'static str {
        match self {
            Self::Experience => td_string!(locale, catalogue.kinds.experience),
            Self::Education => td_string!(locale, catalogue.kinds.education),
            Self::Certification => td_string!(locale, catalogue.kinds.certification),
            Self::Skill => td_string!(locale, catalogue.kinds.skill),
        }
    }

    /// Whether its items are dated and tied to an organisation; a skill is
    /// put in a group instead.
    pub(crate) fn is_dated(self) -> bool {
        self != Self::Skill
    }
}

/// The profile in one language; a blank field is none.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ProfileText {
    pub(crate) title: String,
    pub(crate) tagline: String,
    pub(crate) summary: String,
    pub(crate) location: String,
    /// One per line.
    pub(crate) highlights: String,
}

/// An item in one language.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ItemText {
    pub(crate) title: String,
    pub(crate) subtitle: String,
    pub(crate) place: String,
    pub(crate) summary: String,
    /// One per line.
    pub(crate) highlights: String,
}

/// What an angle says instead of the item's own summary and highlights.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct AngleText {
    pub(crate) summary: String,
    /// One per line.
    pub(crate) highlights: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct AngleEntry {
    pub(crate) name: String,
    pub(crate) texts: Bilingual<AngleText>,
}

/// An item of the catalogue as the owner edits it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ItemEntry {
    /// `None` until it is saved.
    pub(crate) slug: Option<String>,
    pub(crate) kind: Kind,
    pub(crate) organisation: String,
    /// `YYYY-MM`.
    pub(crate) started: String,
    /// `YYYY-MM`; blank while it goes on.
    pub(crate) ended: String,
    /// The slug of a skill's group.
    pub(crate) group: String,
    /// Slugs of the portfolio's technologies, separated by commas.
    pub(crate) technologies: String,
    pub(crate) link: String,
    pub(crate) texts: Bilingual<ItemText>,
    pub(crate) angles: Vec<AngleEntry>,
}

/// A group of skills.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct GroupEntry {
    /// `None` until it is saved.
    pub(crate) slug: Option<String>,
    pub(crate) names: Bilingual<String>,
}

/// All the owner edits of their résumé.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct CatalogueView {
    pub(crate) profile: Bilingual<ProfileText>,
    pub(crate) groups: Vec<GroupEntry>,
    pub(crate) items: Vec<ItemEntry>,
}

/// The lines of a text area, blank ones left out.
#[cfg(any(test, feature = "ssr"))]
pub(super) fn lines(text: &str) -> Vec<String> {
    split(text, '\n')
}

#[cfg(any(test, feature = "ssr"))]
pub(super) fn split(text: &str, separator: char) -> Vec<String> {
    text.split(separator)
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(feature = "ssr")]
mod from_dto {
    use resume_application::catalogue::{CatalogueDto, ItemDto};

    use super::{
        AngleEntry, AngleText, CatalogueView, GroupEntry, ItemEntry, ItemText, Kind, ProfileText,
    };
    use crate::shared::i18n::Bilingual;

    impl From<ItemDto> for ItemEntry {
        fn from(item: ItemDto) -> Self {
            Self {
                slug: Some(item.slug),
                kind: Kind::ALL
                    .into_iter()
                    .find(|kind| kind.code() == item.kind)
                    .unwrap_or_default(),
                organisation: item.organisation.unwrap_or_default(),
                started: item.started.unwrap_or_default(),
                ended: item.ended.unwrap_or_default(),
                group: item.group.unwrap_or_default(),
                technologies: item.technologies.join(", "),
                link: item.link.unwrap_or_default(),
                texts: Bilingual::of(item.texts.into_iter().map(|text| {
                    (
                        text.language,
                        ItemText {
                            title: text.title,
                            subtitle: text.subtitle.unwrap_or_default(),
                            place: text.place.unwrap_or_default(),
                            summary: text.summary.unwrap_or_default(),
                            highlights: text.highlights.join("\n"),
                        },
                    )
                })),
                angles: item
                    .angles
                    .into_iter()
                    .map(|angle| AngleEntry {
                        name: angle.name,
                        texts: Bilingual::of(angle.texts.into_iter().map(|text| {
                            (
                                text.language,
                                AngleText {
                                    summary: text.summary.unwrap_or_default(),
                                    highlights: text.highlights.join("\n"),
                                },
                            )
                        })),
                    })
                    .collect(),
            }
        }
    }

    impl From<CatalogueDto> for CatalogueView {
        fn from(catalogue: CatalogueDto) -> Self {
            Self {
                profile: Bilingual::of(catalogue.profile.into_iter().map(|text| {
                    (
                        text.language,
                        ProfileText {
                            title: text.title,
                            tagline: text.tagline,
                            summary: text.summary,
                            location: text.location.unwrap_or_default(),
                            highlights: text.highlights.join("\n"),
                        },
                    )
                })),
                groups: catalogue
                    .groups
                    .into_iter()
                    .map(|group| GroupEntry {
                        slug: Some(group.slug),
                        names: Bilingual::of(group.names),
                    })
                    .collect(),
                items: catalogue.items.into_iter().map(ItemEntry::from).collect(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_area_gives_its_written_lines() {
        assert_eq!(lines(" One \n\n Two\n"), ["One", "Two"]);
        assert_eq!(split("rust, sql ,", ','), ["rust", "sql"]);
    }
}
