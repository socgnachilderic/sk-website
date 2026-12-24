//! The folder of the portfolio's content (see `content-example/portfolio/`):
//!
//! ```text
//! technologies.yaml              every technology: slug and name
//! case-studies/<slug>/
//!     case-study.yaml            facts, and the short texts in each language
//!     fr.md, en.md               the full story, in Markdown
//!     visual.svg                 the visual shown first
//!     diagrams/<name>.svg        drawings, shown with ![…](<name>.svg)
//! ```

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::Context;
use portfolio_application::commands::ImportPortfolio;
use portfolio_domain::{
    CaseStudy, CaseStudyTranslation, Diagram, Figure, Period, Slug, Svg, Technology, UsedTechnology,
};
use serde::Deserialize;
use sk_document::markdown::to_document;
use sk_kernel::Language;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TechnologiesFile {
    technologies: Vec<TechnologyEntry>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TechnologyEntry {
    slug: String,
    name: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CaseStudyFile {
    kind: String,
    /// `YYYY-MM`.
    started: String,
    /// `YYYY-MM`; absent while the project goes on.
    ended: Option<String>,
    team_size: u16,
    /// `public`, `restricted` (signed-in recruiters) or `private` (the
    /// owner alone: a draft).
    visibility: String,
    technologies: TechnologiesEntry,
    /// Language code → short texts.
    texts: BTreeMap<String, TextsEntry>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TechnologiesEntry {
    /// The three to five shown first.
    main: Vec<String>,
    #[serde(default)]
    others: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TextsEntry {
    title: String,
    tagline: String,
    role: String,
    visual_alt: String,
    figures: Vec<FigureEntry>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FigureEntry {
    value: String,
    label: String,
}

fn read(path: &Path) -> anyhow::Result<String> {
    std::fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))
}

fn slug(value: &str) -> anyhow::Result<Slug> {
    Ok(value.parse()?)
}

/// Reads the whole folder into the import command, checking every file.
pub(crate) fn read_portfolio(folder: &Path) -> anyhow::Result<ImportPortfolio> {
    let technologies_path = folder.join("technologies.yaml");
    let technologies: TechnologiesFile = serde_norway::from_str(&read(&technologies_path)?)
        .with_context(|| {
            format!(
                "{} is not a valid technologies file",
                technologies_path.display()
            )
        })?;
    let technologies = technologies
        .technologies
        .into_iter()
        .map(|entry| Ok(Technology::new(slug(&entry.slug)?, &entry.name)?))
        .collect::<anyhow::Result<Vec<_>>>()?;

    let mut folders: Vec<PathBuf> = std::fs::read_dir(folder.join("case-studies"))
        .with_context(|| format!("cannot list {}/case-studies", folder.display()))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    folders.sort();
    let case_studies = folders
        .iter()
        .map(|folder| read_case_study(folder).with_context(|| format!("in {}", folder.display())))
        .collect::<anyhow::Result<Vec<_>>>()?;

    Ok(ImportPortfolio {
        technologies,
        case_studies,
        replace_rewritten: false,
    })
}

/// A case study's folder: its name is its slug.
fn read_case_study(folder: &Path) -> anyhow::Result<CaseStudy> {
    let name = folder
        .file_name()
        .and_then(|name| name.to_str())
        .context("the folder name is not text")?;
    let file: CaseStudyFile = serde_norway::from_str(&read(&folder.join("case-study.yaml"))?)
        .context("case-study.yaml is not valid")?;

    let mut translations = BTreeMap::new();

    for (code, texts) in file.texts {
        let language: Language = code.parse()?;
        let body = to_document(&read(&folder.join(format!("{code}.md")))?)
            .with_context(|| format!("{code}.md"))?;
        let figures = texts
            .figures
            .iter()
            .map(|figure| Figure::new(&figure.value, &figure.label))
            .collect::<Result<Vec<_>, _>>()?;
        let text = CaseStudyTranslation::new(
            &texts.title,
            &texts.tagline,
            &texts.role,
            &texts.visual_alt,
            figures,
            body,
        )?;
        translations.insert(language, text);
    }

    let technologies = file
        .technologies
        .main
        .iter()
        .map(|value| (value, true))
        .chain(file.technologies.others.iter().map(|value| (value, false)))
        .map(|(value, main)| {
            Ok(UsedTechnology {
                technology: slug(value)?,
                main,
            })
        })
        .collect::<anyhow::Result<Vec<_>>>()?;

    Ok(CaseStudy::new(
        slug(name)?,
        file.kind.parse()?,
        Period::new(
            file.started.parse()?,
            file.ended.as_deref().map(str::parse).transpose()?,
        )?,
        file.team_size,
        file.visibility.parse()?,
        Svg::parse(&read(&folder.join("visual.svg"))?).context("visual.svg")?,
        technologies,
        read_diagrams(&folder.join("diagrams"))?,
        translations,
    )?)
}

/// Every `<name>.svg` of the folder, if there is one.
fn read_diagrams(folder: &Path) -> anyhow::Result<Vec<Diagram>> {
    if !folder.is_dir() {
        return Ok(Vec::new());
    }

    let mut paths: Vec<PathBuf> = std::fs::read_dir(folder)
        .with_context(|| format!("cannot list {}", folder.display()))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "svg"))
        .collect();
    paths.sort();
    paths
        .iter()
        .map(|path| {
            let name = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .context("a drawing's name is not text")?;
            let svg = Svg::parse(&read(path)?).with_context(|| path.display().to_string())?;
            Ok(Diagram::new(slug(name)?, svg))
        })
        .collect()
}
