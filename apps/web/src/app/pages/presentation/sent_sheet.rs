use leptos::prelude::*;
use leptos_icons::Icon;

use super::reading_tracker::{ReadSnapshot, ReadingTracker};
use super::sent_part::SentPartItem;
use crate::app::layout::{PUBLIC_EMAIL, mail_to, tel_to};
use crate::features::invitations::SentPresentationView;
use crate::i18n::{t_string, use_i18n};

/// The presentation as it was sent, measured as the recruiter reads it,
/// with the note that says so.
#[component]
pub(super) fn SentSheet(presentation: SentPresentationView, name: String) -> impl IntoView {
    let i18n = use_i18n();
    let id = presentation.id.clone();
    let note_name = name.clone();
    provide_context(ReadSnapshot(id.clone()));
    let pdf = format!("/presentation/{id}/pdf");
    view! {
        <p class="sent-actions">
            <a class="btn btn-line" href=pdf download>
                <Icon icon=icondata_lu::LuDownload />
                {move || t_string!(i18n, presentation.download)}
            </a>
        </p>
        <SentPaper presentation name />
        <ReadingTracker snapshot=id />
        <p class="sent-note">{move || t_string!(i18n, presentation.tracking_note, name = &note_name).to_string()}</p>
    }
}

/// The presentation as the recruiter reads it: the hook, the profile, then
/// the chosen parts in their order. It prints like the résumé; the editor
/// shows it as its preview.
#[component]
pub(crate) fn SentPaper(presentation: SentPresentationView, name: String) -> impl IntoView {
    let i18n = use_i18n();
    let SentPresentationView {
        id: _,
        title,
        language,
        sent,
        hook,
        profile_title,
        profile_tagline,
        profile_summary,
        parts,
        phone,
    } = presentation;
    view! {
        <article class="resume-sheet sent-sheet" lang=language.code()>
            <header class="resume-head">
                <div class="resume-identity">
                    <p class="sent-label">{title}</p>
                    <h1>{name}</h1>
                    {profile_title.map(|title| view! { <p class="resume-title">{title}</p> })}
                    {profile_tagline.map(|tagline| view! { <p class="resume-tagline">{tagline}</p> })}
                </div>
                <ul class="resume-contacts">
                    <li><a href=mail_to()>{PUBLIC_EMAIL}</a></li>
                    {phone.map(|phone| view! { <li><a href=tel_to(&phone)>{phone.clone()}</a></li> })}
                    <li>{move || t_string!(i18n, presentation.sent_on, date = &sent.written(i18n.get_locale())).to_string()}</li>
                </ul>
            </header>
            {hook.map(|hook| view! { <p class="sent-hook" data-spot="hook">{hook}</p> })}
            {profile_summary.map(|summary| view! {
                <section class="resume-section resume-profile" aria-labelledby="sent-profile" data-spot="profile">
                    <h2 id="sent-profile">{move || t_string!(i18n, resume.profile)}</h2>
                    <p>{summary}</p>
                </section>
            })}
            <section class="resume-section" aria-labelledby="sent-parts">
                <h2 id="sent-parts">{move || t_string!(i18n, presentation.parts_heading)}</h2>
                <ol class="resume-entries sent-parts">
                    {parts
                        .into_iter()
                        .enumerate()
                        .map(|(index, part)| view! { <SentPartItem part spot=format!("section-{index}") /> })
                        .collect_view()}
                </ol>
            </section>
        </article>
    }
}
