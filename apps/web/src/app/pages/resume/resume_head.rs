use leptos::prelude::*;

use crate::app::layout::{GITHUB_PROFILE, LINKEDIN_PROFILE, PUBLIC_EMAIL, mail_to, tel_to};
use crate::features::resume::ProfileView;
use crate::i18n::{t_string, use_i18n};

/// The name, the title and the public addresses (the phone too, for a
/// recruiter), then the profile and its key achievements.
#[component]
pub(super) fn ResumeHead(
    name: String,
    profile: Option<ProfileView>,
    phone: Option<String>,
) -> impl IntoView {
    let i18n = use_i18n();

    let (title, tagline, location, summary, highlights) = match profile {
        Some(profile) => (
            Some(profile.title),
            Some(profile.tagline),
            profile.location,
            Some(profile.summary),
            profile.highlights,
        ),
        None => (None, None, None, None, vec![]),
    };

    view! {
        <header class="resume-head">
            <div class="resume-identity">
                <h1>{name}</h1>
                {title.map(|title| view! { <p class="resume-title">{title}</p> })}
                {tagline.map(|tagline| view! { <p class="resume-tagline">{tagline}</p> })}
            </div>
            <ul class="resume-contacts">
                {location.map(|location| view! { <li>{location}</li> })}
                <li><a href=mail_to()>{PUBLIC_EMAIL}</a></li>
                {phone.map(|phone| view! { <li><a href=tel_to(&phone)>{phone.clone()}</a></li> })}
                <li><a href=LINKEDIN_PROFILE>{LINKEDIN_PROFILE.trim_start_matches("https://www.")}</a></li>
                <li><a href=GITHUB_PROFILE>{GITHUB_PROFILE.trim_start_matches("https://")}</a></li>
            </ul>
        </header>
        {summary.map(|summary| view! {
            <section class="resume-section resume-profile" aria-labelledby="resume-profile">
                <h2 id="resume-profile">{move || t_string!(i18n, resume.profile)}</h2>
                <p>{summary}</p>
                {(!highlights.is_empty()).then(|| view! {
                    <ul class="resume-highlights">
                        {highlights.into_iter().map(|line| view! { <li>{line}</li> }).collect_view()}
                    </ul>
                })}
            </section>
        })}
    }
}
