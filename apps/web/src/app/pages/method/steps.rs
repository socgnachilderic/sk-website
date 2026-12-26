use leptos::prelude::*;

use crate::features::site_pages::{SiteCopy, Spot};
use crate::i18n::{td_string, use_i18n};

/// The steps of the method, in order: the title, what happens, what comes
/// out. The owner may rewrite each line, not add a step.
const STEPS: [[Spot; 3]; 8] = [
    [Spot::VisionTitle, Spot::VisionBody, Spot::VisionOutput],
    [Spot::ImpactTitle, Spot::ImpactBody, Spot::ImpactOutput],
    [
        Spot::PersonasTitle,
        Spot::PersonasBody,
        Spot::PersonasOutput,
    ],
    [
        Spot::EventStormingTitle,
        Spot::EventStormingBody,
        Spot::EventStormingOutput,
    ],
    [
        Spot::StoryMappingTitle,
        Spot::StoryMappingBody,
        Spot::StoryMappingOutput,
    ],
    [
        Spot::ExampleMappingTitle,
        Spot::ExampleMappingBody,
        Spot::ExampleMappingOutput,
    ],
    [
        Spot::DeliveryTitle,
        Spot::DeliveryBody,
        Spot::DeliveryOutput,
    ],
    [
        Spot::MonitoringTitle,
        Spot::MonitoringBody,
        Spot::MonitoringOutput,
    ],
];

/// The steps as a numbered list, each with what it yields.
#[component]
pub(super) fn Steps() -> impl IntoView {
    let i18n = use_i18n();
    let copy = SiteCopy::use_copy();
    let said = move |spot: Spot| move || copy.text(spot, i18n.get_locale());
    view! {
        <ol class="method-steps">
            {STEPS
                .into_iter()
                .enumerate()
                .map(|(index, [title, body, output])| {
                    view! {
                        <li class="method-step">
                            <span class="method-number" aria-hidden="true">{format!("{:02}", index + 1)}</span>
                            <div>
                                <h2>{said(title)}</h2>
                                <p>{said(body)}</p>
                                <p class="method-output">
                                    <span>{move || td_string!(i18n.get_locale(), method.output)}</span>
                                    {said(output)}
                                </p>
                            </div>
                        </li>
                    }
                })
                .collect_view()}
        </ol>
    }
}
