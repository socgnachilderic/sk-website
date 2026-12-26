//! The blocks written in fields of their own, drawn as the published page
//! draws them: a formula and a figure show their drawing above their
//! source, the blocks of a case study are written in their places.

use leptos::prelude::*;
use leptos_icons::Icon;
use sk_document::{Block, Step};

use super::fields::is_blank;
use super::keys::{on_code_key, on_field_key, on_figure_key};
use super::preview::Preview;
use super::state::Editing;
use crate::features::document::list_technologies;
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::Select;

/// What a field shows when it is empty, and names it.
type Label = fn(Locale) -> &'static str;

/// Writes an optional text: none when blank.
fn optional(text: String) -> Option<String> {
    Some(text).filter(|text| !text.is_empty())
}

#[component]
pub(super) fn FieldsBlock(id: u32, block: Block) -> impl IntoView {
    match block {
        Block::Formula { source, caption } => {
            view! { <FormulaFields id source caption /> }.into_any()
        }
        Block::Drawing {
            source,
            alt,
            caption,
        } => view! { <DrawingFields id source alt caption /> }.into_any(),
        Block::KeyFigure { value, label } => {
            view! { <KeyFigureFields id value label /> }.into_any()
        }
        Block::Decision {
            choice,
            reason,
            alternatives,
        } => view! { <DecisionFields id choice reason alternatives /> }.into_any(),
        Block::BeforeAfter { before, after } => {
            view! { <BeforeAfterFields id before after /> }.into_any()
        }
        Block::Timeline { steps } => view! { <TimelineFields id steps /> }.into_any(),
        Block::Technology { technology, note } => {
            view! { <TechnologyFields id technology note /> }.into_any()
        }
        // The other blocks are written as text.
        _ => ().into_any(),
    }
}

/// The block around its fields: on the block itself, the keys of a drawing
/// apply; those typed in its fields are theirs.
#[component]
fn Frame(id: u32, class: &'static str, children: Children) -> impl IntoView {
    let editing = expect_context::<Editing>();
    view! {
        <div
            class=format!("editor-fields {class}")
            data-block=id.to_string()
            tabindex="0"
            on:keydown=move |event| {
                if event.target() == event.current_target() {
                    on_figure_key(editing, id, &event);
                }
            }
            on:focusin=move |_| editing.current.set(Some(id))
        >
            {children()}
        </div>
    }
}

/// Text written in its place in a block: one line, or as many as it takes.
#[component]
fn Written(
    id: u32,
    value: String,
    label: Label,
    /// Keeps what is written.
    write: impl Fn(&mut Block, String) + Copy + Send + Sync + 'static,
    #[prop(optional)] class: &'static str,
    #[prop(optional)] lines: bool,
    /// The field the caret enters the block by.
    #[prop(optional)]
    first: bool,
) -> impl IntoView {
    let i18n = use_i18n();
    let editing = expect_context::<Editing>();
    let label = move || label(i18n.get_locale());
    let class = format!("editor-field {class}");
    let input = move |event| {
        let text = event_target_value(&event);
        editing.keep_fields(id, |block| write(block, text));
    };
    let key = move |event: leptos::ev::KeyboardEvent| {
        let blank = editing.blocks.with_untracked(|blocks| {
            blocks.iter().any(|block| {
                block.id == id
                    && matches!(&block.content, super::model::Content::Fields(block) if is_blank(block))
            })
        });
        on_field_key(editing, id, lines, blank, &event);
    };

    if lines {
        view! {
            <textarea
                class=class
                rows="1"
                aria-label=label
                placeholder=label
                data-first=first.then_some("")
                on:input=input
                on:keydown=key
            >
                {value}
            </textarea>
        }
        .into_any()
    } else {
        view! {
            <input
                class=class
                aria-label=label
                placeholder=label
                value=value
                data-first=first.then_some("")
                on:input=input
                on:keydown=key
            />
        }
        .into_any()
    }
}

