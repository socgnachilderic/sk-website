use leptos::prelude::*;

use crate::app::pages::format;
use crate::app::routes::Detail;
use crate::features::resume::{EntryView, TagView};
use crate::i18n::use_i18n;

/// An experience, a course or a certification: never cut across two pages.
#[component]
pub(super) fn Entry(entry: EntryView) -> impl IntoView {
    let i18n = use_i18n();
    let EntryView {
        organisation,
        started,
        ended,
        title,
        subtitle,
        place,
        summary,
        highlights,
        tags,
        link,
        ..
    } = entry;
    let period = started
        .map(|started| move || format::period(i18n.get_locale(), &started, ended.as_deref()));
    let organisation = organisation.map(|name| match link {
        Some(href) => view! { <a href=href>{name}</a> }.into_any(),
        None => name.into_any(),
    });
    view! {
        <li class="resume-entry">
            <div class="resume-entry-when">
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
                {(!tags.is_empty()).then(|| view! {
                    <ul class="resume-tags">{tags.into_iter().map(|tag| view! { <Tag tag /> }).collect_view()}</ul>
                })}
            </div>
        </li>
    }
}

/// A technology, linked to its projects when there are some.
#[component]
fn Tag(tag: TagView) -> impl IntoView {
    let i18n = use_i18n();
    let TagView { name, technology } = tag;
    view! {
        <li>
            {match technology {
                Some(slug) => view! {
                    <a href=move || Detail::Technology.path(i18n.get_locale(), &slug)>{name}</a>
                }.into_any(),
                None => name.into_any(),
            }}
        </li>
    }
}
