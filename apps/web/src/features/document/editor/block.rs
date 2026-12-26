//! One block on the page, drawn with the elements the published page uses,
//! so it looks as readers will see it; its text is edited in place.

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;
use sk_kernel::Visibility;

use super::dom;
use super::facts::FieldsBlock;
use super::keys::{on_code_key, on_figure_key, on_text_key};
use super::model::{
    Content, EditBlock, Picture, Shortcut, TextKind, elements, inline_html, safe_links, shortcut,
    split,
};
use super::state::{Editing, Menu, Turn};
use crate::features::document::view::tone_name;
use crate::i18n::{t_string, use_i18n};

/// The element an event happened on.
pub(super) fn target(event: &leptos::ev::Event) -> Option<Element> {
    event.current_target()?.dyn_into::<Element>().ok()
}

#[component]
pub(super) fn BlockView(block: EditBlock) -> impl IntoView {
    match block.content {
        Content::Text { kind, inlines } => {
            view! { <TextBlock id=block.id kind html=inline_html(&inlines) /> }.into_any()
        }
        Content::Code { language, source } => {
            view! { <CodeBlock id=block.id language source /> }.into_any()
        }
        Content::Figure {
            diagram,
            alt,
            caption,
        } => view! { <FigureBlock id=block.id diagram alt caption /> }.into_any(),
        Content::Image(picture) => view! { <ImageBlock id=block.id picture /> }.into_any(),
        Content::Fields(fields) => view! { <FieldsBlock id=block.id block=fields /> }.into_any(),
    }
}

/// What typing in a block of text does: keep its text, turn it when a
/// Markdown habit starts it, open the menu after `/`. What a paste brought
/// is drawn again from the blocks' model: another page's markup keeps only
/// its bold, italic, code and the links the site follows.
fn on_input(editing: Editing, id: u32, kind: TextKind, element: &Element, pasted: bool) {
    let mut inlines = dom::read_inlines(element);

    if pasted {
        inlines = safe_links(inlines);
        let selection = dom::selection_in(element);
        element.set_inner_html(&inline_html(&inlines));

        if let Some((_, end)) = selection {
            dom::select_in(element, end, end);
        }
    }

    let text = dom::read_text(element);

    if kind == TextKind::Paragraph {
        if let Some((found, length)) = shortcut(&text) {
            let (_, rest) = split(&inlines, length);

            let turn = match found {
                Shortcut::Text(kind) => Turn::Text(kind),
                Shortcut::Code => Turn::Code,
                Shortcut::Fields(kind) => Turn::Fields(kind),
            };

            editing.menu.set(None);
            editing.turn(id, turn, &rest);
            return;
        }

        if let Some(query) = text.strip_prefix('/') {
            let top = element
                .closest(".block-editor")
                .ok()
                .flatten()
                .map_or(0.0, |editor| {
                    dom::top_within(element, &editor) + f64::from(element.client_height())
                });
            editing.menu.set(Some(Menu {
                block: id,
                query: query.to_owned(),
                typed: true,
                chosen: 0,
                top,
            }));
        } else if editing.menu.with_untracked(|menu| {
            menu.as_ref()
                .is_some_and(|menu| menu.block == id && menu.typed)
        }) {
            editing.menu.set(None);
        }
    }

    editing.keep_inlines(id, inlines);
}

#[component]
fn TextBlock(id: u32, kind: TextKind, html: String) -> impl IntoView {
    let i18n = use_i18n();
    let editing = expect_context::<Editing>();
    let placeholder = move || match kind {
        TextKind::Paragraph => t_string!(i18n, editor.placeholder),
        TextKind::Heading { .. } => t_string!(i18n, editor.heading_placeholder),
        TextKind::Item { .. } => t_string!(i18n, editor.item_placeholder),
        TextKind::Quote => t_string!(i18n, editor.quote_placeholder),
        TextKind::Callout(_) => t_string!(i18n, editor.callout_placeholder),
    };
    let field = move || {
        view! {
            <EditableText id kind html=html.clone() placeholder />
        }
    };

    match elements(kind).0 {
        None => field().into_any(),
        Some("ul") => view! { <ul>{field()}</ul> }.into_any(),
        Some("ol") => view! { <ol start=move || editing.ordinal(id)>{field()}</ol> }.into_any(),
        Some("aside") => {
            let TextKind::Callout(tone) = kind else {
                return ().into_any();
            };

            // Its name stands above its first paragraph only (the sheet).
            view! {
                <aside
                    class="callout"
                    data-tone=tone.code()
                    data-name=move || tone_name(tone, i18n.get_locale())
                >
                    {field()}
                </aside>
            }
            .into_any()
        }
        Some(_) => view! { <blockquote>{field()}</blockquote> }.into_any(),
    }
}

