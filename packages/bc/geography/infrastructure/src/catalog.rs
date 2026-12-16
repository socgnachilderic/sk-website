use geography_domain::{Country, CountryCatalog, CountryCode, search_key};
use keshvar::SUPPORTED_ALPHA2_LIST;
use sk_kernel::Language;

/// The countries of ISO 3166, with their names in French and English, their
/// dialling codes and flags, from the `keshvar` crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct KeshvarCountries;

fn country(alpha2: keshvar::Alpha2, language: Language) -> Option<Country> {
    let country = alpha2.to_country();
    let code: CountryCode = alpha2.to_string().parse().ok()?;
    let name = country
        .translations()
        .get(language.code())
        .copied()
        .unwrap_or_else(|| country.iso_short_name());
    Some(Country {
        code,
        name: name.to_owned(),
        dial_code: u16::try_from(country.country_code()).ok()?,
        flag: country.emoji().to_owned(),
    })
}

impl CountryCatalog for KeshvarCountries {
    fn all(&self, language: Language) -> Vec<Country> {
        let mut countries: Vec<Country> = SUPPORTED_ALPHA2_LIST
            .iter()
            .filter_map(|alpha2| country(*alpha2, language))
            .collect();
        countries.sort_by_cached_key(|country| search_key(&country.name));
        countries
    }

    fn find(&self, code: CountryCode, language: Language) -> Option<Country> {
        let alpha2 = keshvar::Alpha2::try_from(code.as_str()).ok()?;
        country(alpha2, language)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn countries_are_named_in_the_language_asked_for() {
        let cameroon = "CM".parse().expect("a valid code");
        let french = KeshvarCountries
            .find(cameroon, Language::French)
            .expect("Cameroon");
        let english = KeshvarCountries
            .find(cameroon, Language::English)
            .expect("Cameroon");

        assert_eq!(
            (french.name.as_str(), english.name.as_str()),
            ("Cameroun", "Cameroon")
        );
        assert_eq!(french.dial_code, 237);
        assert_eq!(french.flag, "🇨🇲");
    }

    #[test]
    fn the_catalogue_is_sorted_by_name() {
        let countries = KeshvarCountries.all(Language::French);
        assert!(countries.len() > 240);
        let keys: Vec<String> = countries
            .iter()
            .map(|country| search_key(&country.name))
            .collect();
        assert!(keys.is_sorted());
    }
}
