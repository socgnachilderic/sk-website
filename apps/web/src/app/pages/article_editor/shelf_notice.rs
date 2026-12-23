use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::features::blog::shelve_article;
use crate::features::shelf::{ShelfMove, ShelfPlace};
use crate::i18n::{t_string, td_string, use_i18n};
use crate::shared::components::{Alert, Toaster, Tone};
use crate::shared::hydration::use_hydrated;

/// Says, above the editor, that the article is archived or in the trash,
/// with the button that brings it back. An article in the trash is not
/// opened: it is restored first.
#[component]
pub(super) fn ShelfNotice(
    id: String,
    place: ShelfPlace,
    /// Called once it moved, to open it again.
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();
    let toaster = Toaster::use_toaster();
    let id = StoredValue::new(id);

    let motion = match place {
        ShelfPlace::Current => return None,
        ShelfPlace::Archived => ShelfMove::Unarchive,
        ShelfPlace::Trashed => ShelfMove::Restore,
    };

    let bring_back = move |_| {
        let locale = i18n.get_locale_untracked();
        spawn_local(async move {
            if shelve_article(id.get_value(), motion).await.is_err() {
                toaster.fail(td_string!(locale, shelf.failed).to_owned());
            }

            changed.run(());
        });
    };
    let message = Signal::derive(move || {
        Some(match place {
            ShelfPlace::Trashed => t_string!(i18n, shelf.article.trashed_notice).to_owned(),
            _ => t_string!(i18n, shelf.article.archived_notice).to_owned(),
        })
    });
    Some(view! {
        <div class="shelf-notice">
            <Alert message tone=Tone::Info />
            <button class="btn btn-sm btn-line" type="button" disabled=move || !hydrated.get() on:click=bring_back>
                {move || match motion {
                    ShelfMove::Restore => t_string!(i18n, shelf.restore),
                    _ => t_string!(i18n, shelf.unarchive),
                }}
            </button>
        </div>
    })
}
