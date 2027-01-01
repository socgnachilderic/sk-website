use std::collections::BTreeMap;

use portfolio_domain::{CaseStudy, Document, Slug, Technology};
use serde::{Deserialize, Serialize};
use sk_kernel::{Actor, Language, Visibility};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TechnologyDto {
    pub slug: String,
    pub name: String,
}

impl From<&Technology> for TechnologyDto {
    fn from(technology: &Technology) -> Self {
        Self {
            slug: technology.slug().to_string(),
            name: technology.name().to_owned(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FigureDto {
    pub value: String,
    pub label: String,
}

/// What a recruiter judges a project on in thirty seconds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaseStudySummary {
    pub slug: String,
    /// `personal`, `client` or `employer`.
    pub kind: String,
    pub title: String,
    pub tagline: String,
    pub role: String,
    /// `YYYY-MM`.
    pub started: String,
    /// `YYYY-MM`, or `None` while it goes on.
    pub ended: Option<String>,
    pub team_size: u16,
    /// Who may read it; the owner sees the others marked.
    pub visibility: Visibility,
    pub figures: Vec<FigureDto>,
    pub main_technologies: Vec<TechnologyDto>,
    /// The visual, an SVG drawing put as is in the page.
    pub visual: String,
    pub visual_alt: String,
}

/// A whole case study, in one language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaseStudyDto {
    pub summary: CaseStudySummary,
    /// Every technology, main ones first.
    pub technologies: Vec<TechnologyDto>,
    pub body: Document,
    /// The drawings the body shows, by name: SVG put as is in the page.
    pub diagrams: BTreeMap<String, String>,
}

/// A value to filter on, and how many case studies have it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FacetDto {
    pub slug: String,
    pub name: String,
    pub count: usize,
}

/// The list of projects: those that match the filter, and every value the
/// filter offers among the projects the reader may see.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaseStudyList {
    pub case_studies: Vec<CaseStudySummary>,
    pub technologies: Vec<FacetDto>,
    /// Kinds of project, by code (`personal`, `client`, `employer`).
    pub kinds: Vec<FacetDto>,
}

/// A technology and every project that uses it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TechnologyPage {
    pub technology: TechnologyDto,
    pub case_studies: Vec<CaseStudySummary>,
}

/// Names a technology for the DTOs; one the repository forgot keeps its slug.
pub(crate) fn technology_dto(
    technologies: &[Technology],
    slug: &portfolio_domain::Slug,
) -> TechnologyDto {
    technologies
        .iter()
        .find(|technology| technology.slug() == slug)
        .map_or_else(
            || TechnologyDto {
                slug: slug.to_string(),
                name: slug.to_string(),
            },
            TechnologyDto::from,
        )
}

pub(crate) fn summary(
    case_study: &CaseStudy,
    language: Language,
    technologies: &[Technology],
) -> CaseStudySummary {
    let text = case_study.translation(language);
    let period = case_study.period();
    CaseStudySummary {
        slug: case_study.slug().to_string(),
        kind: case_study.kind().code().to_owned(),
        title: text.title().to_owned(),
        tagline: text.tagline().to_owned(),
        role: text.role().to_owned(),
        started: period.start().to_string(),
        ended: period.end().map(|end| end.to_string()),
        team_size: case_study.team_size(),
        visibility: case_study.visibility(),
        figures: text
            .figures()
            .iter()
            .map(|figure| FigureDto {
                value: figure.value().to_owned(),
                label: figure.label().to_owned(),
            })
            .collect(),
        main_technologies: case_study
            .technologies()
            .iter()
            .filter(|used| used.main)
            .map(|used| technology_dto(technologies, &used.technology))
            .collect(),
        visual: case_study.visual().as_str().to_owned(),
        visual_alt: text.visual_alt().to_owned(),
    }
}

pub(crate) fn whole(
    case_study: &CaseStudy,
    language: Language,
    technologies: &[Technology],
    actor: &Actor,
) -> CaseStudyDto {
    // The sections kept from the reader, and the drawings they show, never
    // leave the server.
    let body = case_study.translation(language).body().seen_by(actor);
    let diagrams = body
        .diagrams()
        .filter_map(|name| case_study.diagram(name))
        .map(|diagram| {
            (
                diagram.name().to_string(),
                diagram.svg().as_str().to_owned(),
            )
        })
        .collect();
    let mut used = case_study.technologies().to_vec();
    used.sort_by_key(|used| !used.main);
    CaseStudyDto {
        summary: summary(case_study, language, technologies),
        technologies: used
            .iter()
            .map(|used| technology_dto(technologies, &used.technology))
            .collect(),
        body,
        diagrams,
    }
}

/// A case study in the owner's list: its title in each language and who
/// may read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseStudyLine {
    pub slug: Slug,
    pub titles: Vec<(Language, String)>,
    pub visibility: Visibility,
    /// `YYYY-MM`.
    pub started: String,
    /// The client's project it is drawn from.
    pub client_project: Option<uuid::Uuid>,
}

/// One language of a case study, as the editor opens it: its title, its
/// whole text (every section, whoever may read it) and the drawings it may
/// show, by name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditableCaseStudy {
    pub slug: Slug,
    pub title: String,
    pub visibility: Visibility,
    pub body: Document,
    pub drawings: Vec<(String, String)>,
}
