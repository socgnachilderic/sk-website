//! PostgreSQL adapters, built on `sqlx`.

mod city_repository;

pub use city_repository::PgCityRepository;
