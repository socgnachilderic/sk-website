use std::sync::Arc;

use portfolio_application::queries::GetTechnology;
use sk_document::{Block, ContentKind, Document};
use sk_kernel::{Actor, QueryHandler};

use super::model::{BlockView, TechnologyCard, anchor};
use crate::i18n::Locale;
use crate::server::highlight::highlight;
use crate::server::{AppState, figures};

/// The blocks of `document`, a content of `kind`, ready to show. `drawing` gives the SVG of a
/// drawing by its name; a figure that cannot be drawn is left out. The
/// technologies still need [`name_technologies`].
pub(crate) fn shown_blocks(
    document: &Document,
    kind: ContentKind,
    drawing: impl Fn(&str) -> Option<String>,
) -> Vec<BlockView> {
    document
        .blocks()
        .iter()
        .filter_map(|block| {
            Some(match block {
                Block::Heading {
                    level,
                    text,
                    visibility,
                } => BlockView::Heading {
                    level: *level,
                    text: text.clone(),
                    anchor: anchor(text),
                    kept: (!visibility.is_public()).then(|| visibility.code().to_owned()),
                },
                Block::Paragraph { children } => BlockView::Paragraph(children.clone()),
                Block::List { ordered, items } => BlockView::List {
                    ordered: *ordered,
                    items: items.clone(),
                },
                Block::Code { language, source } => BlockView::Code {
                    language: language.clone(),
                    html: highlight(language.as_deref(), source),
                },
                Block::Figure {
                    diagram,
                    alt,
                    caption,
                } => BlockView::Figure {
                    svg: drawing(diagram)?,
                    alt: alt.clone(),
                    caption: caption.clone(),
                },
                Block::Image {
                    image,
                    alt,
                    caption,
                    width,
                    height,
                } => BlockView::Image {
                    src: image.path(kind),
                    alt: alt.clone(),
                    caption: caption.clone(),
                    width: *width,
                    height: *height,
                },
                Block::Quote { children } => BlockView::Quote(children.clone()),
                Block::Formula { source, caption } => BlockView::Formula {
                    mathml: drawn(figures::formula(source))?,
                    caption: caption.clone(),
                },
                Block::Drawing {
                    source,
                    alt,
                    caption,
                } => BlockView::Drawing {
                    svg: drawn(figures::drawing(source))?,
                    alt: alt.clone(),
                    caption: caption.clone(),
                },
                Block::Callout { .. }
                | Block::KeyFigure { .. }
                | Block::Decision { .. }
                | Block::BeforeAfter { .. }
                | Block::Timeline { .. } => BlockView::Plain(block.clone()),
                Block::Technology { technology, note } => BlockView::Technology(TechnologyCard {
                    slug: technology.clone(),
                    name: technology.clone(),
                    note: note.clone(),
                    projects: 0,
                }),
            })
        })
        .collect()
}

/// What was drawn; checked when published, a drawing only fails if the way
/// it is drawn changed since.
fn drawn(result: Result<Arc<str>, String>) -> Option<String> {
    result
        .inspect_err(|why| tracing::error!(why, "a published figure cannot be drawn"))
        .ok()
        .map(|drawn| drawn.to_string())
}

/// Names the technologies of `blocks`, and links those whose page has
/// something for `actor` to see.
pub(crate) async fn name_technologies(
    blocks: &mut [BlockView],
    state: &AppState,
    actor: &Actor,
    language: Locale,
) {
    for block in blocks {
        let BlockView::Technology(card) = block else {
            continue;
        };

        if let Some((name, projects)) = technology_named(state, actor, language, &card.slug).await {
            card.name = name;
            card.projects = projects;
        }
    }
}

/// The name of the technology at `slug`, and how many projects its page
/// shows `actor`.
pub(crate) async fn technology_named(
    state: &AppState,
    actor: &Actor,
    language: Locale,
    slug: &str,
) -> Option<(String, usize)> {
    state
        .portfolio
        .handle(GetTechnology {
            actor: actor.clone(),
            language: language.into(),
            slug: slug.parse().ok()?,
        })
        .await
        .inspect_err(|error| tracing::error!(%error, "cannot read a technology of a document"))
        .ok()
        .flatten()
        .map(|page| (page.technology.name, page.case_studies.len()))
}
