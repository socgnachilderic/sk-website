//! Files sent from a page, through `files.js`: the browser hands them over as
//! they are, without a pass through the page's memory. The server build has
//! no files to send.

pub(crate) use imp::{pick, send};

#[cfg(feature = "hydrate")]
mod imp {
    use leptos::wasm_bindgen::prelude::*;
    use leptos::web_sys::HtmlInputElement;

    #[wasm_bindgen(module = "/src/shared/files.js")]
    extern "C" {
        #[wasm_bindgen(js_name = pickFile)]
        fn pick_file(input: &HtmlInputElement);

        #[wasm_bindgen(catch, js_name = sendFile)]
        async fn send_file(
            input: &HtmlInputElement,
            address: &str,
            media_type: &str,
            heaviest: f64,
        ) -> Result<JsValue, JsValue>;
    }

    /// Opens the file chooser of a hidden field.
    pub(crate) fn pick(input: &HtmlInputElement) {
        pick_file(input);
    }

    /// Sends the file chosen in `input`, as `media_type` or, when it is
    /// blank, as what the browser takes it for. Answers what the server
    /// said, or `None` when no file was chosen.
    ///
    /// # Errors
    ///
    /// The status of the refusal; 0 when no answer came.
    pub(crate) async fn send(
        input: &HtmlInputElement,
        address: &str,
        media_type: &str,
        heaviest: u32,
    ) -> Result<Option<String>, u16> {
        send_file(input, address, media_type, f64::from(heaviest))
            .await
            .map(|answer| answer.as_string())
            .map_err(|status| {
                status
                    .as_string()
                    .and_then(|status| status.parse().ok())
                    .unwrap_or(0)
            })
    }
}

#[cfg(not(feature = "hydrate"))]
mod imp {
    #![allow(
        clippy::unused_async,
        reason = "stands in for the browser's asynchronous call"
    )]

    use leptos::web_sys::HtmlInputElement;

    pub(crate) fn pick(_input: &HtmlInputElement) {}

    pub(crate) async fn send(
        _input: &HtmlInputElement,
        _address: &str,
        _media_type: &str,
        _heaviest: u32,
    ) -> Result<Option<String>, u16> {
        Ok(None)
    }
}
