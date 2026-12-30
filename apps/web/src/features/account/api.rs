#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

//! Server functions of the account. A failure the visitor can act on (a used
//! link, a wrong code) is a value, [`AccessFailure`]; an [`AppError`] is kept
//! for what they cannot.

use leptos::prelude::*;

use super::model::{AccessFailure, AccountView, ChallengeView, DeskAccess, OwnerSetup, PhoneShape};
use crate::i18n::Locale;
use crate::shared::error::AppError;

/// What the account page shows. Sends a visitor without a session or a
/// sign-in link to the sign-in page.
#[server]
pub(crate) async fn fetch_account(language: Locale) -> Result<AccountView, AppError> {
    use identity_application::queries::{CheckLoginLink, GetAccessOverview};
    use sk_kernel::{Grant, QueryHandler};

    use super::PasskeyView;
    use crate::app::routes::Page;

    use crate::server::session::{self, app_state};

    let state = app_state()?;
    let actor = session::actor().await?;

    if !matches!(actor, sk_kernel::Actor::Visitor) {
        let is_owner = actor.holds(Grant::Owner);
        let is_client = actor.holds(Grant::Client);
        let overview = state
            .access_overview
            .handle(GetAccessOverview { actor })
            .await
            .map_err(|error| AppError::failed(&error, "read the account's access"))?;
        return Ok(AccountView::SignedIn {
            is_owner,
            is_client,
            has_password: overview.has_password,
            passkeys: overview
                .passkeys
                .into_iter()
                .map(PasskeyView::from)
                .collect(),
            unused_codes: overview.unused_recovery_codes,
        });
    }

    if let Some(link) = session::cookie(session::LINK).await?
        && state.access.handle(CheckLoginLink { link }).await.is_ok()
    {
        return Ok(AccountView::Enrolling);
    }

    leptos_axum::redirect(&Page::SignIn.path(language));
    Ok(AccountView::Visitor)
}

/// Whether the visitor may open the workshop. With `lead`, on a page the
/// server renders, it also redirects: a visitor to signing in, a recruiter to
/// their account.
#[server]
pub(crate) async fn fetch_desk_access(
    language: Locale,
    lead: bool,
) -> Result<DeskAccess, AppError> {
    use sk_kernel::{Actor, Grant};

    use crate::app::routes::Page;

    use crate::server::session;

    Ok(match session::actor().await? {
        Actor::Visitor => {
            if lead {
                leptos_axum::redirect(&Page::SignIn.path(language));
            }

            DeskAccess::Visitor
        }
        actor if actor.holds(Grant::Owner) => DeskAccess::Owner,
        Actor::Account { .. } => {
            if lead {
                leptos_axum::redirect(&Page::Account.path(language));
            }

            DeskAccess::Elsewhere
        }
    })
}

/// Starts registering a passkey, for the session's account, else for the
/// sign-in link's.
#[server]
pub(crate) async fn start_enrolment() -> Result<Result<ChallengeView, AccessFailure>, AppError> {
    use identity_application::commands::StartPasskeyEnrolment;
    use sk_kernel::CommandHandler;

    use crate::server::session::app_state;

    let Some(access) = enrolment_access().await? else {
        return Ok(Err(AccessFailure::SessionEnded));
    };

    Ok(app_state()?
        .enrolment
        .handle(StartPasskeyEnrolment { access })
        .await
        .map(ChallengeView::from)
        .map_err(AccessFailure::from))
}

/// Finishes registering a passkey. Through a sign-in link, it also signs in;
/// returns the recovery codes when new ones were printed.
#[server]
pub(crate) async fn finish_enrolment(
    ceremony: String,
    response: String,
    name: String,
) -> Result<Result<Option<Vec<String>>, AccessFailure>, AppError> {
    use identity_application::commands::FinishPasskeyEnrolment;
    use sk_kernel::CommandHandler;

    use crate::server::session::{self, app_state};

    let state = app_state()?;

    let Some(access) = enrolment_access().await? else {
        return Ok(Err(AccessFailure::SessionEnded));
    };

    let Ok(ceremony) = ceremony.parse() else {
        return Ok(Err(AccessFailure::PasskeyFailed));
    };

    let enrolment = match state
        .enrolment
        .handle(FinishPasskeyEnrolment {
            access,
            ceremony,
            response,
            name,
        })
        .await
    {
        Ok(enrolment) => enrolment,
        Err(error) => return Ok(Err(error.into())),
    };

    if let Some(issued) = enrolment.session {
        session::open(&issued)?;
        session::send(&session::clear(session::LINK, state.site().is_secure()));
    }

    Ok(Ok(enrolment.recovery_codes))
}

