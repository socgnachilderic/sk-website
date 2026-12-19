use leptos::prelude::*;

use super::reading_tracker::{ReadSnapshot, report_opening};
use crate::app::pages::format;
use crate::app::routes::Detail;
use crate::features::invitations::SentPart;
use crate::i18n::{Locale, td_string, use_i18n};

fn kind_label(locale: Locale, kind: &str) -> &'static str {
    match kind {
        "experience" => td_string!(locale, presentation.part.experience),
        "education" => td_string!(locale, presentation.part.education),
        "skill" => td_string!(locale, presentation.part.skill),
        "certification" => td_string!(locale, presentation.part.certification),
        _ => td_string!(locale, presentation.part.project),
    }
}

/// One part of a sent presentation: an item told for the position, or a
/// project leading to its case study.
#[component]
pub(super) fn SentPartItem(part: SentPart, spot: String) -> impl IntoView {
    let i18n = use_i18n();
    match part {
        SentPart::Item {
            kind,
            title,
            subtitle,
            organisation,
            place,
            started,
            ended,
            summary,
            highlights,
        } => {
            let period = started.map(|started| {
                move || format::period(i18n.get_locale(), &started, ended.as_deref())
            });
            view! {
                <li class="resume-entry" data-spot=spot>
                    <div class="resume-entry-when">
                        <span class="sent-kind">{move || kind_label(i18n.get_locale(), &kind)}</span>
                        {period.map(|period| view! { <span>{period}</span> })}
                        {place.map(|place| view! { <span>{place}</span> })}
                    </div>
                    <div class="resume-entry-what">
                        <h3>{title}</h3>
                        <p class="resume-entry-where">
                            {organisation}
                            {subtitle.map(|subtitle| view! { <span>{subtitle}</span> })}
                        </p>
                        {summary.map(|summary| view! { <p>{summary}</p> })}
                        {(!highlights.is_empty()).then(|| view! {
                            <ul>{highlights.into_iter().map(|line| view! { <li>{line}</li> }).collect_view()}</ul>
                        })}
                    </div>
                </li>
            }
                .into_any()
        }
        SentPart::Project {
            slug,
            title,
            tagline,
            started,
            technologies,
        } => {
            let since = move || format::period(i18n.get_locale(), &started, None);
            let opened = spot.clone();
            let snapshot = use_context::<ReadSnapshot>();
            view! {
                <li class="resume-entry" data-spot=spot>
                    <div class="resume-entry-when">
                        <span class="sent-kind">{move || kind_label(i18n.get_locale(), "project")}</span>
                        <span>{since}</span>
                    </div>
                    <div class="resume-entry-what">
                        <h3>
                            <a
                                href=move || Detail::CaseStudy.path(i18n.get_locale(), &slug)
                                on:click=move |_| report_opening(snapshot.as_ref(), &opened)
                            >
                                {title}
                            </a>
                        </h3>
                        <p>{tagline}</p>
                        {(!technologies.is_empty()).then(|| view! {
                            <ul class="resume-tags">
                                {technologies.into_iter().map(|name| view! { <li>{name}</li> }).collect_view()}
                            </ul>
                        })}
                    </div>
                </li>
            }
                .into_any()
        }
    }
}
