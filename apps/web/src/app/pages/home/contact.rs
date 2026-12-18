//! The contact card at the end of the journey, signed in pencil when it
//! comes into view.

use leptos::html::Section;
use leptos::prelude::*;
use leptos_use::{UseIntersectionObserverOptions, use_intersection_observer_with_options};

use crate::app::layout::{GITHUB_PROFILE, LINKEDIN_PROFILE, PUBLIC_EMAIL, mail_to};
use crate::app::routes::{HomeSection, Page};
use crate::i18n::{t_string, use_i18n};
use crate::shared::browser;
use crate::shared::components::ArrowIcon;

/// How long the signature takes to draw, in milliseconds; past it, the
/// stroke stops animating.
const SIGNING: u32 = 3300;
/// Share of the card that must be visible before it is signed.
const SIGN_WHEN_VISIBLE: f64 = 0.6;

#[component]
pub(super) fn ContactCard(first_name: String) -> impl IntoView {
    let i18n = use_i18n();
    let card = NodeRef::<Section>::new();
    let signed = RwSignal::new(false);
    let done = RwSignal::new(false);

    let _ = use_intersection_observer_with_options(
        card,
        move |entries, observer| {
            if entries
                .iter()
                .any(leptos::web_sys::IntersectionObserverEntry::is_intersecting)
            {
                observer.disconnect();
                signed.set(true);
                leptos::task::spawn_local(async move {
                    browser::sleep(SIGNING).await;
                    done.try_set(true);
                });
            }
        },
        UseIntersectionObserverOptions::default().thresholds(vec![SIGN_WHEN_VISIBLE]),
    );

    let label = {
        let first_name = first_name.clone();
        move || t_string!(i18n, home.contact.signature, first_name = &first_name).to_string()
    };

    view! {
        <section
            class="contact tracing-paper"
            id=HomeSection::Contact.anchor()
            aria-labelledby="contact-title"
            node_ref=card
        >
            <div class="layout-container">
                <div class="contact-card">
                    <span class="layer">{move || t_string!(i18n, home.contact.layer)}</span>
                    <h2 id="contact-title">{move || t_string!(i18n, home.contact.heading)}</h2>
                    <p>{move || t_string!(i18n, home.contact.body)}</p>
                    <div class="signoff">
                        <p>{move || t_string!(i18n, home.contact.signoff)}</p>
                        <svg
                            class="signature"
                            class:signed=signed
                            class:done=done
                            viewBox="0 0 320 104"
                            role="img"
                            aria-label=label
                        >
                            <text class="signature-text" x="4" y="66">
                                {first_name}
                            </text>
                            <path class="signature-line" d="M16 86c60-10 150-14 236-6" pathLength="1" />
                        </svg>
                    </div>
                    <div class="actions">
                        <a class="btn" href=mail_to()>
                            {move || t_string!(i18n, home.contact.write)}
                            <ArrowIcon />
                        </a>
                        <a class="btn btn-line" href=move || Page::Resume.path(i18n.get_locale())>
                            {move || t_string!(i18n, home.contact.resume)}
                        </a>
                        <a class="btn btn-line" href=LINKEDIN_PROFILE rel="me">
                            "LinkedIn"
                        </a>
                        <a class="btn btn-line" href=GITHUB_PROFILE rel="me">
                            "GitHub"
                        </a>
                    </div>
                    <p class="mailbox">
                        {move || t_string!(i18n, home.contact.mailbox)}
                        " "
                        <a href=mail_to()>{PUBLIC_EMAIL}</a>
                    </p>
                </div>
            </div>
        </section>
    }
}
