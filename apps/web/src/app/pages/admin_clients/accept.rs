use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;

use super::requests_page::Answering;
use crate::app::pages::entry::{EntryField, Form, HoldsPerson, PersonFields, at};
use crate::features::clients::{AcceptEntry, PersonEntry, accept_request};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Alert, Drawer, Toaster};

impl HoldsPerson for AcceptEntry {
    fn person(&mut self, at: usize) -> Option<&mut PersonEntry> {
        self.people.get_mut(at)
    }
}

/// Opening a space: the organisation's name, and who is invited into it.
#[component]
pub(super) fn AcceptPanel(answering: Answering) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <Drawer
            open=answering.accepting
            id="accept-request"
            title=Signal::derive(move || t_string!(i18n, clients.accept_title).to_owned())
            lead=Signal::derive(move || t_string!(i18n, clients.accept_lead).to_owned())
            close_label=Signal::derive(move || t_string!(i18n, admin.close).to_owned())
        >
            {move || {
                answering
                    .request
                    .get()
                    .map(|request| view! { <AcceptForm answering entry=AcceptEntry::from(&request) /> })
            }}
        </Drawer>
    }
}

#[component]
fn AcceptForm(answering: Answering, entry: AcceptEntry) -> impl IntoView {
    let i18n = use_i18n();
    let toaster = Toaster::use_toaster();
    let form = Form::new(entry, i18n.get_locale_untracked());
    let count = Memo::new(move |_| form.values.with(|entry| entry.people.len()));
    let pending = RwSignal::new(false);
    let refused = RwSignal::new(None::<String>);
    let accept = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        pending.set(true);
        refused.set(None);
        spawn_local(async move {
            let locale = i18n.get_locale_untracked();
            let entry = form.values.get_untracked();
            let name = entry.organisation.clone();
            let accepted = accept_request(entry).await;
            pending.try_set(false);

            match accepted {
                Ok(undelivered) => {
                    if undelivered.is_empty() {
                        toaster.say(td_string!(locale, clients.accepted, name = name).to_string());
                    } else {
                        let emails = undelivered.join(", ");
                        toaster.fail(
                            td_string!(locale, clients.undelivered, emails = emails).to_string(),
                        );
                    }

                    answering.accepting.set(false);
                    answering.answered.run(());
                }
                Err(error) => {
                    refused.try_set(Some(error.message(locale)));
                }
            }
        });
    };

    view! {
        <form on:submit=accept>
            <EntryField
                form
                id="organisation"
                label=|locale| td_string!(locale, clients.organisation)
                place=at(|entry: &mut AcceptEntry, _| &mut entry.organisation)
                required=true
            />
            <fieldset class="angles">
                <legend>{move || t_string!(i18n, clients.people)}</legend>
                <For each=move || 0..count.get() key=|at| *at let(at)>
                    <div class="angle">
                        <PersonFields form id=format!("person-{at}") at />
                        <Show when=move || { count.get() > 1 }>
                            <button
                                class="more-link"
                                type="button"
                                on:click=move |_| form.change(|entry| {
                                    if at < entry.people.len() {
                                        entry.people.remove(at);
                                    }
                                })
                            >
                                {move || t_string!(i18n, clients.remove_person)}
                            </button>
                        </Show>
                    </div>
                </For>
                <button
                    class="btn btn-line"
                    type="button"
                    on:click=move |_| form.change(|entry| entry.people.push(PersonEntry::default()))
                >
                    <Icon icon=icondata_lu::LuPlus />
                    {move || t_string!(i18n, clients.add_person)}
                </button>
            </fieldset>
            <Alert message=refused />
            <footer class="side-panel-foot">
                <button class="btn btn-line" type="button" on:click=move |_| answering.accepting.set(false)>
                    {move || t_string!(i18n, entry.cancel)}
                </button>
                <button class="btn" type="submit" disabled=move || pending.get()>
                    {move || t_string!(i18n, clients.open_space)}
                </button>
            </footer>
        </form>
    }
}
