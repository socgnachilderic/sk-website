use leptos::prelude::*;

use crate::app::layout::{Section, Workshop};
use crate::app::pages::entry::EntrySection;
use crate::app::routes::Detail;
use crate::features::site_pages::{CopyPage, PageLineView, list_owner_pages};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::PageHead;

/// `/{lang}/admin/pages`.
#[component]
pub(crate) fn AdminPagesPage() -> impl IntoView {
    let i18n = use_i18n();
    let pages = Resource::new(|| (), |()| list_owner_pages());
    let draw = Callback::new(|pages: Vec<PageLineView>| view! { <Rows pages /> }.into_any());
    view! {
        <Workshop
            section=Section::Pages
            title=|locale, name| td_string!(locale, pages.title, name = name).to_string()
        >
            <PageHead
                title=Signal::derive(move || t_string!(i18n, admin.sections.pages).to_owned())
                lead=|locale| td_string!(locale, pages.lead)
            />
            <EntrySection list=pages draw />
        </Workshop>
    }
}

#[component]
fn Rows(pages: Vec<PageLineView>) -> impl IntoView {
    let i18n = use_i18n();
    let row = move |code: &'static str,
                    label: Box<dyn Fn(Locale) -> &'static str + Send + Sync>,
                    published: bool| {
        view! {
            <tr>
                <td class="lead">
                    <a class="t-title pencil" href=move || Detail::AdminPage.path(i18n.get_locale(), code)>
                        {move || label(i18n.get_locale())}
                    </a>
                </td>
                <td>
                    <span class="pill" class:read=published class:draft=!published>
                        {move || if published {
                            t_string!(i18n, pages.online)
                        } else {
                            t_string!(i18n, pages.draft)
                        }}
                    </span>
                </td>
            </tr>
        }
    };
    view! {
        <div class="table-wrap">
            <table class="schedule">
                <thead>
                    <tr>
                        <th scope="col">{move || t_string!(i18n, pages.page)}</th>
                        <th scope="col">{move || t_string!(i18n, pages.state)}</th>
                    </tr>
                </thead>
                <tbody>
                    {[CopyPage::Home, CopyPage::Method]
                        .map(|page| row(page.code(), Box::new(move |locale| page.label(locale)), true))
                        .collect_view()}
                    {pages
                        .into_iter()
                        .map(|line| {
                            let page = line.page;
                            row(page.code(), Box::new(move |locale| page.label(locale)), line.published)
                        })
                        .collect_view()}
                </tbody>
            </table>
        </div>
    }
}
