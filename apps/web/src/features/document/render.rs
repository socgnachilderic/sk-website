use sk_document::{Block, ContentKind, Document};

use super::model::{BlockView, anchor};
use crate::server::highlight::highlight;

/// The blocks of `document`, a content of `kind`, ready to show. `drawing` gives the SVG of a
/// drawing by its name; a figure whose drawing is missing is left out.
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
            })
        })
        .collect()
}
