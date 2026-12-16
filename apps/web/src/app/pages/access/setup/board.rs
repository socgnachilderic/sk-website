//! The board: the sheet with its form, the tracing paper with the drawing.

use leptos::prelude::*;

use super::super::TornEdge;
use super::super::sequence::{Script, Sequence, Trace};
use super::bill::BillOfParts;
use super::contact::ContactGroup;
use super::password::PasswordGroup;
use super::place::PlaceGroup;
use super::sheet::Sheet;
use super::submit::{SubmitRow, send};
use super::top::SheetTop;
use super::you::YouGroup;
use crate::app::layout::PageMeta;
use crate::features::account::AccessFailure;
use crate::i18n::{t_string, use_i18n};

#[component]
pub(super) fn SetUpBoard() -> impl IntoView {
    let i18n = use_i18n();
    let sheet = Sheet::new();
    provide_context(sheet);
    let busy = Signal::derive(move || sheet.pending.get() || sheet.granted.get());
    let done = Signal::derive(move || sheet.groups());
    let group = move |index: usize| Signal::derive(move || done.get()[index]);
    let trace = Signal::derive(move || {
        let filled = done.get().iter().filter(|done| **done).count();
        let by_provider = sheet.failure.get() == Some(AccessFailure::ProviderAccountTaken);
        Trace::set_up(sheet.progress(), filled, 4, by_provider)
    });
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        send(&sheet, i18n.get_locale_untracked());
    };

    view! {
        <PageMeta title=Signal::derive(move || t_string!(i18n, setup.title).to_string()) page=None />
        <div class="setup-board">
            <main class="setup-sheet" id="content" tabindex="-1">
                <SheetTop />
                <div class="setup-body">
                    <p class="setup-kicker">
                        <span>"00"</span>
                        {move || t_string!(i18n, setup.kicker)}
                    </p>
                    <h1>{move || t_string!(i18n, setup.heading)}</h1>
                    <p class="setup-lede">{move || t_string!(i18n, setup.body)}</p>
                    <form class="setup-form" novalidate on:submit=submit>
                        <fieldset disabled=busy aria-busy=move || busy.get().to_string()>
                            <legend class="sr-only">{move || t_string!(i18n, setup.heading)}</legend>
                            <YouGroup done=group(0) />
                            <ContactGroup done=group(1) />
                            <PlaceGroup done=group(2) />
                            <PasswordGroup done=group(3) />
                            <SubmitRow />
                        </fieldset>
                    </form>
                </div>
            </main>
            <aside class="setup-trace">
                <TornEdge />
                <Sequence script=Signal::derive(|| Script::SetUp) trace />
                <BillOfParts done />
            </aside>
        </div>
    }
}
