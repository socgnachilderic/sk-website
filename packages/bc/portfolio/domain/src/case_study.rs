use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

use sk_document::Mask;
use sk_kernel::{Language, Visibility};
use uuid::Uuid;

use crate::error::non_empty;
use crate::{Document, Period, Slug, Svg, ValidationError};

/// For whom a project was made: what the list of projects filters on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ProjectKind {
    /// The owner's own project.
    Personal,
    /// A mission for a client.
    Client,
    /// Work as an employee.
    Employer,
}

impl ProjectKind {
    pub const ALL: [Self; 3] = [Self::Personal, Self::Client, Self::Employer];

    /// The name in addresses, content files and storage.
    pub fn code(self) -> &'static str {
        match self {
            Self::Personal => "personal",
            Self::Client => "client",
            Self::Employer => "employer",
        }
    }
}

impl FromStr for ProjectKind {
    type Err = ValidationError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.code() == value)
            .ok_or_else(|| ValidationError::UnknownKind {
                value: value.to_owned(),
            })
    }
}

impl fmt::Display for ProjectKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// A key figure of a project: `−40 %` and what it measures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Figure {
    value: String,
    label: String,
}

impl Figure {
    /// # Errors
    ///
    /// [`ValidationError::Empty`] when the value or the label is blank.
    pub fn new(value: &str, label: &str) -> Result<Self, ValidationError> {
        Ok(Self {
            value: non_empty("figure value", value)?,
            label: non_empty("figure label", label)?,
        })
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn label(&self) -> &str {
        &self.label
    }
}

/// A drawing of the case study, shown by name in its documents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagram {
    name: Slug,
    svg: Svg,
}

impl Diagram {
    pub fn new(name: Slug, svg: Svg) -> Self {
        Self { name, svg }
    }

    pub fn name(&self) -> &Slug {
        &self.name
    }

    pub fn svg(&self) -> &Svg {
        &self.svg
    }
}

/// A technology of the project, and whether it is one of the few shown
/// first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsedTechnology {
    pub technology: Slug,
    pub main: bool,
}

/// A case study as it reads in one language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseStudyTranslation {
    title: String,
    tagline: String,
    role: String,
    visual_alt: String,
    figures: Vec<Figure>,
    body: Document,
    /// Whether this text was rewritten in the workshop since it was imported.
    rewritten: bool,
}

impl CaseStudyTranslation {
    /// # Errors
    ///
    /// [`ValidationError::Empty`] when a text is blank.
    pub fn new(
        title: &str,
        tagline: &str,
        role: &str,
        visual_alt: &str,
        figures: Vec<Figure>,
        body: Document,
    ) -> Result<Self, ValidationError> {
        Ok(Self {
            title: non_empty("title", title)?,
            tagline: non_empty("tagline", tagline)?,
            role: non_empty("role", role)?,
            visual_alt: non_empty("visual description", visual_alt)?,
            figures,
            body,
            rewritten: false,
        })
    }

    /// The same text, marked as rewritten in the workshop or not.
    #[must_use]
    pub fn marked_rewritten(mut self, rewritten: bool) -> Self {
        self.rewritten = rewritten;
        self
    }

    /// Whether the owner rewrote this text in the workshop since it was
    /// imported: an import then leaves it alone unless told otherwise.
    pub fn rewritten(&self) -> bool {
        self.rewritten
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn tagline(&self) -> &str {
        &self.tagline
    }

    pub fn role(&self) -> &str {
        &self.role
    }

    /// What the visual shows, for those who cannot see it.
    pub fn visual_alt(&self) -> &str {
        &self.visual_alt
    }

    pub fn figures(&self) -> &[Figure] {
        &self.figures
    }

    pub fn body(&self) -> &Document {
        &self.body
    }
}

/// The story of one of the owner's projects, in every language of the site.
///
/// It always reads in French and in English, shows three to five main
/// technologies and one to four key figures, and every drawing its texts
/// show is provided. Its visibility says who may read it, and each section
/// of its texts may narrow it further.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseStudy {
    slug: Slug,
    kind: ProjectKind,
    period: Period,
    team_size: u16,
    visibility: Visibility,
    visual: Svg,
    technologies: Vec<UsedTechnology>,
    diagrams: Vec<Diagram>,
    translations: BTreeMap<Language, CaseStudyTranslation>,
    client_project: Option<Uuid>,
}

