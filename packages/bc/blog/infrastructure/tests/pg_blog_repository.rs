//! Integration tests against a real PostgreSQL server. They need
//! `DATABASE_URL`, so they are ignored by default:
//!
//! ```bash
//! cargo test -p blog_infrastructure -- --ignored
//! ```

use blog_domain::{
    Article, ArticleRepository, Block, Document, Draft, Form, Inline, Language, Slug, Topic,
    TopicRepository, Version,
};
use blog_infrastructure::postgres::PgBlogRepository;
use chrono::{DateTime, TimeZone, Utc};
use sqlx::PgPool;
use uuid::Uuid;

fn slug(value: &str) -> Slug {
    value.parse().expect("a slug")
}

fn at(day: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, day, 9, 0, 0)
        .single()
        .expect("a date")
}

fn draft(title: &str) -> Draft {
    let body = Document::new(vec![Block::Paragraph {
        children: vec![
            Inline::Text {
                text: "A ".to_owned(),
            },
            Inline::Strong {
                children: vec![Inline::Text {
                    text: title.to_owned(),
                }],
            },
        ],
    }])
    .expect("a document");
    Draft::new(title, "In short.", body).expect("a draft")
}

fn topic(at: &str, name: &str) -> Topic {
    Topic::new(
        slug(at),
        [
            (Language::French, name.to_owned()),
            (Language::English, name.to_owned()),
        ],
    )
    .expect("a topic")
}

#[sqlx::test(migrations = "../../../../migrations")]
#[ignore = "needs DATABASE_URL"]
async fn an_article_reads_back_with_its_versions_and_topics(pool: PgPool) {
    let blog = PgBlogRepository::new(pool);
    blog.save_topic(&topic("rust", "Rust"))
        .await
        .expect("saved");
    blog.save_topic(&topic("architecture", "Architecture"))
        .await
        .expect("saved");
    let mut article = Article::new(
        Uuid::new_v4(),
        Version::new(Language::French, slug("le-cache"), draft("Le cache"), at(1)),
    )
    .told_as(Form::Workshop);
    article.publish(Language::French, at(2)).expect("published");
    article.write(
        Language::French,
        slug("le-cache"),
        draft("Le cache, revu"),
        at(3),
    );
    article.write(Language::English, slug("caching"), draft("Caching"), at(4));
    article
        .file_under(vec![slug("architecture"), slug("rust")])
        .expect("filed");
    article.feature(true);

    blog.save(&article).await.expect("saved");
    let back = blog
        .find_by_slug(Language::English, &slug("caching"))
        .await
        .expect("read")
        .expect("found");

    assert_eq!(back, article);
    assert_eq!(
        blog.topics()
            .await
            .expect("read")
            .iter()
            .map(|topic| topic.slug().as_str().to_owned())
            .collect::<Vec<_>>(),
        ["rust", "architecture"]
    );
}

#[sqlx::test(migrations = "../../../../migrations")]
#[ignore = "needs DATABASE_URL"]
async fn saving_again_replaces_and_delete_forgets(pool: PgPool) {
    let blog = PgBlogRepository::new(pool);
    let mut article = Article::new(
        Uuid::new_v4(),
        Version::new(Language::French, slug("premier"), draft("Premier"), at(1)),
    );
    blog.save(&article).await.expect("saved");

    article.write(Language::French, slug("renomme"), draft("Renommé"), at(2));
    blog.save(&article).await.expect("saved again");

    assert!(
        blog.find_by_slug(Language::French, &slug("premier"))
            .await
            .expect("read")
            .is_none()
    );
    assert_eq!(blog.all().await.expect("read"), [article.clone()]);
    blog.delete(article.id()).await.expect("deleted");
    assert!(blog.find(article.id()).await.expect("read").is_none());
}

#[sqlx::test(migrations = "../../../../migrations")]
#[ignore = "needs DATABASE_URL"]
async fn a_removed_topic_leaves_the_articles_filed_under_the_others(pool: PgPool) {
    let blog = PgBlogRepository::new(pool);
    blog.save_topic(&topic("rust", "Rust"))
        .await
        .expect("saved");
    blog.save_topic(&topic("architecture", "Architecture"))
        .await
        .expect("saved");
    let mut article = Article::new(
        Uuid::new_v4(),
        Version::new(Language::French, slug("le-cache"), draft("Le cache"), at(1)),
    );
    article
        .file_under(vec![slug("architecture"), slug("rust")])
        .expect("filed");
    blog.save(&article).await.expect("saved");

    blog.delete_topic(&slug("architecture"))
        .await
        .expect("removed");
    blog.delete_topic(&slug("never-there"))
        .await
        .expect("nothing to remove");

    let topics = blog.topics().await.expect("read");
    assert_eq!(topics.len(), 1);
    let back = blog.find(article.id()).await.expect("read").expect("found");
    assert_eq!(back.topics(), [slug("rust")]);
}

#[sqlx::test(migrations = "../../../../migrations")]
#[ignore = "needs DATABASE_URL"]
async fn an_article_reads_back_where_it_was_put_away(pool: PgPool) {
    let blog = PgBlogRepository::new(pool);
    let mut article = Article::new(
        Uuid::new_v4(),
        Version::new(Language::French, slug("range"), draft("Rangé"), at(1)),
    );
    article.archive(at(2)).expect("archived");
    article.trash(at(3));
    blog.save(&article).await.expect("saved");

    let read = blog.find(article.id()).await.expect("read").expect("found");

    assert_eq!(read.shelf().archived(), Some(at(2)));
    assert_eq!(read.shelf().trashed(), Some(at(3)));
    assert_eq!(read, article);
}
