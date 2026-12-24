//! Rows of the catalogue tables, and how they become domain values again.

use std::collections::{BTreeMap, HashMap};

use chrono::{Datelike, NaiveDate};
use resume_domain::{
    Angle, AngleText, CatalogueItem, ItemFacts, ItemText, ProfileText, SkillGroup, ValidationError,
};
use sk_kernel::{InvalidValue, Language, Period, RepositoryError, Slug, YearMonth};
use uuid::Uuid;

/// The first day of `month`, as stored.
pub(super) fn first_day(month: YearMonth) -> NaiveDate {
    NaiveDate::from_ymd_opt(i32::from(month.year()), u32::from(month.month()), 1)
        .expect("a valid month has a first day")
}

pub(super) fn corrupted(what: &str) -> impl Fn(ValidationError) -> RepositoryError + '_ {
    move |error| RepositoryError::CorruptedRecord(format!("{what}: {error}"))
}

fn invalid(what: &str) -> impl Fn(InvalidValue) -> RepositoryError + '_ {
    let corrupted = corrupted(what);
    move |error| corrupted(error.into())
}

fn month_of(date: NaiveDate, what: &str) -> Result<YearMonth, RepositoryError> {
    let wrong = || {
        invalid(what)(InvalidValue::Month {
            value: date.to_string(),
        })
    };
    YearMonth::new(
        u16::try_from(date.year()).map_err(|_| wrong())?,
        u8::try_from(date.month()).map_err(|_| wrong())?,
    )
    .map_err(invalid(what))
}

fn language(code: &str, what: &str) -> Result<Language, RepositoryError> {
    code.parse()
        .map_err(|_| RepositoryError::CorruptedRecord(format!("{what}: language {code}")))
}

#[derive(Debug, sqlx::FromRow)]
pub(super) struct ProfileRow {
    pub(super) language: String,
    pub(super) title: String,
    pub(super) tagline: String,
    pub(super) summary: String,
    pub(super) location: Option<String>,
    pub(super) highlights: Vec<String>,
}

impl ProfileRow {
    pub(super) fn text(&self) -> Result<(Language, ProfileText), RepositoryError> {
        let text = ProfileText::new(
            &self.title,
            &self.tagline,
            &self.summary,
            self.location.as_deref(),
            &self.highlights,
        )
        .map_err(corrupted("profile"))?;
        Ok((language(&self.language, "profile")?, text))
    }
}

#[derive(Debug, sqlx::FromRow)]
pub(super) struct GroupRow {
    pub(super) slug: String,
    pub(super) language: String,
    pub(super) name: String,
}

/// Rows of the groups, ordered by position, become groups.
pub(super) fn groups(rows: Vec<GroupRow>) -> Result<Vec<SkillGroup>, RepositoryError> {
    let mut groups: Vec<(String, BTreeMap<Language, String>)> = Vec::new();

    for row in rows {
        let language = language(&row.language, &row.slug)?;

        match groups.last_mut() {
            Some((slug, names)) if *slug == row.slug => {
                names.insert(language, row.name);
            }
            _ => groups.push((row.slug, BTreeMap::from([(language, row.name)]))),
        }
    }

    groups
        .into_iter()
        .map(|(slug, names)| {
            let what = format!("skill group {slug}");
            let slug: Slug = slug.parse().map_err(invalid(&what))?;
            SkillGroup::new(slug, &names).map_err(corrupted(&what))
        })
        .collect()
}

#[derive(Debug, sqlx::FromRow)]
pub(super) struct ItemRow {
    pub(super) catalogue_item_id: Uuid,
    pub(super) slug: String,
    pub(super) kind: String,
    pub(super) organisation: Option<String>,
    pub(super) started: Option<NaiveDate>,
    pub(super) ended: Option<NaiveDate>,
    pub(super) skill_group: Option<String>,
    pub(super) link: Option<String>,
}

#[derive(Debug, sqlx::FromRow)]
pub(super) struct ItemTextRow {
    pub(super) catalogue_item_id: Uuid,
    pub(super) language: String,
    pub(super) title: String,
    pub(super) subtitle: Option<String>,
    pub(super) place: Option<String>,
    pub(super) summary: Option<String>,
    pub(super) highlights: Vec<String>,
}

