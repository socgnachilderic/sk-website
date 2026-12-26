use leptos::prelude::*;
use leptos_icons::Icon;

use crate::app::pages::entry::{Entry, EntryField, Form, within};
use crate::features::catalogue::{AngleEntry, AngleText, ItemEntry};
use crate::i18n::{Locale, t_string, td_string, use_i18n};

/// The angles an item is told from: each has its own summary and
/// highlights, which take the place of the item's.
#[component]
pub(super) fn Angles(form: Form<ItemEntry>) -> impl IntoView {
    let i18n = use_i18n();
    let count = Memo::new(move |_| form.values.with(|item| item.angles.len()));
    view! {
        <fieldset class="angles">
            <legend>{move || t_string!(i18n, catalogue.angles)}</legend>
            <p class="hint">{move || t_string!(i18n, catalogue.angles_hint)}</p>
            <For each=move || 0..count.get() key=|at| *at let(at)>
                <AngleFields form at />
            </For>
            <button
                class="btn btn-line"
                type="button"
                on:click=move |_| form.change(|item| item.angles.push(AngleEntry::default()))
            >
                <Icon icon=icondata_lu::LuPlus />
                {move || t_string!(i18n, catalogue.add_angle)}
            </button>
        </fieldset>
    }
}

/// The text of the angle `at`, unless it was just removed.
fn text(item: &mut ItemEntry, at: usize, locale: Locale) -> Option<&mut AngleText> {
    Some(item.angles.get_mut(at)?.texts.get_mut(locale))
}

#[component]
fn AngleFields(form: Form<ItemEntry>, at: usize) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class="angle">
            <EntryField
                form
                id=format!("angle-{at}-name")
                label=|locale| td_string!(locale, catalogue.angle_name)
                hint=|locale| td_string!(locale, catalogue.angle_name_hint)
                place=within(move |item: &mut ItemEntry, _| Some(&mut item.angles.get_mut(at)?.name))
                required=true
            />
            <EntryField
                form
                id=format!("angle-{at}-summary")
                label=|locale| td_string!(locale, catalogue.summary)
                place=within(move |item, locale| Some(&mut text(item, at, locale)?.summary))
                kind=Entry::Text(3)
                told=true
            />
            <EntryField
                form
                id=format!("angle-{at}-highlights")
                label=|locale| td_string!(locale, catalogue.highlights)
                hint=|locale| td_string!(locale, catalogue.one_per_line)
                place=within(move |item, locale| Some(&mut text(item, at, locale)?.highlights))
                kind=Entry::Text(4)
                told=true
            />
            <button
                class="more-link"
                type="button"
                on:click=move |_| form.change(|item| {
                    if at < item.angles.len() {
                        item.angles.remove(at);
                    }
                })
            >
                {move || t_string!(i18n, catalogue.remove_angle)}
            </button>
        </div>
    }
}
