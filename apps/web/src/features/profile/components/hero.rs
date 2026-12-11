use leptos::prelude::*;
use leptos_icons::Icon;

use crate::features::profile::OwnerProfile;
use crate::shared::components::atoms::Button;
use crate::shared::components::molecules::SocialIcons;

const BACKGROUND: &str = "linear-gradient(to top, rgba(0, 0, 0, 0.7), rgba(0, 0, 0, 0.7)), \
                          url(/img/header.jpg)";

#[component]
pub(crate) fn Hero(profile: OwnerProfile) -> impl IntoView {
    view! {
        <header
            id="home"
            class="relative min-h-[600px] h-[80vh] text-white bg-cover bg-center bg-no-repeat bg-fixed"
            style:background-image=BACKGROUND
        >
            <div class="relative h-full layout-container">
                <SocialIcons class="py-4 text-[20px]" />
                <div class="w-full absolute top-[55%] left-0 -translate-y-1/2 space-y-4">
                    <p class="text-4xl font-extralight">"Hello, I am"</p>
                    <h1 class="text-6xl font-bold">{profile.full_name()}</h1>
                    <p class="font-semibold text-lg tracking-[5px]">{profile.job_title}</p>
                    <Button>
                        <Icon icon=icondata::IoPrintOutline width="18px" height="18px" />
                        <span class="ml-1.5">"Print Resume"</span>
                    </Button>
                </div>
            </div>
        </header>
    }
}
