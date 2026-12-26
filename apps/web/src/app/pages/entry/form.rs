use std::sync::Arc;

use leptos::prelude::*;

use crate::i18n::{Locale, t_string, use_i18n};
use crate::shared::components::{Options, Segmented, Select};

/// Finds a field of `F` in a language; one the same in every language
/// ignores it.
pub(crate) type Place<F> =
    Arc<dyn Fn(&mut F, Locale) -> Option<&mut String> + Send + Sync + 'static>;

/// The place of a field every `F` has.
pub(crate) fn at<F: 'static>(
    place: impl Fn(&mut F, Locale) -> &mut String + Send + Sync + 'static,
) -> Place<F> {
    Arc::new(move |values, locale| Some(place(values, locale)))
}

/// The place of a field that may go: a line of a list.
pub(crate) fn within<F: 'static>(
    place: impl Fn(&mut F, Locale) -> Option<&mut String> + Send + Sync + 'static,
) -> Place<F> {
    Arc::new(place)
}

/// The values of a form told in both languages, written one language at a
/// time.
#[derive(Debug)]
pub(crate) struct Form<F: Send + Sync + 'static> {
    pub(crate) values: RwSignal<F>,
    /// The code of the language being written.
    pub(crate) language: RwSignal<String>,
    /// Counts the changes, for a page that saves on demand.
    pub(crate) edits: RwSignal<u32>,
}

impl<F: Send + Sync + 'static> Clone for Form<F> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<F: Send + Sync + 'static> Copy for Form<F> {}

impl<F: Clone + Send + Sync + 'static> Form<F> {
    pub(crate) fn new(values: F, language: Locale) -> Self {
        Self {
            values: RwSignal::new(values),
            language: RwSignal::new(language.code().to_owned()),
            edits: RwSignal::new(0),
        }
    }

    pub(crate) fn locale(self) -> Locale {
        self.language
            .with(|code| code.parse().ok())
            .unwrap_or(Locale::fr)
    }

    pub(crate) fn read(self, place: &Place<F>) -> String {
        let locale = self.locale();
        let mut values = self.values.get();
        place(&mut values, locale).cloned().unwrap_or_default()
    }

    pub(crate) fn write(self, place: &Place<F>, text: String) {
        let locale = untrack(|| self.locale());
        self.change(|values| {
            if let Some(field) = place(values, locale) {
                *field = text;
            }
        });
    }

    /// Changes the values themselves: a line added or removed.
    pub(crate) fn change(self, change: impl FnOnce(&mut F)) {
        self.values.update(change);
        self.edits.update(|edits| *edits += 1);
    }
}

/// The language being written: French or English, side by side.
#[component]
pub(crate) fn LanguageSwitch<F: Clone + Send + Sync + 'static>(form: Form<F>) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <Segmented
            value=form.language
            options=Locale::choices(i18n)
            label=Signal::derive(move || t_string!(i18n, entry.languages).to_owned())
        />
    }
}

/// What a field takes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Entry {
    #[default]
    Line,
    /// A month, `YYYY-MM`.
    Month,
    Url,
    Email,
    /// A paragraph, or one thing per line, over this many lines.
    Text(u8),
}

/// A labelled field of a [`Form`].
#[component]
pub(crate) fn EntryField<F: Clone + Send + Sync + 'static>(
    form: Form<F>,
    #[prop(into)] id: String,
    label: fn(Locale) -> &'static str,
    place: Place<F>,
    #[prop(optional)] kind: Entry,
    /// What the field takes, under it.
    #[prop(optional)]
    hint: Option<fn(Locale) -> &'static str>,
    /// What it reads while blank.
    #[prop(optional, into)]
    placeholder: Signal<String>,
    #[prop(optional)] required: bool,
    /// Whether it is written in the form's language.
    #[prop(optional)]
    told: bool,
) -> impl IntoView {
    let i18n = use_i18n();
    let hint_id = hint.map(|_| format!("{id}-hint"));
    let described_by = hint_id.clone();
    let shown = {
        let place = place.clone();
        Memo::new(move |_| form.read(&place))
    };
    let input = move |event: leptos::ev::Event| form.write(&place, event_target_value(&event));
    let lang = move || told.then(|| form.locale().code());

    view! {
        <div class="field">
            <label for=id.clone()>{move || label(i18n.get_locale())}</label>
            {match kind {
                Entry::Text(rows) => view! {
                    <textarea
                        id=id
                        rows=rows.to_string()
                        required=required
                        lang=lang
                        placeholder=placeholder
                        aria-describedby=described_by
                        prop:value=shown
                        on:input=input
                    ></textarea>
                }
                    .into_any(),
                _ => view! {
                    <input
                        id=id
                        type=match kind {
                            Entry::Month => "month",
                            Entry::Url => "url",
                            Entry::Email => "email",
                            _ => "text",
                        }
                        // Where months have no picker, the field takes text.
                        pattern=(kind == Entry::Month).then_some("[0-9]{4}-[0-9]{2}")
                        autocomplete="off"
                        required=required
                        lang=lang
                        placeholder=placeholder
                        aria-describedby=described_by
                        prop:value=shown
                        on:input=input
                    />
                }
                    .into_any(),
            }}
            {hint
                .zip(hint_id)
                .map(|(hint, id)| view! { <p class="hint" id=id>{move || hint(i18n.get_locale())}</p> })}
        </div>
    }
}

/// A labelled choice of a [`Form`].
#[component]
pub(crate) fn EntryChoice<F: Clone + Send + Sync + 'static>(
    form: Form<F>,
    #[prop(into)] id: String,
    label: fn(Locale) -> &'static str,
    place: Place<F>,
    options: Options,
) -> impl IntoView {
    let i18n = use_i18n();
    let value = RwSignal::new(untrack(|| form.read(&place)));
    let on_change = Callback::new(move |chosen| form.write(&place, chosen));
    view! {
        <div class="field">
            <span class="field-label" id=format!("{id}-label")>
                {move || label(i18n.get_locale())}
            </span>
            <Select id value options on_change />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::i18n::Bilingual;

    #[test]
    fn a_field_is_written_in_the_language_chosen() {
        let owner = Owner::new();
        owner.set();
        let form = Form::new(Bilingual::<String>::default(), Locale::fr);
        let title = at(|told: &mut Bilingual<String>, locale| told.get_mut(locale));

        form.write(&title, "Bonjour".to_owned());
        form.language.set("en".to_owned());
        form.write(&title, "Hello".to_owned());

        assert_eq!(form.read(&title), "Hello");
        assert_eq!(form.values.get_untracked().french, "Bonjour");
        assert_eq!(form.edits.get_untracked(), 2);
    }
}