impl CaseStudy {
    pub const MAIN_TECHNOLOGIES: std::ops::RangeInclusive<usize> = 3..=5;
    pub const FIGURES: std::ops::RangeInclusive<usize> = 1..=4;

    /// # Errors
    ///
    /// The first rule the case study breaks, as a [`ValidationError`].
    #[expect(
        clippy::too_many_arguments,
        reason = "a case study is built once, by the import, from a file that names each part"
    )]
    pub fn new(
        slug: Slug,
        kind: ProjectKind,
        period: Period,
        team_size: u16,
        visibility: Visibility,
        visual: Svg,
        technologies: Vec<UsedTechnology>,
        diagrams: Vec<Diagram>,
        translations: BTreeMap<Language, CaseStudyTranslation>,
    ) -> Result<Self, ValidationError> {
        if team_size == 0 {
            return Err(ValidationError::EmptyTeam);
        }

        check_technologies(&technologies)?;
        check_translations(&translations)?;
        check_diagrams(&diagrams, &translations)?;
        Ok(Self {
            slug,
            kind,
            period,
            team_size,
            visibility,
            visual,
            technologies,
            diagrams,
            translations,
            client_project: None,
        })
    }

    /// The same case study, drawn from a client's project: others read it
    /// only while that client agrees.
    #[must_use]
    pub fn drawn_from(mut self, project: Uuid) -> Self {
        self.client_project = Some(project);
        self
    }

    /// The client's project it tells, when it tells one followed here.
    pub fn client_project(&self) -> Option<Uuid> {
        self.client_project
    }

    /// The same case study, for other readers.
    #[must_use]
    pub fn shown_to(mut self, visibility: Visibility) -> Self {
        self.visibility = visibility;
        self
    }

    /// The case study without the words `mask` hides: in its texts, its
    /// figures and its drawings.
    #[must_use]
    pub fn without(mut self, mask: &Mask) -> Self {
        if mask.is_empty() {
            return self;
        }

        self.visual = self.visual.without(mask);

        for diagram in &mut self.diagrams {
            diagram.svg = diagram.svg.without(mask);
        }

        for text in self.translations.values_mut() {
            for words in [
                &mut text.title,
                &mut text.tagline,
                &mut text.role,
                &mut text.visual_alt,
            ] {
                *words = mask.text(words);
            }

            for figure in &mut text.figures {
                figure.value = mask.text(&figure.value);
                figure.label = mask.text(&figure.label);
            }

            text.body = mask.document(&text.body);
        }

        self
    }

    pub fn slug(&self) -> &Slug {
        &self.slug
    }

    pub fn kind(&self) -> ProjectKind {
        self.kind
    }

    pub fn period(&self) -> Period {
        self.period
    }

    pub fn team_size(&self) -> u16 {
        self.team_size
    }

    /// Who may read it: everyone, the recruiters, or the owner alone (a
    /// draft).
    pub fn visibility(&self) -> Visibility {
        self.visibility
    }

    pub fn visual(&self) -> &Svg {
        &self.visual
    }

    /// Every technology, main ones first, in the order of the file.
    pub fn technologies(&self) -> &[UsedTechnology] {
        &self.technologies
    }

    pub fn uses(&self, technology: &Slug) -> bool {
        self.technologies
            .iter()
            .any(|used| &used.technology == technology)
    }

    pub fn diagrams(&self) -> &[Diagram] {
        &self.diagrams
    }

    pub fn diagram(&self, name: &str) -> Option<&Diagram> {
        self.diagrams
            .iter()
            .find(|diagram| diagram.name.as_str() == name)
    }

    /// The text in `language`; every language of the site has one.
    ///
    /// # Panics
    ///
    /// Never: [`CaseStudy::new`] refuses a case study without a text in
    /// every language.
    pub fn translation(&self, language: Language) -> &CaseStudyTranslation {
        self.translations
            .get(&language)
            .or_else(|| self.translations.values().next())
            .expect("a case study holds a text in every language")
    }

    pub fn translations(&self) -> &BTreeMap<Language, CaseStudyTranslation> {
        &self.translations
    }

    /// Replaces the text of `language` with `body`; the other parts of the
    /// case study stay as imported.
    ///
    /// # Errors
    ///
    /// [`ValidationError::UnknownDiagram`] when `body` shows a drawing the
    /// case study does not provide: drawings come with the import only.
    pub fn rewrite(&mut self, language: Language, body: Document) -> Result<(), ValidationError> {
        let mut translations = self.translations.clone();

        if let Some(translation) = translations.get_mut(&language) {
            translation.body = body;
            translation.rewritten = true;
        } else {
            return Err(ValidationError::MissingTranslation { language });
        }

        check_diagrams(&self.diagrams, &translations)?;
        self.translations = translations;
        Ok(())
    }
}

