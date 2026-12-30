use identity_domain::access::PhoneDigits;
use identity_domain::value_objects::{AccountId, DisplayName, Email};
use identity_domain::{Account, AccountRepository};
use sk_kernel::{Grant, RepositoryError};
use sqlx::PgPool;

use super::account_row::AccountRow;

/// Builds a static `SELECT` on `accounts` with their grants, completed by the
/// given clause.
macro_rules! select_accounts {
    ($clause:literal) => {
        concat!(
            "SELECT a.account_id, a.first_name, a.last_name, a.jobs, a.birthdate, a.email, ",
            "a.phone_number, a.country, a.city, a.language, a.display_name, ",
            "ARRAY(SELECT g.grant_name FROM account_grants g WHERE g.account_id = a.account_id ",
            "ORDER BY g.grant_name) AS grants ",
            "FROM accounts a ",
            $clause,
        )
    };
}

/// [`AccountRepository`] backed by the `accounts` and `account_grants` tables.
#[derive(Debug, Clone)]
pub struct PgAccountRepository {
    pool: PgPool,
}

impl PgAccountRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn fetch(
        &self,
        query: sqlx::query::QueryAs<'_, sqlx::Postgres, AccountRow, sqlx::postgres::PgArguments>,
    ) -> Result<Option<Account>, RepositoryError> {
        query
            .fetch_optional(&self.pool)
            .await
            .map_err(RepositoryError::storage)?
            .map(Account::try_from)
            .transpose()
    }
}

impl AccountRepository for PgAccountRepository {
    async fn insert(&self, account: &Account) -> Result<(), RepositoryError> {
        let profile = account.profile();
        let details = profile.details.as_ref();
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;
        sqlx::query(
            "INSERT INTO accounts (account_id, first_name, last_name, email, phone_number, jobs, \
             birthdate, country, city, language, display_name) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
        )
        .bind(account.id().as_uuid())
        .bind(profile.name.first_name())
        .bind(profile.name.last_name())
        .bind(profile.email.as_str())
        .bind(profile.phone_number.as_ref().map(ToString::to_string))
        .bind(details.map(|details| details.job_title.as_str()))
        .bind(details.map(|details| details.birthdate.date()))
        .bind(details.map(|details| details.location.country()))
        .bind(details.map(|details| details.location.city()))
        .bind(account.language().code())
        .bind(account.display_name().map(DisplayName::as_str))
        .execute(&mut *transaction)
        .await
        .map_err(RepositoryError::storage)?;

        for grant in account.grants() {
            sqlx::query("INSERT INTO account_grants (account_id, grant_name) VALUES ($1, $2)")
                .bind(account.id().as_uuid())
                .bind(grant.code())
                .execute(&mut *transaction)
                .await
                .map_err(RepositoryError::storage)?;
        }

        transaction.commit().await.map_err(RepositoryError::storage)
    }

    async fn update(&self, account: &Account) -> Result<(), RepositoryError> {
        let name = &account.profile().name;
        sqlx::query(
            "UPDATE accounts SET first_name = $2, last_name = $3, display_name = $4, language = $5 \
             WHERE account_id = $1",
        )
        .bind(account.id().as_uuid())
        .bind(name.first_name())
        .bind(name.last_name())
        .bind(account.display_name().map(DisplayName::as_str))
        .bind(account.language().code())
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn add_grant(&self, account: AccountId, grant: Grant) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO account_grants (account_id, grant_name) VALUES ($1, $2) \
             ON CONFLICT DO NOTHING",
        )
        .bind(account.as_uuid())
        .bind(grant.code())
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn find_owner(&self) -> Result<Option<Account>, RepositoryError> {
        self.fetch(sqlx::query_as(select_accounts!(
            "WHERE EXISTS (SELECT 1 FROM account_grants g \
             WHERE g.account_id = a.account_id AND g.grant_name = 'owner')"
        )))
        .await
    }

    async fn find(&self, id: AccountId) -> Result<Option<Account>, RepositoryError> {
        self.fetch(sqlx::query_as(select_accounts!("WHERE a.account_id = $1")).bind(*id.as_uuid()))
            .await
    }

    async fn find_by_email(&self, email: &Email) -> Result<Option<Account>, RepositoryError> {
        self.fetch(
            sqlx::query_as(select_accounts!("WHERE a.email = $1")).bind(email.as_str().to_owned()),
        )
        .await
    }

    async fn find_by_phone(&self, phone: &PhoneDigits) -> Result<Option<Account>, RepositoryError> {
        self.fetch(
            sqlx::query_as(select_accounts!(
                "WHERE regexp_replace(a.phone_number, '[^0-9]', '', 'g') = $1"
            ))
            .bind(phone.as_str().to_owned()),
        )
        .await
    }
}
