use leptos::prelude::*;

use crate::app::routes::Page;
use crate::features::clients::SendContactRequest;
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::hydration::use_hydrated;

/// What a need takes: enough to be understood, and to be read.
const LEAST: &str = "20";
const MOST: &str = "5000";

/// The form, then a word of thanks in its place.
#[component]
pub(super) fn ContactForm() -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let request = ServerAction::<SendContactRequest>::new();
    let sent = Memo::new(move |_| request.value().with(|value| matches!(value, Some(Ok(())))));
    let refused = Signal::derive(move || {
        request.value().with(|value| match value {
            Some(Err(error)) => Some(error.message(i18n.get_locale())),
            _ => None,
        })
    });

    view! {
        <div role="status">
            <Show when=move || sent.get()>
                <section class="contact-sheet contact-thanks">
                    <h2>{move || t_string!(i18n, contact.sent_heading)}</h2>
                    <p>{move || t_string!(i18n, contact.sent_body)}</p>
                    <a class="more-link" href=move || Page::Projects.path(i18n.get_locale())>
                        {move || t_string!(i18n, contact.see_projects)}
                    </a>
                </section>
            </Show>
        </div>
        <div hidden=sent>
            <ActionForm action=request attr:class="contact-sheet">
                <input type="hidden" name="language" value=move || i18n.get_locale().code() />
                <div class="contact-two">
                    <Field name="first_name" label=|locale| td_string!(locale, contact.first_name) autocomplete="given-name" />
                    <Field name="last_name" label=|locale| td_string!(locale, contact.last_name) autocomplete="family-name" />
                    <Field name="email" label=|locale| td_string!(locale, contact.email) autocomplete="email" />
                    <Field
                        name="company"
                        label=|locale| td_string!(locale, contact.company)
                        autocomplete="organization"
                        optional=true
                    />
                </div>
                <div class="field">
                    <label for="contact-need">{move || t_string!(i18n, contact.need)}</label>
                    <textarea
                        id="contact-need"
                        name="need"
                        rows="8"
                        required
                        minlength=LEAST
                        maxlength=MOST
                        aria-describedby="contact-need-hint"
                    ></textarea>
                    <p class="hint" id="contact-need-hint">{move || t_string!(i18n, contact.need_hint)}</p>
                </div>
                // Nobody sees this field: only a robot fills it.
                <div class="contact-trap" aria-hidden="true">
                    <label for="contact-website">"Website"</label>
                    <input id="contact-website" name="website" type="text" tabindex="-1" autocomplete="off" />
                </div>
                <p class="contact-refused" role="alert">{refused}</p>
                <button class="btn" type="submit" disabled=move || request.pending().get() || !hydrated.get()>
                    {move || {
                        if request.pending().get() {
                            t_string!(i18n, contact.sending)
                        } else {
                            t_string!(i18n, contact.send)
                        }
                    }}
                </button>
                <p class="hint">
                    {move || t_string!(i18n, contact.privacy)}
                    " "
                    <a class="pencil" href=move || Page::Privacy.path(i18n.get_locale())>
                        {move || t_string!(i18n, footer.privacy)}
                    </a>
                </p>
            </ActionForm>
        </div>
    }
}

#[component]
fn Field(
    name: &'static str,
    label: fn(Locale) -> &'static str,
    autocomplete: &'static str,
    #[prop(optional)] optional: bool,
) -> impl IntoView {
    let i18n = use_i18n();
    let id = format!("contact-{}", name.replace('_', "-"));
    view! {
        <div class="field">
            <label for=id.clone()>{move || label(i18n.get_locale())}</label>
            <input
                id=id
                name=name
                type=if name == "email" { "email" } else { "text" }
                autocomplete=autocomplete
                required=!optional
                maxlength="254"
            />
        </div>
    }
}
