use std::time::Duration;

use leptos::prelude::*;

use crate::i18n::{t_string, use_i18n};

/// How long the full bar stays once the new page is shown, before it is
/// reset for the next navigation.
const SETTLE: Duration = Duration::from_millis(450);

/// Where the bar is in a navigation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Idle,
    Loading,
    Done,
}

impl Phase {
    const fn code(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Loading => "loading",
            Self::Done => "done",
        }
    }
}

/// A pencil line drawn along the top of the window while the router fetches
/// the next page, so that a click never seems ignored. It creeps towards the
/// end while the page loads, closes once it is shown, then fades.
#[component]
pub(crate) fn RouteProgress(loading: ReadSignal<bool>) -> impl IntoView {
    let i18n = use_i18n();
    let phase = RwSignal::new(Phase::Idle);
    Effect::new(move |_| {
        if loading.get() {
            phase.set(Phase::Loading);
        } else if phase.get_untracked() == Phase::Loading {
            phase.set(Phase::Done);
            set_timeout(
                move || {
                    if phase.get_untracked() == Phase::Done {
                        phase.set(Phase::Idle);
                    }
                },
                SETTLE,
            );
        }
    });

    view! {
        <div class="route-progress" data-phase=move || phase.get().code() aria-hidden="true">
            <i></i>
        </div>
        <p class="sr-only" role="status">
            {move || loading.get().then(|| t_string!(i18n, header.loading))}
        </p>
    }
}
