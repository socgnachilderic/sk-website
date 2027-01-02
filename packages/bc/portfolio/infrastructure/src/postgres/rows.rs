//! Rows of the portfolio tables, and the case studies rebuilt from them.

use std::collections::{BTreeMap, HashMap};

use chrono::{Datelike, NaiveDate};
use portfolio_domain::{
    CaseStudy, CaseStudyTranslation, Diagram, Document, Figure, Period, ProjectKind, Slug, Svg,
    Technology, UsedTechnology, ValidationError, YearMonth,
};
use serde::{Deserialize, Serialize};
use sk_kernel::{InvalidValue, Language, RepositoryError, Visibility};
use uuid::Uuid;

#[derive(Debug, sqlx::FromRow)]
pub(super) struct TechnologyRow {
    pub(super) slug: String,
    pub(super) name: String,
}

impl TryFrom<TechnologyRow> for Technology {
    type Error = RepositoryError;

    fn try_from(row: TechnologyRow) -> Result<Self, Self::Error> {
        let corrupted = corrupted("technology", &row.slug);
        Technology::new(
            row.slug
                .parse()
                .map_err(|error: InvalidValue| corrupted(error.into()))?,
            &row.name,
        )
        .map_err(corrupted)
    }
}

#[derive(Debug, sqlx::FromRow)]
pub(super) struct CaseStudyRow {
    pub(super) case_study_id: Uuid,
    pub(super) slug: String,
    pub(super) kind: String,
    pub(super) started: NaiveDate,
    pub(super) ended: Option<NaiveDate>,
    pub(super) team_size: i16,
    pub(super) visibility: String,
    pub(super) visual: String,
    pub(super) client_project: Option<Uuid>,
}

#[derive(Debug, sqlx::FromRow)]
pub(super) struct TranslationRow {
    pub(super) case_study_id: Uuid,
    pub(super) language: String,
    pub(super) title: String,
    pub(super) tagline: String,
    pub(super) role: String,
    pub(super) visual_alt: String,
    pub(super) figures: sqlx::types::Json<Vec<FigureJson>>,
    pub(super) body: sqlx::types::Json<Document>,
    pub(super) rewritten: bool,
}

#[derive(Debug, sqlx::FromRow)]
pub(super) struct UsedRow {
    pub(super) case_study_id: Uuid,
    pub(super) slug: String,
    pub(super) main: bool,
}

#[derive(Debug, sqlx::FromRow)]
pub(super) struct DiagramRow {
    pub(super) case_study_id: Uuid,
    pub(super) name: String,
    pub(super) svg: String,
}

/// A key figure, as stored in the `figures` column.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct FigureJson {
    pub(super) value: String,
    pub(super) label: String,
}

impl From<&Figure> for FigureJson {
    fn from(figure: &Figure) -> Self {
        Self {
            value: figure.value().to_owned(),
            label: figure.label().to_owned(),
        }
    }
}

/// The first day of the month, as stored.
pub(super) fn first_day(month: YearMonth) -> NaiveDate {
    NaiveDate::from_ymd_opt(i32::from(month.year()), u32::from(month.month()), 1)
        .expect("a valid month has a first day")
}

fn month_of(date: NaiveDate, slug: &str) -> Result<YearMonth, RepositoryError> {
    let corrupted = corrupted("case study", slug);
    let invalid = || {
        corrupted(ValidationError::from(InvalidValue::Month {
            value: date.to_string(),
        }))
    };
    YearMonth::new(
        u16::try_from(date.year()).map_err(|_| invalid())?,
        u8::try_from(date.month()).map_err(|_| invalid())?,
    )
    .map_err(|error| corrupted(error.into()))
}

fn corrupted<'a>(what: &'a str, slug: &'a str) -> impl Fn(ValidationError) -> RepositoryError + 'a {
    move |error| RepositoryError::CorruptedRecord(format!("{what} {slug}: {error}"))
}

