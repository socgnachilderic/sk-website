use leptos::prelude::*;
use leptos_router::components::A;

const LINK_CLASS: &str = "py-3 px-6 block text-lg font-bold";

/// Sticky navigation bar with the owner's avatar in the middle.
#[component]
pub(crate) fn Navbar() -> impl IntoView {
    view! {
        <nav class="bg-white shadow sticky top-0 z-[1020] flex items-center px-4 py-3 flex-wrap text-gray-700">
            <div class="layout-container flex items-center">
                <ul class="mr-auto flex [&>*:first-child>a]:pl-0">
                    <li><a href="#home" class=format!("{LINK_CLASS} text-red-500")>"Home"</a></li>
                    <li><a href="#about" class=LINK_CLASS>"About"</a></li>
                    <li><a href="#resume" class=LINK_CLASS>"Resume"</a></li>
                </ul>

                <img
                    class="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 border-[10px] border-white w-44 h-44 rounded-full shadow-[0_5px_1px_rgba(128,128,128,0.13)]"
                    src="/img/avatar.jpg"
                    alt="Avatar"
                />

                <ul class="ml-auto flex [&>*:last-child>a]:pr-0">
                    <li><A href="/blog/1" attr:class=LINK_CLASS>"Portfolio"</A></li>
                    <li><A href="/blog/1" attr:class=LINK_CLASS>"Blog"</A></li>
                    <li><A href="/blog/1" attr:class=LINK_CLASS>"Contact"</A></li>
                </ul>
            </div>
        </nav>
    }
}
