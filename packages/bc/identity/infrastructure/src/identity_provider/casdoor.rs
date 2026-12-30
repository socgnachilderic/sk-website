//! Casdoor, used headless: the site's own pages take the password or the code
//! and the server asks Casdoor's API, as its login page would. A sign-in is
//! the authorization code flow with PKCE, done server to server: `/api/login`
//! answers with a code, exchanged for a token, which names the user.
//!
//! Signing in with Google or GitHub is the one time the browser goes there:
//! Casdoor holds their keys and sends it on to them (`provider_hint`), then
//! back to the site.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use identity_application::ports::{
    IdentityProvider, NewProviderUser, ProviderError, ProviderIdentity, SocialAnswer,
    SocialIdentity, SocialProvider,
};
use identity_domain::access::{Identifier, ProviderLink, ProviderUser, Secret};
use reqwest::{Client, RequestBuilder, Url};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};

/// Where Casdoor is and which of its applications the site signs in to.
#[derive(Clone)]
pub struct CasdoorSettings {
    /// Casdoor's origin, such as `https://auth.example.com`.
    pub endpoint: String,
    pub client_id: String,
    pub client_secret: String,
    /// The organization the users belong to.
    pub organization: String,
    /// The application's name, as Casdoor's console shows it.
    pub application: String,
    /// One of the application's redirect URLs. Nothing is sent to it: Casdoor
    /// only checks that it is allowed before giving a code.
    pub redirect_uri: String,
    /// Where Casdoor sends the browser back after a sign-in with an account
    /// held elsewhere: another of the application's redirect URLs.
    pub return_to: String,
}

impl std::fmt::Debug for CasdoorSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CasdoorSettings")
            .field("endpoint", &self.endpoint)
            .field("client_id", &self.client_id)
            .field("organization", &self.organization)
            .field("application", &self.application)
            .finish_non_exhaustive()
    }
}

/// The HTTP client could not be built.
#[derive(Debug, thiserror::Error)]
#[error("the Casdoor client could not be built: {0}")]
pub struct InvalidCasdoor(String);

/// [`IdentityProvider`] backed by a Casdoor server.
#[derive(Debug, Clone)]
pub struct Casdoor {
    http: Client,
    settings: CasdoorSettings,
    /// What the application offered when last asked.
    offered: Arc<Mutex<Option<Offer>>>,
}

/// The accounts elsewhere the application offers, and when it was asked.
#[derive(Debug, Clone)]
struct Offer {
    since: Instant,
    providers: Vec<SocialProvider>,
}

/// Casdoor's usual answer: `status` is `ok` or `error`, with a message.
#[derive(Debug, Deserialize)]
struct Answer {
    status: String,
    #[serde(default)]
    msg: String,
    data: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct Token {
    access_token: Option<String>,
}

#[derive(Debug, Deserialize)]
struct UserInfo {
    sub: String,
    preferred_username: Option<String>,
    email: Option<String>,
    #[serde(default)]
    email_verified: bool,
    /// The name shown, such as « Ada Lovelace ».
    name: Option<String>,
}

/// The public part of a Casdoor application.
#[derive(Debug, Deserialize)]
struct Application {
    providers: Option<Vec<ApplicationProvider>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApplicationProvider {
    #[serde(default)]
    can_sign_in: bool,
    provider: Option<ProviderCard>,
}

#[derive(Debug, Deserialize)]
struct ProviderCard {
    name: String,
    category: String,
    /// Its brand, as Casdoor spells it: `Google`, `GitHub`.
    #[serde(rename = "type")]
    brand: String,
}

/// Errors in an answer that come from the site's settings, not from the
/// person signing in: they must not lock anyone out, so the site takes over.
const SETTINGS_ERRORS: [&str; 5] = [
    "client",
    "redirect",
    "application",
    "organization",
    "not enabled",
];

impl Casdoor {
    pub const NAME: &str = "casdoor";
    /// Past this delay Casdoor counts as away and the site answers alone.
    const TIMEOUT: Duration = Duration::from_secs(8);
    /// How long the accounts offered are kept before asking again.
    const OFFER: Duration = Duration::from_mins(5);