/// The session's account if one is signed in, else the sign-in link's.
#[cfg(feature = "ssr")]
async fn enrolment_access()
-> Result<Option<identity_application::commands::EnrolmentAccess>, AppError> {
    use identity_application::commands::EnrolmentAccess;

    use crate::server::session;

    if let Some(secret) = session::cookie(session::SESSION).await?
        && !matches!(session::actor().await?, sk_kernel::Actor::Visitor)
    {
        return Ok(Some(EnrolmentAccess::Session(secret)));
    }

    Ok(session::cookie(session::LINK)
        .await?
        .map(EnrolmentAccess::Link))
}

/// The answer of a sign-in `by` a way (`password`, `code`, `passkey`,
/// `recovery code`, `setup`): the session's cookie when it opened, else why
/// not. Both are logged, without the identifier typed.
#[cfg(feature = "ssr")]
fn signed_in(
    by: &'static str,
    result: Result<identity_application::IssuedSecret, identity_application::IdentityError>,
) -> Result<Result<(), AccessFailure>, AppError> {
    use crate::server::session;

    match result {
        Ok(issued) => {
            session::open(&issued)?;
            tracing::info!(by, "signed in");
            Ok(Ok(()))
        }
        Err(error) => {
            let failure = AccessFailure::from(error);
            tracing::warn!(by, ?failure, "sign-in refused");
            Ok(Err(failure))
        }
    }
}

/// Signs in with an email address or a phone number and the password.
#[server]
pub(crate) async fn sign_in_with_password(
    identifier: String,
    password: String,
) -> Result<Result<(), AccessFailure>, AppError> {
    use identity_application::commands::SignInWithPassword;
    use sk_kernel::CommandHandler;

    use crate::server::session::{app_state, origin};

    signed_in(
        "password",
        app_state()?
            .credentials
            .handle(SignInWithPassword {
                identifier,
                password,
                origin: origin().await,
            })
            .await,
    )
}

/// Sends a one-time code to the email address or the phone number typed, if
/// an account has it. The answer is the same either way.
#[server]
pub(crate) async fn request_sign_in_code(
    identifier: String,
) -> Result<Result<(), AccessFailure>, AppError> {
    use identity_application::commands::RequestSignInCode;
    use sk_kernel::CommandHandler;

    use crate::server::session::app_state;

    Ok(app_state()?
        .sign_in_codes
        .handle(RequestSignInCode { identifier })
        .await
        .map_err(AccessFailure::from))
}

/// Signs in with the one-time code received.
#[server]
pub(crate) async fn sign_in_with_one_time_code(
    identifier: String,
    code: String,
) -> Result<Result<(), AccessFailure>, AppError> {
    use identity_application::commands::SignInWithCode;
    use sk_kernel::CommandHandler;

    use crate::server::session::{app_state, origin};

    signed_in(
        "code",
        app_state()?
            .credentials
            .handle(SignInWithCode {
                identifier,
                code,
                origin: origin().await,
            })
            .await,
    )
}

/// Starts signing in with one of the passkeys of the account named.
#[server]
pub(crate) async fn start_sign_in(
    identifier: String,
) -> Result<Result<ChallengeView, AccessFailure>, AppError> {
    use identity_application::commands::StartSignIn;
    use sk_kernel::CommandHandler;

    use crate::server::session::app_state;

    Ok(app_state()?
        .sign_in
        .handle(StartSignIn { identifier })
        .await
        .map(ChallengeView::from)
        .map_err(AccessFailure::from))
}

/// Finishes signing in with the passkey's signature.
#[server]
pub(crate) async fn finish_sign_in(
    identifier: String,
    ceremony: String,
    response: String,
) -> Result<Result<(), AccessFailure>, AppError> {
    use identity_application::commands::FinishSignIn;
    use sk_kernel::CommandHandler;

    use crate::server::session::app_state;

    let Ok(ceremony) = ceremony.parse() else {
        return Ok(Err(AccessFailure::PasskeyFailed));
    };

    signed_in(
        "passkey",
        app_state()?
            .sign_in
            .handle(FinishSignIn {
                identifier,
                ceremony,
                response,
            })
            .await,
    )
}

/// Signs in with a printed recovery code, which then stops working.
#[server]
pub(crate) async fn sign_in_with_recovery_code(
    code: String,
) -> Result<Result<(), AccessFailure>, AppError> {
    use identity_application::commands::SignInWithRecoveryCode;
    use sk_kernel::CommandHandler;

    use crate::server::session::{app_state, origin};

    signed_in(
        "recovery code",
        app_state()?
            .recovery
            .handle(SignInWithRecoveryCode {
                code,
                origin: origin().await,
            })
            .await,
    )
}

/// Sets the password of the account signed in.
#[server]
pub(crate) async fn set_password(password: String) -> Result<Result<(), AccessFailure>, AppError> {
    use identity_application::commands::SetPassword;
    use sk_kernel::CommandHandler;

    use crate::server::session::{self, app_state};

    let actor = session::actor().await?;
    let result = app_state()?
        .set_password
        .handle(SetPassword { actor, password })
        .await
        .map_err(AccessFailure::from);

    if result == Err(AccessFailure::SessionEnded) {
        crate::shared::error::status(axum::http::StatusCode::FORBIDDEN);
    }

    Ok(result)
}

