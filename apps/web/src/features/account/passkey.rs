//! The browser's passkeys, through `passkey.js`. On the server there is no
//! browser: the calls report passkeys as unsupported.

use super::AccessFailure;

/// Creates a passkey from the server's options; returns the browser's answer.
pub(super) async fn create(options: &str) -> Result<String, AccessFailure> {
    imp::create(options).await
}

/// Signs the server's challenge with a passkey; returns the browser's answer.
pub(super) async fn sign(options: &str) -> Result<String, AccessFailure> {
    imp::sign(options).await
}

#[cfg(feature = "hydrate")]
mod imp {
    use wasm_bindgen::prelude::*;

    use super::AccessFailure;

    #[wasm_bindgen(module = "/src/features/account/passkey.js")]
    extern "C" {
        #[wasm_bindgen(js_name = passkeysSupported)]
        fn supported() -> bool;

        #[wasm_bindgen(catch, js_name = createPasskey)]
        async fn create_passkey(options: &str) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = getPasskey)]
        async fn get_passkey(options: &str) -> Result<JsValue, JsValue>;
    }

    /// The browser's answer, or why there is none: the visitor cancelled, the
    /// device refused, or the browser has no passkeys.
    fn answer(result: Result<JsValue, JsValue>) -> Result<String, AccessFailure> {
        result
            .ok()
            .and_then(|answer| answer.as_string())
            .ok_or(AccessFailure::PasskeyFailed)
    }

    pub(super) async fn create(options: &str) -> Result<String, AccessFailure> {
        if !supported() {
            return Err(AccessFailure::Unsupported);
        }

        answer(create_passkey(options).await)
    }

    pub(super) async fn sign(options: &str) -> Result<String, AccessFailure> {
        if !supported() {
            return Err(AccessFailure::Unsupported);
        }

        answer(get_passkey(options).await)
    }
}

#[cfg(not(feature = "hydrate"))]
mod imp {
    #![allow(
        clippy::unused_async,
        reason = "stands in for the browser's asynchronous calls"
    )]

    use super::AccessFailure;

    pub(super) async fn create(_options: &str) -> Result<String, AccessFailure> {
        Err(AccessFailure::Unsupported)
    }

    pub(super) async fn sign(_options: &str) -> Result<String, AccessFailure> {
        Err(AccessFailure::Unsupported)
    }
}
