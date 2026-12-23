use leptos::prelude::*;
use leptos_icons::Icon;

use crate::app::routes::Page;
use crate::features::dashboard::ReadView;
use crate::features::invitations::duration;
use crate::i18n::{t_string, td_string, use_i18n};

/// What each invited recruiter read: one row per invitation, one block per
/// part of what was sent, darker the longer they stayed, vermilion where
/// they stayed longest.
#[component]
pub(super) fn Reads(reads: Vec<ReadView>) -> impl IntoView {
    let i18n = use_i18n();
    let first = reads.first().cloned();
    let take = move || {
        let locale = i18n.get_locale();
        first
            .as_ref()
            .and_then(|read| {
                let lingered = read.lingered()?;
                let (done, total) = read.coverage();
                Some(
                    td_string!(
                        locale,
                        admin.dashboard.reads.take,
                        name = &read.recruiter,
                        read = done,
                        total = total,
                        part = lingered.name(locale)
                    )
                    .to_string(),
                )
            })
            .unwrap_or_else(|| td_string!(locale, admin.dashboard.reads.take_none).to_owned())
    };

    view! {
        <section class="card chart-card reads-card" aria-labelledby="reads-title">
            <div class="card-head">
                <div class="ch-title">
                    <h2 id="reads-title">{move || t_string!(i18n, admin.dashboard.reads.title)}</h2>
                    <p class="takeaway">{take}</p>
                </div>
                <a class="more-link pencil" href=move || Page::AdminPresentations.path(i18n.get_locale())>
                    {move || t_string!(i18n, admin.dashboard.reads.more)}
                    <Icon icon=icondata_lu::LuArrowRight />
                </a>
            </div>
            <div class="reads">
                {reads.into_iter().map(|read| view! { <ReadRow read /> }).collect_view()}
            </div>
            <div class="chart-foot" aria-hidden="true">
                <span class="key ramp">
                    {move || t_string!(i18n, admin.dashboard.reads.skimmed)}
                    <i></i>
                    {move || t_string!(i18n, admin.dashboard.reads.lingered)}
                </span>
                <span class="key"><i class="k-read"></i>{move || t_string!(i18n, admin.dashboard.audience.recruiter_read)}</span>
            </div>
        </section>
    }
}

#[component]
fn ReadRow(read: ReadView) -> impl IntoView {
    let i18n = use_i18n();
    let seconds = read.seconds();
    let unopened = read.visits == 0;
    let most = read
        .spots
        .iter()
        .map(|spot| spot.seconds)
        .max()
        .unwrap_or(0)
        .max(1);
    let lingered = read
        .lingered()
        .map(|spot| (spot.kind.clone(), spot.title.clone()));

    let who = match &read.company {
        Some(company) => format!("{company} · {}", read.title),
        None => read.title.clone(),
    };

    let visits = read.visits;
    let total = move || {
        let locale = i18n.get_locale();

        if unopened {
            td_string!(locale, admin.dashboard.reads.unopened).to_owned()
        } else if visits == 1 {
            td_string!(locale, admin.dashboard.reads.visit_one).to_owned()
        } else {
            td_string!(locale, admin.dashboard.reads.visits, count = visits).to_string()
        }
    };

    view! {
        <div class="read-row" class:unopened=unopened class:revoked=!read.live>
            <p class="who">
                <b>{read.recruiter.clone()}</b>
                <span>{who}</span>
            </p>
            <ul class="strip" aria-label=move || t_string!(i18n, admin.dashboard.reads.strip_label)>
                {read
                    .spots
                    .into_iter()
                    .map(|spot| {
                        let level = f64::from(spot.seconds) / f64::from(most);
                        let longest = lingered.as_ref().is_some_and(|(kind, title)| *kind == spot.kind && *title == spot.title);
                        let (read, opened) = (spot.seconds > 0, spot.opens > 0);
                        let label = move || {
                            let locale = i18n.get_locale();
                            td_string!(locale, admin.dashboard.reads.spot, part = spot.name(locale), time = duration(locale, spot.seconds)).to_string()
                        };
                        view! {
                            <li class:read=read class:longest=longest class:opened=opened style=format!("--level: {level:.2}")>
                                <span class="sr-only">{label.clone()}</span>
                                <span class="tip" aria-hidden="true">{label}</span>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
            <p class="total">
                <b>{move || if unopened { String::from("—") } else { duration(i18n.get_locale(), seconds) }}</b>
                {total}
            </p>
        </div>
    }
}