/// Prints a new set of recovery codes; the previous ones stop working.
#[server]
pub(crate) async fn renew_recovery_codes() -> Result<Result<Vec<String>, AccessFailure>, AppError> {
    use identity_application::commands::RenewRecoveryCodes;
    use sk_kernel::CommandHandler;

    use crate::server::session::{self, app_state};

    let actor = session::actor().await?;
    let renewed = app_state()?
        .renew_recovery_codes
        .handle(RenewRecoveryCodes { actor })
        .await
        .map_err(AccessFailure::from);

    if renewed == Err(AccessFailure::SessionEnded) {
        crate::shared::error::status(axum::http::StatusCode::FORBIDDEN);
    }

    Ok(renewed)
}

/// Ends the session of this browser.
#[server]
pub(crate) async fn sign_out() -> Result<(), AppError> {
    use identity_application::commands::SignOut;
    use sk_kernel::CommandHandler;

    use crate::server::session::{self, app_state};

    let state = app_state()?;

    if let Some(secret) = session::cookie(session::SESSION).await? {
        state
            .sessions
            .handle(SignOut { session: secret })
            .await
            .map_err(|error| AppError::failed(&error, "end a session"))?;
        tracing::info!("signed out");
    }

    session::send(&session::clear(session::SESSION, state.site().is_secure()));
    Ok(())
}

/// Sets the site up while it has no owner: the person filling in the setup
/// page becomes it, at the identity provider too, and is signed in. The
/// country is named in `language`, the page's.
#[server]
pub(crate) async fn set_up_owner(
    setup: OwnerSetup,
    language: Locale,
) -> Result<Result<(), AccessFailure>, AppError> {
    use geography_application::GeographyError;
    use geography_application::queries::ResolvePlace;
    use identity_application::commands::SetUpOwner;
    use identity_domain::value_objects::Location;
    use identity_domain::{PersonalDetails, Profile};
    use sk_kernel::{CommandHandler, QueryHandler};

    use super::model::SetupField;
    use crate::server::session::app_state;

    let state = app_state()?;

    let owner = match setup.check(chrono::Utc::now().date_naive()) {
        Ok(owner) => owner,
        Err(failure) => return Ok(Err(failure)),
    };

    let place = state
        .resolve_place
        .handle(ResolvePlace {
            country: setup.country.clone(),
            city: setup.city,
            language: language.into(),
        })
        .await;

    let place = match place {
        Ok(place) => place,
        Err(GeographyError::Validation(_) | GeographyError::UnknownCountry(_)) => {
            return Ok(Err(AccessFailure::Invalid(SetupField::Country)));
        }
        Err(GeographyError::UnknownCity) => {
            return Ok(Err(AccessFailure::Invalid(SetupField::City)));
        }
        Err(error) => {
            tracing::error!(?error, "cannot resolve the owner's place");
            return Ok(Err(AccessFailure::Unexpected));
        }
    };

    let Ok(location) = Location::new(&place.country.name, &place.city.name) else {
        return Ok(Err(AccessFailure::Invalid(SetupField::City)));
    };

    let outcome = state
        .set_up
        .handle(SetUpOwner {
            profile: Profile {
                name: owner.name,
                email: owner.email,
                phone_number: Some(owner.phone_number),
                details: Some(PersonalDetails {
                    job_title: owner.job_title,
                    birthdate: owner.birthdate,
                    location,
                }),
            },
            password: setup.password,
        })
        .await;
    // The owner now exists: what was kept about them is stale.
    state.cache.forget(sk_kernel::ContentTopic::Identity);
    signed_in("setup", outcome)
}

/// A phone number of `region` as it is being typed: laid out the way that
/// country writes numbers, and whether it can be dialled yet.
#[allow(
    clippy::unused_async,
    reason = "a server function is asynchronous; laying a number out needs no I/O"
)]
#[server]
pub(crate) async fn shape_phone(region: String, typed: String) -> Result<PhoneShape, AppError> {
    use identity_domain::value_objects::PhoneNumber;

    Ok(PhoneShape {
        shown: PhoneNumber::as_typed(&region, &typed),
        valid: PhoneNumber::in_region(&region, &typed).is_ok(),
        example: PhoneNumber::example(&region),
    })
}

/// Whose session is open. Whoever is signed in has no sign-in form to fill in
/// until they sign out: a page rendered on the server is sent to their own
/// part of the site.
#[server]
pub(crate) async fn signed_in_already(language: Locale) -> Result<DeskAccess, AppError> {
    use sk_kernel::{Actor, Grant};

    use crate::server::session;

    let access = match session::actor().await? {
        Actor::Visitor => return Ok(DeskAccess::Visitor),
        actor if actor.holds(Grant::Owner) => DeskAccess::Owner,
        Actor::Account { .. } => DeskAccess::Elsewhere,
    };

    leptos_axum::redirect(&access.page().path(language));
    Ok(access)
}
