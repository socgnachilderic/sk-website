use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use super::access_notice::{AccessNotice, Notice};
use super::entry_panel::EntryPanel;
use super::sent_sheet::SentSheet;
use crate::app::layout::{PageMeta, SiteFooter, SiteHeader, WithOwner};
use crate::features::invitations::{SentView, fetch_sent_presentation};
use crate::features::profile::OwnerIdentity;
use crate::i18n::{t_string, use_i18n};

/// The page a recruiter's invitation leads to. It is never indexed.
#[component]
pub(crate) fn PresentationPage() -> impl IntoView {
    let i18n = use_i18n();
    let params = use_params_map();
    let sent = Resource::new(
        move || params.read().get("slug").unwrap_or_default(),
        fetch_sent_presentation,
    );

    view! {
        <WithOwner render=move |owner: OwnerIdentity| {
            let name = owner.full_name();
            let fallback = {
                let name = name.clone();
                move || t_string!(i18n, presentation.fallback_title, name = &name).to_string()
            };
            let title = RwSignal::new(fallback());
            view! {
                <PageMeta title page=None />
                <SiteHeader owner=owner.clone() />
                <main class="resume layout-container" id="content" tabindex="-1">
                    <Transition>
                        {
                            let name = name.clone();
                            move || {
                                let name = name.clone();
                                Suspend::new(async move {
                                    match sent.await {
                                        Ok(SentView::Readable(presentation)) => {
                                            title.set(
                                                t_string!(i18n, presentation.title, title = &presentation.title, name = &name)
                                                    .to_string(),
                                            );
                                            view! { <SentSheet presentation=*presentation name /> }.into_any()
                                        }
                                        Ok(SentView::SignInRequired(entry)) => {
                                            view! { <EntryPanel entry owner=name /> }.into_any()
                                        }
                                        Ok(SentView::Expired) => {
                                            view! { <AccessNotice notice=Notice::Expired owner=name /> }.into_any()
                                        }
                                        Ok(SentView::Revoked) => {
                                            view! { <AccessNotice notice=Notice::Revoked owner=name /> }.into_any()
                                        }
                                        Ok(SentView::NotFound) => {
                                            view! { <AccessNotice notice=Notice::NotFound owner=name /> }.into_any()
                                        }
                                        Err(_) => view! {
                                            <p class="resume-note" role="alert">
                                                {move || t_string!(i18n, resume.unavailable)}
                                            </p>
                                        }
                                            .into_any(),
                                    }
                                })
                            }
                        }
                    </Transition>
                </main>
                <SiteFooter owner />
            }
        } />
    }
}
