//! Integration tests against a real PostgreSQL server. They need
//! `DATABASE_URL`, so they are ignored by default: `make test-db`.

use std::collections::BTreeMap;

use resume_domain::{
    Angle, AngleText, CatalogueItem, CatalogueRepository, ItemFacts, ItemKind, ItemText,
    OwnerProfile, ProfileText, SkillGroup,
};
use resume_infrastructure::postgres::PgCatalogueRepository;
use sk_kernel::{Language, Period, Slug};
use sqlx::PgPool;

fn slug(value: &str) -> Slug {
    value.parse().expect("a slug")
}

fn in_every_language<T: Clone>(value: &T) -> BTreeMap<Language, T> {
    Language::ALL
        .into_iter()
        .map(|language| (language, value.clone()))
        .collect()
}

fn profile(title: &str) -> OwnerProfile {
    let text = ProfileText::new(
        title,
        "Business applications",
        "Five years.",
        Some("Yaoundé"),
        &["Payments".to_owned(), "Observability".to_owned()],
    )
    .expect("a text");
    OwnerProfile::new(in_every_language(&text)).expect("a profile")
}

fn experience(highlight: &str) -> CatalogueItem {
    let text = ItemText::new(
        "Technical Lead",
        Some("Python / React"),
        Some("Yaoundé"),
        None,
        &[highlight.to_owned()],
    )
    .expect("a text");
    let angle = AngleText::new(Some("Led a team of four."), &[]).expect("an angle text");
    CatalogueItem::new(
        slug("nzhinusoft"),
        ItemKind::Experience,
        ItemFacts {
            organisation: Some("Nzhinusoft".to_owned()),
            period: Some(
                Period::new(
                    "2022-12".parse().expect("a month"),
                    Some("2025-03".parse().expect("a month")),
                )
                .expect("a period"),
            ),
            technologies: vec![slug("python"), slug("react")],
            ..ItemFacts::default()
        },
        in_every_language(&text),
        vec![Angle::new(slug("leadership"), in_every_language(&angle)).expect("an angle")],
    )
    .expect("an experience")
}

fn skill() -> CatalogueItem {
    let text = ItemText::new("Rust", None, None, Some("daily"), &[]).expect("a text");
    CatalogueItem::new(
        slug("rust"),
        ItemKind::Skill,
        ItemFacts {
            group: Some(slug("backend")),
            technologies: vec![slug("rust")],
            ..ItemFacts::default()
        },
        in_every_language(&text),
        vec![],
    )
    .expect("a skill")
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn the_catalogue_reads_back_whole(pool: PgPool) {
    let repository = PgCatalogueRepository::new(pool);
    let backend = SkillGroup::new(slug("backend"), &in_every_language(&"Backend".to_owned()))
        .expect("a group");
    let languages = SkillGroup::new(slug("languages"), &in_every_language(&"Langues".to_owned()))
        .expect("a group");

    repository
        .save_profile(&profile("Engineer"))
        .await
        .expect("saved");
    repository
        .save_skill_group(&languages, 1)
        .await
        .expect("saved");
    repository
        .save_skill_group(&backend, 0)
        .await
        .expect("saved");
    repository.save_item(&skill(), 1).await.expect("saved");
    repository
        .save_item(&experience("LogExplorer"), 0)
        .await
        .expect("saved");

    assert_eq!(
        repository.profile().await.expect("read"),
        Some(profile("Engineer"))
    );
    assert_eq!(
        repository.skill_groups().await.expect("read"),
        [backend, languages]
    );
    assert_eq!(
        repository.items().await.expect("read"),
        [experience("LogExplorer"), skill()]
    );
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn saving_again_replaces_without_duplicates(pool: PgPool) {
    let repository = PgCatalogueRepository::new(pool);

    repository
        .save_profile(&profile("Engineer"))
        .await
        .expect("saved");
    repository
        .save_profile(&profile("Architect"))
        .await
        .expect("saved again");
    repository
        .save_item(&experience("First"), 0)
        .await
        .expect("saved");
    repository
        .save_item(&experience("Second"), 0)
        .await
        .expect("saved again");

    assert_eq!(
        repository.profile().await.expect("read"),
        Some(profile("Architect"))
    );
    assert_eq!(
        repository.items().await.expect("read"),
        [experience("Second")]
    );
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn a_skill_of_an_unknown_group_is_refused(pool: PgPool) {
    let repository = PgCatalogueRepository::new(pool);

    assert!(repository.save_item(&skill(), 0).await.is_err());
    assert_eq!(repository.items().await.expect("read"), []);
    assert_eq!(repository.profile().await.expect("read"), None);
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn items_and_groups_are_ordered_and_deleted(pool: PgPool) {
    let repository = PgCatalogueRepository::new(pool);
    let skill = skill();
    let experience = experience("First");
    let group = skill.facts().group.clone().expect("a group");
    let named = |slug: &Slug| {
        SkillGroup::new(
            slug.clone(),
            &Language::ALL
                .map(|language| (language, "Named".to_owned()))
                .into(),
        )
        .expect("a group")
    };
    let other: Slug = "other".parse().expect("a slug");
    repository
        .save_skill_group(&named(&group), 0)
        .await
        .expect("saved");
    repository
        .save_skill_group(&named(&other), 1)
        .await
        .expect("saved");
    repository.save_item(&experience, 0).await.expect("saved");
    repository.save_item(&skill, 1).await.expect("saved");

    repository
        .order_items(&[skill.slug().clone(), experience.slug().clone()])
        .await
        .expect("ordered");
    repository
        .order_skill_groups(&[other.clone(), group.clone()])
        .await
        .expect("ordered");

    assert_eq!(
        repository.items().await.expect("read"),
        [skill, experience.clone()]
    );
    let groups = repository.skill_groups().await.expect("read");
    assert_eq!(groups[0].slug(), &other);

    repository
        .delete_item(experience.slug())
        .await
        .expect("deleted");
    repository
        .delete_skill_group(&other)
        .await
        .expect("deleted");
    assert_eq!(repository.items().await.expect("read").len(), 1);
    assert_eq!(repository.skill_groups().await.expect("read").len(), 1);
}
