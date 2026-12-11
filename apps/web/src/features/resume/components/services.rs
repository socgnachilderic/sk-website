use leptos::prelude::*;
use leptos_icons::Icon;

use crate::shared::components::atoms::{Heading, Level};
use crate::shared::components::organisms::{Section, SectionTitle};

const SERVICES: [&str; 6] = [
    "Ullam",
    "Asperiores",
    "Tempora",
    "Provident",
    "Consectetur",
    "Veritatis",
];

const DESCRIPTION: &str = "Lorem ipsum dolor sit amet, consectetur adipisicing elit. Ullam \
                           commodi provident, dolores reiciendis enim pariatur error optio, \
                           tempora ex, nihil nesciunt! In praesentium sunt commodi, unde ipsam \
                           ex veritatis laboriosam dolor asperiores suscipit blanditiis, \
                           dignissimos quos nesciunt nulla aperiam officia.";

#[component]
pub(crate) fn Services() -> impl IntoView {
    view! {
        <Section id="services">
            <SectionTitle highlight="My" title="Services" />
            <div class="grid grid-cols-3 gap-y-14">
                {SERVICES
                    .iter()
                    .map(|title| view! { <ServiceCard title description=DESCRIPTION /> })
                    .collect_view()}
            </div>
        </Section>
    }
}

#[component]
fn ServiceCard(title: &'static str, description: &'static str) -> impl IntoView {
    view! {
        <div class="space-y-4 w-full max-w-sm py-6 px-6 bg-white border border-gray-200 relative">
            <div class="absolute top-0 -translate-y-1/2 bg-white px-1 text-5xl text-red-500">
                <Icon icon=icondata::IoBriefcaseOutline />
            </div>
            <Heading level=Level::H4>{title}</Heading>
            <p class="text-gray-600">{description}</p>
        </div>
    }
}
