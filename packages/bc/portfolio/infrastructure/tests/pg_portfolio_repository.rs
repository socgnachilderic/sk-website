//! Integration tests against a real PostgreSQL server. They need
//! `DATABASE_URL`, so they are ignored by default:
//!
//! ```bash
//! cargo test -p portfolio_infrastructure -- --ignored
//! ```

use std::collections::BTreeMap;

use portfolio_domain::{
    CaseStudy, CaseStudyTranslation, Diagram, Figure, Period, PortfolioRepository, ProjectKind,
    Slug, Svg, Technology, UsedTechnology,
};
use portfolio_infrastructure::postgres::PgPortfolioRepository;
use sk_document::markdown::to_document;
use sk_kernel::{Language, Visibility};
use sqlx::PgPool;

fn slug(value: &str) -> Slug {
    value.parse().expect("a slug")
}

fn case_study(visibility: Visibility, tagline: &str) -> CaseStudy {
    let translations: BTreeMap<_, _> = Language::ALL
        .into_iter()
        .map(|language| {
            let text = CaseStudyTranslation::new(
                &format!("sk-website ({language})"),
                tagline,
                "Architect and developer",
                "The home page drawn as a plan",
                vec![
                    Figure::new("100 %", "Rust").expect("a figure"),
                    Figure::new("2", "languages").expect("a figure"),
                ],
                to_document("## Context\n\nA **site**.\n\n![The layers](layers.svg \"Layers\")\n")
                    .expect("a document"),
            )
            .expect("a text");
            (language, text)
        })
        .collect();
    CaseStudy::new(
        slug("sk-website"),
        ProjectKind::Personal,
        Period::new("2026-11".parse().expect("a month"), None).expect("a period"),
        1,
        visibility,
        Svg::parse(r#"<svg viewBox="0 0 4 4"><path d="M0 0h4"/></svg>"#).expect("a drawing"),
        ["rust", "leptos", "postgresql", "axum"]
            .iter()
            .enumerate()
            .map(|(position, value)| UsedTechnology {
                technology: slug(value),
                main: position < 3,
            })
            .collect(),
        vec![Diagram::new(
            slug("layers"),
            Svg::parse("<svg><rect/></svg>").expect("a drawing"),
        )],
        translations,
    )
    .expect("a case study")
}

async fn technologies(repository: &PgPortfolioRepository) {
    for (value, name) in [
        ("rust", "Rust"),
        ("leptos", "Leptos"),
        ("postgresql", "PostgreSQL"),
        ("axum", "Axum"),
    ] {
        repository
            .save_technology(&Technology::new(slug(value), name).expect("a technology"))
            .await
            .expect("saved");
    }
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn a_case_study_reads_back_whole(pool: PgPool) {
    let repository = PgPortfolioRepository::new(pool);
    technologies(&repository).await;
    let mut saved = case_study(Visibility::Public, "A site that shows how it is built");
    let body = saved.translation(Language::English).body().clone();
    saved
        .rewrite(Language::English, body)
        .expect("rewritten in the workshop");

    repository.save_case_study(&saved).await.expect("saved");
    let found = repository
        .find_case_study(&slug("sk-website"))
        .await
        .expect("read")
        .expect("found");

    assert_eq!(found, saved);
    assert!(found.translation(Language::English).rewritten());
    assert!(!found.translation(Language::French).rewritten());
    assert_eq!(
        repository.technologies().await.expect("read")[0].name(),
        "Axum"
    );
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn saving_again_replaces_without_duplicates(pool: PgPool) {
    let repository = PgPortfolioRepository::new(pool);
    technologies(&repository).await;
    repository
        .save_case_study(&case_study(Visibility::Public, "First words"))
        .await
        .expect("saved");

    let changed = case_study(Visibility::Restricted, "Second words");
    repository
        .save_case_study(&changed)
        .await
        .expect("saved again");

    let all = repository.case_studies().await.expect("read");
    assert_eq!(all, vec![changed]);
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn an_unknown_technology_saves_nothing(pool: PgPool) {
    let repository = PgPortfolioRepository::new(pool);

    let result = repository
        .save_case_study(&case_study(Visibility::Public, "Words"))
        .await;

    assert!(result.is_err());
    assert_eq!(
        repository.case_studies().await.expect("read"),
        [] as [portfolio_domain::CaseStudy; 0]
    );
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn an_import_never_unties_a_client_s_project(pool: PgPool) {
    let repository = PgPortfolioRepository::new(pool);
    technologies(&repository).await;
    let project = uuid::Uuid::from_u128(7);
    let imported = case_study(Visibility::Public, "Told");
    repository
        .save_case_study(&imported.clone().drawn_from(project))
        .await
        .expect("saved");
    repository.save_case_study(&imported).await.expect("saved");

    let found = repository
        .find_case_study(&slug("sk-website"))
        .await
        .expect("read")
        .expect("found");
    assert_eq!(found.client_project(), Some(project));
}