    /// # Errors
    ///
    /// [`InvalidCasdoor`] when the TLS settings are refused.
    pub fn new(settings: CasdoorSettings) -> Result<Self, InvalidCasdoor> {
        let roots = rustls::RootCertStore {
            roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
        };
        let tls = rustls::ClientConfig::builder_with_provider(Arc::new(
            rustls::crypto::aws_lc_rs::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .map_err(|error| InvalidCasdoor(error.to_string()))?
        .with_root_certificates(roots)
        .with_no_client_auth();
        let http = Client::builder()
            .tls_backend_preconfigured(tls)
            .connect_timeout(Duration::from_secs(3))
            .timeout(Self::TIMEOUT)
            .build()
            .map_err(|error| InvalidCasdoor(error.to_string()))?;
        Ok(Self {
            http,
            settings,
            offered: Arc::default(),
        })
    }

    fn url(&self, path: &str) -> String {
        format!("{}/{path}", self.settings.endpoint.trim_end_matches('/'))
    }

    /// Signs in with Casdoor's `/api/login`, then trades the code it answers
    /// with for the user's identity. `secret` is the password or the one-time
    /// code, under `field`, for the sign-in `method` Casdoor names.
    async fn sign_in(
        &self,
        identifier: &Identifier,
        field: &str,
        secret: &str,
        method: &str,
    ) -> Result<ProviderIdentity, ProviderError> {
        let verifier = random_token();
        let challenge = digest(&verifier);
        let settings = &self.settings;
        let mut body = serde_json::json!({
            "application": settings.application,
            "organization": settings.organization,
            "username": identifier.to_string(),
            "signinMethod": method,
            "type": "code",
        });
        body[field] = serde_json::Value::String(secret.to_owned());
        let answer: Answer = read(
            self.http
                .post(self.url("api/login"))
                .query(&[
                    ("clientId", settings.client_id.as_str()),
                    ("responseType", "code"),
                    ("redirectUri", settings.redirect_uri.as_str()),
                    ("scope", "openid profile email"),
                    ("state", &random_token()),
                    ("code_challenge", &challenge),
                    ("code_challenge_method", "S256"),
                ])
                .json(&body),
        )
        .await?;
        let code = accepted(answer)?
            .as_ref()
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| ProviderError::Unreachable("no code in the answer".to_owned()))?;
        let user = self
            .user(&code, &verifier, &settings.redirect_uri)
            .await
            // Casdoor has just given this code: refusing it comes from the
            // settings, not from the person.
            .map_err(|error| match error {
                ProviderError::Refused(reason) => ProviderError::Unreachable(reason),
                away @ ProviderError::Unreachable(_) => away,
            })?;
        Ok(ProviderIdentity {
            username: user.preferred_username.unwrap_or_else(|| user.sub.clone()),
            subject: user.sub,
            email: user.email,
        })
    }

    /// Trades a sign-in's code for who signed in.
    async fn user(
        &self,
        code: &str,
        verifier: &str,
        redirect_uri: &str,
    ) -> Result<UserInfo, ProviderError> {
        let answer = self
            .http
            .post(self.url("api/login/oauth/access_token"))
            .form(&[
                ("grant_type", "authorization_code"),
                ("client_id", self.settings.client_id.as_str()),
                ("client_secret", self.settings.client_secret.as_str()),
                ("code", code),
                ("code_verifier", verifier),
                ("redirect_uri", redirect_uri),
            ])
            .send()
            .await
            .map_err(away)?;
        let refused = || ProviderError::Refused("the code was refused".to_owned());

        // Anyone may come back with a made-up code: that is no outage.
        if answer.status().is_client_error() {
            return Err(refused());
        }

        let token: Token = answer
            .error_for_status()
            .map_err(away)?
            .json()
            .await
            .map_err(away)?;
        let token = token.access_token.ok_or_else(refused)?;
        read(self.http.get(self.url("api/userinfo")).bearer_auth(&token)).await
    }

    /// The accounts elsewhere the application lets people sign in with.
    ///
    /// # Errors
    ///
    /// [`ProviderError`] when Casdoor cannot tell.
    pub(super) async fn read_offered(&self) -> Result<Vec<SocialProvider>, ProviderError> {
        let known = self
            .offered
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();

        if let Some(offer) = known
            && offer.since.elapsed() < Self::OFFER
        {
            return Ok(offer.providers);
        }

        let id = format!("admin/{}", self.settings.application);
        let answer: Answer = read(
            self.http
                .get(self.url("api/get-application"))
                .query(&[("id", &id)]),
        )
        .await?;
        let application: Option<Application> =
            serde_json::from_value(accepted(answer)?.unwrap_or_default())
                .map_err(|error| ProviderError::Unreachable(error.to_string()))?;
        let offered: Vec<_> = application
            .and_then(|application| application.providers)
            .unwrap_or_default()
            .into_iter()
            .filter(|item| item.can_sign_in)
            .filter_map(|item| item.provider)
            .filter(|provider| provider.category == "OAuth")
            .map(|provider| SocialProvider {
                name: provider.name,
                label: provider.brand,
            })
            .collect();
        *self.offered.lock().unwrap_or_else(PoisonError::into_inner) = Some(Offer {
            since: Instant::now(),
            providers: offered.clone(),
        });
        Ok(offered)
    }

    /// Casdoor's sign-in page, told to go straight on to `name`.
    pub(super) fn address_of(&self, name: &str, proof: &Secret) -> Option<String> {
        let settings = &self.settings;
        Url::parse_with_params(
            &self.url("login/oauth/authorize"),
            [
                ("client_id", settings.client_id.as_str()),
                ("response_type", "code"),
                ("redirect_uri", &settings.return_to),
                ("scope", "openid profile email"),
                ("state", &state_of(proof)),
                ("code_challenge", &digest(proof.expose())),
                ("code_challenge_method", "S256"),
                ("provider_hint", name),
            ],
        )
        .ok()
        .map(String::from)
    }

    /// Who came back from [`Self::address_of`].
    pub(super) async fn recognise(
        &self,
        answer: &SocialAnswer,
        proof: &Secret,
    ) -> Result<SocialIdentity, ProviderError> {
        // Someone else's browser left with it: nobody is signed in to an
        // account they did not choose.
        if answer.state != state_of(proof) {
            return Err(ProviderError::Refused("not the same browser".to_owned()));
        }

        let user = self
            .user(&answer.code, proof.expose(), &self.settings.return_to)
            .await?;
        let email = user
            .email
            .filter(|email| !email.is_empty())
            .ok_or_else(|| ProviderError::Refused("no email address".to_owned()))?;
        let (first_name, last_name) = split(user.name.as_deref());
        Ok(SocialIdentity {
            user: ProviderUser {
                provider: Self::NAME.to_owned(),
                username: user.preferred_username.unwrap_or_else(|| user.sub.clone()),
                subject: user.sub,
            },
            email,
            email_verified: user.email_verified,
            first_name,
            last_name,
        })
    }
}

impl IdentityProvider for Casdoor {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    async fn sign_in_with_password(
        &self,
        identifier: &Identifier,
        password: &str,
    ) -> Result<ProviderIdentity, ProviderError> {
        self.sign_in(identifier, "password", password, "Password")
            .await
    }

