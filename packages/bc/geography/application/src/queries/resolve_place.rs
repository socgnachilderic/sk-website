use std::sync::Arc;

use geography_domain::{CityId, CityRepository, CountryCatalog, CountryCode};
use sk_kernel::{Language, QueryHandler};

use crate::{CityDto, CountryDto, GeographyError, PlaceDto};

/// A country and one of its cities, as a form sends them, named in
/// `language`: checks that the city does lie in that country.
#[derive(Debug, Clone)]
pub struct ResolvePlace {
    pub country: String,
    pub city: u32,
    pub language: Language,
}

#[derive(Debug)]
pub struct ResolvePlaceHandler<C, R> {
    countries: Arc<C>,
    cities: Arc<R>,
}

impl<C, R> ResolvePlaceHandler<C, R> {
    pub fn new(countries: Arc<C>, cities: Arc<R>) -> Self {
        Self { countries, cities }
    }
}

impl<C: CountryCatalog, R: CityRepository> QueryHandler<ResolvePlace>
    for ResolvePlaceHandler<C, R>
{
    type Output = PlaceDto;
    type Error = GeographyError;

    async fn handle(&self, query: ResolvePlace) -> Result<PlaceDto, GeographyError> {
        let code: CountryCode = query.country.parse()?;
        let country = self
            .countries
            .find(code, query.language)
            .ok_or_else(|| GeographyError::UnknownCountry(query.country.clone()))?;
        let city = self
            .cities
            .find(CityId(query.city))
            .await?
            .filter(|city| city.country() == code)
            .ok_or(GeographyError::UnknownCity)?;
        Ok(PlaceDto {
            country: CountryDto::from(country),
            city: CityDto::from(city),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FixedCatalog, InMemoryCityRepository, cities};

    #[tokio::test]
    async fn a_city_must_lie_in_the_country_given() {
        let handler = ResolvePlaceHandler::new(
            Arc::new(FixedCatalog),
            Arc::new(InMemoryCityRepository::with(cities())),
        );
        let resolve = |country: &str, city| ResolvePlace {
            country: country.to_owned(),
            city,
            language: Language::French,
        };

        let place = handler
            .handle(resolve("CM", 2))
            .await
            .expect("Douala, Cameroon");
        assert_eq!(
            (place.country.name.as_str(), place.city.name.as_str()),
            ("Cameroun", "Douala")
        );
        assert!(matches!(
            handler.handle(resolve("CI", 2)).await,
            Err(GeographyError::UnknownCity)
        ));
        assert!(matches!(
            handler.handle(resolve("DE", 2)).await,
            Err(GeographyError::UnknownCountry(_))
        ));
    }
}
