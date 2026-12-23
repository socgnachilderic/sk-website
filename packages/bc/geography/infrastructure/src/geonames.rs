//! Reading GeoNames' dumps (<https://download.geonames.org/export/dump/>,
//! CC BY 4.0): the cities (`cities5000.txt`) and the names of the first-level
//! divisions (`admin1CodesASCII.txt`). Both are tab-separated, one record a
//! line, without a header.

use std::collections::HashMap;
use std::io::BufRead;

use geography_domain::{City, CityId, CountryCode};

/// A line of a GeoNames file that cannot be read.
#[derive(Debug, thiserror::Error)]
pub enum GeoNamesError {
    #[error("line {line}: {reason}")]
    Malformed { line: usize, reason: String },

    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// The names of the first-level divisions, by their key (`CM.10`).
#[derive(Debug, Clone, Default)]
pub struct Regions(HashMap<String, String>);

impl Regions {
    fn name(&self, country: &str, division: &str) -> Option<&str> {
        self.0
            .get(&format!("{country}.{division}"))
            .map(String::as_str)
    }
}

/// Reads `admin1CodesASCII.txt`.
///
/// # Errors
///
/// [`GeoNamesError`] when the file cannot be read or a line lacks a name.
pub fn read_regions(reader: impl BufRead) -> Result<Regions, GeoNamesError> {
    let mut regions = HashMap::new();

    for (index, line) in reader.lines().enumerate() {
        let line = line?;
        let mut fields = line.split('\t');

        match (fields.next(), fields.next()) {
            (Some(key), Some(name)) if !key.is_empty() => {
                regions.insert(key.to_owned(), name.to_owned());
            }
            _ => {
                return Err(GeoNamesError::Malformed {
                    line: index + 1,
                    reason: "a division needs a key and a name".to_owned(),
                });
            }
        }
    }

    Ok(Regions(regions))
}

/// The cities of a `cities*.txt` dump, each with the name of its division.
///
/// # Errors
///
/// [`GeoNamesError`] when the file cannot be read or a line is malformed.
pub fn read_cities(reader: impl BufRead, regions: &Regions) -> Result<Vec<City>, GeoNamesError> {
    let mut cities = Vec::new();

    for (index, line) in reader.lines().enumerate() {
        let line = line?;
        let malformed = |reason: &str| GeoNamesError::Malformed {
            line: index + 1,
            reason: reason.to_owned(),
        };
        let fields: Vec<&str> = line.split('\t').collect();

        if fields.len() < 15 {
            return Err(malformed("a city has at least 15 fields"));
        }

        let id = fields[0]
            .parse()
            .map_err(|_| malformed("the id is not a number"))?;
        let country: CountryCode = fields[8]
            .parse()
            .map_err(|_| malformed("the country code is not two letters"))?;
        let region = regions.name(fields[8], fields[10]);
        let population = fields[14].parse().unwrap_or(0);
        let city = City::new(CityId(id), country, fields[1], region, population)
            .map_err(|error| malformed(&error.to_string()))?;
        cities.push(city);
    }

    Ok(cities)
}

#[cfg(test)]
mod tests {
    use super::*;

    const REGIONS: &str =
        "CM.10\tAdamaoua\tAdamaoua\t2235881\nCM.05\tLittoral\tLittoral\t2229880\n";
    const CITIES: &str = "2223763\tNgaoundéré\tNgaoundere\tN'Gaoundere\t7.32\t13.58\tP\tPPLA\tCM\t\t10\t\t\t\t231357\t\t1104\tAfrica/Douala\t2024-01-01\n\
2232593\tDouala\tDouala\t\t4.05\t9.70\tP\tPPLA\tCM\t\t05\t\t\t\t2446945\t\t13\tAfrica/Douala\t2024-01-01\n";

    #[test]
    fn cities_are_read_with_their_division() {
        let regions = read_regions(REGIONS.as_bytes()).expect("divisions");
        let cities = read_cities(CITIES.as_bytes(), &regions).expect("cities");

        assert_eq!(cities.len(), 2);
        assert_eq!(cities[0].name(), "Ngaoundéré");
        assert_eq!(cities[0].region(), Some("Adamaoua"));
        assert_eq!(cities[1].population(), 2_446_945);
        assert_eq!(cities[1].country().as_str(), "CM");
    }

    #[test]
    fn a_malformed_line_is_named() {
        let error =
            read_cities("1\tNowhere\n".as_bytes(), &Regions::default()).expect_err("too short");
        assert!(error.to_string().starts_with("line 1:"));
    }
}
