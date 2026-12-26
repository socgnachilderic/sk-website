use leptos::prelude::*;
use leptos_use::signal_debounced;
use sk_document::Block;

use super::fields::is_blank;
use crate::features::document::{DocumentBlocks, Preview as Drawn, Problem, draw_block};
use crate::i18n::{t_string, use_i18n};

/// How long writing pauses before the block is drawn again.
const PAUSE_MS: f64 = 400.0;

/// The block as readers will get it, drawn by the server while its source
/// is written, or what keeps it from them. The last drawing stays while the
/// next is on its way.
#[component]
pub(super) fn Preview(block: RwSignal<Block>) -> impl IntoView {
    let i18n = use_i18n();
    let settled: Signal<Block> = signal_debounced(block, PAUSE_MS);
    let drawn = LocalResource::new(move || {
        let (block, locale) = (settled.get(), i18n.get_locale());
        async move {
            if is_blank(&block) {
                return Ok(Drawn::default());
            }

            draw_block(block, locale).await
        }
    });
    let view = RwSignal::new(None);
    let refused = RwSignal::new(None::<String>);
    Effect::new(move |_| {
        let Some(answer) = drawn.get() else { return };
        let locale = i18n.get_locale_untracked();

        match answer {
            Ok(preview) => {
                refused.set(preview.problem.map(|problem| match problem {
                    Problem::Broken(why) => t_string!(i18n, editor.broken, why = why).to_string(),
                    Problem::Heavy(weight) => {
                        t_string!(i18n, editor.heavy, weight = weight).to_string()
                    }
                }));

                // A source being written is often broken: its last drawing
                // stays in sight.
                if preview.view.is_some() || refused.with_untracked(Option::is_none) {
                    view.set(preview.view);
                }
            }
            Err(error) => refused.set(Some(error.message(locale))),
        }
    });

    view! {
        <div class="editor-preview">
            {move || view.get().map(|view| view! { <DocumentBlocks blocks=vec![view] /> })}
        </div>
        <p class="editor-problem" role="status">{refused}</p>
    }
}
