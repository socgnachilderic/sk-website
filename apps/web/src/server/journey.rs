//! Nobody guesses an address: every page must be found from the home page by
//! following the links on screen, by whoever may read it. These tests browse
//! the site as the server draws it, against a real PostgreSQL server (they
//! need `DATABASE_URL`, so they are ignored by default).

use std::collections::{BTreeSet, VecDeque};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{COOKIE, LOCATION};
use axum::http::{Request, StatusCode};
use axum::response::Response;
use chrono::Utc;
use client_domain::{
    Agreement, ContactRequest, Feedback, FeedbackAuthor, FeedbackRepository, Member, Need,
    Organisation, OrganisationRepository, Person, Phase, Project, ProjectRepository,
};
use client_infrastructure::postgres::{
    PgFeedbackRepository, PgOrganisationRepository, PgProjectRepository,
};
use identity_domain::access::{AccessRepository, Session};
use identity_domain::value_objects::{Email, PersonName};
use identity_domain::{Account, AccountRepository, Profile};
use identity_infrastructure::identity_provider::ConfiguredProvider;
use identity_infrastructure::postgres::{PgAccessRepository, PgAccountRepository};
use leptos::config::LeptosOptions;
use sk_kernel::{Grant, Language};
use sqlx::PgPool;
use tower::ServiceExt;

use super::{AppState, SiteConfig, deliveries_from_env, router};
use crate::app::routes::{Detail, Page, in_workshop, split_language};
use crate::i18n::Locale;

struct Site {
    pool: PgPool,
    router: Router,
}

impl Site {
    /// The site with its owner, whose session is answered too.
    async fn open(pool: PgPool) -> (Self, String) {
        let config = SiteConfig::new("http://localhost:3100").expect("valid origin");
        let deliveries = deliveries_from_env(&config).expect("valid deliveries");
        let state = AppState::new(
            pool.clone(),
            config,
            deliveries,
            ConfiguredProvider::None,
            None,
        )
        .expect("a site");
        let options = LeptosOptions::builder().output_name("sk-website").build();
        let site = Self {
            pool,
            router: router(state, options),
        };
        let owner = site
            .sign_in(&Account::register_owner(Profile {
                name: PersonName::new("Ada", "Lovelace").expect("valid name"),
                email: Email::parse("ada@example.com").expect("valid email"),
                phone_number: None,
                details: None,
            }))
            .await;
        (site, owner)
    }

    /// Keeps an account and opens its session: the cookie it carries.
    async fn sign_in(&self, account: &Account) -> String {
        PgAccountRepository::new(self.pool.clone())
            .insert(account)
            .await
            .expect("an account");
        let (secret, session) = Session::open(account.id(), Utc::now());
        PgAccessRepository::new(self.pool.clone())
            .insert_session(&session)
            .await
            .expect("a session");
        format!("{}={}", super::session::SESSION, secret.expose())
    }

    async fn answer(&self, address: &str, cookie: &str) -> Response {
        let request = Request::get(address)
            .header(COOKIE, cookie)
            .body(Body::empty())
            .expect("a request");
        self.router
            .clone()
            .oneshot(request)
            .await
            .expect("an answer")
    }

    /// What an address answers: its status and its page.
    async fn ask(&self, address: &str, cookie: &str) -> (StatusCode, String) {
        let answer = self.answer(address, cookie).await;
        let status = answer.status();
        let body = to_bytes(answer.into_body(), usize::MAX)
            .await
            .expect("a page");
        (status, String::from_utf8_lossy(&body).into_owned())
    }

    /// The addresses someone finds from the home page, following the links
    /// and the redirects only.
    async fn browse(&self, cookie: &str) -> BTreeSet<String> {
        let home = Page::Home.path(Locale::fr);
        let mut found = BTreeSet::from([home.clone()]);
        let mut waiting = VecDeque::from([home]);

        while let Some(address) = waiting.pop_front() {
            let answer = self.answer(&address, cookie).await;
            assert!(
                answer.status().is_success() || answer.status().is_redirection(),
                "{address} answers {}",
                answer.status()
            );
            let led = answer
                .headers()
                .get(LOCATION)
                .and_then(|to| to.to_str().ok())
                .map(str::to_owned);
            let body = to_bytes(answer.into_body(), usize::MAX)
                .await
                .expect("a page");
            let mut next = links(&String::from_utf8_lossy(&body));
            next.extend(led);

            for link in next {
                let link = link.split(['?', '#']).next().unwrap_or_default().to_owned();

                // One language is enough: every link stays in it.
                if link.starts_with("/fr") && found.insert(link.clone()) {
                    waiting.push_back(link);
                }
            }
        }

        found
    }
}

/// The addresses of a page's links: what the head declares for crawlers does
/// not show anyone the way.
fn links(page: &str) -> Vec<String> {
    page.split("<a ")
        .skip(1)
        .filter_map(|link| {
            let tag = link.split('>').next()?;
            let (_, after) = tag.split_once("href=\"")?;
            after.split('"').next().map(str::to_owned)
        })
        .collect()
}

fn missing(found: &BTreeSet<String>, expected: impl IntoIterator<Item = Page>) -> Vec<Page> {
    expected
        .into_iter()
        .filter(|page| !found.contains(&page.path(Locale::fr)))
        .collect()
}

fn leading_to_workshop(found: &BTreeSet<String>) -> Vec<&String> {
    found
        .iter()
        .filter(|address| {
            split_language(address).is_some_and(|(_, segments)| in_workshop(segments))
        })
        .collect()
}

