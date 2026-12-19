use leptos::prelude::*;

use crate::i18n::{Locale, t_string, td_string, use_i18n};

/// One bar: its label, an optional line under it, and its value.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Bar {
    label: String,
    note: Option<String>,
    value: u32,
}

/// Visits per source family, the families in a fixed order.
#[component]
pub(super) fn Sources(sources: Vec<(String, u32)>) -> impl IntoView {
    let i18n = use_i18n();
    let sources = StoredValue::new(sources);
    let bars = Signal::derive(move || {
        let locale = i18n.get_locale();
        sources.with_value(|sources| {
            sources
                .iter()
                .map(|(code, value)| Bar {
                    label: source_name(locale, code).to_owned(),
                    note: None,
                    value: *value,
                })
                .collect::<Vec<_>>()
        })
    });
    let take = Signal::derive(move || {
        let bars = bars.get();
        let total: u32 = bars.iter().map(|bar| bar.value).sum();
        bars.iter()
            .max_by_key(|bar| bar.value)
            .filter(|_| total > 0)
            .map(|bar| {
                t_string!(
                    i18n,
                    admin.dashboard.audience.sources_take,
                    source = &bar.label,
                    share = (bar.value * 100 + total / 2) / total
                )
                .to_string()
            })
    });

    view! { <BarCard id="sources-title" title=|locale| td_string!(locale, admin.dashboard.audience.sources) take bars /> }
}

fn source_name(locale: Locale, code: &str) -> &'static str {
    match code {
        "search" => td_string!(locale, admin.dashboard.audience.source.search),
        "social" => td_string!(locale, admin.dashboard.audience.source.social),
        "referral" => td_string!(locale, admin.dashboard.audience.source.referral),
        _ => td_string!(locale, admin.dashboard.audience.source.direct),
    }
}

/// The most read pages, by their path without the language.
#[component]
pub(super) fn Pages(pages: Vec<(String, u32)>) -> impl IntoView {
    let i18n = use_i18n();
    let pages = StoredValue::new(pages);
    let bars = Signal::derive(move || {
        let locale = i18n.get_locale();
        pages.with_value(|pages| {
            pages
                .iter()
                .map(|(path, value)| Bar {
                    label: if path == "/" {
                        td_string!(locale, admin.dashboard.audience.home).to_owned()
                    } else {
                        path.trim_start_matches('/').to_owned()
                    },
                    note: (path != "/").then(|| format!("/{}{path}", locale.code())),
                    value: *value,
                })
                .collect::<Vec<_>>()
        })
    });
    let take = Signal::derive(move || {
        bars.get().first().map(|bar| {
            t_string!(i18n, admin.dashboard.audience.pages_take, page = &bar.label).to_string()
        })
    });

    view! { <BarCard id="pages-title" title=|locale| td_string!(locale, admin.dashboard.audience.pages) take bars /> }
}

/// A card of horizontal bars, all in ink, the longest at full width.
#[component]
fn BarCard(
    id: &'static str,
    title: fn(Locale) -> &'static str,
    take: Signal<Option<String>>,
    bars: Signal<Vec<Bar>>,
) -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <section class="card chart-card bar-card" aria-labelledby=id>
            <div class="card-head">
                <div class="ch-title">
                    <h2 id=id>{move || title(i18n.get_locale())}</h2>
                    <p class="takeaway">
                        {move || take.get().unwrap_or_else(|| t_string!(i18n, admin.dashboard.audience.empty).to_owned())}
                    </p>
                </div>
            </div>
            <ol class="bars">
                {move || {
                    let bars = bars.get();
                    let most = bars.iter().map(|bar| bar.value).max().unwrap_or(0).max(1);
                    bars.into_iter()
                        .map(|bar| {
                            let width = f64::from(bar.value) / f64::from(most);
                            view! {
                                <li>
                                    <span class="b-label">{bar.label}{bar.note.map(|note| view! { <small>{note}</small> })}</span>
                                    <span class="b-track">
                                        <span class="b-bar" style=format!("--w: {width:.3}")></span>
                                        <span class="b-val">{bar.value}</span>
                                    </span>
                                </li>
                            }
                        })
                        .collect_view()
                }}
            </ol>
        </section>
    }
}
