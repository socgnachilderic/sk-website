//! Setting the site up: while it has no owner, every page leads here, and the
//! first person to fill the sheet in becomes it, at the identity provider
//! too. Once there is an owner, the page leads to signing in.

use std::time::Duration;

use leptos::html::Input;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::Redirect;

use super::sequence::{Script, Sequence, Trace};
use super::{Progress, TornEdge, flatten, value};
use crate::app::layout::DeskFrame;
use crate::app::pages::UnavailablePage;
use crate::app::routes::Page;
use crate::features::account::{AccessFailure, OwnerSetup, set_up_owner};
use crate::features::profile::use_owner;
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::browser;
use crate::shared::components::ArrowIcon;
use crate::shared::hydration::use_hydrated;

/// The setup page, or the way to signing in once the site has its owner.
#[component]
pub(crate) fn SetUpPage() -> impl IntoView {
    let owner = use_owner();
    let i18n = use_i18n();

    view! {
        <Suspense>
            {move || Suspend::new(async move {
                match owner.await {
                    Ok(None) => view! { <SetUpSheet /> }.into_any(),
                    Ok(Some(_)) => {
                        let sign_in = Page::SignIn.path(i18n.get_locale_untracked());
                        view! { <Redirect path=sign_in /> }.into_any()
                    }
                    Err(_) => view! { <UnavailablePage /> }.into_any(),
                }
            })}
        </Suspense>
    }
}

/// One labelled input of the sheet.
#[component]
fn Field(
    id: &'static str,
    label: Signal<String>,
    input: NodeRef<Input>,
    #[prop(default = "text")] kind: &'static str,
    #[prop(default = "off")] autocomplete: &'static str,
    #[prop(optional)] placeholder: &'static str,
) -> impl IntoView {
    view! {
        <span class="setup-field">
            <label for=id>{label}</label>
            <input
                id=id
                name=id
                type=kind
                node_ref=input
                required
                autocomplete=autocomplete
                placeholder=placeholder
            />
        </span>
    }
}

/// The owner's profile and password, beside the setup drawn as a sequence.
#[component]
fn SetUpSheet() -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let pending = RwSignal::new(false);
    let failure = RwSignal::new(None::<AccessFailure>);
    let granted = RwSignal::new(false);
    let progress = move || {
        if granted.get() {
            Progress::Granted
        } else if pending.get() {
            Progress::Asking
        } else if failure.get().is_some() {
            Progress::Refused
        } else {
            Progress::Idle
        }
    };
    let script = Signal::derive(|| Script::SetUp);
    let trace = Signal::derive(move || Trace::set_up(progress()));
    let [
        first_name,
        last_name,
        job_title,
        birthdate,
        email,
        phone,
        country,
        city,
        password,
        again,
    ] = std::array::from_fn(|_| NodeRef::<Input>::new());

    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        if value(password) != value(again) {
            failure.set(Some(AccessFailure::PasswordsDiffer));
            return;
        }
        let setup = OwnerSetup {
            first_name: value(first_name),
            last_name: value(last_name),
            job_title: value(job_title),
            birthdate: value(birthdate),
            email: value(email),
            phone: value(phone),
            country: value(country),
            city: value(city),
            password: value(password),
        };
        pending.set(true);
        failure.set(None);
        spawn_local(async move {
            let result = flatten(set_up_owner(setup).await);
            pending.set(false);
            match result {
                Ok(()) => {
                    granted.set(true);
                    let account = Page::Account.path(i18n.get_locale_untracked());
                    set_timeout(move || browser::go_to(account), Duration::from_millis(650));
                }
                Err(error) => failure.set(Some(error)),
            }
        });
    };
    let label = move |key: fn(crate::i18n::Locale) -> &'static str| {
        Signal::derive(move || key(i18n.get_locale()).to_owned())
    };

    view! {
        <DeskFrame
            title=Signal::derive(move || t_string!(i18n, setup.title).to_string())
            home_label=Signal::derive(move || t_string!(i18n, setup.home_link).to_string())
            sheet=|locale| td_string!(locale, setup.sheet)
        >
            <section class="access">
                <div class="access-sheet">
                    <h1>{move || t_string!(i18n, setup.heading)}</h1>
                    <p class="access-lede">{move || t_string!(i18n, setup.body)}</p>
                    <form class="sign-in setup" on:submit=submit>
                        <div class="setup-row">
                            <Field id="first-name" input=first_name autocomplete="given-name"
                                label=label(|l| td_string!(l, setup.first_name)) />
                            <Field id="last-name" input=last_name autocomplete="family-name"
                                label=label(|l| td_string!(l, setup.last_name)) />
                        </div>
                        <Field id="job-title" input=job_title autocomplete="organization-title"
                            label=label(|l| td_string!(l, setup.job_title)) />
                        <div class="setup-row">
                            <Field id="email" input=email kind="email" autocomplete="email"
                                label=label(|l| td_string!(l, setup.email)) />
                            <Field id="phone" input=phone kind="tel" autocomplete="tel"
                                placeholder="+237 690000000"
                                label=label(|l| td_string!(l, setup.phone)) />
                        </div>
                        <div class="setup-row">
                            <Field id="country" input=country autocomplete="country-name"
                                label=label(|l| td_string!(l, setup.country)) />
                            <Field id="city" input=city autocomplete="address-level2"
                                label=label(|l| td_string!(l, setup.city)) />
                        </div>
                        <Field id="birthdate" input=birthdate kind="date" autocomplete="bday"
                            label=label(|l| td_string!(l, setup.birthdate)) />
                        <div class="setup-row">
                            <Field id="new-password" input=password kind="password"
                                autocomplete="new-password"
                                label=label(|l| td_string!(l, setup.password)) />
                            <Field id="password-again" input=again kind="password"
                                autocomplete="new-password"
                                label=label(|l| td_string!(l, setup.password_again)) />
                        </div>
                        <small>{move || t_string!(i18n, setup.password_hint)}</small>
                        <div class="sign-in-actions">
                            <button
                                class="btn"
                                type="submit"
                                disabled=move || pending.get() || granted.get() || !hydrated.get()
                            >
                                {move || {
                                    if granted.get() {
                                        t_string!(i18n, sign_in.granted)
                                    } else {
                                        t_string!(i18n, setup.button)
                                    }
                                }}
                                <ArrowIcon />
                            </button>
                        </div>
                    </form>
                    <p class="failure" role="alert">
                        {move || failure.get().map(|failure| failure.message(i18n.get_locale()))}
                    </p>
                </div>
                <div class="access-trace">
                    <TornEdge />
                    <Sequence script trace />
                </div>
            </section>
        </DeskFrame>
    }
}
