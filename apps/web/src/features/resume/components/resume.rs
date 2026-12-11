use leptos::prelude::*;

use crate::shared::components::atoms::{Heading, Level};
use crate::shared::components::organisms::{Section, SectionTitle};

struct Milestone {
    period: &'static str,
    role: &'static str,
    description: &'static str,
}

const PLACEHOLDER: &str = "Lorem ipsum dolor sit amet, consectetur adipisicing elit. Nostrum \
                           recusandae, cupiditate ullam dolor ratione repellendus.aliquid \
                           repudiandae saepe!.";

const MILESTONES: [Milestone; 3] = [
    Milestone {
        period: "2022 - Present",
        role: "UX Developer",
        description: PLACEHOLDER,
    },
    Milestone {
        period: "2021 - 2022",
        role: "Front-end Developer",
        description: PLACEHOLDER,
    },
    Milestone {
        period: "2020 - 2021",
        role: "UX Designer",
        description: PLACEHOLDER,
    },
];

#[component]
pub(crate) fn Resume() -> impl IntoView {
    view! {
        <Section id="resume">
            <SectionTitle highlight="My" title="Resume" />
            <div class="grid grid-cols-3 gap-12">
                <ResumeCard title="Expertise">
                    <Timeline />
                </ResumeCard>
                <ResumeCard title="Education">
                    <Timeline />
                </ResumeCard>
                <ResumeCard title="Skills">"HTML5 & CSS3"</ResumeCard>
            </div>
        </Section>
    }
}

#[component]
fn ResumeCard(title: &'static str, children: Children) -> impl IntoView {
    view! {
        <div class="border border-gray-300 space-y-4 p-4 text-gray-600">
            <Heading>{title}</Heading>
            {children()}
        </div>
    }
}

#[component]
fn Timeline() -> impl IntoView {
    MILESTONES
        .iter()
        .map(|milestone| {
            view! {
                <Heading level=Level::H4 class="text-red-500">{milestone.period}</Heading>
                <h5>{milestone.role}</h5>
                <p>{milestone.description}</p>
            }
        })
        .collect_view()
}
