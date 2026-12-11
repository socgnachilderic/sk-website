use leptos::prelude::*;
use leptos_icons::Icon;

use crate::features::profile::OwnerProfile;
use crate::shared::components::atoms::{Button, Heading, Level};
use crate::shared::components::molecules::SocialIcons;

struct Expertise {
    title: &'static str,
    summary: &'static str,
    icon: icondata::Icon,
}

const EXPERTISES: [Expertise; 3] = [
    Expertise {
        title: "Software Development",
        summary: "exercitat Repellendus, corrupt.",
        icon: icondata::IoCafeOutline,
    },
    Expertise {
        title: "DevOps and Cloud",
        summary: "Lorem ipsum dolor sit consectetur.",
        icon: icondata::IoCloudOutline,
    },
    Expertise {
        title: "Blockchain",
        summary: "voluptate commodi illo voluptatib.",
        icon: icondata::IoLogoBitcoin,
    },
];

#[component]
pub(crate) fn About(profile: OwnerProfile) -> impl IntoView {
    let personal_info = [
        ("Birthdate", profile.birthdate.clone()),
        ("Email", profile.email.clone()),
        ("Phone", profile.phone_number.clone()),
        ("Location", profile.location()),
    ];

    view! {
        <section id="about" class="grid grid-cols-3">
            <AboutCard title="Who am I ?">
                <Heading level=Level::H5>
                    "A Web Designer / Developer Located In Our Lovely Earth"
                </Heading>
                <p class="text-gray-600">
                    "Lorem ipsum dolor sit amet, consectetur adipisicing elit.sit amet, Qui deserunt consequatur fugit repellendusillo voluptas?"
                </p>
                <Button>"Download My CV"</Button>
            </AboutCard>

            <AboutCard title="Personal Info">
                <div class="space-y-10">
                    <ul class="space-y-4 text-gray-600">
                        {personal_info
                            .into_iter()
                            .map(|(label, value)| {
                                view! {
                                    <li>
                                        <span class="font-semibold text-gray-700">{label}" : "</span>
                                        {value}
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                    <SocialIcons class="text-red-500" />
                </div>
            </AboutCard>

            <AboutCard title="My Expertise">
                <ul>
                    {EXPERTISES
                        .iter()
                        .map(|expertise| {
                            view! {
                                <li class="flex gap-4">
                                    <span class="text-4xl text-red-500">
                                        <Icon icon=expertise.icon />
                                    </span>
                                    <div class="flex-1">
                                        <Heading level=Level::H5 class="font-normal!">
                                            {expertise.title}
                                        </Heading>
                                        <p class="text-gray-600">{expertise.summary}</p>
                                        <hr class="my-4" />
                                    </div>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </AboutCard>
        </section>
    }
}

#[component]
fn AboutCard(title: &'static str, children: Children) -> impl IntoView {
    view! {
        <div class="p-16 border border-gray-300 space-y-4">
            <Heading>{title}</Heading>
            {children()}
        </div>
    }
}
