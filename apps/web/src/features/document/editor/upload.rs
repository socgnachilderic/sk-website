//! Images sent from the editor, through `upload.js`: the owner picks a file,
//! the server makes it fit for the page and keeps it (`/admin/media/images/{kind}`),
//! and answers the image a block shows. The server build has no files to
//! send.

use serde::Deserialize;
use sk_document::{ContentKind, ImageName};

use crate::i18n::{Locale, td_string};

/// Where the editor sends an image, followed by the kind of content.
#[cfg_attr(
    not(any(feature = "hydrate", feature = "ssr")),
    allow(dead_code, reason = "read by the browser and the server builds")
)]
pub(crate) const UPLOAD_PATH: &str = "/admin/media/images";

/// The image the server kept, as it answers it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, Deserialize)]
pub(crate) struct Uploaded {
    pub(crate) image: ImageName,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

/// Why an image did not arrive.
#[cfg_attr(
    not(feature = "hydrate"),
    allow(dead_code, reason = "made from the browser's answers only")
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UploadFailure {
    TooHeavy,
    NotAnImage,
    Refused,
    /// The image store cannot be reached.
    Unavailable,
    Failed,
}

#[cfg_attr(
    not(feature = "hydrate"),
    allow(dead_code, reason = "made from the browser's answers only")
)]
impl UploadFailure {
    /// The failure an answer's status tells.
    pub(crate) fn of_status(status: u16) -> Self {
        match status {
            413 => Self::TooHeavy,
            400 | 415 => Self::NotAnImage,
            401 | 403 => Self::Refused,
            503 => Self::Unavailable,
            _ => Self::Failed,
        }
    }

    pub(crate) fn message(self, locale: Locale) -> &'static str {
        match self {
            Self::TooHeavy => td_string!(locale, editor.image_too_heavy),
            Self::NotAnImage => td_string!(locale, editor.image_unreadable),
            Self::Refused => td_string!(locale, editor.image_refused),
            Self::Unavailable => td_string!(locale, editor.image_unavailable),
            Self::Failed => td_string!(locale, editor.image_failed),
        }
    }
}

pub(super) use imp::{pick, send};

#[cfg(feature = "hydrate")]
mod imp {
    use leptos::wasm_bindgen::prelude::*;
    use leptos::web_sys::HtmlInputElement;

    use super::{ContentKind, UPLOAD_PATH, UploadFailure, Uploaded};

    #[wasm_bindgen(module = "/src/features/document/editor/upload.js")]
    extern "C" {
        #[wasm_bindgen(js_name = pickImage)]
        fn pick_image(input: &HtmlInputElement);

        #[wasm_bindgen(catch, js_name = sendImage)]
        async fn send_image(input: &HtmlInputElement, address: &str) -> Result<JsValue, JsValue>;
    }

    pub(in crate::features::document::editor) fn pick(input: &HtmlInputElement) {
        pick_image(input);
    }

    /// The image the server kept from the file chosen in `input`; `None`
    /// when no file was chosen.
    pub(in crate::features::document::editor) async fn send(
        input: &HtmlInputElement,
        kind: ContentKind,
    ) -> Result<Option<Uploaded>, UploadFailure> {
        let address = format!("{UPLOAD_PATH}/{}", kind.folder());

        match send_image(input, &address).await {
            Ok(answer) => match answer.as_string() {
                None => Ok(None),
                Some(json) => serde_json::from_str(&json)
                    .map(Some)
                    .map_err(|_| UploadFailure::Failed),
            },
            Err(status) => Err(status
                .as_string()
                .and_then(|status| status.parse().ok())
                .map_or(UploadFailure::Failed, UploadFailure::of_status)),
        }
    }
}

#[cfg(not(feature = "hydrate"))]
mod imp {
    #![allow(
        clippy::unused_async,
        reason = "stands in for the browser's asynchronous call"
    )]

    use leptos::web_sys::HtmlInputElement;

    use super::{ContentKind, UploadFailure, Uploaded};

    pub(in crate::features::document::editor) fn pick(_input: &HtmlInputElement) {}

    pub(in crate::features::document::editor) async fn send(
        _input: &HtmlInputElement,
        _kind: ContentKind,
    ) -> Result<Option<Uploaded>, UploadFailure> {
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_status_tells_why() {
        assert_eq!(UploadFailure::of_status(413), UploadFailure::TooHeavy);
        assert_eq!(UploadFailure::of_status(415), UploadFailure::NotAnImage);
        assert_eq!(UploadFailure::of_status(403), UploadFailure::Refused);
        assert_eq!(UploadFailure::of_status(503), UploadFailure::Unavailable);
        assert_eq!(UploadFailure::of_status(500), UploadFailure::Failed);
    }
}
