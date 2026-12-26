//! Checks the queries of the site's own pages against a real database.

use site_domain::{CopyLine, PageName, PageRepository, PageText, SitePage};
use site_infrastructure::postgres::PgPageRepository;
use sk_document::{Block, Document, Inline};
use sk_kernel::Language;
use sqlx::PgPool;

fn line(spot: &str, text: &str) -> CopyLine {
    CopyLine::new(spot.parse().expect("a spot"), Language::French, text).expect("a line")
}

fn text(title: &str) -> PageText {
    let body = Document::new(vec![Block::Paragraph {
        children: vec![Inline::Text {
            text: "Bonjour.".to_owned(),
        }],
    }])
    .expect("a document");
    PageText::new(title, Some("En bref."), body).expect("a text")
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn lines_are_rewritten_and_given_back(pool: PgPool) {
    let pages = PgPageRepository::new(pool);

    pages
        .save_copy(
            &[line("home.lede", "Un"), line("home.data.body", "Deux")],
            &[],
        )
        .await
        .expect("saved");
    let reset = ("home.data.body".parse().expect("a spot"), Language::French);
    pages
        .save_copy(&[line("home.lede", "Trois")], &[reset])
        .await
        .expect("saved again");

    assert_eq!(
        pages.copy().await.expect("read"),
        [line("home.lede", "Trois")]
    );
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn a_page_reads_back_as_written(pool: PgPool) {
    let pages = PgPageRepository::new(pool);
    let blank = pages.page(PageName::About).await.expect("read");
    assert_eq!(blank, SitePage::blank(PageName::About));

    let mut page = blank;
    page.write(Language::French, text("À propos"));
    page.write(Language::English, text("About"));
    page.publish().expect("complete");
    pages.save_page(&page).await.expect("saved");
    page.write(Language::English, text("About me"));
    pages.save_page(&page).await.expect("saved again");

    assert_eq!(pages.page(PageName::About).await.expect("read"), page);
    assert!(
        !pages
            .page(PageName::Services)
            .await
            .expect("read")
            .is_published()
    );
}
