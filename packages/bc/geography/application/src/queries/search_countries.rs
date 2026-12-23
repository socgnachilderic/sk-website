use std::sync::Arc;

use geography_domain::{CountryCatalog, search_key};
use sk_kernel::{Language, QueryHandler};

use crate::{CountryDto, GeographyError};

/// The countries whose name, code or dialling code starts with what was
/// typed, in `language`. Names starting with it come first, then names with
/// a word starting with it. An empty text lists every country.
#[derive(Debug, Clone)]
pub struct SearchCountries {
    pub text: String,
    pub language: Language,
    pub limit: usize,
}

#[derive(Debug)]
pub struct SearchCountriesHandler<C> {
    countries: Arc<C>,
}

impl<C> SearchCountriesHandler<C> {
    pub fn new(countries: Arc<C>) -> Self {
        Self { countries }
    }
}

impl<C: CountryCatalog> QueryHandler<SearchCountries> for SearchCountriesHandler<C> {
    type Output = Vec<CountryDto>;
    type Error = GeographyError;

    #[allow(
        clippy::unused_async_trait_impl,
        reason = "the catalogue is in memory; the handler keeps the shape of the others"
    )]
    async fn handle(&self, query: SearchCountries) -> Result<Vec<CountryDto>, GeographyError> {
        let wanted = search_key(&query.text);
        let digits = query.text.trim().trim_start_matches('+');
        let mut ranked: Vec<(u8, CountryDto)> = self
            .countries
            .all(query.language)
            .into_iter()
            .filter_map(|country| {
                let name = search_key(&country.name);

                let rank = if wanted.is_empty() || name.starts_with(&wanted) {
                    0
                } else if name.split(' ').any(|word| word.starts_with(&wanted))
                    || country.code.as_str().eq_ignore_ascii_case(&wanted)
                {
                    1
                } else if !digits.is_empty()
                    && digits.chars().all(|c| c.is_ascii_digit())
                    && country.dial_code.to_string().starts_with(digits)
                {
                    2
                } else {
                    return None;
                };

                Some((rank, CountryDto::from(country)))
            })
            .collect();
        // Stable: names stay in the catalogue's order within a rank.
        ranked.sort_by_key(|(rank, _)| *rank);
        Ok(ranked
            .into_iter()
            .take(query.limit)
            .map(|(_, country)| country)
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::FixedCatalog;

    async fn search(text: &str) -> Vec<String> {
        SearchCountriesHandler::new(Arc::new(FixedCatalog))
            .handle(SearchCountries {
                text: text.to_owned(),
                language: Language::French,
                limit: 10,
            })
            .await
            .expect("a search")
            .into_iter()
            .map(|country| country.code)
            .collect()
    }

    #[tokio::test]
    async fn a_country_is_found_by_its_name_its_code_or_its_dial_code() {
        assert_eq!(search("came").await, ["CM"]);
        assert_eq!(search("ivoire").await, ["CI"]);
        assert_eq!(search("fr").await, ["FR"]);
        assert_eq!(search("+22").await, ["CI"]);
        assert_eq!(search("").await.len(), 3);
        assert_eq!(search("zz").await, Vec::<String>::new());
    }
}
