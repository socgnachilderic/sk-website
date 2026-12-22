use leptos::prelude::*;

/// Whether the page is hydrated: `false` in the HTML the server sends, `true`
/// once the browser runs the component.
///
/// A form that only works through its handler keeps its submit button
/// disabled until then: submitted earlier, the browser would send it as a
/// plain `GET` and print its fields, such as a recovery code, in the address.
pub(crate) fn use_hydrated() -> ReadSignal<bool> {
    let (hydrated, set_hydrated) = signal(false);
    // Effects run only in the browser.
    Effect::new(move |_| set_hydrated.set(true));
    hydrated
}
