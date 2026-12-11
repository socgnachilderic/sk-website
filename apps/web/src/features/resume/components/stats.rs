use leptos::prelude::*;
use leptos_icons::Icon;

use crate::shared::components::organisms::Section;

struct Stat {
    value: &'static str,
    label: &'static str,
    icon: icondata::Icon,
}

const STATS: [Stat; 4] = [
    Stat {
        value: "500",
        label: "Hours Worked",
        icon: icondata::IoAlarmOutline,
    },
    Stat {
        value: "50K",
        label: "Project Finished",
        icon: icondata::IoLayersOutline,
    },
    Stat {
        value: "200K",
        label: "Happy Clients",
        icon: icondata::IoHappyOutline,
    },
    Stat {
        value: "2k",
        label: "Coffee Drinked",
        icon: icondata::IoHeartDislikeOutline,
    },
];

#[component]
pub(crate) fn Stats() -> impl IntoView {
    view! {
        <Section class="bg-gray-800">
            <ul class="flex justify-between">
                {STATS
                    .iter()
                    .map(|stat| {
                        view! {
                            <li class="flex text-gray-300 gap-4 items-center">
                                <span class="text-7xl text-white">
                                    <Icon icon=stat.icon />
                                </span>
                                <div class="h-full w-px bg-white"></div>
                                <div class="py-4">
                                    <p class="text-4xl font-bold text-red-500">{stat.value}</p>
                                    <p>{stat.label}</p>
                                </div>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </Section>
    }
}
