//! What the editor shows is what is published: the same document, drawn
//! by the block editor and by the published page, gives the same elements
//! around the same text.

use leptos::prelude::*;
use sk_document::ContentKind;
use sk_document::markdown::to_document;

use super::editor::model::{Content, Ids, blocks_of, elements, inline_html};
use super::{DocumentBlocks, shown_blocks};

const SOURCE: &str = "\
## Why a block editor

A paragraph with **bold**, *italic*, `code` and [a link](/en/method).

### Lists

- first item
- second **item**

1. one
2. two

> A quote, as readers see it.
";

/// The published page, without what only it carries: hydration markers
/// and the titles' anchors.
fn published(source: &str) -> String {
    let document = to_document(source).expect("a document");
    let blocks = shown_blocks(&document, ContentKind::Articles, |_| None);
    let html = Owner::new().with(|| view! { <DocumentBlocks blocks /> }.to_html());
    let mut kept = String::new();
    let mut rest = html.as_str();

    while let Some(start) = rest.find("<!--") {
        kept.push_str(&rest[..start]);
        let end = rest[start..].find("-->").expect("a closed comment");
        rest = &rest[start + end + 3..];
    }

    kept.push_str(rest);
    let kept = kept.replace("<!>", "");
    let mut bare = String::new();
    let mut rest = kept.as_str();

    while let Some(start) = rest.find(" id=\"") {
        bare.push_str(&rest[..start]);
        let end = rest[start + 5..].find('"').expect("a closed attribute");
        rest = &rest[start + 5 + end + 1..];
    }

    bare.push_str(rest);
    bare
}

/// The editor's blocks, drawn with the elements it gives them; the lists
/// it draws one per item read as one.
fn edited(source: &str) -> String {
    let document = to_document(source).expect("a document");
    let mut html = String::new();

    for block in blocks_of(&document, &mut Ids::default()) {
        let Content::Text { kind, inlines } = block.content else {
            panic!("only text in this document");
        };

        let (around, tag) = elements(kind);
        let (open, close) = around.map_or_else(Default::default, |around| {
            (format!("<{around}>"), format!("</{around}>"))
        });
        html.push_str(&open);
        html.push_str(&["<", tag, ">", &inline_html(&inlines), "</", tag, ">"].concat());
        html.push_str(&close);
    }

    html.replace("</ul><ul>", "").replace("</ol><ol>", "")
}

#[test]
fn the_editor_draws_the_elements_readers_get() {
    assert_eq!(edited(SOURCE), published(SOURCE));
}
