//! Integration tests against a real PostgreSQL server.
//!
//! `sqlx::test` creates a fresh database per test and applies the migrations.
//! They need `DATABASE_URL`, so they are ignored by default:
//!
//! ```bash
//! cargo test -p geography_infrastructure -- --ignored
//! ```

use geography_domain::{City, CityId, CityRepository, CountryCode};
use geography_infrastructure::postgres::PgCityRepository;
use sqlx::PgPool;

fn country(code: &str) -> CountryCode {
    code.parse().expect("a valid code")
}

fn city(id: u32, code: &str, name: &str, population: u32) -> City {
    City::new(
        CityId(id),
        country(code),
        name,
        Some("Somewhere"),
        population,
    )
    .expect("a valid city")
}

#[ignore = "needs DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn cities_are_found_by_the_start_of_their_name(pool: PgPool) {
    let repository = PgCityRepository::new(pool);
    repository
        .replace_all(&[
            city(1, "CM", "Ngaoundéré", 231_357),
            city(2, "CM", "Douala", 2_446_945),
            city(3, "CM", "Dschang", 96_112),
            city(4, "CI", "Daloa", 255_168),
            city(5, "CM", "100%_ville", 1),
        ])
        .await
        .expect("an import");

    let names = |cities: Vec<City>| {
        cities
            .iter()
            .map(|city| city.name().to_owned())
            .collect::<Vec<_>>()
    };
    let found = repository
        .search(country("CM"), "d", 10)
        .await
        .expect("a search");
    assert_eq!(names(found), ["Douala", "Dschang"]);
    let found = repository
        .search(country("CM"), "ngaoundere", 10)
        .await
        .expect("a search");
    assert_eq!(names(found), ["Ngaoundéré"]);
    let found = repository
        .search(country("CM"), "%", 10)
        .await
        .expect("a search");
    assert_eq!(names(found), Vec::<String>::new());
    let found = repository
        .search(country("CM"), "", 2)
        .await
        .expect("a search");
    assert_eq!(names(found), ["Douala", "Ngaoundéré"]);

    let douala = repository
        .find(CityId(2))
        .await
        .expect("a read")
        .expect("Douala");
    assert_eq!(douala.region(), Some("Somewhere"));

    repository
        .replace_all(&[city(9, "FR", "Lyon", 522_250)])
        .await
        .expect("an import");
    assert!(repository.find(CityId(2)).await.expect("a read").is_none());
}