/// The parts of the case studies read, grouped by case study.
#[derive(Debug, Default)]
pub(super) struct Parts {
    pub(super) translations: HashMap<Uuid, Vec<TranslationRow>>,
    pub(super) technologies: HashMap<Uuid, Vec<UsedRow>>,
    pub(super) diagrams: HashMap<Uuid, Vec<DiagramRow>>,
}

impl Parts {
    pub(super) fn new(
        translations: Vec<TranslationRow>,
        technologies: Vec<UsedRow>,
        diagrams: Vec<DiagramRow>,
    ) -> Self {
        let mut parts = Self::default();

        for row in translations {
            parts
                .translations
                .entry(row.case_study_id)
                .or_default()
                .push(row);
        }

        for row in technologies {
            parts
                .technologies
                .entry(row.case_study_id)
                .or_default()
                .push(row);
        }

        for row in diagrams {
            parts
                .diagrams
                .entry(row.case_study_id)
                .or_default()
                .push(row);
        }

        parts
    }

    /// Rebuilds a case study from its row and its parts.
    pub(super) fn case_study(&mut self, row: &CaseStudyRow) -> Result<CaseStudy, RepositoryError> {
        let slug = row.slug.as_str();
        let corrupted = corrupted("case study", slug);
        let translations = self
            .translations
            .remove(&row.case_study_id)
            .unwrap_or_default()
            .into_iter()
            .map(|text| translation(text, slug))
            .collect::<Result<BTreeMap<_, _>, _>>()?;
        let technologies = self
            .technologies
            .remove(&row.case_study_id)
            .unwrap_or_default()
            .into_iter()
            .map(|used| {
                Ok(UsedTechnology {
                    technology: used
                        .slug
                        .parse::<Slug>()
                        .map_err(|error| corrupted(error.into()))?,
                    main: used.main,
                })
            })
            .collect::<Result<Vec<_>, RepositoryError>>()?;
        let diagrams = self
            .diagrams
            .remove(&row.case_study_id)
            .unwrap_or_default()
            .into_iter()
            .map(|diagram| {
                Ok(Diagram::new(
                    diagram
                        .name
                        .parse()
                        .map_err(|error: InvalidValue| corrupted(error.into()))?,
                    Svg::parse(&diagram.svg).map_err(&corrupted)?,
                ))
            })
            .collect::<Result<Vec<_>, RepositoryError>>()?;
        let period = Period::new(
            month_of(row.started, slug)?,
            row.ended.map(|ended| month_of(ended, slug)).transpose()?,
        )
        .map_err(|error| corrupted(error.into()))?;
        CaseStudy::new(
            slug.parse()
                .map_err(|error: InvalidValue| corrupted(error.into()))?,
            row.kind.parse::<ProjectKind>().map_err(&corrupted)?,
            period,
            u16::try_from(row.team_size).map_err(|_| corrupted(ValidationError::EmptyTeam))?,
            row.visibility.parse::<Visibility>().map_err(|error| {
                RepositoryError::CorruptedRecord(format!("case study {slug}: {error}"))
            })?,
            Svg::parse(&row.visual).map_err(&corrupted)?,
            technologies,
            diagrams,
            translations,
        )
        .map(|case_study| match row.client_project {
            Some(project) => case_study.drawn_from(project),
            None => case_study,
        })
        .map_err(corrupted)
    }
}

fn translation(
    row: TranslationRow,
    slug: &str,
) -> Result<(Language, CaseStudyTranslation), RepositoryError> {
    let corrupted = corrupted("case study", slug);
    let language: Language = row.language.parse().map_err(|_| {
        RepositoryError::CorruptedRecord(format!("case study {slug}: language {}", row.language))
    })?;
    let figures = row
        .figures
        .0
        .iter()
        .map(|figure| Figure::new(&figure.value, &figure.label))
        .collect::<Result<Vec<_>, _>>()
        .map_err(&corrupted)?;
    let text = CaseStudyTranslation::new(
        &row.title,
        &row.tagline,
        &row.role,
        &row.visual_alt,
        figures,
        row.body
            .0
            .checked()
            .map_err(|error| corrupted(error.into()))?,
    )
    .map_err(corrupted)?
    .marked_rewritten(row.rewritten);
    Ok((language, text))
}
