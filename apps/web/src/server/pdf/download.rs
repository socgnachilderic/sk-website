//! `/presentation/{id}/pdf`: a sent presentation as a PDF file, for whoever
//! may read it. Anyone else is led to its page, which tells them why they
//! cannot, without saying more than for an address that names nothing.

use std::fmt::Write;

use axum::body::Body;
use axum::extract::Path;
use axum::http::HeaderMap;
use axum::http::header::{
    CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS,
};
use axum::response::{IntoResponse, Redirect, Response};
use identity_application::queries::Authenticate;
use resume_application::sent::{
    Download, DownloadSentPresentation, DownloadSentPresentationHandler,
};
use sk_kernel::{Actor, Language, QueryHandler};

use super::TypstPresentation;
use crate::app::layout::PUBLIC_EMAIL;
use crate::app::routes::Detail;
use crate::server::{AppState, owner, session};

pub(crate) async fn download(
    state: AppState,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let visitor_lang = crate::server::language::visitor_language(&headers);
    let page = Redirect::to(&Detail::Presentation.path(visitor_lang, &id)).into_response();

    let Some(actor) = reader(&state, &headers).await else {
        return page;
    };

    let name = match owner::identity(&state).await {
        Ok(Some(owner)) => owner.full_name(),
        Ok(None) => return page,
        Err(error) => {
            tracing::error!(%error, "cannot read the owner's identity");
            return page;
        }
    };

    let handler = DownloadSentPresentationHandler::new(
        state.snapshots.clone(),
        state.readers.clone(),
        std::sync::Arc::new(TypstPresentation {
            name: name.clone(),
            email: PUBLIC_EMAIL,
            phone: owner::phone(&state, &actor).await,
            origin: state.site().origin().to_owned(),
        }),
    );

    match handler.handle(DownloadSentPresentation { actor, id }).await {
        Ok(Download::Ready { presentation, pdf }) => {
            tracing::info!(
                lang = presentation.language.code(),
                "presentation downloaded"
            );
            let file = file_name(&name, &presentation.title, presentation.language);
            attachment(&file, PDF, pdf)
        }
        Ok(Download::Refused(_)) => page,
        Err(error) => {
            tracing::error!(%error, "cannot make the presentation's PDF");
            page
        }
    }
}

/// Who asks for a file; `None` when the session cannot be read, which is
/// logged.
pub(crate) async fn reader(state: &AppState, headers: &HeaderMap) -> Option<Actor> {
    state
        .access
        .handle(Authenticate {
            session: session::read(headers, session::SESSION),
        })
        .await
        .inspect_err(|error| tracing::error!(?error, "cannot read the session"))
        .ok()
}

/// The type of the files made here.
pub(super) const PDF: &str = "application/pdf";

/// A file the browser saves as `name`, never shows. What it holds depends on
/// who asks for it, so nothing on the way keeps it.
pub(crate) fn attachment(name: &str, media_type: &str, bytes: impl Into<Body>) -> Response {
    (
        [
            (CONTENT_TYPE, media_type.to_owned()),
            (CONTENT_DISPOSITION, saved_as(name)),
            (CACHE_CONTROL, "private, no-store".to_owned()),
            (X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
        ],
        bytes.into(),
    )
        .into_response()
}

/// A name in plain letters for the oldest browsers, then the whole one
/// (RFC 6266).
fn saved_as(name: &str) -> String {
    let mut simple = String::new();
    let mut whole = String::new();

    for letter in name.chars() {
        let letter_is_plain =
            |letter: char| letter.is_ascii_alphanumeric() || " .-_()".contains(letter);
        let nearest = plain(letter);
        simple.push(if letter_is_plain(nearest) {
            nearest
        } else {
            '_'
        });

        for byte in letter.encode_utf8(&mut [0; 4]).bytes() {
            if byte.is_ascii_alphanumeric() || b".-_".contains(&byte) {
                whole.push(char::from(byte));
            } else {
                _ = write!(whole, "%{byte:02X}");
            }
        }
    }

    format!("attachment; filename=\"{simple}\"; filename*=UTF-8''{whole}")
}

/// A plain-letter file name: the author, then what the file holds.
pub(super) fn file_name(name: &str, title: &str, language: Language) -> String {
    let words = format!("{name} {title}");
    let mut file = String::new();

    for c in words.chars().map(plain) {
        if c.is_ascii_alphanumeric() {
            file.push(c.to_ascii_lowercase());
        } else if !file.is_empty() && !file.ends_with('-') {
            file.push('-');
        }
    }

    format!("{}-{}.pdf", file.trim_end_matches('-'), language.code())
}

/// A letter without its accent, when it has one.
fn plain(c: char) -> char {
    match c {
        'à' | 'â' | 'ä' | 'À' | 'Â' | 'Ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
        'î' | 'ï' | 'Î' | 'Ï' => 'i',
        'ô' | 'ö' | 'Ô' | 'Ö' => 'o',
        'ù' | 'û' | 'ü' | 'Ù' | 'Û' | 'Ü' => 'u',
        'ç' | 'Ç' => 'c',
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_keeps_its_name_whatever_its_letters() {
        assert_eq!(
            saved_as("Compte rendu d'été \"1\".pdf"),
            "attachment; filename=\"Compte rendu d_ete _1_.pdf\"; \
             filename*=UTF-8''Compte%20rendu%20d%27%C3%A9t%C3%A9%20%221%22.pdf"
        );
        assert!(!saved_as("a\r\nSet-Cookie: x.pdf").contains('\n'));
    }

    #[test]
    fn the_file_is_named_in_plain_letters() {
        assert_eq!(
            file_name(
                "Childéric SOCGNA",
                "Backend chez « Acme »",
                Language::French
            ),
            "childeric-socgna-backend-chez-acme-fr.pdf"
        );
    }
}
