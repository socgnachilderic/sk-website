//! `/presentation/{id}/pdf`: a sent presentation as a PDF file, for whoever
//! may read it. Anyone else is led to its page, which tells them why they
//! cannot, without saying more than for an address that names nothing.

use axum::extract::Path;
use axum::http::HeaderMap;
use axum::http::header::{
    ACCEPT_LANGUAGE, CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE, COOKIE,
};
use axum::response::{IntoResponse, Redirect, Response};
use identity_application::queries::Authenticate;
use resume_application::sent::{
    Download, DownloadSentPresentation, DownloadSentPresentationHandler,
};
use sk_kernel::{Language, QueryHandler};

use super::TypstPresentation;
use crate::app::layout::PUBLIC_EMAIL;
use crate::app::routes::Detail;
use crate::i18n::Locale;
use crate::server::{AppState, owner, session};

pub(crate) async fn download(
    state: AppState,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let header = |name| headers.get(name).and_then(|value| value.to_str().ok());
    let visitor_lang = Locale::negotiate(header(COOKIE), header(ACCEPT_LANGUAGE));
    let page = Redirect::to(&Detail::Presentation.path(visitor_lang, &id)).into_response();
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
            return page;
        }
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
            (
                [
                    (CONTENT_TYPE, "application/pdf".to_owned()),
                    (
                        CONTENT_DISPOSITION,
                        format!("attachment; filename=\"{file}\""),
                    ),
                    (CACHE_CONTROL, "private, no-store".to_owned()),
                ],
                pdf,
            )
                .into_response()
        }
        Ok(Download::Refused(_)) => page,
        Err(error) => {
            tracing::error!(%error, "cannot make the presentation's PDF");
            page
        }
    }
}

/// A plain-letter file name: the author, then what was sent.
fn file_name(name: &str, title: &str, language: Language) -> String {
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
