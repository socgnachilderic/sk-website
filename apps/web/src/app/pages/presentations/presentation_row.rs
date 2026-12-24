use leptos::prelude::*;

use super::row_actions::RowActions;
use crate::app::pages::lists::{PickRow, Selection};
use crate::app::pages::shelf::{DeletedOn, Shelving};
use crate::app::routes::Detail;
use crate::features::presentations::{PresentationLine, PresentationView};
use crate::features::shelf::ShelfPlace;
use crate::i18n::{t_string, use_i18n};
use crate::shared::hydration::use_hydrated;
use crate::shared::i18n::Moment;

/// One presentation in the table: its title and hook, its language and
/// size, what came of its invitations, and what can be done with it.
#[component]
pub(super) fn PresentationRow(
    line: PresentationLine,
    /// The rows ticked.
    selection: Selection,
    shelving: Shelving,
    /// Called once the list has changed.
    changed: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let PresentationLine {
        presentation,
        invitations,
        opened,
        live,
        last_read,
    } = line;
    let PresentationView {
        id,
        language,
        title,
        hook,
        selections,
        place,
        deleted_at,
    } = presentation;
    let count = selections.len();
    let edit = {
        let id = id.clone();
        move || Detail::AdminPresentation.path(i18n.get_locale(), &id)
    };

    let hook = match hook {
        Some(hook) => view! { <span class="t-sub">{hook}</span> }.into_any(),
        None => {
            view! { <span class="t-sub">{move || t_string!(i18n, presentations.no_hook)}</span> }
                .into_any()
        }
    };

    view! {
        <tr>
            <PickRow selection id=id.clone() name=title.clone() />
            <td class="lead">
                {if place == ShelfPlace::Trashed {
                    view! { <span class="t-title">{title.clone()}</span> }.into_any()
                } else {
                    view! { <a class="t-title pencil" href=edit>{title.clone()}</a> }.into_any()
                }}
                {hook}
            </td>
            <td class="hide-sm">
                <span class="t-mono">{language.code().to_uppercase()}</span>
            </td>
            <td class="num hide-sm">
                <span class="t-mono">{count}</span>
            </td>
            <td class="nw">
                <InvitationsCell invitations opened live />
            </td>
            <td class="hide-sm">
                {match deleted_at {
                    Some(deleted) => view! { <DeletedOn deleted /> }.into_any(),
                    None => view! { <LastRead last_read /> }.into_any(),
                }}
            </td>
            <td class="end">
                <RowActions id title place shelving changed />
            </td>
        </tr>
    }
}

/// A bead per invitation, inked once opened, and how many still last.
#[component]
fn InvitationsCell(invitations: usize, opened: usize, live: usize) -> impl IntoView {
    let i18n = use_i18n();

    if invitations == 0 {
        return view! {
            <span class="pill draft">{move || t_string!(i18n, presentations.never_sent)}</span>
        }
        .into_any();
    }

    view! {
        <span class="beads" aria-hidden="true">
            {(0..invitations.min(6))
                .map(|index| view! { <i class:ring={index >= opened}></i> })
                .collect_view()}
        </span>
        <span class="t-mono">
            {move || t_string!(i18n, presentations.invitations_cell, count = invitations, live = live).to_string()}
        </span>
    }
    .into_any()
}

/// When the presentation was last read, and by whom.
#[component]
fn LastRead(last_read: Option<(Moment, String)>) -> impl IntoView {
    let i18n = use_i18n();
    let hydrated = use_hydrated();

    let Some((at, reader)) = last_read else {
        return view! { <span class="t-mono">"—"</span> }.into_any();
    };

    let now = Moment::now();
    view! {
        <time class="t-mono strong" datetime=at.iso()>
            {move || {
                let clock = at.shown(hydrated.get());
                let today = now.shown(hydrated.get()).day;
                format!("{} {} · {reader}", clock.day.relative(today, i18n.get_locale()), clock.time())
            }}
        </time>
    }
    .into_any()
}
