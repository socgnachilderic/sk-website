//! The address of a link, written in a dialog over the selection it links.

use leptos::prelude::*;
use sk_document::{Block, Document, Inline};

use super::dom;
use super::model::{inline_html, link};
use super::state::Editing;
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::{Alert, Dialog};

/// Whether the site follows `href`, by the document's own rule.
fn followed(href: &str) -> bool {
    Document::new(vec![Block::Paragraph {
        children: vec![Inline::Link {
            href: href.to_owned(),
            children: Vec::new(),
        }],
    }])
    .is_ok()
}

#[component]
pub(super) fn LinkDialog() -> impl IntoView {
    let i18n = use_i18n();
    let editing = expect_context::<Editing>();
    let open = RwSignal::new(false);
    // The dialog opens with a link to write and closes it when dismissed.
    // Each side writes only a change: a write always notifies, and the two
    // would wake each other without end.
    Effect::new(move |_| {
        let wanted = editing.linking.with(Option::is_some);

        if open.get_untracked() != wanted {
            open.set(wanted);
        }
    });
    Effect::new(move |_| {
        if !open.get() && editing.linking.with_untracked(Option::is_some) {
            editing.linking.set(None);
        }
    });

    view! {
        <Dialog
            open
            id="editor-link"
            title=Signal::derive(move || t_string!(i18n, editor.link_title).to_owned())
            close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
        >
            <LinkForm open />
        </Dialog>
    }
}

#[component]
fn LinkForm(open: RwSignal<bool>) -> impl IntoView {
    let i18n = use_i18n();
    let editing = expect_context::<Editing>();
    let started = editing.linking.get_untracked();
    let existed = started
        .as_ref()
        .is_some_and(|linking| !linking.href.is_empty());
    let href = RwSignal::new(started.map(|linking| linking.href).unwrap_or_default());
    let refused = RwSignal::new(false);
    let apply = move |address: Option<String>| {
        let Some(linking) = editing.linking.get_untracked() else {
            return;
        };

        if let Some(address) = &address
            && !followed(address)
        {
            refused.set(true);
            return;
        }

        if let Some(element) = dom::block_element(linking.block) {
            let inlines = link(
                &dom::read_inlines(&element),
                linking.start,
                linking.end,
                address.as_deref(),
            );
            element.set_inner_html(&inline_html(&inlines));
            editing.keep_inlines(linking.block, inlines);
        }

        open.set(false);
        editing.place(linking.block, linking.end, linking.end);
    };

    view! {
        <form
            class="modal-form"
            on:submit=move |event| {
                event.prevent_default();
                apply(Some(href.get_untracked().trim().to_owned()));
            }
        >
            <div class="field">
                <label for="editor-link-href">{move || t_string!(i18n, editor.link_label)}</label>
                <input
                    id="editor-link-href"
                    autofocus
                    required
                    placeholder="https://"
                    prop:value=href
                    on:input=move |event| {
                        refused.set(false);
                        href.set(event_target_value(&event));
                    }
                />
            </div>
            <Alert message=Signal::derive(move || refused.get().then(|| t_string!(i18n, editor.link_refused).to_owned())) />
            <footer class="modal-foot">
                {existed.then(|| view! {
                    <button class="btn btn-line danger" type="button" on:click=move |_| apply(None)>
                        {move || t_string!(i18n, editor.link_remove)}
                    </button>
                })}
                <button class="btn btn-line" type="button" on:click=move |_| open.set(false)>
                    {move || t_string!(i18n, editor.cancel)}
                </button>
                <button class="btn" type="submit" disabled=move || href.get().trim().is_empty()>
                    {move || t_string!(i18n, editor.link_apply)}
                </button>
            </footer>
        </form>
    }
}
