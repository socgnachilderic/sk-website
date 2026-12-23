//! The owner's character, standing beside the circuit's screen: a still image
//! first, then three.js takes over once loaded. The character waves on arrival
//! and at the answer, types while the chapters talk about code, follows the
//! pointer with its eyes and turns into an outline in the architect's view.
//!
//! The 3D never runs for visitors who save data, are on a slow connection,
//! have no WebGL 2 or asked for less motion: the image stays alone.

mod assets;

use leptos::html::Canvas;
use leptos::prelude::*;

use self::assets::{MODEL, POSTER_DAY, POSTER_NIGHT, POSTER_SCHEMA, SCENE};
use crate::shared::browser::Point;

/// Starts the scene as soon as the page is read, without waiting for the
/// page to be hydrated: the canvas shows itself once drawn. Runs only when the
/// 3D may run: no reduced motion, no data saving, no slow connection, WebGL 2.
/// Keep in step with `canAnimate` in `glue.js`, which does the same after a
/// navigation in the browser.
pub(crate) fn start_script() -> String {
    format!(
        r#"(()=>{{const canvas=document.currentScript.previousElementSibling,c=navigator.connection;if(matchMedia("(prefers-reduced-motion: reduce)").matches||c&&(c.saveData||/2g|3g/.test(c.effectiveType||""))||!("IntersectionObserver"in window&&"ResizeObserver"in window))return;const g=document.createElement("canvas").getContext("webgl2");if(!g)return;g.getExtension("WEBGL_lose_context")?.loseContext();const l=document.createElement("link");l.rel="preload";l.as="fetch";l.crossOrigin="anonymous";l.href="{MODEL}";document.head.append(l);const scene=import("{SCENE}").then(m=>m.mount(canvas)).catch(()=>null);window.skCharacter={{canvas,scene}}}})()"#
    )
}

/// The animation the character plays for a chapter of the journey.
fn animation(step: usize) -> &'static str {
    match step {
        // The greeting and the answer.
        0 | 7 => "Wave",
        // The interface and the API: the chapters about code.
        1 | 2 => "Typing",
        _ => "Idle",
    }
}

/// What the page tells the scene, and what it learns from it.
#[derive(Debug, Clone, Copy)]
#[cfg_attr(
    not(feature = "hydrate"),
    allow(dead_code, reason = "only the browser drives the scene")
)]
struct Controls {
    canvas: NodeRef<Canvas>,
    animation: Signal<&'static str>,
    schema: Memo<bool>,
    pointer: RwSignal<Option<Point>>,
}

#[component]
pub(super) fn Character(
    step: Memo<usize>,
    schema: Memo<bool>,
    pointer: RwSignal<Option<Point>>,
) -> impl IntoView {
    let canvas = NodeRef::<Canvas>::new();
    let animation = Signal::derive(move || animation(step.get()));
    scene::drive(Controls {
        canvas,
        animation,
        schema,
        pointer,
    });

    view! {
        <div class="character">
            <img class="poster day" src=POSTER_DAY alt="" width="160" height="240" decoding="async" />
            <img
                class="poster night"
                src=POSTER_NIGHT
                alt=""
                width="160"
                height="240"
                loading="lazy"
                decoding="async"
            />
            <img
                class="poster schema"
                src=POSTER_SCHEMA
                alt=""
                width="160"
                height="240"
                loading="lazy"
                decoding="async"
            />
            <canvas node_ref=canvas></canvas>
            <script inner_html=start_script()></script>
        </div>
    }
}

#[cfg(feature = "hydrate")]
mod scene {
    use leptos::prelude::*;
    use leptos::task::spawn_local;
    use leptos::web_sys::HtmlCanvasElement;
    use wasm_bindgen::JsCast;
    use wasm_bindgen::prelude::*;

    use super::Controls;
    use super::assets::SCENE;

    #[wasm_bindgen(module = "/src/app/pages/home/character/glue.js")]
    extern "C" {
        #[wasm_bindgen(js_name = mountCharacter, catch)]
        async fn mount_character(url: &str, canvas: &HtmlCanvasElement)
        -> Result<JsValue, JsValue>;

        type Scene;

        #[wasm_bindgen(method)]
        fn play(this: &Scene, animation: &str);

        #[wasm_bindgen(method, js_name = lookAt)]
        fn look_at(this: &Scene, x: f64, y: f64);

        #[wasm_bindgen(method, js_name = setSchema)]
        fn set_schema(this: &Scene, on: bool);

        #[wasm_bindgen(method)]
        fn dispose(this: &Scene);
    }

    /// Loads the scene once the canvas is in the page, then forwards the
    /// journey to it; frees it when the page goes.
    pub(super) fn drive(controls: Controls) {
        let Controls {
            canvas,
            animation,
            schema,
            pointer,
        } = controls;
        let scene = StoredValue::new_local(None::<Scene>);

        Effect::new(move |_| {
            let Some(canvas) = canvas.get() else { return };
            spawn_local(async move {
                // No 3D, or a failure (offline, lost context): the poster stays.
                let Ok(mounted) = mount_character(SCENE, &canvas).await else {
                    return;
                };

                if mounted.is_null() {
                    return;
                }

                let mounted: Scene = mounted.unchecked_into();
                mounted.play(animation.get_untracked());
                mounted.set_schema(schema.get_untracked());

                // The page may have gone while the scene loaded.
                if let Some(Some(orphan)) = scene.try_set_value(Some(mounted)) {
                    orphan.dispose();
                }
            });
        });

        let with_scene = move |action: &dyn Fn(&Scene)| {
            scene.try_with_value(|scene| {
                if let Some(scene) = scene {
                    action(scene);
                }
            });
        };
        Effect::new(move |_| {
            let animation = animation.get();
            with_scene(&|scene| scene.play(animation));
        });
        Effect::new(move |_| {
            let on = schema.get();
            with_scene(&|scene| scene.set_schema(on));
        });
        Effect::new(move |_| {
            if let Some((x, y)) = pointer.get() {
                with_scene(&|scene| scene.look_at(x, y));
            }
        });

        on_cleanup(move || {
            scene.try_update_value(|scene| {
                if let Some(scene) = scene.take() {
                    scene.dispose();
                }
            });
        });
    }
}

/// The server and the tests draw the poster only.
#[cfg(not(feature = "hydrate"))]
mod scene {
    pub(super) fn drive(_controls: super::Controls) {}
}

#[cfg(test)]
mod tests {
    use super::animation;

    #[test]
    fn waves_on_arrival_and_at_the_answer() {
        assert_eq!(animation(0), "Wave");
        assert_eq!(animation(7), "Wave");
    }

    #[test]
    fn types_while_the_chapters_talk_about_code() {
        assert_eq!(animation(1), "Typing");
        assert_eq!(animation(2), "Typing");
        assert_eq!(animation(3), "Idle");
        assert_eq!(animation(6), "Idle");
    }
}
