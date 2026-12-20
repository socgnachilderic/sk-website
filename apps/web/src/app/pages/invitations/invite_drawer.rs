use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;

use super::access_end::AccessEnd;
use super::known_recruiter::{CompanyField, KnownRecruiter};
use super::text_field::TextField;
use crate::features::invitations::{RecruiterChoice, invite_recruiter};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::{Alert, Drawer, Options, Select, Toaster, Tone};
use crate::shared::hydration::use_hydrated;
use crate::shared::i18n::Date;

/// Why an invitation did not leave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Refusal {
    Owner,
    Failed,
}

/// What the owner is told once an invitation was sent: a recorded
/// invitation is told even when its email did not leave.
fn told(result: &Result<(), ServerFnError>, locale: Locale, name: &str) -> Result<String, Refusal> {
    match result {
        Ok(()) => Ok(td_string!(locale, invitations.invited, name = name).to_string()),
        Err(error) if error.to_string().ends_with("delivery") => {
            Ok(td_string!(locale, invitations.delivery).to_owned())
        }
        Err(error) if error.to_string().ends_with("owner") => Err(Refusal::Owner),
        Err(_) => Err(Refusal::Failed),
    }
}

/// Inviting a recruiter, in a side panel: who they are, which presentation
/// they read, and until when. Sending freezes the presentation as saved.
#[component]
pub(crate) fn InviteDrawer(
    open: RwSignal<bool>,
    /// The presentations to choose from, by identifier and title.
    #[prop(into)]
    presentations: Signal<Vec<(String, String)>>,
    /// The presentation chosen when the panel opens.
    #[prop(into)]
    chosen: Signal<Option<String>>,
    reload: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let toaster = Toaster::use_toaster();
    let presentation = RwSignal::new(None::<String>);
    let invitee = Invitee::new();
    let pending = RwSignal::new(false);
    let refused = RwSignal::new(None::<Refusal>);
    Effect::new(move |_| {
        if open.get() {
            refused.set(None);
            presentation.set(chosen.get_untracked().or_else(|| {
                presentations.with_untracked(|all| all.first().map(|(id, _)| id.clone()))
            }));
        }
    });
    let title = move || {
        let chosen = presentation.get();
        presentations.with(|all| {
            all.iter()
                .find(|(id, _)| Some(id) == chosen.as_ref())
                .map(|(_, title)| title.clone())
                .unwrap_or_default()
        })
    };
    let refusal = move || match refused.get() {
        Some(Refusal::Owner) => Some(t_string!(i18n, invitations.owner)),
        Some(Refusal::Failed) => Some(t_string!(i18n, invitations.failed)),
        None => None,
    };

    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let Some(chosen) = presentation.get_untracked() else {
            return;
        };
        let locale = i18n.get_locale_untracked();
        pending.set(true);
        refused.set(None);
        let name = invitee.name();
        let invitation = invitee.invite(chosen);
        spawn_local(async move {
            let result = invitation.await;
            pending.set(false);
            let message = match told(&result, locale, &name) {
                Ok(message) => message,
                Err(refusal) => {
                    refused.set(Some(refusal));
                    return;
                }
            };
            invitee.clear();
            open.set(false);
            toaster.say(message);
            reload.run(());
        });
    };

    view! {
        <Drawer
            open
            id="invite"
            title=Signal::derive(move || t_string!(i18n, invitations.invite_heading).to_owned())
            lead=Signal::derive(move || td_string!(i18n.get_locale(), invitations.invite_lead, title = title()).to_string())
            close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
        >
            <form class="invite-form" on:submit=submit>
                <PresentationPick presentations presentation />
                <InviteeFields invitee />
                <Alert tone=Tone::Info message=Signal::derive(move || Some(t_string!(i18n, invitations.frozen_note).to_owned())) />
                <Alert message=Signal::derive(move || refusal().map(ToString::to_string)) />
                <footer class="side-panel-foot">
                    <button class="btn btn-line" type="button" on:click=move |_| open.set(false)>
                        {move || t_string!(i18n, presentations.cancel)}
                    </button>
                    <button class="btn" type="submit" disabled=move || { pending.get() || !hydrated.get() || presentation.with(Option::is_none) }>
                        <Icon icon=icondata_lu::LuSend />
                        {move || t_string!(i18n, invitations.invite)}
                    </button>
                </footer>
            </form>
        </Drawer>
    }
}

