//! The documents' images: `/admin/media/images/{kind}` keeps the one the owner
//! sends from the editor, `/media/{kind}/{name}` hands them to the pages. Both go
//! to the media store (RustFS), set by the variables of `S3Settings`; without
//! it the site runs, and says images are unavailable.

use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{Path, Query};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use identity_application::queries::Authenticate;
use sk_document::{ContentKind, ImageName};
use sk_kernel::{CommandHandler, QueryHandler};
use sk_media::s3::{S3Settings, S3Store};
use sk_media::{
    AddImage, AddImageHandler, ImageError, MediaError, ReadImage, ReadImageHandler, WebImage,
};

use crate::features::document::editor::upload::Uploaded;
use crate::server::{AppState, session};

/// The largest request the upload accepts: the heaviest image, and some.
pub(super) const UPLOAD_LIMIT: usize = WebImage::MAX_BYTES + 64 * 1024;

/// The formats a browser may send; the server reads the file whatever it
/// says, but the type keeps another site's form from posting here.
const SENT_TYPES: [&str; 3] = ["image/jpeg", "image/png", "image/webp"];

/// The use cases over the media store.
#[derive(Debug)]
pub(crate) struct Media {
    add: AddImageHandler<S3Store>,
    pub(super) read: ReadImageHandler<S3Store>,
}

impl Media {
    pub(crate) fn new(store: S3Store) -> Self {
        let store = Arc::new(store);
        Self {
            add: AddImageHandler::new(store.clone()),
            read: ReadImageHandler::new(store),
        }
    }
}

/// Why the media store settings are invalid.
#[derive(Debug, thiserror::Error)]
#[error("invalid media store settings: {0}")]
pub struct InvalidMedia(String);

/// The media store named by the environment, its bucket created if needed;
/// `None` when `S3_ENDPOINT_URL` is not set. A store that cannot be
/// reached at start-up is kept: it may come up later.
///
/// # Errors
///
/// [`InvalidMedia`] when a variable is missing or the endpoint is no
/// address.
pub async fn media_from_env() -> Result<Option<S3Store>, InvalidMedia> {
    let Some(settings) =
        S3Settings::from_env().map_err(|missing| InvalidMedia(format!("{missing} must be set")))?
    else {
        tracing::warn!("S3_ENDPOINT_URL is not set: images cannot be added or shown");
        return Ok(None);
    };

    let store = S3Store::new(settings).map_err(|error| InvalidMedia(error.0))?;

    if let Err(error) = store.ensure_bucket().await {
        tracing::error!(%error, "the media store cannot be reached");
    }

    Ok(Some(store))
}

/// What the address of an upload says of the file.
#[derive(Debug, serde::Deserialize)]
pub(super) struct SentFile {
    #[serde(default)]
    name: String,
}

/// `POST /admin/media/images/{kind}?name=`: the image the owner sends for a content
/// of that kind, kept; answers the
/// name, width and height the editor's block needs, as JSON.
pub(super) async fn upload(
    state: AppState,
    Path(kind): Path<String>,
    Query(file): Query<SentFile>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let Ok(kind) = kind.parse::<ContentKind>() else {
        return StatusCode::NOT_FOUND.into_response();
    };

    let sent_type = headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();

    if !SENT_TYPES.contains(&sent_type) {
        return StatusCode::UNSUPPORTED_MEDIA_TYPE.into_response();
    }

    let Some(media) = state.media.as_deref() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };

    let actor = match state
        .access
        .handle(Authenticate {
            session: session::read(&headers, session::SESSION),
        })
        .await
    {
        Ok(actor) => actor,
        Err(error) => {
            tracing::error!(?error, "cannot read the session");
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    let added = media
        .add
        .handle(AddImage {
            actor,
            kind,
            file_name: file.name,
            bytes: body.to_vec(),
        })
        .await;

    match added {
        Ok(added) => {
            tracing::info!(image = %added.name, "image added");
            let uploaded = Uploaded {
                image: added.name,
                width: added.width,
                height: added.height,
            };
            ([(CACHE_CONTROL, "no-store")], axum::Json(uploaded)).into_response()
        }
        Err(error) => refusal(&error).into_response(),
    }
}

/// The status a failure answers; the editor tells the owner why from it.
fn refusal(error: &MediaError) -> StatusCode {
    match error {
        MediaError::Denied(_) => StatusCode::FORBIDDEN,
        MediaError::Image(ImageError::TooHeavy | ImageError::TooLarge) => {
            StatusCode::PAYLOAD_TOO_LARGE
        }
        MediaError::Image(ImageError::UnknownFormat | ImageError::Unreadable(_)) => {
            StatusCode::UNSUPPORTED_MEDIA_TYPE
        }
        MediaError::Image(ImageError::Encoding(_)) => {
            tracing::error!(%error, "cannot encode an image");
            StatusCode::INTERNAL_SERVER_ERROR
        }
        MediaError::Storage(_) => {
            tracing::error!(%error, "cannot keep an image");
            StatusCode::SERVICE_UNAVAILABLE
        }
    }
}

/// `GET /media/{kind}/{name}`: an image, for anyone who has its name. Names come
/// from the documents' blocks; anything else answers 404.
pub(super) async fn serve(state: AppState, Path((kind, name)): Path<(String, String)>) -> Response {
    let (Ok(kind), Ok(name)) = (kind.parse::<ContentKind>(), name.parse::<ImageName>()) else {
        return StatusCode::NOT_FOUND.into_response();
    };

    let Some(media) = state.media.as_deref() else {
        return StatusCode::NOT_FOUND.into_response();
    };

    match media.read.handle(ReadImage { kind, name }).await {
        Ok(Some(image)) => (
            [
                (CONTENT_TYPE, image.content_type),
                (X_CONTENT_TYPE_OPTIONS, "nosniff"),
            ],
            image.bytes,
        )
            .into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(error) => {
            tracing::error!(%error, "cannot read an image");
            StatusCode::SERVICE_UNAVAILABLE.into_response()
        }
    }
}

#[cfg(test)]
mod tests {
    use sk_kernel::AccessDenied;
    use sk_media::StorageError;

    use super::*;

    #[test]
    fn each_failure_tells_the_editor_why() {
        assert_eq!(
            refusal(&MediaError::Denied(AccessDenied::SignInRequired)),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            refusal(&MediaError::Image(ImageError::TooLarge)),
            StatusCode::PAYLOAD_TOO_LARGE
        );
        assert_eq!(
            refusal(&MediaError::Image(ImageError::UnknownFormat)),
            StatusCode::UNSUPPORTED_MEDIA_TYPE
        );
        assert_eq!(
            refusal(&MediaError::Storage(StorageError("down".to_owned()))),
            StatusCode::SERVICE_UNAVAILABLE
        );
    }
}
