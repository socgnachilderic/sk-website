use leptos::prelude::*;

use crate::i18n::{Locale, scope_locale, td_string, use_i18n};

/// The steps of the method, in order; each names its strings in
/// `method.steps`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Vision,
    ImpactMapping,
    Personas,
    EventStorming,
    StoryMapping,
    ExampleMapping,
    Delivery,
    Monitoring,
}

impl Step {
    const ALL: [Self; 8] = [
        Self::Vision,
        Self::ImpactMapping,
        Self::Personas,
        Self::EventStorming,
        Self::StoryMapping,
        Self::ExampleMapping,
        Self::Delivery,
        Self::Monitoring,
    ];

    /// `(title, what happens, what comes out)` in `locale`.
    fn text(self, locale: Locale) -> [&'static str; 3] {
        let locale = scope_locale!(locale, method.steps);

        match self {
            Self::Vision => [
                td_string!(locale, vision.title),
                td_string!(locale, vision.body),
                td_string!(locale, vision.output),
            ],
            Self::ImpactMapping => [
                td_string!(locale, impact_mapping.title),
                td_string!(locale, impact_mapping.body),
                td_string!(locale, impact_mapping.output),
            ],
            Self::Personas => [
                td_string!(locale, personas.title),
                td_string!(locale, personas.body),
                td_string!(locale, personas.output),
            ],
            Self::EventStorming => [
                td_string!(locale, event_storming.title),
                td_string!(locale, event_storming.body),
                td_string!(locale, event_storming.output),
            ],
            Self::StoryMapping => [
                td_string!(locale, story_mapping.title),
                td_string!(locale, story_mapping.body),
                td_string!(locale, story_mapping.output),
            ],
            Self::ExampleMapping => [
                td_string!(locale, example_mapping.title),
                td_string!(locale, example_mapping.body),
                td_string!(locale, example_mapping.output),
            ],
            Self::Delivery => [
                td_string!(locale, delivery.title),
                td_string!(locale, delivery.body),
                td_string!(locale, delivery.output),
            ],
            Self::Monitoring => [
                td_string!(locale, monitoring.title),
                td_string!(locale, monitoring.body),
                td_string!(locale, monitoring.output),
            ],
        }
    }
}

/// The steps as a numbered list, each with what it yields.
#[component]
pub(super) fn Steps() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <ol class="method-steps">
            {Step::ALL
                .into_iter()
                .enumerate()
                .map(|(index, step)| {
                    let text = move |part: usize| step.text(i18n.get_locale())[part];
                    view! {
                        <li class="method-step">
                            <span class="method-number" aria-hidden="true">{format!("{:02}", index + 1)}</span>
                            <div>
                                <h2>{move || text(0)}</h2>
                                <p>{move || text(1)}</p>
                                <p class="method-output">
                                    <span>{move || td_string!(i18n.get_locale(), method.output)}</span>
                                    {move || text(2)}
                                </p>
                            </div>
                        </li>
                    }
                })
                .collect_view()}
        </ol>
    }
}