/// Who is invited, and until when they may read.
#[derive(Debug, Clone, Copy)]
struct Invitee {
    first_name: RwSignal<String>,
    last_name: RwSignal<String>,
    email: RwSignal<String>,
    company: RwSignal<String>,
    until: RwSignal<Option<Date>>,
    /// What is typed to find a recruiter invited before.
    search: RwSignal<String>,
}

impl Invitee {
    fn new() -> Self {
        Self {
            first_name: RwSignal::new(String::new()),
            last_name: RwSignal::new(String::new()),
            email: RwSignal::new(String::new()),
            company: RwSignal::new(String::new()),
            until: RwSignal::new(None),
            search: RwSignal::new(String::new()),
        }
    }

    /// Fills the fields with a recruiter invited before.
    fn fill(self, recruiter: RecruiterChoice) {
        self.first_name.set(recruiter.first_name);
        self.last_name.set(recruiter.last_name);
        self.email.set(recruiter.email);
        self.company.set(recruiter.company.unwrap_or_default());
    }

    /// The recruiter's full name, as typed.
    fn name(self) -> String {
        format!(
            "{} {}",
            self.first_name.get_untracked().trim(),
            self.last_name.get_untracked().trim()
        )
    }

    /// Asks the server to invite them to read `presentation`.
    fn invite(self, presentation: String) -> impl Future<Output = Result<(), ServerFnError>> {
        let company = self.company.get_untracked();
        invite_recruiter(
            presentation,
            self.first_name.get_untracked(),
            self.last_name.get_untracked(),
            self.email.get_untracked(),
            (!company.trim().is_empty()).then_some(company),
            self.until.get_untracked().map(Date::iso),
        )
    }

    /// Empties the fields for the next recruiter; the end of the access
    /// stays.
    fn clear(self) {
        for field in [
            self.first_name,
            self.last_name,
            self.email,
            self.company,
            self.search,
        ] {
            field.set(String::new());
        }
    }
}

/// The fields naming the recruiter and the end of their access.
#[component]
fn InviteeFields(invitee: Invitee) -> impl IntoView {
    let i18n = use_i18n();
    let Invitee {
        first_name,
        last_name,
        email,
        company,
        until,
        search,
    } = invitee;
    view! {
        <KnownRecruiter query=search fill=Callback::new(move |recruiter| invitee.fill(recruiter)) />
        <div class="two">
            <TextField id="invite-first-name" label=move || t_string!(i18n, invitations.first_name) value=first_name required=true />
            <TextField id="invite-last-name" label=move || t_string!(i18n, invitations.last_name) value=last_name required=true />
        </div>
        <TextField id="invite-email" label=move || t_string!(i18n, invitations.email) value=email kind="email" required=true />
        <CompanyField value=company />
        <div class="field">
            <label for="invite-until">{move || t_string!(i18n, invitations.until)}</label>
            <AccessEnd id="invite-until" value=until />
            <p class="hint">{move || t_string!(i18n, invitations.until_hint)}</p>
        </div>
    }
}

/// The presentation to send, when there is more than one to choose from.
#[component]
fn PresentationPick(
    presentations: Signal<Vec<(String, String)>>,
    presentation: RwSignal<Option<String>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let chosen = RwSignal::new(String::new());
    Effect::new(move |_| chosen.set(presentation.get().unwrap_or_default()));
    let options: Options = presentations;
    view! {
        <Show when=move || presentations.with(|all| all.len() > 1)>
            <div class="field">
                <label id="invite-presentation-label" for="invite-presentation">
                    {move || t_string!(i18n, invitations.presentation)}
                </label>
                <Select
                    id="invite-presentation"
                    value=chosen
                    options
                    on_change=Callback::new(move |id| presentation.set(Some(id)))
                />
            </div>
        </Show>
    }
}
