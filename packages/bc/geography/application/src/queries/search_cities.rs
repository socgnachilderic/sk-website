use std::sync::Arc;

use geography_domain::{CityRepository, CountryCode, search_key};
use sk_kernel::QueryHandler;

use crate::{CityDto, GeographyError};

/// The most populated cities of a country whose name starts with what was
/// typed; with nothing typed, its largest cities.
#[derive(Debug, Clone)]
pub struct SearchCities {
    pub country: String,
    pub text: String,
    pub limit: u16,
}

#[derive(Debug)]
pub struct SearchCitiesHandler<R> {
    cities: Arc<R>,
}

impl<R> SearchCitiesHandler<R> {
    pub fn new(cities: Arc<R>) -> Self {
        Self { cities }
    }
}

impl<R: CityRepository> QueryHandler<SearchCities> for SearchCitiesHandler<R> {
    type Output = Vec<CityDto>;
    type Error = GeographyError;

    async fn handle(&self, query: SearchCities) -> Result<Vec<CityDto>, GeographyError> {
        let country: CountryCode = query.country.parse()?;
        let cities = self
            .cities
            .search(country, &search_key(&query.text), query.limit)
            .await?;
        Ok(cities.into_iter().map(CityDto::from).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{InMemoryCityRepository, cities};

    #[tokio::test]
    async fn cities_are_searched_within_their_country_largest_first() {
        let handler = SearchCitiesHandler::new(Arc::new(InMemoryCityRepository::with(cities())));
        let search = |country: &str, text: &str| SearchCities {
            country: country.to_owned(),
            text: text.to_owned(),
            limit: 5,
        };

        let names =
            |found: Vec<CityDto>| found.into_iter().map(|city| city.name).collect::<Vec<_>>();
        assert_eq!(
            names(handler.handle(search("cm", "")).await.expect("a search")),
            ["Douala", "Yaoundé", "Ngaoundéré"]
        );
        assert_eq!(
            names(
                handler
                    .handle(search("CM", "ngaoun"))
                    .await
                    .expect("a search")
            ),
            ["Ngaoundéré"]
        );
        assert_eq!(
            names(
                handler
                    .handle(search("CM", "abidjan"))
                    .await
                    .expect("a search")
            ),
            Vec::<String>::new()
        );
        assert!(handler.handle(search("Cameroon", "")).await.is_err());
    }
}
