use leptos::prelude::*;

use crate::features::account::{ProfileView, SaveProfile};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::{Alert, Card, Segmented};

/// Who someone is, the name they appear under and the language the site
/// writes to them in.
#[component]
pub(super) fn ProfileCard(
    profile: ProfileView,
    /// Where what was done is told.
    notice: RwSignal<Option<String>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let save = ServerAction::<SaveProfile>::new();
    let language = RwSignal::new(profile.language.to_string());
    let languages = Locale::choices(i18n);
    let failure = Signal::derive(move || {
        save.value().with(|value| match value {
            Some(Err(error)) => Some(error.message(i18n.get_locale())),
            _ => None,
        })
    });
    Effect::new(move |_| {
        if save.value().with(|value| matches!(value, Some(Ok(())))) {
            notice.set(Some(
                td_string!(i18n.get_locale_untracked(), account.profile_saved).to_owned(),
            ));
        }
    });

    view! {
        <Card heading=|locale| td_string!(locale, account.profile_heading)>
            <ActionForm action=save attr:class="modal-form profile-form">
                <div class="field">
                    <label for="profile-first-name">{move || t_string!(i18n, join.first_name)}</label>
                    <input
                        id="profile-first-name"
                        name="first_name"
                        required
                        maxlength="80"
                        autocomplete="given-name"
                        value=profile.first_name
                    />
                </div>
                <div class="field">
                    <label for="profile-last-name">{move || t_string!(i18n, join.last_name)}</label>
                    <input
                        id="profile-last-name"
                        name="last_name"
                        required
                        maxlength="80"
                        autocomplete="family-name"
                        value=profile.last_name
                    />
                </div>
                <div class="field wide">
                    <label for="profile-display-name">{move || t_string!(i18n, account.display_name)}</label>
                    <input
                        id="profile-display-name"
                        name="display_name"
                        maxlength="40"
                        autocomplete="nickname"
                        aria-describedby="profile-display-hint"
                        value=profile.display_name
                    />
                    <p class="hint" id="profile-display-hint">{move || t_string!(i18n, account.display_name_hint)}</p>
                </div>
                <div class="field wide">
                    <span class="field-label">{move || t_string!(i18n, account.language)}</span>
                    <Segmented
                        value=language
                        options=languages
                        label=move || t_string!(i18n, account.language).to_owned()
                    />
                    <input type="hidden" name="language" prop:value=move || language.get() />
                </div>
                <p class="hint wide">
                    {move || t_string!(i18n, account.address, email = &profile.email).to_string()}
                </p>
                <Alert message=failure />
                <footer class="form-actions wide">
                    <button class="btn" type="submit" disabled=move || save.pending().get()>
                        {move || t_string!(i18n, account.save_profile)}
                    </button>
                </footer>
            </ActionForm>
        </Card>
    }
}
