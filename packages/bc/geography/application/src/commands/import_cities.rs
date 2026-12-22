use std::sync::Arc;

use geography_domain::{City, CityRepository};
use sk_kernel::CommandHandler;

use crate::GeographyError;

/// Replaces the gazetteer's cities, read from its file.
#[derive(Debug, Clone)]
pub struct ImportCities {
    pub cities: Vec<City>,
}

#[derive(Debug)]
pub struct ImportCitiesHandler<R> {
    cities: Arc<R>,
}

impl<R> ImportCitiesHandler<R> {
    pub fn new(cities: Arc<R>) -> Self {
        Self { cities }
    }
}

impl<R: CityRepository> CommandHandler<ImportCities> for ImportCitiesHandler<R> {
    /// How many cities were imported.
    type Output = usize;
    type Error = GeographyError;

    async fn handle(&self, command: ImportCities) -> Result<usize, GeographyError> {
        self.cities.replace_all(&command.cities).await?;
        Ok(command.cities.len())
    }
}

#[cfg(test)]
mod tests {
    use geography_domain::CityId;

    use super::*;
    use crate::testing::{InMemoryCityRepository, cities};

    #[tokio::test]
    async fn an_import_replaces_every_city() {
        let repository = Arc::new(InMemoryCityRepository::with(cities()));
        let handler = ImportCitiesHandler::new(repository.clone());

        let count = handler
            .handle(ImportCities {
                cities: cities().into_iter().take(1).collect(),
            })
            .await
            .expect("an import");

        assert_eq!(count, 1);
        assert!(repository.find(CityId(1)).await.expect("a read").is_some());
        assert!(repository.find(CityId(2)).await.expect("a read").is_none());
    }
}