impl CaseStudy {
    /// Takes the texts `previous` had rewritten in the workshop in place of
    /// the imported ones, and answers the languages kept. A rewritten text
    /// showing a drawing this import no longer provides gives way to the
    /// imported one.
    pub fn keep_rewritten(&mut self, previous: &CaseStudy) -> Vec<Language> {
        let mut kept = Vec::new();

        for (language, text) in &previous.translations {
            if !text.rewritten {
                continue;
            }

            let mut translations = self.translations.clone();

            if let Some(translation) = translations.get_mut(language) {
                translation.body = text.body.clone();
                translation.rewritten = true;
            }

            if check_diagrams(&self.diagrams, &translations).is_ok() {
                self.translations = translations;
                kept.push(*language);
            }
        }

        kept
    }
}

fn check_technologies(technologies: &[UsedTechnology]) -> Result<(), ValidationError> {
    let mut seen = BTreeSet::new();

    for used in technologies {
        if !seen.insert(&used.technology) {
            return Err(ValidationError::DuplicateTechnology {
                slug: used.technology.to_string(),
            });
        }
    }

    let main = technologies.iter().filter(|used| used.main).count();

    if !CaseStudy::MAIN_TECHNOLOGIES.contains(&main) {
        return Err(ValidationError::MainTechnologies { count: main });
    }

    Ok(())
}

fn check_translations(
    translations: &BTreeMap<Language, CaseStudyTranslation>,
) -> Result<(), ValidationError> {
    for language in Language::ALL {
        let Some(translation) = translations.get(&language) else {
            return Err(ValidationError::MissingTranslation { language });
        };

        let count = translation.figures.len();

        if !CaseStudy::FIGURES.contains(&count) {
            return Err(ValidationError::Figures { language, count });
        }
    }

    let counts: BTreeSet<usize> = translations
        .values()
        .map(|translation| translation.figures.len())
        .collect();

    if counts.len() > 1 {
        return Err(ValidationError::FiguresDiffer {
            language: Language::English,
        });
    }

    Ok(())
}

