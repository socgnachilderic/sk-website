use leptos::prelude::*;

use crate::app::pages::testimonials::TestimonialCard;
use crate::app::routes::Page;
use crate::features::testimonials::list_testimonials;
use crate::i18n::{t_string, use_i18n};

/// How many the home page shows; the others are a link away.
const SHOWN: usize = 3;

/// What the latest clients said of the collaboration. Absent while none
/// agreed to be published.
#[component]
pub(super) fn Testimonials() -> impl IntoView {
    let i18n = use_i18n();
    let told = Resource::new(|| (), |()| list_testimonials());
    view! {
        <Transition>
            {move || Suspend::new(async move {
                let told = told.await.unwrap_or_default();
                (!told.is_empty()).then(|| view! {
                    <section class="featured-articles layout-container" aria-labelledby="testimonials-title">
                        <span class="layer">{move || t_string!(i18n, testimonials.kicker)}</span>
                        <div class="featured-head">
                            <h2 id="testimonials-title">{move || t_string!(i18n, testimonials.heading)}</h2>
                            <a class="pencil" href=move || Page::Testimonials.path(i18n.get_locale())>
                                {move || t_string!(i18n, testimonials.all)}
                            </a>
                        </div>
                        <ul class="testimonial-list">
                            {told
                                .into_iter()
                                .take(SHOWN)
                                .map(|told| view! { <TestimonialCard told /> })
                                .collect_view()}
                        </ul>
                    </section>
                })
            })}
        </Transition>
    }
}
