use leptos::prelude::*;

use crate::app::layout::{Section, Workshop};
use crate::app::pages::entry::{Entry, EntryField, Form, LanguageSwitch, at};
use crate::app::pages::on_demand::{OnDemand, SaveButton, SaveStatus};
use crate::app::routes::Page;
use crate::features::catalogue::{ProfileText, fetch_catalogue, save_profile};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::PageHead;
use crate::shared::i18n::Bilingual;
use crate::shared::leave_guard::LeaveConfirm;

type Profile = Bilingual<ProfileText>;

/// `/{lang}/admin/profile`: what the owner says of themselves at the head
/// of the résumé, whose title also names them across the site.
#[component]
pub(crate) fn AdminProfilePage() -> impl IntoView {
    let i18n = use_i18n();
    let catalogue = Resource::new(|| (), |()| fetch_catalogue());
    view! {
        <Workshop
            section=Section::Profile
            title=|locale, name| td_string!(locale, catalogue.profile_title, name = name).to_string()
        >
            <Transition>
                {move || Suspend::new(async move {
                    match catalogue.await {
                        Ok(catalogue) => view! { <ProfileDesk profile=catalogue.profile /> }.into_any(),
                        Err(error) => view! {
                            <p class="hint" role="alert">{move || error.message(i18n.get_locale())}</p>
                        }
                            .into_any(),
                    }
                })}
            </Transition>
        </Workshop>
    }
}

#[component]
fn ProfileDesk(profile: Profile) -> impl IntoView {
    let i18n = use_i18n();
    let form = Form::new(profile, i18n.get_locale_untracked());
    let saving = OnDemand::new(form.edits);
    let save = Callback::new(move |()| {
        saving.save(|| Ok(save_profile(form.values.get_untracked())), || ());
    });
    let guard = saving.guard();
    view! {
        <PageHead
            title=Signal::derive(move || t_string!(i18n, admin.sections.profile).to_owned())
            lead=|locale| td_string!(locale, catalogue.profile_lead)
        >
            <a class="btn btn-line" href=move || Page::Resume.path(i18n.get_locale())>
                {move || t_string!(i18n, entry.view)}
            </a>
            <SaveButton saving save />
        </PageHead>
        <section class="card entry-sheet">
            <LanguageSwitch form />
            <EntryField
                form
                id="profile-job"
                label=|locale| td_string!(locale, catalogue.job_title)
                hint=|locale| td_string!(locale, catalogue.job_title_hint)
                place=at(|profile: &mut Profile, locale| &mut profile.get_mut(locale).title)
                required=true
                told=true
            />
            <EntryField
                form
                id="profile-tagline"
                label=|locale| td_string!(locale, catalogue.tagline)
                place=at(|profile: &mut Profile, locale| &mut profile.get_mut(locale).tagline)
                required=true
                told=true
            />
            <EntryField
                form
                id="profile-location"
                label=|locale| td_string!(locale, catalogue.location)
                place=at(|profile: &mut Profile, locale| &mut profile.get_mut(locale).location)
                told=true
            />
            <EntryField
                form
                id="profile-summary"
                label=|locale| td_string!(locale, catalogue.summary)
                place=at(|profile: &mut Profile, locale| &mut profile.get_mut(locale).summary)
                kind=Entry::Text(6)
                required=true
                told=true
            />
            <EntryField
                form
                id="profile-highlights"
                label=|locale| td_string!(locale, catalogue.highlights)
                hint=|locale| td_string!(locale, catalogue.one_per_line)
                place=at(|profile: &mut Profile, locale| &mut profile.get_mut(locale).highlights)
                kind=Entry::Text(5)
                told=true
            />
        </section>
        <SaveStatus saving />
        <LeaveConfirm guard />
    }
}
