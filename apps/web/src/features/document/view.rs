use leptos::prelude::*;
use sk_document::{Block, Inline, Tone};

use super::BlockView;
use super::model::TechnologyCard;
use crate::app::routes::Detail;
use crate::i18n::{Locale, t_string, td_string, use_i18n};

/// The blocks of a document, in order. Put them in a `.prose` element.
#[component]
pub(crate) fn DocumentBlocks(blocks: Vec<BlockView>) -> impl IntoView {
    blocks.into_iter().map(block).collect_view()
}

/// Says that what is drawn below was written by a reader of the site: the
/// owner does not vouch for its links.
#[derive(Debug, Clone, Copy)]
struct WrittenByReader;

/// What a reader wrote, drawn like the rest. Put it in a `.prose` element.
#[component]
pub(crate) fn ReaderBlocks(blocks: Vec<BlockView>) -> impl IntoView {
    provide_context(WrittenByReader);
    view! { <DocumentBlocks blocks /> }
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
                    t_string!(i18n, document.kept_private)
                } else {
                    t_string!(i18n, document.kept_restricted)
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
        BlockView::Image {
            src,
            alt,
            caption,
            width,
            height,
        } => view! {
            <figure class="picture">
                <img src=src alt=alt width=width height=height loading="lazy" decoding="async" />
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
        // The server drew it from the owner's LaTeX, every text escaped.
        BlockView::Formula { mathml, caption } => view! {
            <figure class="formula">
                <div class="formula-art" inner_html=mathml></div>
                {caption.map(|caption| view! { <figcaption>{caption}</figcaption> })}
            </figure>
        }
        .into_any(),
        // The server drew it from the owner's Typst: shapes only.
        BlockView::Drawing { svg, alt, caption } => view! {
            <figure class="diagram typeset">
                <div class="diagram-art" role="img" aria-label=alt inner_html=svg></div>
                {caption.map(|caption| view! { <figcaption>{caption}</figcaption> })}
            </figure>
        }
        .into_any(),
        BlockView::Plain(block) => plain(block),
        BlockView::Technology(card) => view! { <TechnologyBlock card /> }.into_any(),
    }
}

/// The blocks shown as they are written.
fn plain(block: Block) -> AnyView {
    match block {
        Block::Callout { tone, paragraphs } => {
            view! { <CalloutBlock tone paragraphs /> }.into_any()
        }
        Block::KeyFigure { value, label } => view! {
            <p class="key-figure">
                <strong>{value}</strong>
                <span>{label}</span>
            </p>
        }
        .into_any(),
        Block::Decision {
            choice,
            reason,
            alternatives,
        } => view! { <DecisionBlock choice reason alternatives /> }.into_any(),
        Block::BeforeAfter { before, after } => {
            view! { <BeforeAfterBlock before after /> }.into_any()
        }
        Block::Timeline { steps } => {
            let steps = steps
                .into_iter()
                .map(|step| {
                    view! {
                        <li>
                            <span class="timeline-when">{step.when}</span>
                            <p>{step.what}</p>
                        </li>
                    }
                })
                .collect_view();
            view! { <ol class="timeline">{steps}</ol> }.into_any()
        }
        // The other blocks have a view of their own.
        _ => ().into_any(),
    }
}

/// What a callout is, told above it.
pub(super) fn tone_name(tone: Tone, locale: Locale) -> &'static str {
    match tone {
        Tone::Note => td_string!(locale, document.tones.note),
        Tone::Warning => td_string!(locale, document.tones.warning),
        Tone::Exercise => td_string!(locale, document.tones.exercise),
    }
}

#[component]
fn CalloutBlock(tone: Tone, paragraphs: Vec<Vec<Inline>>) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <aside class="callout" data-tone=tone.code()>
            <span class="callout-name">{move || tone_name(tone, i18n.get_locale())}</span>
            {paragraphs
                .into_iter()
                .map(|paragraph| view! { <p>{inlines(paragraph)}</p> })
                .collect_view()}
        </aside>
    }
}

#[component]
fn DecisionBlock(choice: String, reason: String, alternatives: Option<String>) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <section class="decision">
            <span class="fact-name">{move || t_string!(i18n, document.decision)}</span>
            <p class="decision-choice">{choice}</p>
            <dl>
                <div>
                    <dt>{move || t_string!(i18n, document.reason)}</dt>
                    <dd>{reason}</dd>
                </div>
                {alternatives.map(|alternatives| view! {
                    <div>
                        <dt>{move || t_string!(i18n, document.alternatives)}</dt>
                        <dd>{alternatives}</dd>
                    </div>
                })}
            </dl>
        </section>
    }
}

#[component]
fn BeforeAfterBlock(before: String, after: String) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <dl class="before-after">
            <div>
                <dt>{move || t_string!(i18n, document.before)}</dt>
                <dd>{before}</dd>
            </div>
            <div class="after">
                <dt>{move || t_string!(i18n, document.after)}</dt>
                <dd>{after}</dd>
            </div>
        </dl>
    }
}

/// A technology, leading to the projects that use it when the reader may
/// see some.
#[component]
fn TechnologyBlock(card: TechnologyCard) -> impl IntoView {
    let i18n = use_i18n();
    let TechnologyCard {
        slug,
        name,
        note,
        projects,
    } = card;
    view! {
        <section class="technology-card">
            <span class="fact-name">{move || t_string!(i18n, document.technology)}</span>
            <p class="technology-name">{name}</p>
            {note.map(|note| view! { <p>{note}</p> })}
            {(projects > 0).then(|| view! {
                <a href=move || Detail::Technology.path(i18n.get_locale(), &slug)>
                    {move || t_string!(i18n, document.projects, count = projects).to_string()}
                </a>
            })}
        </section>
    }
}

fn inlines(children: Vec<Inline>) -> AnyView {
    children.into_iter().map(inline).collect_view().into_any()
}

fn inline(inline: Inline) -> AnyView {
    match inline {
        Inline::Text { text } => text.into_any(),
        Inline::Strong { children } => view! { <strong>{inlines(children)}</strong> }.into_any(),
        Inline::Emphasis { children } => view! { <em>{inlines(children)}</em> }.into_any(),
        Inline::Code { text } => view! { <code>{text}</code> }.into_any(),
        Inline::Link { href, children } => {
            let rel = href.starts_with("http").then(|| {
                if use_context::<WrittenByReader>().is_some() {
                    "noopener noreferrer nofollow ugc"
                } else {
                    "noopener noreferrer"
                }
            });
            view! {
                <a href=href rel=rel>
                    {inlines(children)}
                </a>
            }
            .into_any()
        }
    }
}
