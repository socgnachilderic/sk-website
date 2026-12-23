use geography_domain::{City, CityId, CityRepository, CountryCode};
use sk_kernel::RepositoryError;
use sqlx::PgPool;

/// How many cities one `INSERT` sends.
const BATCH: usize = 5_000;

/// [`CityRepository`] backed by the `cities` table.
#[derive(Debug, Clone)]
pub struct PgCityRepository {
    pool: PgPool,
}

impl PgCityRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct CityRow {
    geoname_id: i32,
    country: String,
    name: String,
    region: Option<String>,
    population: i32,
}

impl TryFrom<CityRow> for City {
    type Error = RepositoryError;

    fn try_from(row: CityRow) -> Result<Self, Self::Error> {
        let corrupted = |what: &str| {
            RepositoryError::CorruptedRecord(format!("city {}: {what}", row.geoname_id))
        };
        let id = u32::try_from(row.geoname_id).map_err(|_| corrupted("negative id"))?;
        let population =
            u32::try_from(row.population).map_err(|_| corrupted("negative population"))?;
        let country: CountryCode = row.country.parse().map_err(|_| corrupted("country code"))?;
        City::new(
            CityId(id),
            country,
            &row.name,
            row.region.as_deref(),
            population,
        )
        .map_err(|error| corrupted(&error.to_string()))
    }
}

impl CityRepository for PgCityRepository {
    async fn replace_all(&self, cities: &[City]) -> Result<(), RepositoryError> {
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;
        sqlx::query("DELETE FROM cities")
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;

        for batch in cities.chunks(BATCH) {
            let ids: Vec<i32> = batch
                .iter()
                .map(|city| i32::try_from(city.id().0))
                .collect::<Result<_, _>>()
                .map_err(RepositoryError::storage)?;
            let countries: Vec<String> = batch
                .iter()
                .map(|city| city.country().to_string())
                .collect();
            let names: Vec<&str> = batch.iter().map(City::name).collect();
            let keys: Vec<String> = batch.iter().map(City::search_key).collect();
            let regions: Vec<Option<&str>> = batch.iter().map(City::region).collect();
            let populations: Vec<i32> = batch
                .iter()
                .map(|city| i32::try_from(city.population()).unwrap_or(i32::MAX))
                .collect();
            sqlx::query(
                "INSERT INTO cities (geoname_id, country, name, search_key, region, population) \
                 SELECT * FROM UNNEST($1::INTEGER[], $2::CHAR(2)[], $3::TEXT[], $4::TEXT[], \
                 $5::TEXT[], $6::INTEGER[])",
            )
            .bind(&ids)
            .bind(&countries)
            .bind(&names)
            .bind(&keys)
            .bind(&regions)
            .bind(&populations)
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;
        }

        transaction.commit().await.map_err(RepositoryError::storage)
    }

    async fn search(
        &self,
        country: CountryCode,
        prefix: &str,
        limit: u16,
    ) -> Result<Vec<City>, RepositoryError> {
        // `LIKE` reads `%`, `_` and `\` as patterns: they are escaped.
        let pattern = format!(
            "{}%",
            prefix
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_")
        );
        let rows: Vec<CityRow> = sqlx::query_as(
            "SELECT geoname_id, country, name, region, population FROM cities \
             WHERE country = $1 AND search_key LIKE $2 \
             ORDER BY population DESC, name LIMIT $3",
        )
        .bind(country.as_str())
        .bind(pattern)
        .bind(i64::from(limit))
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        rows.into_iter().map(City::try_from).collect()
    }

    async fn find(&self, id: CityId) -> Result<Option<City>, RepositoryError> {
        let Ok(id) = i32::try_from(id.0) else {
            return Ok(None);
        };

        let row: Option<CityRow> = sqlx::query_as(
            "SELECT geoname_id, country, name, region, population FROM cities WHERE geoname_id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        row.map(City::try_from).transpose()
    }
}
