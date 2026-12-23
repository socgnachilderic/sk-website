use leptos::prelude::*;
use leptos_icons::Icon;

use super::{Shelving, words};
use crate::features::shelf::{ShelfMove, ShelfPlace};
use crate::i18n::use_i18n;
use crate::shared::components::Tooltip;
use crate::shared::hydration::use_hydrated;

/// The moves a row offers where it stands: in use, it goes to the archive
/// or the trash; archived, it comes back or goes to the trash; in the
/// trash, it is restored or deleted for good.
fn moves(place: ShelfPlace) -> [ShelfMove; 2] {
    match place {
        ShelfPlace::Current => [ShelfMove::Archive, ShelfMove::Trash],
        ShelfPlace::Archived => [ShelfMove::Unarchive, ShelfMove::Trash],
        ShelfPlace::Trashed => [ShelfMove::Restore, ShelfMove::Delete],
    }
}

fn icon(motion: ShelfMove) -> icondata_core::Icon {
    match motion {
        ShelfMove::Archive => icondata_lu::LuArchive,
        ShelfMove::Unarchive => icondata_lu::LuArchiveRestore,
        ShelfMove::Trash => icondata_lu::LuTrash2,
        ShelfMove::Restore => icondata_lu::LuRotateCcw,
        ShelfMove::Delete => icondata_lu::LuTrash,
    }
}

/// A row's shelf buttons. It reads only plain values and the list's own
/// signals, so it may outlive its row while the list is read again.
#[component]
pub(crate) fn ShelfButtons(
    shelving: Shelving,
    id: String,
    name: String,
    place: ShelfPlace,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let id = StoredValue::new(id);
    let name = StoredValue::new(name);
    moves(place)
        .into_iter()
        .map(|motion| {
            let destroys = matches!(motion, ShelfMove::Trash | ShelfMove::Delete);
            let label = move || words::named(i18n.get_locale(), motion, &name.get_value());
            view! {
                <Tooltip text=move || words::button(i18n.get_locale(), motion).to_owned()>
                    <button
                        type="button"
                        class="ghost"
                        class:danger=destroys
                        aria-haspopup=destroys.then_some("dialog")
                        aria-label=label
                        disabled=move || !hydrated.get()
                        on:click=move |_| shelving.ask(id.get_value(), name.get_value(), motion)
                    >
                        <Icon icon=icon(motion) />
                    </button>
                </Tooltip>
            }
        })
        .collect_view()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_trash_deletes_for_good() {
        for place in [ShelfPlace::Current, ShelfPlace::Archived] {
            assert!(!moves(place).contains(&ShelfMove::Delete));
        }

        assert!(moves(ShelfPlace::Trashed).contains(&ShelfMove::Delete));
    }
}