    async fn send_code(&self, identifier: &Identifier) -> Result<(), ProviderError> {
        let kind = match identifier {
            Identifier::Email(_) => "email",
            Identifier::Phone(_) => "phone",
        };

        let application = format!("admin/{}", self.settings.application);
        let answer: Answer = read(
            self.http
                .post(self.url("api/send-verification-code"))
                .form(&[
                    ("dest", identifier.to_string().as_str()),
                    ("type", kind),
                    ("method", "login"),
                    ("applicationId", &application),
                    ("organization", &self.settings.organization),
                    ("captchaType", "none"),
                    ("captchaToken", ""),
                    ("clientSecret", ""),
                    ("countryCode", ""),
                    ("checkUser", ""),
                ]),
        )
        .await?;
        accepted(answer).map(drop)
    }

    async fn sign_in_with_code(
        &self,
        identifier: &Identifier,
        code: &str,
    ) -> Result<ProviderIdentity, ProviderError> {
        self.sign_in(identifier, "code", code, "Verification code")
            .await
    }

    /// Creates the user with the application's credentials, unless the
    /// organization already has one with this email address, then signs it
    /// in.
    async fn register(&self, user: &NewProviderUser) -> Result<ProviderIdentity, ProviderError> {
        let settings = &self.settings;
        let email = user.email.as_str();
        let existing: Answer = read(
            self.http
                .get(self.url("api/get-user"))
                .basic_auth(&settings.client_id, Some(&settings.client_secret))
                .query(&[("owner", settings.organization.as_str()), ("email", email)]),
        )
        .await?;

        if accepted(existing)?.is_some_and(|user| !user.is_null()) {
            return Err(ProviderError::Refused(
                "a user already has this email".to_owned(),
            ));
        }

        let body = serde_json::json!({
            "owner": settings.organization,
            "name": username_from(email),
            "type": "normal-user",
            "createdTime": chrono::Utc::now().to_rfc3339(),
            "displayName": format!("{} {}", user.first_name, user.last_name),
            "firstName": user.first_name,
            "lastName": user.last_name,
            "email": email,
            "password": user.password,
            "signupApplication": settings.application,
        });
        let added: Answer = read(
            self.http
                .post(self.url("api/add-user"))
                .basic_auth(&settings.client_id, Some(&settings.client_secret))
                .json(&body),
        )
        .await?;

        // Casdoor answers `ok` with `Unaffected` when the name is taken.
        if accepted(added)?
            .as_ref()
            .and_then(serde_json::Value::as_str)
            != Some("Affected")
        {
            return Err(ProviderError::Refused(
                "the user could not be created".to_owned(),
            ));
        }

        self.sign_in_with_password(&Identifier::Email(user.email.clone()), &user.password)
            .await
    }

