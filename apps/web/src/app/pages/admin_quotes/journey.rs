use leptos::prelude::*;
use leptos::task::spawn_local;

use super::excerpt;
use crate::app::pages::entry::Managed;
use crate::features::library::{JOURNEY_STEPS, QuoteEntry, illustrate_step};
use crate::features::site_pages::SpotGroup;
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Select, Skeleton, Toaster};
use crate::shared::error::AppError;

/// The chapters of the home page the steps are, in the same order.
const CHAPTERS: [SpotGroup; JOURNEY_STEPS.len()] = [
    SpotGroup::Interface,
    SpotGroup::Api,
    SpotGroup::Domain,
    SpotGroup::Data,
    SpotGroup::Back,
    SpotGroup::LongLoop,
    SpotGroup::Response,
];

/// A step of the journey per line, with the quote it shows.
#[component]
pub(super) fn Journey(
    quotes: Resource<Result<Vec<QuoteEntry>, AppError>>,
    /// Called once a step has changed its quote.
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <section class="card entry-sheet" aria-labelledby="journey-title">
            <h2 id="journey-title">{move || t_string!(i18n, library.journey)}</h2>
            <p class="hint">{move || t_string!(i18n, library.journey_lead)}</p>
            <Transition fallback=move || view! { <Skeleton label=move || t_string!(i18n, admin.loading).to_owned() /> }>
                {move || Suspend::new(async move {
                    let quotes = StoredValue::new(quotes.await.unwrap_or_default());
                    view! {
                        <div class="field-row">
                            {JOURNEY_STEPS
                                .into_iter()
                                .zip(CHAPTERS)
                                .map(|(step, chapter)| view! { <Step step chapter quotes changed /> })
                                .collect_view()}
                        </div>
                    }
                })}
            </Transition>
        </section>
    }
}

#[component]
fn Step(
    step: &'static str,
    chapter: SpotGroup,
    quotes: StoredValue<Vec<QuoteEntry>>,
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let toaster = Toaster::use_toaster();
    let id = format!("journey-{step}");
    let shown = quotes.with_value(|quotes| {
        quotes
            .iter()
            .find(|quote| quote.steps.iter().any(|shown| shown == step))
            .and_then(|quote| quote.slug.clone())
            .unwrap_or_default()
    });
    let value = RwSignal::new(shown);
    let options = Signal::derive(move || {
        let locale = i18n.get_locale();
        let none = (
            String::new(),
            td_string!(locale, library.no_quote).to_owned(),
        );
        std::iter::once(none)
            .chain(quotes.with_value(|quotes| {
                quotes
                    .iter()
                    .filter_map(|quote| {
                        let text = excerpt(&quote.texts.get(locale).text, 60);
                        let label = format!("{} · {text}", quote.name(locale));
                        Some((quote.slug.clone()?, label))
                    })
                    .collect::<Vec<_>>()
            }))
            .collect()
    });
    let on_change = Callback::new(move |chosen: String| {
        spawn_local(async move {
            let locale = i18n.get_locale_untracked();
            let quote = Some(chosen).filter(|slug| !slug.is_empty());

            match illustrate_step(step.to_owned(), quote).await {
                Ok(()) => toaster.say(td_string!(locale, library.step_saved).to_owned()),
                Err(error) => toaster.fail(error.message(locale)),
            }

            changed.run(());
        });
    });
    view! {
        <div class="field">
            <span class="field-label" id=format!("{id}-label")>
                {move || chapter.label(i18n.get_locale())}
            </span>
            <Select id value options on_change />
        </div>
    }
}
