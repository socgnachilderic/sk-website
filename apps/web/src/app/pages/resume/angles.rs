use leptos::prelude::*;

use super::print_button::PrintButton;
use crate::app::routes::Page;
use crate::i18n::{t_string, use_i18n};

/// The angles the résumé can be told from, as links, and the print button.
/// Neither prints.
#[component]
pub(super) fn Angles(angles: Vec<String>, angle: Option<String>) -> impl IntoView {
    let i18n = use_i18n();
    let resume = move || Page::Resume.path(i18n.get_locale());
    let plain = angle.is_none();
    view! {
        <div class="resume-tools">
            {(!angles.is_empty()).then(|| view! {
                <nav class="chip-row" aria-label=move || t_string!(i18n, resume.angles)>
                    <span class="chip-row-label">{move || t_string!(i18n, resume.angles)}</span>
                    <ul>
                        <li>
                            <a class="filter-chip" href=resume aria-current=plain.then_some("page")>
                                {move || t_string!(i18n, resume.plain)}
                            </a>
                        </li>
                        {angles.into_iter().map(|name| {
                            let current = angle.as_deref() == Some(name.as_str());
                            let href = {
                                let name = name.clone();
                                move || format!("{}?angle={name}", resume())
                            };
                            view! {
                                <li>
                                    <a class="filter-chip" href=href aria-current=current.then_some("page")>
                                        {label(&name)}
                                    </a>
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                </nav>
            })}
            <PrintButton />
        </div>
    }
}

/// `devops` as « Devops »: angles are named in the content, which reads the
/// same in both languages.
fn label(slug: &str) -> String {
    let words = slug.replace('-', " ");
    let mut letters = words.chars();
    letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::label;

    #[test]
    fn an_angle_reads_as_a_capitalised_word() {
        assert_eq!(label("tech-lead"), "Tech lead");
        assert_eq!(label(""), "");
    }
}
