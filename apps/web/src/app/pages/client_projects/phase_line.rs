use leptos::prelude::*;
use leptos_icons::Icon;

use crate::features::clients::{Phase, Standing};
use crate::i18n::{t_string, use_i18n};
use crate::shared::hydration::use_hydrated;

/// The line of phases: what was approved and when, where the work is, what
/// is still ahead.
#[component]
pub(super) fn PhaseLine(phases: Vec<(Phase, Standing)>) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    view! {
        <ol class="phase-line" aria-label=move || t_string!(i18n, client_projects.line)>
            {phases
                .into_iter()
                .map(|(phase, standing)| {
                    let class = match standing {
                        Standing::Ahead => "ahead",
                        Standing::Current => "current",
                        Standing::Interrupted => "interrupted",
                        Standing::Approved(_) => "approved",
                    };

                    let told = move || match standing {
                        Standing::Ahead => t_string!(i18n, client_projects.standing.ahead).to_owned(),
                        Standing::Current => t_string!(i18n, client_projects.standing.current).to_owned(),
                        Standing::Interrupted => {
                            t_string!(i18n, client_projects.standing.interrupted).to_owned()
                        }
                        Standing::Approved(at) => {
                            let date = at.shown(hydrated.get()).day.written(i18n.get_locale());
                            t_string!(i18n, client_projects.standing.approved, date = date).to_string()
                        }
                    };
                    view! {
                        <li class=class aria-current=(standing == Standing::Current).then_some("step")>
                            <span class="bead" aria-hidden="true">
                                {matches!(standing, Standing::Approved(_))
                                    .then(|| view! { <Icon icon=icondata_lu::LuCheck /> })}
                            </span>
                            <span class="phase-name">{move || phase.label(i18n.get_locale())}</span>
                            <span class="phase-told">{told}</span>
                        </li>
                    }
                })
                .collect_view()}
        </ol>
    }
}
