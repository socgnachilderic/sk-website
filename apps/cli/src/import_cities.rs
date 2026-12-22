//! `sk-cli import-cities`: replaces the gazetteer behind the city field with
//! GeoNames' dumps (see `geonames/fetch.sh`).

use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::sync::Arc;

use anyhow::Context;
use geography_application::commands::{ImportCities, ImportCitiesHandler};
use geography_infrastructure::geonames;
use geography_infrastructure::postgres::PgCityRepository;
use sk_kernel::CommandHandler;
use sqlx::PgPool;

fn open(path: &Path) -> anyhow::Result<BufReader<File>> {
    let file = File::open(path).with_context(|| format!("cannot open {}", path.display()))?;
    Ok(BufReader::new(file))
}

pub(crate) async fn run(pool: PgPool, cities: &Path, regions: &Path) -> anyhow::Result<()> {
    let regions = geonames::read_regions(open(regions)?)
        .with_context(|| format!("cannot read {}", regions.display()))?;
    let cities = geonames::read_cities(open(cities)?, &regions)
        .with_context(|| format!("cannot read {}", cities.display()))?;
    let count = ImportCitiesHandler::new(Arc::new(PgCityRepository::new(pool)))
        .handle(ImportCities { cities })
        .await
        .context("cannot save the cities")?;
    tracing::info!(count, "cities imported");
    Ok(())
}
