//! A text field that suggests what to pick, as the ARIA combobox pattern
//! describes it: type to filter, arrows to move, Enter to pick, Escape to
//! close. What it suggests comes from its parent, which searches as it likes
//! (a debounced server function for places).

mod choice;
mod list;

use leptos::prelude::*;

pub(crate) use choice::Choice;
use list::{ChoiceList, option_id};

/// The option reached from `active` by an arrow, among `count`.
fn step(active: Option<usize>, count: usize, down: bool) -> usize {
    match (active, down) {
        (None, true) => 0,
        (None, false) => count - 1,
        (Some(index), true) => (index + 1) % count,
        (Some(index), false) => (index + count - 1) % count,
    }
}

#[component]
pub(crate) fn Combobox(
    id: &'static str,
    /// What is typed: the parent searches from it.
    query: RwSignal<String>,
    /// What the search found for it.
    choices: Signal<Vec<Choice>>,
    /// Whether a search is under way.
    #[prop(into)]
    searching: Signal<bool>,
    /// What was picked; typing again forgets it.
    picked: RwSignal<Option<Choice>>,
    #[prop(into)] placeholder: Signal<String>,
    /// Said in the list when the search found nothing.
    #[prop(into)]
    nothing: Signal<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] invalid: Signal<bool>,
    /// The id of the message that describes the field, when it is wrong.
    #[prop(optional)]
    described_by: Option<&'static str>,
    /// Names the field when no `<label>` does.
    #[prop(into, optional)]
    label: MaybeProp<String>,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let active = RwSignal::new(None::<usize>);
    let expanded = Signal::derive(move || open.get() && !disabled.get());
    let pick = Callback::new(move |choice: Choice| {
        query.set(choice.label.clone());
        picked.set(Some(choice));
        open.set(false);
        active.set(None);
    });
    let keydown = move |event: leptos::ev::KeyboardEvent| {
        let count = choices.with(Vec::len);
        match event.key().as_str() {
            key @ ("ArrowDown" | "ArrowUp") if count > 0 => {
                event.prevent_default();
                open.set(true);
                active.update(|active| *active = Some(step(*active, count, key == "ArrowDown")));
            }
            "Enter" if open.get() => {
                let choice = active
                    .get()
                    .and_then(|index| choices.with(|all| all.get(index).cloned()));
                if let Some(choice) = choice {
                    event.prevent_default();
                    pick.run(choice);
                }
            }
            "Escape" if open.get() => {
                event.prevent_default();
                open.set(false);
            }
            _ => {}
        }
    };
    let lead = move || picked.with(|picked| picked.as_ref().and_then(|choice| choice.lead.clone()));

    view! {
        <div class="combobox" class:open=expanded class:picked=move || picked.with(Option::is_some)>
            {move || lead().map(|lead| view! { <span class="combobox-lead" aria-hidden="true">{lead}</span> })}
            <input
                id=id
                name=id
                type="text"
                role="combobox"
                autocomplete="off"
                spellcheck="false"
                aria-autocomplete="list"
                aria-controls=format!("{id}-choices")
                aria-expanded=move || expanded.get().to_string()
                aria-activedescendant=move || active.get().map(|index| option_id(id, index))
                aria-invalid=move || invalid.get().then_some("true")
                aria-describedby=described_by
                aria-label=move || label.get()
                placeholder=placeholder
                disabled=disabled
                prop:value=move || query.get()
                on:input=move |event| {
                    query.set(event_target_value(&event));
                    picked.set(None);
                    active.set(None);
                    open.set(true);
                }
                on:focus=move |_| open.set(true)
                on:blur=move |_| open.set(false)
                on:keydown=keydown
            />
            <ChoiceList id choices searching picked active nothing expanded pick />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_wrap_around_the_list() {
        assert_eq!(step(None, 3, true), 0);
        assert_eq!(step(None, 3, false), 2);
        assert_eq!(step(Some(2), 3, true), 0);
        assert_eq!(step(Some(0), 3, false), 2);
    }
}
