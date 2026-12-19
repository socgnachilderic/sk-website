use audience_domain::{HourlyCount, PagePath, PageView, Source, TrafficRepository};
use chrono::NaiveDate;
use sk_kernel::RepositoryError;
use sqlx::PgPool;

/// [`TrafficRepository`] backed by the `traffic_counts` table: one row per
/// day, hour, page and source family, never one per visitor.
#[derive(Debug, Clone)]
pub struct PgTrafficRepository {
    pool: PgPool,
}

impl PgTrafficRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(Debug, sqlx::FromRow)]
struct CountRow {
    day: NaiveDate,
    hour: i16,
    page: String,
    source: String,
    views: i32,
}

impl TryFrom<CountRow> for HourlyCount {
    type Error = RepositoryError;

    fn try_from(row: CountRow) -> Result<Self, Self::Error> {
        let corrupted = |what: String| {
            RepositoryError::CorruptedRecord(format!("traffic count of {}: {what}", row.day))
        };
        Ok(Self {
            day: row.day,
            hour: u8::try_from(row.hour).map_err(|_| corrupted(format!("hour {}", row.hour)))?,
            page: PagePath::parse(&row.page).map_err(|error| corrupted(error.to_string()))?,
            source: row
                .source
                .parse::<Source>()
                .map_err(|error| corrupted(error.to_string()))?,
            views: u32::try_from(row.views)
                .map_err(|_| corrupted(format!("{} views", row.views)))?,
        })
    }
}

impl TrafficRepository for PgTrafficRepository {
    async fn count(&self, view: &PageView) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO traffic_counts (day, hour, page, source, views) \
             VALUES ($1, $2, $3, $4, 1) \
             ON CONFLICT (day, hour, page, source) \
             DO UPDATE SET views = traffic_counts.views + 1",
        )
        .bind(view.day())
        .bind(i16::from(view.hour()))
        .bind(view.page.as_str())
        .bind(view.source.code())
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn counts(
        &self,
        from: NaiveDate,
        to: NaiveDate,
    ) -> Result<Vec<HourlyCount>, RepositoryError> {
        sqlx::query_as::<_, CountRow>(
            "SELECT day, hour, page, source, views FROM traffic_counts \
             WHERE day BETWEEN $1 AND $2 ORDER BY day, hour",
        )
        .bind(from)
        .bind(to)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        .into_iter()
        .map(HourlyCount::try_from)
        .collect()
    }
}