/// The source a formula or a figure is drawn from, in the code's dress.
#[component]
fn Source(
    id: u32,
    source: String,
    label: Label,
    /// The block the preview draws, kept in step.
    shown: RwSignal<Block>,
) -> impl IntoView {
    let i18n = use_i18n();
    let editing = expect_context::<Editing>();
    let lines = RwSignal::new(source.split('\n').count());
    view! {
        <pre class="code-block">
            <textarea
                class="editor-source"
                rows=move || lines.get()
                spellcheck="false"
                aria-label=move || label(i18n.get_locale())
                placeholder=move || label(i18n.get_locale())
                data-first=""
                on:input=move |event| {
                    let text = event_target_value(&event);
                    lines.set(text.split('\n').count());
                    let write = |block: &mut Block| {
                        if let Block::Formula { source, .. } | Block::Drawing { source, .. } = block {
                            source.clone_from(&text);
                        }
                    };
                    shown.update(write);
                    editing.keep_fields(id, write);
                }
                on:keydown=move |event| on_code_key(editing, id, &event)
            >
                {source}
            </textarea>
        </pre>
    }
}

#[component]
fn Caption(id: u32, caption: Option<String>) -> impl IntoView {
    view! {
        <Written
            id
            value=caption.unwrap_or_default()
            label=|locale| td_string!(locale, editor.image_caption)
            class="editor-caption"
            write=|block, text| {
                if let Block::Formula { caption, .. } | Block::Drawing { caption, .. } = block {
                    *caption = optional(text);
                }
            }
        />
    }
}

#[component]
fn FormulaFields(id: u32, source: String, caption: Option<String>) -> impl IntoView {
    let shown = RwSignal::new(Block::Formula {
        source: source.clone(),
        caption: None,
    });
    view! {
        <Frame id class="editor-formula">
            <Preview block=shown />
            <Source id source label=|locale| td_string!(locale, editor.formula_source) shown />
            <Caption id caption />
        </Frame>
    }
}

#[component]
fn DrawingFields(id: u32, source: String, alt: String, caption: Option<String>) -> impl IntoView {
    let shown = RwSignal::new(Block::Drawing {
        source: source.clone(),
        alt: String::new(),
        caption: None,
    });
    view! {
        <Frame id class="editor-drawing">
            <Preview block=shown />
            <Source id source label=|locale| td_string!(locale, editor.drawing_source) shown />
            <Caption id caption />
            <Written
                id
                value=alt
                label=|locale| td_string!(locale, editor.image_alt_hint)
                class="editor-caption"
                write=|block, text| {
                    if let Block::Drawing { alt, .. } = block {
                        *alt = text;
                    }
                }
            />
        </Frame>
    }
}

#[component]
fn KeyFigureFields(id: u32, value: String, label: String) -> impl IntoView {
    view! {
        <Frame id class="key-figure">
            <Written
                id
                value
                label=|locale| td_string!(locale, editor.figure_value)
                class="key-figure-value"
                first=true
                write=|block, text| {
                    if let Block::KeyFigure { value, .. } = block {
                        *value = text;
                    }
                }
            />
            <Written
                id
                value=label
                label=|locale| td_string!(locale, editor.figure_label)
                write=|block, text| {
                    if let Block::KeyFigure { label, .. } = block {
                        *label = text;
                    }
                }
            />
        </Frame>
    }
}

#[component]
fn DecisionFields(
    id: u32,
    choice: String,
    reason: String,
    alternatives: Option<String>,
) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <Frame id class="decision">
            <span class="fact-name">{move || t_string!(i18n, document.decision)}</span>
            <Written
                id
                value=choice
                label=|locale| td_string!(locale, editor.decision_choice)
                class="decision-choice"
                first=true
                write=|block, text| {
                    if let Block::Decision { choice, .. } = block {
                        *choice = text;
                    }
                }
            />
            <dl>
                <div>
                    <dt>{move || t_string!(i18n, document.reason)}</dt>
                    <dd>
                        <Written
                            id
                            value=reason
                            label=|locale| td_string!(locale, editor.decision_reason)
                            lines=true
                            write=|block, text| {
                                if let Block::Decision { reason, .. } = block {
                                    *reason = text;
                                }
                            }
                        />
                    </dd>
                </div>
                <div>
                    <dt>{move || t_string!(i18n, document.alternatives)}</dt>
                    <dd>
                        <Written
                            id
                            value=alternatives.unwrap_or_default()
                            label=|locale| td_string!(locale, editor.decision_alternatives)
                            lines=true
                            write=|block, text| {
                                if let Block::Decision { alternatives, .. } = block {
                                    *alternatives = optional(text);
                                }
                            }
                        />
                    </dd>
                </div>
            </dl>
        </Frame>
    }
}

