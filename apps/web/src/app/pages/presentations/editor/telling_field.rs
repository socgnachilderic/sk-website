use leptos::prelude::*;

use super::Draft;
use crate::features::presentations::Telling;
use crate::i18n::{t_string, use_i18n};

/// The value of the menu for a way of telling.
fn menu_value(telling: &Telling) -> String {
    match telling {
        Telling::AsCatalogued => "catalogue".to_owned(),
        Telling::Angle(angle) => format!("angle:{angle}"),
        Telling::OwnText(_) => "own".to_owned(),
    }
}

/// How a selection is told: as catalogued, from one of its angles, or in a
/// text written for the position.
#[component]
pub(super) fn TellingField(
    key: String,
    telling: Telling,
    /// The angles of a catalogue item; none for a project.
    angles: Vec<String>,
) -> impl IntoView {
    let i18n = use_i18n();
    let draft = Draft::use_draft();
    let own_text = RwSignal::new(match &telling {
        Telling::OwnText(text) => text.clone(),
        _ => String::new(),
    });
    let mode = RwSignal::new(menu_value(&telling));
    let field = format!("telling-{}", key.replace(':', "-"));
    let text_field = StoredValue::new(format!("{field}-text"));
    let field_label = field.clone();
    let key = StoredValue::new(key);
    let tell = move || {
        let telling = match mode.get_untracked().as_str() {
            "own" => Telling::OwnText(own_text.get_untracked()),
            value => value
                .strip_prefix("angle:")
                .map_or(Telling::AsCatalogued, |angle| {
                    Telling::Angle(angle.to_owned())
                }),
        };
        key.with_value(|key| draft.tell(key, telling));
    };

    view! {
        <label class="selection-telling" for=field_label>
            {move || t_string!(i18n, presentations.telling_label)}
            <select
                id=field
                prop:value=mode
                on:change=move |event| {
                    mode.set(event_target_value(&event));
                    tell();
                }
            >
                <option value="catalogue" selected=move || mode.get() == "catalogue">
                    {move || t_string!(i18n, presentations.as_catalogued)}
                </option>
                {angles
                    .into_iter()
                    .map(|angle| {
                        let value = format!("angle:{angle}");
                        let selected = value.clone();
                        view! {
                            <option value=value selected=move || mode.get() == selected>
                                {move || t_string!(i18n, presentations.angle, name = &angle).to_string()}
                            </option>
                        }
                    })
                    .collect_view()}
                <option value="own" selected=move || mode.get() == "own">
                    {move || t_string!(i18n, presentations.own_text)}
                </option>
            </select>
        </label>
        <Show when=move || mode.get() == "own">
            <label class="selection-text" for=text_field.get_value()>
                {move || t_string!(i18n, presentations.own_text_label)}
                <textarea
                    id=text_field.get_value()
                    rows="3"
                    prop:value=own_text
                    on:input=move |event| {
                        own_text.set(event_target_value(&event));
                        tell();
                    }
                ></textarea>
            </label>
        </Show>
    }
}