fn check_diagrams(
    diagrams: &[Diagram],
    translations: &BTreeMap<Language, CaseStudyTranslation>,
) -> Result<(), ValidationError> {
    let mut names = BTreeSet::new();

    for diagram in diagrams {
        if !names.insert(diagram.name.as_str()) {
            return Err(ValidationError::DuplicateDiagram {
                name: diagram.name.to_string(),
            });
        }
    }

    for translation in translations.values() {
        if let Some(name) = translation
            .body
            .diagrams()
            .find(|name| !names.contains(name))
        {
            return Err(ValidationError::UnknownDiagram {
                name: name.to_owned(),
            });
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Block, YearMonth};

    fn slug(value: &str) -> Slug {
        value.parse().expect("a slug")
    }

    fn used(slugs: &[&str]) -> Vec<UsedTechnology> {
        slugs
            .iter()
            .map(|value| UsedTechnology {
                technology: slug(value),
                main: true,
            })
            .collect()
    }

    fn body(diagram: Option<&str>) -> Document {
        let mut blocks = vec![Block::Heading {
            level: 2,
            text: "Context".to_owned(),
            visibility: Visibility::Public,
        }];

        if let Some(name) = diagram {
            blocks.push(Block::Figure {
                diagram: name.to_owned(),
                alt: "a drawing".to_owned(),
                caption: None,
            });
        }

        Document::new(blocks).expect("a document")
    }

    fn translations(
        figures: [usize; 2],
        diagram: Option<&str>,
    ) -> BTreeMap<Language, CaseStudyTranslation> {
        Language::ALL
            .into_iter()
            .zip(figures)
            .map(|(language, count)| {
                let figures = (0..count)
                    .map(|n| Figure::new(&n.to_string(), "things").expect("a figure"))
                    .collect();
                let text = CaseStudyTranslation::new(
                    "Title",
                    "Tagline",
                    "Architect",
                    "A drawing of the system",
                    figures,
                    body(diagram),
                )
                .expect("a text");
                (language, text)
            })
            .collect()
    }

    fn case_study(
        technologies: Vec<UsedTechnology>,
        diagrams: Vec<Diagram>,
        translations: BTreeMap<Language, CaseStudyTranslation>,
    ) -> Result<CaseStudy, ValidationError> {
        let start: YearMonth = "2025-01".parse().expect("a month");
        CaseStudy::new(
            slug("sk-website"),
            ProjectKind::Personal,
            Period::new(start, None).expect("a period"),
            1,
            Visibility::Public,
            Svg::parse("<svg></svg>").expect("a drawing"),
            technologies,
            diagrams,
            translations,
        )
    }

    #[test]
    fn a_complete_case_study_is_accepted() {
        let diagram = Diagram::new(slug("layers"), Svg::parse("<svg></svg>").expect("svg"));
        let study = case_study(
            used(&["rust", "leptos", "postgresql"]),
            vec![diagram],
            translations([2, 2], Some("layers")),
        )
        .expect("valid");

        assert!(study.uses(&slug("leptos")));
        assert_eq!(study.translation(Language::English).figures().len(), 2);
        assert!(study.diagram("layers").is_some());
    }

    #[test]
    fn three_to_five_main_technologies() {
        let few = case_study(
            used(&["rust", "leptos"]),
            vec![],
            translations([1, 1], None),
        );
        let many = case_study(
            used(&["a", "b", "c", "d", "e", "f"]),
            vec![],
            translations([1, 1], None),
        );
        let twice = case_study(
            used(&["rust", "rust", "sql"]),
            vec![],
            translations([1, 1], None),
        );

        assert_eq!(few, Err(ValidationError::MainTechnologies { count: 2 }));
        assert_eq!(many, Err(ValidationError::MainTechnologies { count: 6 }));
        assert!(matches!(
            twice,
            Err(ValidationError::DuplicateTechnology { .. })
        ));
    }

    #[test]
    fn both_languages_with_the_same_figures() {
        let mut french_only = translations([1, 1], None);
        french_only.remove(&Language::English);

        assert!(matches!(
            case_study(used(&["a", "b", "c"]), vec![], french_only),
            Err(ValidationError::MissingTranslation { .. })
        ));
        assert!(matches!(
            case_study(used(&["a", "b", "c"]), vec![], translations([2, 1], None)),
            Err(ValidationError::FiguresDiffer { .. })
        ));
        assert!(matches!(
            case_study(used(&["a", "b", "c"]), vec![], translations([0, 0], None)),
            Err(ValidationError::Figures { count: 0, .. })
        ));
    }

    #[test]
    fn a_drawing_shown_must_be_provided() {
        let result = case_study(
            used(&["a", "b", "c"]),
            vec![],
            translations([1, 1], Some("layers")),
        );

        assert_eq!(
            result,
            Err(ValidationError::UnknownDiagram {
                name: "layers".to_owned()
            })
        );
    }

    #[test]
    fn kinds_read_back() {
        for kind in ProjectKind::ALL {
            assert_eq!(kind.code().parse::<ProjectKind>(), Ok(kind));
        }

        assert!("startup".parse::<ProjectKind>().is_err());
    }

    #[test]
    fn a_text_is_rewritten_with_the_drawings_it_was_given() {
        let mut case_study = CaseStudy::new(
            slug("booking"),
            ProjectKind::Personal,
            Period::new("2025-01".parse::<YearMonth>().expect("a month"), None).expect("a period"),
            1,
            Visibility::Public,
            Svg::parse("<svg></svg>").expect("a drawing"),
            used(&["rust", "leptos", "sql"]),
            vec![Diagram::new(
                slug("flow"),
                Svg::parse("<svg></svg>").expect("a drawing"),
            )],
            translations([1, 1], Some("flow")),
        )
        .expect("a case study");

        case_study
            .rewrite(Language::English, body(None))
            .expect("rewritten");
        let unknown = case_study.rewrite(Language::French, body(Some("other")));

        assert_eq!(
            case_study.translation(Language::English).body(),
            &body(None)
        );
        assert_eq!(
            case_study.translation(Language::French).body(),
            &body(Some("flow"))
        );
        assert!(matches!(
            unknown,
            Err(ValidationError::UnknownDiagram { .. })
        ));
    }
}