#[component]
fn BeforeAfterFields(id: u32, before: String, after: String) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <Frame id class="editor-before-after">
            <dl class="before-after">
                <div>
                    <dt>{move || t_string!(i18n, document.before)}</dt>
                    <dd>
                        <Written
                            id
                            value=before
                            label=|locale| td_string!(locale, editor.before)
                            lines=true
                            first=true
                            write=|block, text| {
                                if let Block::BeforeAfter { before, .. } = block {
                                    *before = text;
                                }
                            }
                        />
                    </dd>
                </div>
                <div class="after">
                    <dt>{move || t_string!(i18n, document.after)}</dt>
                    <dd>
                        <Written
                            id
                            value=after
                            label=|locale| td_string!(locale, editor.after)
                            lines=true
                            write=|block, text| {
                                if let Block::BeforeAfter { after, .. } = block {
                                    *after = text;
                                }
                            }
                        />
                    </dd>
                </div>
            </dl>
        </Frame>
    }
}

/// The step `at` of a timeline, unless it was just removed.
fn step(block: &mut Block, at: usize) -> Option<&mut Step> {
    match block {
        Block::Timeline { steps } => steps.get_mut(at),
        _ => None,
    }
}

#[component]
fn TimelineFields(id: u32, steps: Vec<Step>) -> impl IntoView {
    let i18n = use_i18n();
    let editing = expect_context::<Editing>();
    let last = steps.len().saturating_sub(1);
    let steps = steps
        .into_iter()
        .enumerate()
        .map(|(at, Step { when, what })| {
            view! {
                <li>
                    <Written
                        id
                        value=when
                        label=|locale| td_string!(locale, editor.step_when)
                        class="timeline-when"
                        // A step just added is the one to write.
                        first=at == last
                        write=move |block, text| {
                            if let Some(step) = step(block, at) {
                                step.when = text;
                            }
                        }
                    />
                    <Written
                        id
                        value=what
                        label=|locale| td_string!(locale, editor.step_what)
                        lines=true
                        write=move |block, text| {
                            if let Some(step) = step(block, at) {
                                step.what = text;
                            }
                        }
                    />
                    <button
                        class="ghost"
                        type="button"
                        aria-label=move || t_string!(i18n, editor.remove_step)
                        on:click=move |_| editing.reshape(id, |block| {
                            if let Block::Timeline { steps } = block && at < steps.len() {
                                steps.remove(at);
                            }
                        })
                    >
                        <Icon icon=icondata_lu::LuX />
                    </button>
                </li>
            }
        })
        .collect_view();
    view! {
        <Frame id class="editor-timeline">
            <ol class="timeline">{steps}</ol>
            <button
                class="btn btn-line"
                type="button"
                on:click=move |_| editing.reshape(id, |block| {
                    if let Block::Timeline { steps } = block {
                        steps.push(Step::default());
                    }
                })
            >
                <Icon icon=icondata_lu::LuPlus />
                {move || t_string!(i18n, editor.add_step)}
            </button>
        </Frame>
    }
}

#[component]
fn TechnologyFields(id: u32, technology: String, note: Option<String>) -> impl IntoView {
    let i18n = use_i18n();
    let editing = expect_context::<Editing>();
    let chosen = RwSignal::new(technology.clone());
    // Until the list arrives, the choice reads by its slug.
    let options = RwSignal::new(if technology.is_empty() {
        Vec::new()
    } else {
        vec![(technology.clone(), technology)]
    });
    let known = LocalResource::new(list_technologies);
    Effect::new(move |_| {
        if let Some(Ok(all)) = known.get() {
            options.set(all);
        }
    });
    let choose = Callback::new(move |slug: String| {
        editing.keep_fields(id, |block| {
            if let Block::Technology { technology, .. } = block {
                *technology = slug;
            }
        });
    });
    view! {
        <Frame id class="technology-card">
            <span class="fact-name" id=format!("technology-{id}-label")>
                {move || t_string!(i18n, document.technology)}
            </span>
            <Select id=format!("technology-{id}") value=chosen options=options.into() on_change=choose />
            <Written
                id
                value=note.unwrap_or_default()
                label=|locale| td_string!(locale, editor.technology_note)
                lines=true
                first=true
                write=|block, text| {
                    if let Block::Technology { note, .. } = block {
                        *note = optional(text);
                    }
                }
            />
        </Frame>
    }
}