    async fn set_password(&self, link: &ProviderLink, password: &str) -> Result<(), ProviderError> {
        let answer: Answer = read(
            self.http
                .post(self.url("api/set-password"))
                .basic_auth(&self.settings.client_id, Some(&self.settings.client_secret))
                .form(&[
                    ("userOwner", self.settings.organization.as_str()),
                    ("userName", link.username()),
                    ("oldPassword", ""),
                    ("newPassword", password),
                ]),
        )
        .await?;
        accepted(answer).map(drop)
    }
}

fn away(error: reqwest::Error) -> ProviderError {
    ProviderError::Unreachable(error.without_url().to_string())
}

/// Sends a request and reads its JSON answer. Anything but an answer that
/// reads (no network, a time-out, a server error, an unpaid hosting page) means
/// Casdoor is away.
async fn read<T: DeserializeOwned>(request: RequestBuilder) -> Result<T, ProviderError> {
    let response = request
        .header("Accept-Language", "en")
        .send()
        .await
        .map_err(away)?;
    let status = response.status();

    if !status.is_success() {
        return Err(ProviderError::Unreachable(format!("HTTP {status}")));
    }

    response.json().await.map_err(away)
}

/// The answer's data when Casdoor said yes. A refusal caused by the site's own
/// settings counts as Casdoor being away, not as the person's mistake.
fn accepted(answer: Answer) -> Result<Option<serde_json::Value>, ProviderError> {
    if answer.status == "ok" {
        return Ok(answer.data);
    }

    let message = answer.msg.to_lowercase();

    if SETTINGS_ERRORS
        .iter()
        .any(|marker| message.contains(marker))
    {
        return Err(ProviderError::Unreachable(answer.msg));
    }

    Err(ProviderError::Refused(answer.msg))
}

/// A Casdoor user name from an email address: its local part, in the letters,
/// digits, dots, dashes and underscores Casdoor accepts.
fn username_from(email: &str) -> String {
    let local = email.split('@').next().unwrap_or(email);
    local
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect::<String>()
        .to_lowercase()
}

/// 32 random bytes, for a PKCE verifier or a state.
fn random_token() -> String {
    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes).expect("the operating system provides randomness");
    URL_SAFE_NO_PAD.encode(bytes)
}

fn digest(text: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(text.as_bytes()))
}

/// What the browser carries to Casdoor and back: drawn from the proof it
/// keeps, which it cannot be traced back to.
fn state_of(proof: &Secret) -> String {
    digest(&format!("state {}", proof.expose()))
}

/// « Ada King Lovelace » as a first name and the rest.
fn split(name: Option<&str>) -> (Option<String>, Option<String>) {
    let name = name.unwrap_or_default().trim();

    match name.split_once(char::is_whitespace) {
        Some((first, rest)) => (Some(first.to_owned()), Some(rest.trim().to_owned())),
        None if name.is_empty() => (None, None),
        None => (Some(name.to_owned()), None),
    }
}
