//! Images sent from the editor, through `shared::files`: the owner picks a file,
//! the server makes it fit for the page and keeps it (`/admin/media/images/{kind}`),
//! and answers the image a block shows.

use leptos::web_sys::HtmlInputElement;
use serde::Deserialize;
use sk_document::{ContentKind, ImageName};

use crate::i18n::{Locale, td_string};
use crate::shared::files;

/// Where the editor sends an image, followed by the kind of content.
pub(crate) const UPLOAD_PATH: &str = "/admin/media/images";

/// The image the server kept, as it answers it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, Deserialize)]
pub(crate) struct Uploaded {
    pub(crate) image: ImageName,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

/// Why an image did not arrive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UploadFailure {
    TooHeavy,
    NotAnImage,
    Refused,
    /// The image store cannot be reached.
    Unavailable,
    Failed,
}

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

/// The heaviest photo or screenshot, as `sk_media::WebImage` takes it.
const HEAVIEST: u32 = 20 * 1024 * 1024;

/// The image the server kept from the file chosen in `input`; `None` when no
/// file was chosen.
pub(super) async fn send(
    input: &HtmlInputElement,
    kind: ContentKind,
) -> Result<Option<Uploaded>, UploadFailure> {
    let address = format!("{UPLOAD_PATH}/{}", kind.folder());

    match files::send(input, &address, "", HEAVIEST).await {
        Ok(None) => Ok(None),
        Ok(Some(json)) => serde_json::from_str(&json)
            .map(Some)
            .map_err(|_| UploadFailure::Failed),
        Err(status) => Err(UploadFailure::of_status(status)),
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
