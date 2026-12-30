//! The Casdoor adapter against a stand-in server that answers as Casdoor's
//! API does, on a local port.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Form, Json, Router};
use identity_application::ports::{
    IdentityProvider, NewProviderUser, ProviderError, SocialAnswer, SocialProviders,
};
use identity_domain::access::{Identifier, Secret};
use identity_domain::value_objects::Email;
use identity_infrastructure::identity_provider::{Casdoor, CasdoorSettings, Guarded};
use serde_json::{Value, json};
use std::collections::HashMap;

const PASSWORD: &str = "casdoor pass";

#[derive(Default)]
struct Calls {
    login: AtomicUsize,
    added: AtomicUsize,
}

async fn login(
    State(calls): State<Arc<Calls>>,
    Query(query): Query<HashMap<String, String>>,
    Json(body): Json<Value>,
) -> Json<Value> {
    calls.login.fetch_add(1, Ordering::SeqCst);

    if query.get("clientId").map(String::as_str) != Some("site") {
        return Json(json!({ "status": "error", "msg": "Invalid client_id" }));
    }

    if body["username"] == "down@example.com" {
        return Json(
            json!({ "status": "error", "msg": "The application: admin/site does not exist" }),
        );
    }

    if body["username"] != "ada@example.com" || body["password"] != PASSWORD {
        return Json(json!({ "status": "error", "msg": "password or code is incorrect" }));
    }

    assert_eq!(
        query.get("code_challenge_method").map(String::as_str),
        Some("S256")
    );
    Json(json!({ "status": "ok", "msg": "", "data": "the-code" }))
}

async fn token(Form(form): Form<HashMap<String, String>>) -> Json<Value> {
    if form.get("code").map(String::as_str) != Some("the-code") {
        return Json(json!({ "error": "invalid_grant" }));
    }

    assert_eq!(
        form.get("client_secret").map(String::as_str),
        Some("secret")
    );
    assert!(form.contains_key("code_verifier"));
    Json(json!({ "access_token": "the-token", "token_type": "Bearer" }))
}

async fn userinfo() -> Json<Value> {
    Json(json!({
        "sub": "7f1c", "preferred_username": "ada", "email": "ada@example.com",
        "email_verified": true, "name": "Ada King Lovelace",
    }))
}

async fn application(Query(query): Query<HashMap<String, String>>) -> Json<Value> {
    assert_eq!(query.get("id").map(String::as_str), Some("admin/site"));
    let item = |name: &str, category: &str, brand: &str, sign_in: bool| {
        json!({
            "canSignIn": sign_in,
            "provider": { "name": name, "category": category, "type": brand },
        })
    };
    Json(json!({ "status": "ok", "msg": "", "data": { "providers": [
        item("google_site", "OAuth", "Google", true),
        item("github_site", "OAuth", "GitHub", false),
        item("mail", "Email", "SMTP", true),
        { "canSignIn": true, "provider": null },
    ] } }))
}

async fn get_user(Query(query): Query<HashMap<String, String>>) -> Json<Value> {
    let data = if query.get("email").map(String::as_str) == Some("ada@example.com") {
        json!({ "name": "ada", "email": "ada@example.com" })
    } else {
        Value::Null
    };

    Json(json!({ "status": "ok", "msg": "", "data": data }))
}

async fn add_user(State(calls): State<Arc<Calls>>, Json(user): Json<Value>) -> Json<Value> {
    calls.added.fetch_add(1, Ordering::SeqCst);
    assert_eq!(user["name"], "grace.hopper");
    assert_eq!(user["owner"], "people");
    Json(json!({ "status": "ok", "msg": "", "data": "Affected" }))
}

async fn send_code(Form(form): Form<HashMap<String, String>>) -> Json<Value> {
    if form.get("dest").map(String::as_str) == Some("ada@example.com") {
        Json(json!({ "status": "ok", "msg": "" }))
    } else {
        Json(json!({ "status": "error", "msg": "the user does not exist, please sign up first" }))
    }
}

