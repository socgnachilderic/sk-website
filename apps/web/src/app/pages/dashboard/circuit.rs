use leptos::prelude::*;

use crate::app::routes::Page;
use crate::features::dashboard::{CircuitView, ReaderMark};
use crate::i18n::{t_string, use_i18n};

/// The path of the applications, drawn as four modules on a rail:
/// composed, sent, opened, read again; the share opened is dimensioned
/// under the middle, like a drawing's measurement.
#[component]
pub(super) fn Circuit(circuit: CircuitView) -> impl IntoView {
    let i18n = use_i18n();
    let to_list = move || Page::AdminPresentations.path(i18n.get_locale());
    let CircuitView {
        composed,
        never_sent,
        invitations,
        waiting,
        opened,
        reread,
        ..
    } = circuit.clone();
    let share = circuit.opened_share();
    let sent = composed - never_sent;

    view! {
        <section class="circuit-card paper-grid" aria-labelledby="circuit-title">
            <div class="card-top">
                <h2 id="circuit-title">{move || t_string!(i18n, admin.dashboard.circuit.title)}</h2>
                <Legend />
            </div>
            <ol class="circuit">
                <li>
                    <a class="module" href=to_list>
                        <span class="tag">{move || t_string!(i18n, admin.dashboard.circuit.composed)}</span>
                        <span class="n">
                            {composed}
                            <small>{move || t_string!(i18n, admin.dashboard.circuit.presentations)}</small>
                        </span>
                        <span
                            class="sheets"
                            role="img"
                            aria-label=move || {
                                t_string!(i18n, admin.dashboard.circuit.sheets, sent = sent, total = composed).to_string()
                            }
                        >
                            {(0..composed.min(8))
                                .map(|index| {
                                    let draft = index >= sent;
                                    view! { <i class:d=draft></i> }
                                })
                                .collect_view()}
                        </span>
                    </a>
                </li>
                <li>
                    <a class="module" href=to_list>
                        <span class="tag">{move || t_string!(i18n, admin.dashboard.circuit.sent)}</span>
                        <span class="n">
                            {invitations}
                            <small>{move || t_string!(i18n, admin.dashboard.circuit.invitations)}</small>
                        </span>
                        <span class="who">
                            {waiting.into_iter().map(|name| view! { <span><i></i>{name}</span> }).collect_view()}
                        </span>
                    </a>
                </li>
                <li>
                    <a class="module" href=to_list>
                        <span class="tag">{move || t_string!(i18n, admin.dashboard.circuit.opened)}</span>
                        <span class="n">
                            {opened}
                            <small>
                                {move || t_string!(i18n, admin.dashboard.circuit.out_of, total = invitations).to_string()}
                            </small>
                        </span>
                    </a>
                </li>
                <ReadAgain reread readers=circuit.readers />
                {share
                    .map(|share| {
                        view! {
                            <li class="cote">
                                <span>{move || t_string!(i18n, admin.dashboard.circuit.share, share = share).to_string()}</span>
                            </li>
                        }
                    })}
            </ol>
        </section>
    }
}

/// What the marks of the circuit mean.
#[component]
fn Legend() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class="legend" aria-hidden="true">
            <span><i class="latest"></i>{move || t_string!(i18n, admin.dashboard.circuit.legend_latest)}</span>
            <span><i class="opened"></i>{move || t_string!(i18n, admin.dashboard.circuit.legend_opened)}</span>
            <span><i class="waiting"></i>{move || t_string!(i18n, admin.dashboard.circuit.legend_waiting)}</span>
        </div>
    }
}

/// The last module: who read more than once, the latest reader first, in
/// vermilion; a reader whose access is over is struck through.
#[component]
fn ReadAgain(reread: usize, readers: Vec<ReaderMark>) -> impl IntoView {
    let i18n = use_i18n();
    let latest = readers.first().cloned();
    let others = readers.into_iter().skip(1).collect::<Vec<_>>();
    view! {
        <li>
            <a class="module last" href=move || Page::AdminPresentations.path(i18n.get_locale())>
                <span class="tag">{move || t_string!(i18n, admin.dashboard.circuit.reread)}</span>
                <span class="n">
                    {reread}
                    <small>{move || t_string!(i18n, admin.dashboard.circuit.many_visits)}</small>
                </span>
                <span class="who">
                    {latest
                        .map(|reader| {
                            view! {
                                <span class="live" class:gone=!reader.live>
                                    <i class="ball"></i>
                                    {reader.name}
                                </span>
                            }
                        })}
                    {others
                        .into_iter()
                        .map(|reader| {
                            view! {
                                <span class:gone=!reader.live>
                                    <i class="full"></i>
                                    {reader.name}
                                </span>
                            }
                        })
                        .collect_view()}
                </span>
            </a>
        </li>
    }
}
