use std::future::Future;

use sk_kernel::{Language, RepositoryError};

use crate::{City, CityId, Country, CountryCode};

/// Every country, named in the language asked for. A catalogue held in
/// memory: reading it cannot fail.
pub trait CountryCatalog: Send + Sync {
    /// The countries, sorted by their name in `language`.
    fn all(&self, language: Language) -> Vec<Country>;

    fn find(&self, code: CountryCode, language: Language) -> Option<Country>;
}

/// Persistence port for the cities of the gazetteer.
pub trait CityRepository: Send + Sync {
    /// Replaces every city with these, at once.
    fn replace_all(
        &self,
        cities: &[City],
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// The most populated cities of `country` whose search key starts with
    /// `prefix` (already a search key), at most `limit` of them.
    fn search(
        &self,
        country: CountryCode,
        prefix: &str,
        limit: u16,
    ) -> impl Future<Output = Result<Vec<City>, RepositoryError>> + Send;

    fn find(
        &self,
        id: CityId,
    ) -> impl Future<Output = Result<Option<City>, RepositoryError>> + Send;
}