/// Starts the stand-in and returns its origin.
async fn stand_in() -> (String, Arc<Calls>) {
    let calls = Arc::new(Calls::default());
    let app = Router::new()
        .route("/api/login", post(login))
        .route("/api/login/oauth/access_token", post(token))
        .route("/api/userinfo", get(userinfo))
        .route("/api/get-application", get(application))
        .route("/api/send-verification-code", post(send_code))
        .route("/api/get-user", get(get_user))
        .route("/api/add-user", post(add_user))
        .route(
            "/broken/api/login",
            post(|| async { StatusCode::BAD_GATEWAY }),
        )
        .with_state(calls.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("a free port");
    let origin = format!("http://{}", listener.local_addr().expect("bound"));
    tokio::spawn(async move { axum::serve(listener, app).await });
    (origin, calls)
}

fn casdoor(endpoint: &str) -> Casdoor {
    Casdoor::new(CasdoorSettings {
        endpoint: endpoint.to_owned(),
        client_id: "site".to_owned(),
        client_secret: "secret".to_owned(),
        organization: "people".to_owned(),
        application: "site".to_owned(),
        redirect_uri: "http://localhost:3100/callback".to_owned(),
        return_to: "http://localhost:3100/auth/callback".to_owned(),
    })
    .expect("a client")
}

fn identifier(value: &str) -> Identifier {
    value.parse().expect("a valid identifier")
}

#[tokio::test]
async fn a_password_casdoor_accepts_names_the_user() {
    let (origin, _) = stand_in().await;

    let identity = casdoor(&origin)
        .sign_in_with_password(&identifier("ada@example.com"), PASSWORD)
        .await
        .expect("signed in");

    assert_eq!(identity.subject, "7f1c");
    assert_eq!(identity.username, "ada");
}

#[tokio::test]
async fn a_refusal_is_told_apart_from_an_outage() {
    let (origin, _) = stand_in().await;
    let casdoor = casdoor(&origin);

    let wrong = casdoor
        .sign_in_with_password(&identifier("ada@example.com"), "wrong")
        .await;
    let settings = casdoor
        .sign_in_with_password(&identifier("down@example.com"), PASSWORD)
        .await;
    let broken = self::casdoor(&format!("{origin}/broken"))
        .sign_in_with_password(&identifier("ada@example.com"), PASSWORD)
        .await;
    let nobody_there = self::casdoor("http://127.0.0.1:9")
        .sign_in_with_password(&identifier("ada@example.com"), PASSWORD)
        .await;

    assert!(matches!(wrong, Err(ProviderError::Refused(_))));
    assert!(matches!(settings, Err(ProviderError::Unreachable(_))));
    assert!(matches!(broken, Err(ProviderError::Unreachable(_))));
    assert!(matches!(nobody_there, Err(ProviderError::Unreachable(_))));
}

#[tokio::test]
async fn casdoor_sends_codes_to_the_users_it_knows() {
    let (origin, _) = stand_in().await;
    let casdoor = casdoor(&origin);

    assert!(
        casdoor
            .send_code(&identifier("ada@example.com"))
            .await
            .is_ok()
    );
    assert!(matches!(
        casdoor.send_code(&identifier("nobody@example.com")).await,
        Err(ProviderError::Refused(_))
    ));
}

#[tokio::test]
async fn an_away_provider_is_left_alone_for_a_while() {
    let (origin, calls) = stand_in().await;
    let guarded = Guarded::new(casdoor(&origin), Duration::from_secs(60));

    let first = guarded
        .sign_in_with_password(&identifier("down@example.com"), PASSWORD)
        .await;
    let second = guarded
        .sign_in_with_password(&identifier("ada@example.com"), PASSWORD)
        .await;

    assert!(matches!(first, Err(ProviderError::Unreachable(_))));
    assert!(matches!(second, Err(ProviderError::Unreachable(_))));
    assert_eq!(calls.login.load(Ordering::SeqCst), 1);
}

fn new_user(email: &str) -> NewProviderUser {
    NewProviderUser {
        email: Email::parse(email).expect("a valid email"),
        first_name: "Grace".to_owned(),
        last_name: "Hopper".to_owned(),
        password: PASSWORD.to_owned(),
    }
}

#[tokio::test]
async fn casdoor_creates_a_user_it_does_not_have_yet() {
    let (origin, calls) = stand_in().await;
    let casdoor = casdoor(&origin);

    let taken = casdoor.register(&new_user("ada@example.com")).await;
    // The stand-in only signs Ada in: creating Grace is what is checked here.
    let created = casdoor
        .register(&new_user("grace.hopper@example.com"))
        .await;

    assert!(matches!(taken, Err(ProviderError::Refused(_))));
    assert!(matches!(created, Err(ProviderError::Refused(_))));
    assert_eq!(calls.added.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn someone_comes_back_from_the_account_they_chose() {
    let (origin, _) = stand_in().await;
    let casdoor = Guarded::new(casdoor(&origin), Duration::from_secs(30));

    let offered = casdoor.offered().await;
    assert_eq!(
        offered
            .iter()
            .map(|provider| (provider.name.as_str(), provider.label.as_str()))
            .collect::<Vec<_>>(),
        [("google_site", "Google")],
        "only what the application lets people sign in with"
    );

    let proof = Secret::generate();
    assert!(casdoor.address("github_site", &proof).await.is_none());
    let address = casdoor
        .address("google_site", &proof)
        .await
        .expect("offered");
    assert!(address.starts_with(&format!("{origin}/login/oauth/authorize?")));
    assert!(address.contains("provider_hint=google_site"));
    assert!(address.contains("redirect_uri=http%3A%2F%2Flocalhost%3A3100%2Fauth%2Fcallback"));
    assert!(!address.contains(proof.expose()) && !address.contains("secret"));

    let state = address
        .split(['?', '&'])
        .find_map(|pair| pair.strip_prefix("state="))
        .expect("a state");
    let answer = |state: &str| SocialAnswer {
        code: "the-code".to_owned(),
        state: state.to_owned(),
    };
    let identity = casdoor
        .identify(&answer(state), &proof)
        .await
        .expect("recognised");
    assert_eq!(identity.user.provider, "casdoor");
    assert_eq!(identity.user.subject, "7f1c");
    assert!(identity.email_verified);
    assert_eq!(identity.first_name.as_deref(), Some("Ada"));
    assert_eq!(identity.last_name.as_deref(), Some("King Lovelace"));

    // A made-up code is refused, without taking Casdoor for away.
    let made_up = SocialAnswer {
        code: "made up".to_owned(),
        state: state.to_owned(),
    };
    assert!(matches!(
        casdoor.identify(&made_up, &proof).await,
        Err(ProviderError::Refused(_))
    ));
    assert_eq!(casdoor.offered().await.len(), 1);

    // Another browser's answer opens nothing here.
    assert!(matches!(
        casdoor.identify(&answer(state), &Secret::generate()).await,
        Err(ProviderError::Refused(_))
    ));
}

#[tokio::test]
async fn nothing_is_offered_while_casdoor_is_away() {
    let casdoor = Guarded::new(casdoor("http://127.0.0.1:9"), Duration::from_secs(30));

    assert_eq!(casdoor.offered().await, []);
}