/// The element holding the text, itself the paragraph, title or item the
/// published page shows.
#[component]
fn EditableText(
    id: u32,
    kind: TextKind,
    html: String,
    placeholder: impl Fn() -> &'static str + Send + Sync + Copy + 'static,
) -> impl IntoView {
    let i18n = use_i18n();
    let editing = expect_context::<Editing>();

    let kept = match kind {
        TextKind::Heading {
            level: 2,
            visibility: Visibility::Restricted,
        } => Some(Signal::derive(move || {
            t_string!(i18n, document.kept_restricted)
        })),
        TextKind::Heading {
            level: 2,
            visibility: Visibility::Private,
        } => Some(Signal::derive(move || {
            t_string!(i18n, document.kept_private)
        })),
        _ => None,
    };

    let input = move |event: leptos::ev::Event| {
        if let Some(element) = target(&event) {
            on_input(editing, id, kind, &element, dom::pasted(&event));
        }
    };
    let keydown = move |event: leptos::ev::KeyboardEvent| on_text_key(editing, id, kind, &event);
    let focus = move |_| editing.current.set(Some(id));
    let (_, tag) = elements(kind);
    macro_rules! editable {
        ($tag:ident) => {
            view! {
                <$tag
                    contenteditable="true"
                    data-block=id.to_string()
                    data-kept=move || kept.map(|kept| kept.get())
                    data-placeholder=placeholder
                    spellcheck="true"
                    inner_html=html
                    on:input=input
                    on:keydown=keydown
                    on:focus=focus
                ></$tag>
            }
            .into_any()
        };
    }

    match tag {
        "h2" => editable!(h2),
        "h3" => editable!(h3),
        "li" => editable!(li),
        _ => editable!(p),
    }
}

#[component]
fn CodeBlock(id: u32, language: Option<String>, source: String) -> impl IntoView {
    let i18n = use_i18n();
    let editing = expect_context::<Editing>();
    let lines = RwSignal::new(source.lines().count().max(1));
    view! {
        <div class="editor-code">
            <input
                class="editor-code-language"
                aria-label=move || t_string!(i18n, editor.code_language)
                placeholder=move || t_string!(i18n, editor.code_language)
                value=language.unwrap_or_default()
                on:input=move |event| editing.keep_code(id, None, Some(event_target_value(&event)))
            />
            <pre class="code-block">
                <textarea
                    data-block=id.to_string()
                    rows=move || lines.get()
                    spellcheck="false"
                    aria-label=move || t_string!(i18n, editor.code_label)
                    on:input=move |event| {
                        let value = event_target_value(&event);
                        lines.set(value.lines().count().max(1) + usize::from(value.ends_with('\n')));
                        editing.keep_code(id, Some(value), None);
                    }
                    on:keydown=move |event| on_code_key(editing, id, &event)
                    on:focus=move |_| editing.current.set(Some(id))
                >
                    {source}
                </textarea>
            </pre>
        </div>
    }
}

#[component]
fn FigureBlock(id: u32, diagram: String, alt: String, caption: Option<String>) -> impl IntoView {
    let i18n = use_i18n();
    let editing = expect_context::<Editing>();
    let svg = editing.drawing(&diagram);
    view! {
        <figure
            class="diagram editor-figure"
            data-block=id.to_string()
            tabindex="0"
            on:keydown=move |event| on_figure_key(editing, id, &event)
            on:focus=move |_| editing.current.set(Some(id))
        >
            {match svg {
                // The drawing was checked when imported: no script, no outside link.
                Some(svg) => view! { <div class="diagram-art" role="img" aria-label=alt inner_html=svg></div> }.into_any(),
                None => view! { <div class="diagram-art editor-missing">{diagram}</div> }.into_any(),
            }}
            {caption.map(|caption| view! { <figcaption>{caption}</figcaption> })}
            <span class="editor-figure-note">{move || t_string!(i18n, editor.figure_note)}</span>
        </figure>
    }
}

/// An image as the published page shows it, with the words that go with
/// it: a caption under it and, for readers who cannot see it, a text
/// alternative. On the image itself, the keys of a drawing apply.
#[component]
fn ImageBlock(id: u32, picture: Picture) -> impl IntoView {
    let i18n = use_i18n();
    let editing = expect_context::<Editing>();
    let Picture {
        image,
        alt,
        caption,
        width,
        height,
    } = picture;
    let shown_alt = RwSignal::new(alt.clone());
    // Enter in a field goes on writing after the image.
    let field_key = move |event: leptos::ev::KeyboardEvent| {
        if event.key() == "Enter" && !event.is_composing() {
            event.prevent_default();
            editing.add_after(id, Vec::new());
        }
    };
    view! {
        <figure
            class="picture editor-image"
            data-block=id.to_string()
            tabindex="0"
            on:keydown=move |event| {
                // Keys typed in its fields are theirs.
                if event.target() == event.current_target() {
                    on_figure_key(editing, id, &event);
                }
            }
            on:focus=move |_| editing.current.set(Some(id))
        >
            <img src=image.path(editing.kind) alt=move || shown_alt.get() width=width height=height />
            <input
                class="editor-caption"
                aria-label=move || t_string!(i18n, editor.image_caption)
                placeholder=move || t_string!(i18n, editor.image_caption)
                value=caption.unwrap_or_default()
                on:input=move |event| editing.keep_picture(id, None, Some(event_target_value(&event)))
                on:keydown=field_key
                on:focus=move |_| editing.current.set(Some(id))
            />
            <label class="editor-alt">
                <span>{move || t_string!(i18n, editor.image_alt)}</span>
                <input
                    placeholder=move || t_string!(i18n, editor.image_alt_hint)
                    value=alt
                    on:input=move |event| {
                        let alt = event_target_value(&event);
                        shown_alt.set(alt.clone());
                        editing.keep_picture(id, Some(alt), None);
                    }
                    on:keydown=field_key
                    on:focus=move |_| editing.current.set(Some(id))
                />
            </label>
        </figure>
    }
}