#[derive(Debug, sqlx::FromRow)]
pub(super) struct TechnologyRow {
    pub(super) catalogue_item_id: Uuid,
    pub(super) technology: String,
}

#[derive(Debug, sqlx::FromRow)]
pub(super) struct AngleRow {
    pub(super) catalogue_item_id: Uuid,
    pub(super) angle: String,
    pub(super) language: String,
    pub(super) summary: Option<String>,
    pub(super) highlights: Vec<String>,
}

/// The parts of the items read, by item.
#[derive(Debug, Default)]
pub(super) struct Parts {
    pub(super) texts: HashMap<Uuid, Vec<ItemTextRow>>,
    pub(super) technologies: HashMap<Uuid, Vec<TechnologyRow>>,
    /// Ordered by position within each item.
    pub(super) angles: HashMap<Uuid, Vec<AngleRow>>,
}

impl Parts {
    pub(super) fn new(
        texts: Vec<ItemTextRow>,
        technologies: Vec<TechnologyRow>,
        angles: Vec<AngleRow>,
    ) -> Self {
        let mut parts = Self::default();

        for row in texts {
            parts
                .texts
                .entry(row.catalogue_item_id)
                .or_default()
                .push(row);
        }

        for row in technologies {
            parts
                .technologies
                .entry(row.catalogue_item_id)
                .or_default()
                .push(row);
        }

        for row in angles {
            parts
                .angles
                .entry(row.catalogue_item_id)
                .or_default()
                .push(row);
        }

        parts
    }

    pub(super) fn item(&mut self, row: ItemRow) -> Result<CatalogueItem, RepositoryError> {
        let what = format!("catalogue item {}", row.slug);
        let id = row.catalogue_item_id;

        let period = match row.started {
            Some(started) => Some(
                Period::new(
                    month_of(started, &what)?,
                    row.ended.map(|ended| month_of(ended, &what)).transpose()?,
                )
                .map_err(invalid(&what))?,
            ),
            None => None,
        };

        let slugs = |values: Vec<String>| {
            values
                .iter()
                .map(|value| value.parse::<Slug>().map_err(invalid(&what)))
                .collect::<Result<Vec<_>, _>>()
        };
        let facts = ItemFacts {
            organisation: row.organisation,
            period,
            group: row
                .skill_group
                .map(|group| group.parse().map_err(invalid(&what)))
                .transpose()?,
            technologies: slugs(
                self.technologies
                    .remove(&id)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|row| row.technology)
                    .collect(),
            )?,
            link: row.link,
        };
        let texts = self
            .texts
            .remove(&id)
            .unwrap_or_default()
            .into_iter()
            .map(|text| {
                let item_text = ItemText::new(
                    &text.title,
                    text.subtitle.as_deref(),
                    text.place.as_deref(),
                    text.summary.as_deref(),
                    &text.highlights,
                )
                .map_err(corrupted(&what))?;
                Ok((language(&text.language, &what)?, item_text))
            })
            .collect::<Result<BTreeMap<_, _>, RepositoryError>>()?;
        let mut angles: Vec<(String, BTreeMap<Language, AngleText>)> = Vec::new();

        for angle in self.angles.remove(&id).unwrap_or_default() {
            let text = AngleText::new(angle.summary.as_deref(), &angle.highlights)
                .map_err(corrupted(&what))?;
            let language = language(&angle.language, &what)?;

            match angles.iter_mut().find(|(name, _)| *name == angle.angle) {
                Some((_, texts)) => {
                    texts.insert(language, text);
                }
                None => angles.push((angle.angle, BTreeMap::from([(language, text)]))),
            }
        }

        let angles = angles
            .into_iter()
            .map(|(name, texts)| {
                Angle::new(name.parse().map_err(invalid(&what))?, texts).map_err(corrupted(&what))
            })
            .collect::<Result<Vec<_>, RepositoryError>>()?;
        CatalogueItem::new(
            row.slug.parse().map_err(invalid(&what))?,
            row.kind.parse().map_err(corrupted(&what))?,
            facts,
            texts,
            angles,
        )
        .map_err(corrupted(&what))
    }
}