/// What a page says it is.
fn heading(page: &str) -> Option<&str> {
    let (_, after) = page.split_once("<h1")?;
    after.split("</h1>").next()
}

/// Whether the page is linked only once something is published on it.
fn is_awaited(page: Page) -> bool {
    matches!(page, Page::About | Page::Services | Page::Testimonials)
}

/// The pages anyone finds from the first day.
fn public_pages() -> impl Iterator<Item = Page> {
    Page::ALL
        .into_iter()
        .filter(|page| page.is_public() && !is_awaited(*page))
        .chain([Page::SignIn, Page::Join, Page::ClientSpace])
}

fn member(email: &str) -> Account {
    Account::register_member(
        PersonName::new("Grace", "Hopper").expect("valid name"),
        Email::parse(email).expect("valid email"),
        Language::French,
    )
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../migrations")]
async fn a_visitor_finds_every_public_page_and_the_ways_in(pool: PgPool) {
    let (site, _) = Site::open(pool).await;

    let found = site.browse("").await;

    assert_eq!(missing(&found, public_pages()), []);
    assert_eq!(leading_to_workshop(&found), Vec::<&String>::new());
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../migrations")]
async fn the_workshop_is_unknown_to_anyone_but_its_owner(pool: PgPool) {
    let (site, owner) = Site::open(pool).await;
    let session = site.sign_in(&member("grace@example.com")).await;
    let details = [
        Detail::AdminArticle,
        Detail::AdminCaseStudy,
        Detail::AdminPage,
        Detail::AdminPresentation,
        Detail::AdminProject,
    ]
    .map(|detail| detail.path(Locale::fr, "42"));
    let workshop: Vec<String> = Page::ALL
        .into_iter()
        .filter(|page| in_workshop(page.segments()))
        .map(|page| page.path(Locale::fr))
        .chain(details)
        .collect();
    let (status, unknown) = site.ask("/fr/nowhere", "").await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    for address in &workshop {
        for cookie in ["", session.as_str()] {
            let (status, page) = site.ask(address, cookie).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{address}");
            assert_eq!(heading(&page), heading(&unknown), "{address}");
        }
    }

    let (status, _) = site.ask(&Page::Admin.path(Locale::fr), &owner).await;
    assert_eq!(status, StatusCode::OK);
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../migrations")]
async fn a_member_finds_their_account(pool: PgPool) {
    let (site, _) = Site::open(pool).await;
    let session = site.sign_in(&member("grace@example.com")).await;

    let found = site.browse(&session).await;

    assert_eq!(missing(&found, [Page::Account, Page::ClientSpace]), []);
    assert_eq!(leading_to_workshop(&found), Vec::<&String>::new());
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../migrations")]
async fn the_owner_and_the_client_find_the_whole_of_their_side(pool: PgPool) {
    let (site, owner) = Site::open(pool.clone()).await;
    let account = member("grace@example.com");
    let session = site.sign_in(&account).await;
    PgAccountRepository::new(pool.clone())
        .add_grant(account.id(), Grant::Client)
        .await
        .expect("a client");
    let now = Utc::now();
    let grace = Person::new("Grace", "Hopper", "grace@example.com").expect("a person");
    let mut acme = Organisation::open("Acme", now).expect("an organisation");
    acme.join(Member {
        account: *account.id().as_uuid(),
        person: grace.clone(),
        invited_by: None,
        invited_at: now,
    })
    .expect("joined");
    let request = ContactRequest::receive(
        grace,
        Some("Acme"),
        Need::new("We need a tool to follow our stock.").expect("a need"),
        Language::French,
        now,
    )
    .expect("a request");
    PgOrganisationRepository::new(pool.clone())
        .open_for(&acme, &request)
        .await
        .expect("opened");
    let project = Project::open(acme.id(), "Stock", None, Phase::Needs, now).expect("a project");
    PgProjectRepository::new(pool.clone())
        .save(&project, 0)
        .await
        .expect("saved");
    let mut said = Feedback::give(
        project.id(),
        FeedbackAuthor {
            account: *account.id().as_uuid(),
            name: "Grace Hopper".to_owned(),
        },
        "Clear from end to end.",
        Language::English,
        Some(Agreement {
            at: now,
            organisation: None,
        }),
        now,
    )
    .expect("a feedback");
    said.show(true, now).expect("agreed to");
    PgFeedbackRepository::new(pool)
        .save(&said)
        .await
        .expect("published");
    let project = project.id().to_string();

    let found = site.browse(&session).await;
    assert_eq!(missing(&found, [Page::Account, Page::ClientSpace]), []);
    assert_eq!(leading_to_workshop(&found), Vec::<&String>::new());
    let followed = Detail::ClientProject.path(Locale::fr, &project);
    assert!(found.contains(&followed), "{followed}");

    // Once published, a testimonial is found by anyone, its organisation
    // untold.
    let found = site.browse("").await;
    assert_eq!(missing(&found, [Page::Testimonials]), []);
    let testimonial = Detail::Testimonial.path(Locale::fr, &said.id().to_string());
    assert!(found.contains(&testimonial), "{testimonial}");
    let (_, page) = site.ask(&testimonial, "").await;
    assert!(page.contains("Clear from end to end.") && !page.contains("Acme"));

    let found = site.browse(&owner).await;
    // Setting up is over once there is an owner, and signed in, nobody is
    // asked to join.
    let pages = Page::ALL
        .into_iter()
        .filter(|page| !matches!(page, Page::SetUp | Page::Join) && !is_awaited(*page));
    assert_eq!(missing(&found, pages), []);
    let led = Detail::AdminProject.path(Locale::fr, &project);
    assert!(found.contains(&led), "{led}");
}
