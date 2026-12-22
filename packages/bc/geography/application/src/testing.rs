//! In-memory doubles of the ports, for the use case tests.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "the repository port is asynchronous; the in-memory double has nothing to await"
)]

use std::sync::Mutex;

use geography_domain::{
    City, CityId, CityRepository, Country, CountryCatalog, CountryCode, search_key,
};
use sk_kernel::{Language, RepositoryError};

fn code(value: &str) -> CountryCode {
    value.parse().expect("a valid code")
}

/// Three countries, named in French.
pub(crate) struct FixedCatalog;

impl CountryCatalog for FixedCatalog {
    fn all(&self, _language: Language) -> Vec<Country> {
        [
            ("CM", "Cameroun", 237, "🇨🇲"),
            ("CI", "Côte d’Ivoire", 225, "🇨🇮"),
            ("FR", "France", 33, "🇫🇷"),
        ]
        .into_iter()
        .map(|(country, name, dial_code, flag)| Country {
            code: code(country),
            name: name.to_owned(),
            dial_code,
            flag: flag.to_owned(),
        })
        .collect()
    }

    fn find(&self, code: CountryCode, language: Language) -> Option<Country> {
        self.all(language)
            .into_iter()
            .find(|country| country.code == code)
    }
}

/// Ngaoundéré (1), Douala (2), Yaoundé (3) and Abidjan (4).
pub(crate) fn cities() -> Vec<City> {
    [
        (1, "CM", "Ngaoundéré", 231_357),
        (2, "CM", "Douala", 2_446_945),
        (3, "CM", "Yaoundé", 2_440_462),
        (4, "CI", "Abidjan", 3_677_115),
    ]
    .into_iter()
    .map(|(id, country, name, population)| {
        City::new(CityId(id), code(country), name, None, population).expect("a valid city")
    })
    .collect()
}

#[derive(Debug, Default)]
pub(crate) struct InMemoryCityRepository {
    cities: Mutex<Vec<City>>,
}

impl InMemoryCityRepository {
    pub(crate) fn with(cities: Vec<City>) -> Self {
        Self {
            cities: Mutex::new(cities),
        }
    }

    fn cities(&self) -> Vec<City> {
        self.cities.lock().expect("an unpoisoned lock").clone()
    }
}

impl CityRepository for InMemoryCityRepository {
    async fn replace_all(&self, cities: &[City]) -> Result<(), RepositoryError> {
        *self.cities.lock().expect("an unpoisoned lock") = cities.to_vec();
        Ok(())
    }

    async fn search(
        &self,
        country: CountryCode,
        prefix: &str,
        limit: u16,
    ) -> Result<Vec<City>, RepositoryError> {
        let mut found: Vec<City> = self
            .cities()
            .into_iter()
            .filter(|city| city.country() == country && search_key(city.name()).starts_with(prefix))
            .collect();
        found.sort_by_key(|city| std::cmp::Reverse(city.population()));
        found.truncate(usize::from(limit));
        Ok(found)
    }

    async fn find(&self, id: CityId) -> Result<Option<City>, RepositoryError> {
        Ok(self.cities().into_iter().find(|city| city.id() == id))
    }
}
