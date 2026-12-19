use leptos::prelude::*;

use crate::features::portfolio::{BlockView, InlineView};
use crate::i18n::{t_string, use_i18n};

/// The blocks of a story, in order.
#[component]
pub(super) fn Blocks(blocks: Vec<BlockView>) -> impl IntoView {
    blocks.into_iter().map(block).collect_view()
}

/// Who a section is kept for, beside its title: the owner sees it on every
/// section the public does not, a recruiter on those meant for them.
#[component]
fn KeptTag(kept: String) -> impl IntoView {
    let i18n = use_i18n();
    let private = kept == "private";
    view! {
        <span class="section-kept">
            {move || {
                if private {
                    t_string!(i18n, case_study.kept_private)
                } else {
                    t_string!(i18n, case_study.kept_restricted)
                }
            }}
        </span>
    }
}

fn block(block: BlockView) -> AnyView {
    match block {
        BlockView::Heading {
            level: 2,
            text,
            anchor,
            kept,
        } => view! { <h2 id=anchor>{text}{kept.map(|kept| view! { <KeptTag kept /> })}</h2> }
            .into_any(),
        BlockView::Heading { text, anchor, .. } => view! { <h3 id=anchor>{text}</h3> }.into_any(),
        BlockView::Paragraph(children) => view! { <p>{inlines(children)}</p> }.into_any(),
        BlockView::List { ordered, items } => {
            let items = items
                .into_iter()
                .map(|item| view! { <li>{inlines(item)}</li> })
                .collect_view();
            if ordered {
                view! { <ol>{items}</ol> }.into_any()
            } else {
                view! { <ul>{items}</ul> }.into_any()
            }
        }
        // The server escaped the source and coloured it with spans.
        BlockView::Code { language, html } => view! {
            <pre class="code-block" data-language=language>
                <code inner_html=html></code>
            </pre>
        }
        .into_any(),
        // The drawing was checked when imported: no script, no outside link.
        BlockView::Figure { svg, alt, caption } => view! {
            <figure class="diagram">
                <div class="diagram-art" role="img" aria-label=alt inner_html=svg></div>
                {caption.map(|caption| view! { <figcaption>{caption}</figcaption> })}
            </figure>
        }
        .into_any(),
        BlockView::Quote(children) => view! {
            <blockquote>
                <p>{inlines(children)}</p>
            </blockquote>
        }
        .into_any(),
    }
}

fn inlines(children: Vec<InlineView>) -> AnyView {
    children.into_iter().map(inline).collect_view().into_any()
}

fn inline(inline: InlineView) -> AnyView {
    match inline {
        InlineView::Text(text) => text.into_any(),
        InlineView::Strong(children) => view! { <strong>{inlines(children)}</strong> }.into_any(),
        InlineView::Emphasis(children) => view! { <em>{inlines(children)}</em> }.into_any(),
        InlineView::Code(text) => view! { <code>{text}</code> }.into_any(),
        InlineView::Link { href, children } => {
            let outside = href.starts_with("http");
            view! {
                <a href=href rel=outside.then_some("noopener noreferrer")>
                    {inlines(children)}
                </a>
            }
            .into_any()
        }
    }
}
