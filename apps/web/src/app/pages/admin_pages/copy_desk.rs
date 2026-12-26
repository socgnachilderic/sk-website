use leptos::prelude::*;

use crate::app::pages::entry::{Entry, EntryField, Form, LanguageSwitch, within};
use crate::app::pages::on_demand::{OnDemand, SaveButton, SaveStatus};
use crate::app::routes::Page;
use crate::features::site_pages::{CopyPage, SiteCopy, Spot, SpotGroup, WrittenLine, rewrite_copy};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::{PageHead, Toaster};
use crate::shared::i18n::Bilingual;
use crate::shared::leave_guard::LeaveConfirm;

/// The lines of a page, in the order of [`spots`].
type Lines = Bilingual<Vec<String>>;

fn spots(page: CopyPage) -> impl Iterator<Item = Spot> {
    SpotGroup::of(page).flat_map(SpotGroup::spots)
}

/// Every line of a page the owner may rewrite, chapter by chapter. The
/// chapters themselves are the code's.
#[component]
pub(super) fn CopyDesk(page: CopyPage) -> impl IntoView {
    let i18n = use_i18n();
    let toaster = Toaster::use_toaster();
    let copy = SiteCopy::use_copy();
    let mut lines = Lines::default();

    for locale in Locale::ALL {
        *lines.get_mut(locale) =
            untrack(|| spots(page).map(|spot| copy.text(spot, locale)).collect());
    }

    let form = Form::new(lines, i18n.get_locale_untracked());
    let saving = OnDemand::new(form.edits);
    let save = Callback::new(move |()| {
        let content = || {
            let written = form.values.with_untracked(|lines| {
                Locale::ALL
                    .into_iter()
                    .flat_map(|language| {
                        spots(page)
                            .zip(lines.get(language))
                            .map(move |(spot, text)| WrittenLine {
                                spot: spot.key().to_owned(),
                                language,
                                text: text.clone(),
                            })
                    })
                    .collect::<Vec<_>>()
            });
            Ok(async move {
                rewrite_copy(page.code().to_owned(), written).await?;
                // The pages of this visit say the new words at once.
                copy.refresh().await;
                Ok(())
            })
        };
        let done = move || {
            toaster.say(td_string!(i18n.get_locale_untracked(), pages.saved).to_owned());
        };
        saving.save(content, done);
    });
    let guard = saving.guard();

    let shown = match page {
        CopyPage::Home => Page::Home,
        CopyPage::Method => Page::Method,
    };

    let mut first = 0;
    let groups = SpotGroup::of(page)
        .map(|group| {
            let start = first;
            first += group.spots().count();
            view! { <Chapter form group start /> }
        })
        .collect_view();

    view! {
        <PageHead
            title=Signal::derive(move || page.label(i18n.get_locale()).to_owned())
            lead=|locale| td_string!(locale, pages.copy_lead)
        >
            <LanguageSwitch form />
            <a class="btn btn-line" href=move || shown.path(i18n.get_locale()) target="_blank">
                {move || t_string!(i18n, entry.view)}
            </a>
            <SaveButton saving save />
        </PageHead>
        {groups}
        <SaveStatus saving />
        <LeaveConfirm guard />
    }
}

/// The lines of one chapter; `start` is the place of its first among the
/// page's.
#[component]
fn Chapter(form: Form<Lines>, group: SpotGroup, start: usize) -> impl IntoView {
    let i18n = use_i18n();
    let fields = group
        .spots()
        .enumerate()
        .map(|(index, spot)| {
            let part = spot.part();
            let at = start + index;
            view! {
                <div class:copy-long=part.is_whole()>
                    <EntryField
                        form
                        id=spot.key().replace('.', "-")
                        label=part.name()
                        place=within(move |lines: &mut Lines, locale| lines.get_mut(locale).get_mut(at))
                        kind=if part.is_long() { Entry::Text(3) } else { Entry::Line }
                        // Left blank, the line goes back to the site's own.
                        placeholder=Signal::derive(move || spot.standard(form.locale()).to_owned())
                        told=true
                    />
                </div>
            }
        })
        .collect_view();
    view! {
        <section class="card entry-sheet">
            <h2>{move || group.label(i18n.get_locale())}</h2>
            <div class="copy-fields">{fields}</div>
        </section>
    }
}
