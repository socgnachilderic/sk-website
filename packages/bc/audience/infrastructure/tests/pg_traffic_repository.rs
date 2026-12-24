//! Integration tests against a real PostgreSQL server. They need
//! `DATABASE_URL`, so they are ignored by default: `make test-db`.

use audience_domain::{PagePath, PageView, Source, TrafficRepository};
use audience_infrastructure::postgres::PgTrafficRepository;
use chrono::{NaiveDate, TimeZone, Utc};
use sqlx::PgPool;

fn view(page: &str, source: Source, hour: u32) -> PageView {
    PageView {
        page: PagePath::parse(page).expect("a page"),
        source,
        at: Utc
            .with_ymd_and_hms(2026, 12, 18, hour, 30, 0)
            .single()
            .expect("a moment"),
    }
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn page_reads_add_up_without_a_row_per_reader(pool: PgPool) {
    let traffic = PgTrafficRepository::new(pool.clone());

    for _ in 0..3 {
        traffic
            .count(&view("/projects", Source::Search, 9))
            .await
            .expect("counted");
    }

    traffic
        .count(&view("/projects", Source::Within, 9))
        .await
        .expect("counted");

    let day = NaiveDate::from_ymd_opt(2026, 12, 18).expect("a day");
    let counts = traffic.counts(day, day).await.expect("read");

    let totals: Vec<(Source, u32)> = counts
        .iter()
        .map(|count| (count.source, count.views))
        .collect();
    assert_eq!(totals.len(), 2);
    assert!(totals.contains(&(Source::Search, 3)));
    assert!(totals.contains(&(Source::Within, 1)));
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM traffic_counts")
        .fetch_one(&pool)
        .await
        .expect("counted rows");
    assert_eq!(rows, 2);
    let earlier = traffic
        .counts(
            day.pred_opt().expect("a day"),
            day.pred_opt().expect("a day"),
        )
        .await
        .expect("read");
    assert_eq!(earlier, []);
}
