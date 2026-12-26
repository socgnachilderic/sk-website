use leptos::prelude::*;
use leptos_router::hooks::{use_params_map, use_query_map};

use super::copy_desk::CopyDesk;
use super::page_desk::PageDesk;
use crate::app::layout::{Section, Workshop};
use crate::app::routes::Page;
use crate::features::site_pages::{CopyPage, WrittenPage, fetch_page_editor};
use crate::i18n::{Locale, t_string, td_string, use_i18n};
use crate::shared::components::PageHead;

/// What an address of the editor names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Named {
    Copy(CopyPage),
    Written(WrittenPage),
}

impl Named {
    fn parse(name: &str) -> Option<Self> {
        [CopyPage::Home, CopyPage::Method]
            .into_iter()
            .find(|page| page.code() == name)
            .map(Self::Copy)
            .or_else(|| {
                WrittenPage::ALL
                    .into_iter()
                    .find(|page| page.code() == name)
                    .map(Self::Written)
            })
    }

    fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Copy(page) => page.label(locale),
            Self::Written(page) => page.label(locale),
        }
    }
}

/// `/{lang}/admin/pages/{name}?language=fr|en`.
#[component]
pub(crate) fn PageEditorPage() -> impl IntoView {
    let i18n = use_i18n();
    let params = use_params_map();
    let query = use_query_map();
    let named = Memo::new(move |_| Named::parse(&params.read().get("slug").unwrap_or_default()));
    // The language of the text; the page's own by default.
    let language = Memo::new(move |_| {
        query
            .read()
            .get("language")
            .and_then(|code| code.parse().ok())
            .unwrap_or_else(|| i18n.get_locale_untracked())
    });
    let editor = Resource::new(
        move || (named.get(), language.get()),
        async |(named, language)| match named {
            Some(Named::Written(page)) => fetch_page_editor(page, language).await.map(Some),
            _ => Ok(None),
        },
    );
    let leaf = Signal::derive(move || {
        named.get().map_or_else(String::new, |named| {
            named.label(i18n.get_locale()).to_owned()
        })
    });

    view! {
        <Workshop
            section=Section::Pages
            title=|locale, name| td_string!(locale, pages.title, name = name).to_string()
            leaf=leaf
            wide=true
        >
            <Transition>
                {move || Suspend::new(async move {
                    let opened = editor.await;

                    match (named.get(), opened) {
                        (Some(Named::Copy(page)), _) => view! { <CopyDesk page /> }.into_any(),
                        (Some(Named::Written(_)), Ok(Some(page))) => {
                            let language = language.get_untracked();
                            let changed = Callback::new(move |()| editor.refetch());
                            view! { <PageDesk page language changed /> }.into_any()
                        }
                        (_, Err(error)) => view! {
                            <p class="hint" role="alert">{move || error.message(i18n.get_locale())}</p>
                        }
                            .into_any(),
                        _ => view! {
                            <PageHead title=Signal::derive(move || t_string!(i18n, pages.not_found).to_owned()) />
                        }
                            .into_any(),
                    }
                })}
            </Transition>
            <a class="more-link" href=move || Page::AdminPages.path(i18n.get_locale())>
                {move || t_string!(i18n, pages.back)}
            </a>
        </Workshop>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_names_a_page_the_owner_writes() {
        assert_eq!(Named::parse("home"), Some(Named::Copy(CopyPage::Home)));
        assert_eq!(
            Named::parse("about"),
            Some(Named::Written(WrittenPage::About))
        );
        assert_eq!(Named::parse("projects"), None);
    }
}
