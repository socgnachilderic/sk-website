use leptos::prelude::*;
use leptos_icons::Icon;

/// Pages listed on each side of the current one.
const AROUND: u32 = 1;

/// The pages a pagination lists, `None` standing for the ones it skips:
/// always the first and the last, and those around `page`.
fn steps(page: u32, pages: u32) -> Vec<Option<u32>> {
    let mut steps = Vec::new();

    for number in 1..=pages {
        let near = number.abs_diff(page) <= AROUND;

        if number == 1 || number == pages || near {
            steps.push(Some(number));
        } else if steps.last() != Some(&None) {
            steps.push(None);
        }
    }

    // A gap standing for a single page shows that page instead.
    for at in 1..steps.len().saturating_sub(1) {
        if let (Some(Some(before)), None, Some(Some(after))) =
            (steps.get(at - 1), steps[at], steps.get(at + 1))
            && after - before == 2
        {
            steps[at] = Some(before + 1);
        }
    }

    steps
}

/// Previous, numbered and next pages of a list; hidden while it holds a
/// single page. Drawn again with each page of the list, it reads the
/// current page and plain values only, as the checkbox does.
#[component]
pub(crate) fn Pagination(
    /// The current page, counted from 1.
    page: RwSignal<u32>,
    pages: u32,
    /// What the navigation is, for assistive technologies.
    #[prop(into)]
    label: Signal<String>,
    #[prop(into)] previous: Signal<String>,
    #[prop(into)] next: Signal<String>,
    /// The name of page `n`, for assistive technologies.
    named: impl Fn(u32) -> String + Clone + Send + Sync + 'static,
) -> impl IntoView {
    let go = move |to: u32| page.set(to.clamp(1, pages.max(1)));
    view! {
        <nav class="pagination" aria-label=label class:hidden={ pages <= 1 }>
            <button
                type="button"
                aria-label=previous
                disabled=move || { page.get() <= 1 }
                on:click=move |_| go(page.get_untracked().saturating_sub(1))
            >
                <span aria-hidden="true"><Icon icon=icondata_lu::LuChevronLeft /></span>
            </button>
            {move || {
                steps(page.get(), pages)
                    .into_iter()
                    .map(|step| match step {
                        Some(number) => {
                            let named = named.clone();
                            let current = move || page.get() == number;
                            view! {
                                <button
                                    type="button"
                                    aria-label=move || named(number)
                                    aria-current=move || current().then_some("page")
                                    on:click=move |_| go(number)
                                >
                                    {number}
                                </button>
                            }
                                .into_any()
                        }
                        None => view! { <span class="gap" aria-hidden="true">"…"</span> }.into_any(),
                    })
                    .collect_view()
            }}
            <button
                type="button"
                aria-label=next
                disabled=move || { page.get() >= pages }
                on:click=move |_| go(page.get_untracked() + 1)
            >
                <span aria-hidden="true"><Icon icon=icondata_lu::LuChevronRight /></span>
            </button>
        </nav>
    }
}

#[cfg(test)]
mod tests {
    use super::steps;

    #[test]
    fn a_few_pages_are_all_listed() {
        assert_eq!(steps(1, 1), [Some(1)]);
        assert_eq!(steps(2, 4), [Some(1), Some(2), Some(3), Some(4)]);
    }

    #[test]
    fn far_pages_are_skipped_but_never_a_single_one() {
        assert_eq!(steps(1, 9), [Some(1), Some(2), None, Some(9)]);
        assert_eq!(
            steps(5, 9),
            [Some(1), None, Some(4), Some(5), Some(6), None, Some(9)]
        );
        assert_eq!(
            steps(3, 9),
            [Some(1), Some(2), Some(3), Some(4), None, Some(9)]
        );
    }
}
