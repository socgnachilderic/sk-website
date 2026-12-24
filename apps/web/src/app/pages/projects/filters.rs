use leptos::prelude::*;

use crate::app::pages::format;
use crate::app::routes::projects_filtered;
use crate::features::portfolio::FacetView;
use crate::i18n::{Locale, t_string, td_string, use_i18n};

/// The filter of the list, as it stands in the address.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Filter {
    pub(super) technology: Option<String>,
    pub(super) kind: Option<String>,
}

impl Filter {
    pub(super) fn is_empty(&self) -> bool {
        self.technology.is_none() && self.kind.is_none()
    }
}

/// What a chip says.
#[derive(Debug, Clone)]
enum Label {
    /// No filter on this row.
    All,
    /// A technology's name.
    Named(String),
    /// A kind's code.
    Kind(String),
}

impl Label {
    fn text(&self, locale: Locale) -> String {
        match self {
            Self::All => td_string!(locale, projects.all).to_owned(),
            Self::Named(name) => name.clone(),
            Self::Kind(code) => format::kind(locale, code).to_owned(),
        }
    }
}

/// Technologies shown before « + n more »: the most used ones.
const SHOWN_TECHNOLOGIES: usize = 8;

/// A chip leads to the list filtered as it says, keeping the other row's
/// choice.
#[derive(Debug, Clone)]
struct Chip {
    leads_to: Filter,
    label: Label,
    count: Option<usize>,
    current: bool,
}

/// Two rows of chips, technologies then kinds. Each chip is a link: the
/// filter lives in the address, so it can be shared and works without
/// JavaScript.
#[component]
pub(super) fn Filters(
    filter: Filter,
    technologies: Vec<FacetView>,
    kinds: Vec<FacetView>,
) -> impl IntoView {
    let i18n = use_i18n();
    let technologies = with_current(technologies, filter.technology.as_deref());
    let kinds = with_current(kinds, filter.kind.as_deref());
    let technology_row = std::iter::once(Chip {
        leads_to: Filter {
            technology: None,
            ..filter.clone()
        },
        label: Label::All,
        count: None,
        current: filter.technology.is_none(),
    })
    .chain(technologies.into_iter().map(|facet| Chip {
        current: filter.technology.as_ref() == Some(&facet.slug),
        leads_to: Filter {
            technology: Some(facet.slug),
            ..filter.clone()
        },
        label: Label::Named(facet.name),
        count: Some(facet.count),
    }))
    .collect();
    let kind_row = std::iter::once(Chip {
        leads_to: Filter {
            kind: None,
            ..filter.clone()
        },
        label: Label::All,
        count: None,
        current: filter.kind.is_none(),
    })
    .chain(kinds.into_iter().map(|facet| Chip {
        current: filter.kind.as_ref() == Some(&facet.slug),
        leads_to: Filter {
            kind: Some(facet.slug.clone()),
            ..filter.clone()
        },
        label: Label::Kind(facet.slug),
        count: Some(facet.count),
    }))
    .collect();

    view! {
        <nav class="filters" aria-label=move || t_string!(i18n, projects.filter_label)>
            <ChipRow
                label=Signal::derive(move || t_string!(i18n, projects.technology))
                chips=technology_row
                shown=SHOWN_TECHNOLOGIES
            />
            <ChipRow label=Signal::derive(move || t_string!(i18n, projects.kind)) chips=kind_row />
        </nav>
    }
}

/// The values to filter on, and the one applied even when no project has it
/// any more (an old link): the reader sees what filters the list.
fn with_current(mut facets: Vec<FacetView>, current: Option<&str>) -> Vec<FacetView> {
    if let Some(current) = current
        && !facets.iter().any(|facet| facet.slug == current)
    {
        facets.push(FacetView {
            slug: current.to_owned(),
            name: current.to_owned(),
            count: 0,
        });
    }

    facets
}

/// A row of chips. Past `shown` (« All » not counted), the others wait behind
/// « + n more », opened without JavaScript; the applied one always shows.
#[component]
fn ChipRow(
    label: Signal<&'static str>,
    chips: Vec<Chip>,
    #[prop(optional)] shown: Option<usize>,
) -> impl IntoView {
    let i18n = use_i18n();
    // « All » comes first and always shows, like the applied value.
    let extra =
        |index: usize, chip: &Chip| shown.is_some_and(|shown| index > shown) && !chip.current;
    let hidden = chips
        .iter()
        .enumerate()
        .filter(|(index, chip)| extra(*index, chip))
        .count();
    let items = chips
        .into_iter()
        .enumerate()
        .map(|(index, chip)| {
            let extra = extra(index, &chip);
            view! { <ChipLink chip extra /> }
        })
        .collect_view();
    view! {
        <div class="chip-row">
            <span class="chip-row-label">{label}</span>
            <ul>
                {items}
                {(hidden > 0)
                    .then(|| view! {
                        <li>
                            <details class="more-chips">
                                <summary class="filter-chip">
                                    <span class="when-closed">
                                        {move || t_string!(i18n, projects.more, count = hidden)}
                                    </span>
                                    <span class="when-open">{move || t_string!(i18n, projects.less)}</span>
                                </summary>
                            </details>
                        </li>
                    })}
            </ul>
        </div>
    }
}

#[component]
fn ChipLink(chip: Chip, #[prop(optional)] extra: bool) -> impl IntoView {
    let i18n = use_i18n();
    let Chip {
        leads_to,
        label,
        count,
        current,
    } = chip;
    let href = move || {
        projects_filtered(
            i18n.get_locale(),
            leads_to.technology.as_deref(),
            leads_to.kind.as_deref(),
        )
    };
    view! {
        <li class:extra-chip=extra>
            <a class="filter-chip" href=href aria-current=current.then_some("true")>
                {move || label.text(i18n.get_locale())}
                {count.map(|count| view! { <small>{count}</small> })}
            </a>
        </li>
    }
}
