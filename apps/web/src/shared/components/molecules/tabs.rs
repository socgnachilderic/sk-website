use leptos::prelude::*;

/// One tab of [`Tabs`]: where it leads, its name, how many it holds when
/// known, and whether it is the page shown.
#[derive(Debug, Clone)]
pub(crate) struct Tab {
    pub(crate) href: Signal<String>,
    pub(crate) label: Signal<String>,
    pub(crate) count: Signal<Option<usize>>,
    pub(crate) current: bool,
}

/// Views of one section, side by side under its heading. Each is a page of
/// its own, so a tab is a link (the address says which one is open, and
/// the back button goes back), the current one underlined in ink.
#[component]
pub(crate) fn Tabs(
    /// What the tabs choose between, for assistive technologies.
    #[prop(into)]
    label: Signal<String>,
    tabs: Vec<Tab>,
) -> impl IntoView {
    view! {
        <nav class="tabs" aria-label=label>
            {tabs
                .into_iter()
                .map(|tab| {
                    view! {
                        <a href=tab.href aria-current=tab.current.then_some("page")>
                            {tab.label}
                            <small class:hidden=move || tab.count.get().is_none()>{move || tab.count.get()}</small>
                        </a>
                    }
                })
                .collect_view()}
        </nav>
    }
}
