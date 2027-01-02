//! A case study begun from a client's project, once the client agreed, and
//! who reads the case studies.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use sk_kernel::Visibility;

use crate::i18n::Locale;
use crate::shared::error::AppError;
use crate::shared::i18n::Bilingual;

/// What a case study says in one language, at its head.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct StudyWords {
    pub(crate) title: String,
    pub(crate) tagline: String,
    pub(crate) role: String,
    /// What the figure measures.
    pub(crate) figure_label: String,
}

impl StudyWords {
    fn is_complete(&self) -> bool {
        [&self.title, &self.tagline, &self.role, &self.figure_label]
            .iter()
            .all(|words| !words.trim().is_empty())
    }
}

/// What the owner fills to begin a case study; its text is written next, in
/// the block editor.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct StudyEntry {
    pub(crate) slug: String,
    /// `YYYY-MM`.
    pub(crate) started: String,
    /// Blank while the project goes on.
    pub(crate) ended: String,
    pub(crate) team: String,
    /// Slugs of the portfolio's technologies, separated by commas.
    pub(crate) technologies: String,
    pub(crate) figure: String,
    pub(crate) words: Bilingual<StudyWords>,
}

impl StudyEntry {
    /// The first language whose words are not all there.
    pub(crate) fn missing(&self) -> Option<Locale> {
        self.words.missing(StudyWords::is_complete)
    }
}

/// The drawing a case study starts with: a line of phases, the last one
/// reached.
#[cfg(feature = "ssr")]
const FIRST_DRAWING: &str = r#"<svg viewBox="0 0 320 240" xmlns="http://www.w3.org/2000/svg">
<path class="d-soft" d="M40 60h240M40 120h240M40 180h240"/>
<path class="d-accent" d="M52 180h54l54-60h54l54-60"/>
<circle class="d-paper d-line" cx="52" cy="180" r="9"/>
<circle class="d-paper d-line" cx="133" cy="150" r="9"/>
<circle class="d-paper d-line" cx="187" cy="120" r="9"/>
<circle class="d-dot" cx="268" cy="60" r="7"/>
</svg>"#;

/// The sections a case study starts with, in its language.
#[cfg(feature = "ssr")]
fn first_body(locale: Locale) -> Result<sk_document::Document, sk_document::DocumentError> {
    use sk_document::{Block, Document};

    use crate::i18n::td_string;

    Document::new(
        [
            td_string!(locale, studies.section_need),
            td_string!(locale, studies.section_answer),
            td_string!(locale, studies.section_result),
        ]
        .map(|text| Block::Heading {
            level: 2,
            text: text.to_owned(),
            visibility: Visibility::Public,
        })
        .to_vec(),
    )
}

/// Begins the case study of a client's project, as a draft; answers the
/// slug it is edited at.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn draft_case_study(
    project: String,
    entry: StudyEntry,
) -> Result<String, AppError> {
    use portfolio_application::commands::{DraftCaseStudy, DraftText};
    use portfolio_domain::{Period, Slug, Svg};
    use sk_kernel::CommandHandler;

    use super::writing::failure;
    use crate::i18n::td_string;
    use crate::server::session::{actor, app_state};
    use crate::shared::error::Refusal;

    let rule = |error: sk_kernel::InvalidValue| AppError::rule(&error);
    let slug: Slug = entry.slug.trim().parse().map_err(rule)?;
    let started = entry.started.parse().map_err(rule)?;

    let ended = match entry.ended.trim() {
        "" => None,
        ended => Some(ended.parse().map_err(rule)?),
    };

    let technologies = entry
        .technologies
        .split(',')
        .map(str::trim)
        .filter(|slug| !slug.is_empty())
        .map(str::parse)
        .collect::<Result<_, _>>()
        .map_err(rule)?;
    let mut texts = std::collections::BTreeMap::new();

    for locale in Locale::ALL {
        let words = entry.words.get(locale).clone();
        texts.insert(
            locale.into(),
            DraftText {
                title: words.title,
                tagline: words.tagline,
                role: words.role,
                visual_alt: td_string!(locale, studies.first_drawing).to_owned(),
                figure_label: words.figure_label,
                body: first_body(locale).map_err(|error| AppError::rule(&error))?,
            },
        );
    }

    app_state()?
        .portfolio_writer
        .handle(DraftCaseStudy {
            actor: actor().await?,
            project: project.parse().map_err(|_| AppError::not_found())?,
            slug: slug.clone(),
            period: Period::new(started, ended).map_err(rule)?,
            team_size: entry
                .team
                .trim()
                .parse()
                .map_err(|_| AppError::refused(Refusal::Unreadable))?,
            visual: Svg::parse(FIRST_DRAWING).map_err(|error| AppError::rule(&error))?,
            technologies,
            figure: entry.figure,
            texts,
        })
        .await
        .map_err(|error| failure(error, "begin a case study"))?;
    Ok(slug.to_string())
}

/// Says who reads a case study: everyone, the recruiters, or the owner.
#[server]
pub(crate) async fn show_case_study(slug: String, visibility: Visibility) -> Result<(), AppError> {
    use portfolio_application::commands::ShowCaseStudy;
    use sk_kernel::{CommandHandler, ContentTopic};

    use super::writing::failure;
    use crate::server::session::{actor, app_state};

    let state = app_state()?;
    state
        .portfolio_writer
        .handle(ShowCaseStudy {
            actor: actor().await?,
            slug: slug.parse().map_err(|_| AppError::not_found())?,
            visibility,
        })
        .await
        .map_err(|error| failure(error, "choose who reads a case study"))?;
    state.cache.forget(ContentTopic::Portfolio);
    Ok(())
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;

    #[test]
    fn a_case_study_starts_with_a_drawing_and_sections_in_both_languages() {
        portfolio_domain::Svg::parse(FIRST_DRAWING).expect("a safe drawing");

        for locale in Locale::ALL {
            assert_eq!(first_body(locale).expect("a document").blocks().len(), 3);
        }
    }

    #[test]
    fn both_languages_are_asked_for() {
        let words = StudyWords {
            title: "Stock".to_owned(),
            tagline: "Counted".to_owned(),
            role: "Architect".to_owned(),
            figure_label: "stock-outs".to_owned(),
        };
        let mut entry = StudyEntry::default();
        assert_eq!(entry.missing(), Some(Locale::ALL[0]));

        for locale in Locale::ALL {
            *entry.words.get_mut(locale) = words.clone();
        }

        assert_eq!(entry.missing(), None);
    }
}
