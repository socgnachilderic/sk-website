#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

//! Server functions of the places. Their arguments are what was typed: a
//! search is never refused, it finds nothing.

use leptos::prelude::*;

use super::{CityView, CountryView};

/// The countries whose name, code or dial code starts with `text`, named in
/// `language` (`fr`, `en`); every country when `text` is empty.
#[server]
pub(crate) async fn search_countries(
    language: String,
    text: String,
) -> Result<Vec<CountryView>, ServerFnError> {
    use geography_application::queries::SearchCountries;
    use sk_kernel::{Language, QueryHandler};

    use crate::server::session::app_state;

    let language = language.parse::<Language>().unwrap_or(Language::French);
    let countries = app_state()?
        .search_countries
        .handle(SearchCountries {
            text,
            language,
            limit: usize::MAX,
        })
        .await
        .map_err(|error| {
            tracing::error!(?error, "cannot search the countries");
            ServerFnError::new("cannot search the countries")
        })?;
    Ok(countries.into_iter().map(CountryView::from).collect())
}

/// The largest cities of `country` whose name starts with `text`.
#[server]
pub(crate) async fn search_cities(
    country: String,
    text: String,
) -> Result<Vec<CityView>, ServerFnError> {
    use geography_application::GeographyError;
    use geography_application::queries::SearchCities;
    use sk_kernel::QueryHandler;

    use crate::server::session::app_state;

    let found = app_state()?
        .search_cities
        .handle(SearchCities {
            country,
            text,
            limit: 8,
        })
        .await;
    match found {
        Ok(cities) => Ok(cities.into_iter().map(CityView::from).collect()),
        Err(GeographyError::Validation(_)) => Ok(Vec::new()),
        Err(error) => {
            tracing::error!(?error, "cannot search the cities");
            Err(ServerFnError::new("cannot search the cities"))
        }
    }
}
