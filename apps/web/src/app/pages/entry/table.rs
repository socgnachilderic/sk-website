use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_icons::Icon;

use super::{Entries, Managed};
use crate::features::library::Way;
use crate::i18n::{Locale, t_string, use_i18n};
use crate::shared::components::{EmptyState, Skeleton, Toaster, Tooltip};
use crate::shared::error::AppError;
use crate::shared::hydration::use_hydrated;

/// A card that waits for what it lists, then draws it.
#[component]
pub(crate) fn EntrySection<T: Clone + Send + Sync + 'static>(
    list: Resource<Result<T, AppError>>,
    draw: Callback<T, AnyView>,
) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <section class="card table-card">
            <Transition fallback=move || view! { <Skeleton label=move || t_string!(i18n, admin.loading).to_owned() /> }>
                {move || Suspend::new(async move {
                    match list.await {
                        Ok(list) => draw.run(list),
                        Err(error) => view! {
                            <p class="hint" role="alert">{move || error.message(i18n.get_locale())}</p>
                        }
                            .into_any(),
                    }
                })}
            </Transition>
        </section>
    }
}

/// The entries, one per row, with what may be done to each.
#[component]
pub(crate) fn EntryTable<T: Managed>(
    entries: Entries<T>,
    rows: Vec<T>,
    /// The headings of the cells `cells` draws.
    columns: &'static [fn(Locale) -> &'static str],
    /// An entry's `<td>`s, the first one its name.
    cells: Callback<T, AnyView>,
    /// What the table says while it is empty: a title, a sentence.
    empty: [fn(Locale) -> &'static str; 2],
    /// Whether the owner orders the list; else it follows a rule.
    #[prop(optional)]
    ordered: bool,
) -> impl IntoView {
    let i18n = use_i18n();

    if rows.is_empty() {
        let [title, body] = empty;
        return view! {
            <EmptyState
                title=Signal::derive(move || title(i18n.get_locale()).to_owned())
                body=Signal::derive(move || body(i18n.get_locale()).to_owned())
            />
        }
        .into_any();
    }

    let last = rows.len() - 1;
    view! {
        <div class="table-wrap">
            <table class="schedule entry-table">
                <thead>
                    <tr>
                        {columns
                            .iter()
                            .map(|column| view! { <th scope="col">{move || column(i18n.get_locale())}</th> })
                            .collect_view()}
                        <th scope="col">
                            <span class="sr-only">{move || t_string!(i18n, entry.actions)}</span>
                        </th>
                    </tr>
                </thead>
                <tbody>
                    {rows
                        .into_iter()
                        .enumerate()
                        .map(|(at, entry)| view! {
                            <tr>
                                {cells.run(entry.clone())}
                                <td class="end"><RowActions entries entry ordered first={at == 0} last={at == last} /></td>
                            </tr>
                        })
                        .collect_view()}
                </tbody>
            </table>
        </div>
    }
    .into_any()
}

#[component]
fn RowActions<T: Managed>(
    entries: Entries<T>,
    entry: T,
    ordered: bool,
    first: bool,
    last: bool,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let toaster = Toaster::use_toaster();
    let entry = StoredValue::new(entry);
    let name = move || entry.with_value(|entry| entry.name(i18n.get_locale()));
    let shift = move |way: Way| {
        let Some(id) = entry.with_value(|entry| entry.id().map(str::to_owned)) else {
            return;
        };

        spawn_local(async move {
            if let Err(error) = T::shift(id, way).await {
                toaster.fail(error.message(i18n.get_locale_untracked()));
            }

            entries.changed.run(());
        });
    };
    view! {
        <span class="row-actions">
            {ordered
                .then(|| view! {
                    <Tooltip text=move || t_string!(i18n, entry.up).to_owned()>
                        <button
                            type="button"
                            class="ghost"
                            aria-label=move || t_string!(i18n, entry.up_named, name = name()).to_string()
                            disabled=move || first || !hydrated.get()
                            on:click=move |_| shift(Way::Up)
                        >
                            <Icon icon=icondata_lu::LuArrowUp />
                        </button>
                    </Tooltip>
                    <Tooltip text=move || t_string!(i18n, entry.down).to_owned()>
                        <button
                            type="button"
                            class="ghost"
                            aria-label=move || t_string!(i18n, entry.down_named, name = name()).to_string()
                            disabled=move || last || !hydrated.get()
                            on:click=move |_| shift(Way::Down)
                        >
                            <Icon icon=icondata_lu::LuArrowDown />
                        </button>
                    </Tooltip>
                })}
            <Tooltip text=move || t_string!(i18n, entry.edit).to_owned()>
                <button
                    type="button"
                    class="ghost"
                    aria-haspopup="dialog"
                    aria-label=move || t_string!(i18n, entry.edit_named, name = name()).to_string()
                    disabled=move || !hydrated.get()
                    on:click=move |_| entries.edit(entry.get_value())
                >
                    <Icon icon=icondata_lu::LuPencil />
                </button>
            </Tooltip>
            <Tooltip text=move || t_string!(i18n, entry.remove).to_owned()>
                <button
                    type="button"
                    class="ghost danger"
                    aria-haspopup="dialog"
                    aria-label=move || t_string!(i18n, entry.remove_named, name = name()).to_string()
                    disabled=move || !hydrated.get()
                    on:click=move |_| entries.ask(entry.get_value())
                >
                    <Icon icon=icondata_lu::LuTrash2 />
                </button>
            </Tooltip>
        </span>
    }
}
