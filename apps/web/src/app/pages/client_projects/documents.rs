use leptos::html::Input;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;

use crate::features::clients::{
    DocumentView, FILES_PATH, HEAVIEST_FILE, SENT_AS, TAKEN, VersionView, told_refusal,
};
use crate::i18n::{t_string, use_i18n};
use crate::shared::components::{EmptyState, Toaster};
use crate::shared::files;
use crate::shared::hydration::use_hydrated;

/// Sends a file: one field for the whole page, opened by the button of the
/// list or by a document's own.
#[derive(Clone, Copy)]
struct Sending {
    field: NodeRef<Input>,
    /// The document the file is a new version of.
    of: RwSignal<Option<String>>,
    pending: RwSignal<bool>,
    hydrated: ReadSignal<bool>,
}

impl Sending {
    fn ask(self, of: Option<String>) {
        self.of.set(of);

        if let Some(field) = self.field.get_untracked() {
            files::pick(&field);
        }
    }

    fn is_busy(self) -> bool {
        self.pending.get() || !self.hydrated.get()
    }
}

/// The documents of a project: each one with its last version, the earlier
/// ones a click away.
#[component]
pub(super) fn Documents(
    project: String,
    documents: Vec<DocumentView>,
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let toaster = Toaster::use_toaster();
    let sending = Sending {
        field: NodeRef::new(),
        of: RwSignal::new(None),
        pending: RwSignal::new(false),
        hydrated: use_hydrated(),
    };
    let address = format!("{FILES_PATH}/{project}");
    let files = StoredValue::new(address.clone());
    let send = move |_| {
        let Some(field) = sending.field.get_untracked() else {
            return;
        };

        let address = match sending.of.get_untracked() {
            Some(document) => format!("{address}?document={document}"),
            None => address.clone(),
        };

        let locale = i18n.get_locale_untracked();
        sending.pending.set(true);
        spawn_local(async move {
            let sent = files::send(&field, &address, SENT_AS, HEAVIEST_FILE).await;
            // The page may have been left meanwhile.
            sending.pending.try_set(false);

            match sent {
                Ok(None) => {}
                Ok(Some(_)) => {
                    toaster.say(crate::i18n::td_string!(locale, documents.sent).to_owned());
                    changed.try_run(());
                }
                Err(status) => toaster.fail(told_refusal(status, locale).to_owned()),
            }
        });
    };

    let listed = if documents.is_empty() {
        view! {
            <EmptyState
                title=Signal::derive(move || t_string!(i18n, documents.empty).to_owned())
                body=Signal::derive(move || t_string!(i18n, documents.empty_body).to_owned())
            >
                ""
            </EmptyState>
        }
        .into_any()
    } else {
        view! {
            <ul class="documents">
                {documents
                    .into_iter()
                    .map(|document| view! { <DocumentRow document files sending /> })
                    .collect_view()}
            </ul>
        }
        .into_any()
    };

    view! {
        <section class="card">
            <header class="card-head">
                <h2>{move || t_string!(i18n, documents.heading)}</h2>
                <button
                    class="btn btn-line"
                    type="button"
                    disabled=move || sending.is_busy()
                    on:click=move |_| sending.ask(None)
                >
                    <span aria-hidden="true"><Icon icon=icondata_lu::LuUpload /></span>
                    {move || {
                        if sending.pending.get() {
                            t_string!(i18n, documents.sending)
                        } else {
                            t_string!(i18n, documents.deposit)
                        }
                    }}
                </button>
            </header>
            <input
                class="hidden"
                type="file"
                aria-label=move || t_string!(i18n, documents.deposit)
                accept=TAKEN
                node_ref=sending.field
                on:change=send
            />
            {listed}
            <p class="hint documents-help">{move || t_string!(i18n, documents.help)}</p>
        </section>
    }
}

#[component]
fn DocumentRow(
    document: DocumentView,
    /// Where the files of the project are read.
    files: StoredValue<String>,
    sending: Sending,
) -> impl IntoView {
    let i18n = use_i18n();
    let DocumentView {
        id,
        name,
        mut versions,
    } = document;
    let earlier = versions.split_off(versions.len().min(1));
    let folder = StoredValue::new(format!("{}/{id}", files.get_value()));
    let asked = id;
    let label = name.clone();
    let count = earlier.len();

    view! {
        <li>
            <div class="document-head">
                <p class="t-title">{name}</p>
                <button
                    class="btn btn-line"
                    type="button"
                    aria-label=move || t_string!(i18n, documents.renew_named, name = &label).to_string()
                    disabled=move || sending.is_busy()
                    on:click=move |_| sending.ask(Some(asked.clone()))
                >
                    {move || t_string!(i18n, documents.renew)}
                </button>
            </div>
            {versions.pop().map(|version| view! { <VersionLine version folder /> })}
            {(count > 0)
                .then(|| view! {
                    <details>
                        <summary>
                            {move || match count {
                                1 => t_string!(i18n, documents.earlier_one).to_owned(),
                                _ => t_string!(i18n, documents.earlier, count = count).to_string(),
                            }}
                        </summary>
                        {earlier
                            .into_iter()
                            .map(|version| view! { <VersionLine version folder /> })
                            .collect_view()}
                    </details>
                })}
        </li>
    }
}

/// A version: the way to its file, then who handed it over and when.
#[component]
fn VersionLine(version: VersionView, folder: StoredValue<String>) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let href = format!("{}/{}", folder.get_value(), version.number);
    let number = version.number;
    let at = version.at;
    let client = version.client.clone();
    view! {
        <p class="document-version">
            <a href=href download>
                {move || t_string!(i18n, documents.version, number = number).to_string()}
                <small>{move || version.weighed(i18n.get_locale())}</small>
            </a>
            <span class="t-sub">
                <time datetime=at.iso()>
                    {move || at.shown(hydrated.get()).day.written(i18n.get_locale())}
                </time>
                " · "
                {move || {
                    client
                        .clone()
                        .unwrap_or_else(|| t_string!(i18n, client_projects.owner).to_owned())
                }}
            </span>
        </p>
    }
}
