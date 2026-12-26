use std::collections::BTreeMap;

use resume_domain::{CatalogueItem, CatalogueRepository, OwnerProfile, SkillGroup};
use sk_kernel::{RepositoryError, Slug};
use sqlx::PgPool;
use uuid::Uuid;

use super::catalogue_rows::{
    AngleRow, GroupRow, ItemRow, ItemTextRow, Parts, ProfileRow, TechnologyRow, corrupted,
    first_day, groups,
};

/// A skill names a group that is not saved.
#[derive(Debug, thiserror::Error)]
#[error("no skill group has the slug `{0}`")]
struct MissingGroup(String);

/// [`CatalogueRepository`] backed by `owner_profile_texts`, `skill_group*`
/// and `catalogue_*` tables.
#[derive(Debug, Clone)]
pub struct PgCatalogueRepository {
    pool: PgPool,
}

impl PgCatalogueRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn parts(&self, ids: &[Uuid]) -> Result<Parts, RepositoryError> {
        let texts = sqlx::query_as::<_, ItemTextRow>(
            "SELECT catalogue_item_id, language, title, subtitle, place, summary, highlights \
             FROM catalogue_item_texts WHERE catalogue_item_id = ANY($1)",
        )
        .bind(ids)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        let technologies = sqlx::query_as::<_, TechnologyRow>(
            "SELECT catalogue_item_id, technology FROM catalogue_item_technologies \
             WHERE catalogue_item_id = ANY($1) ORDER BY catalogue_item_id, position",
        )
        .bind(ids)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        let angles = sqlx::query_as::<_, AngleRow>(
            "SELECT catalogue_item_id, angle, language, summary, highlights \
             FROM catalogue_angle_texts WHERE catalogue_item_id = ANY($1) \
             ORDER BY catalogue_item_id, position, language",
        )
        .bind(ids)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(Parts::new(texts, technologies, angles))
    }
}

fn position(value: usize) -> i16 {
    i16::try_from(value).unwrap_or(i16::MAX)
}

fn names(slugs: &[Slug]) -> Vec<&str> {
    slugs.iter().map(Slug::as_str).collect()
}

impl CatalogueRepository for PgCatalogueRepository {
    async fn profile(&self) -> Result<Option<OwnerProfile>, RepositoryError> {
        let rows = sqlx::query_as::<_, ProfileRow>(
            "SELECT language, title, tagline, summary, location, highlights \
             FROM owner_profile_texts",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;

        if rows.is_empty() {
            return Ok(None);
        }

        let texts = rows
            .iter()
            .map(ProfileRow::text)
            .collect::<Result<BTreeMap<_, _>, _>>()?;
        OwnerProfile::new(texts)
            .map(Some)
            .map_err(corrupted("profile"))
    }

    async fn save_profile(&self, profile: &OwnerProfile) -> Result<(), RepositoryError> {
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;

        for (language, text) in profile.texts() {
            sqlx::query(
                "INSERT INTO owner_profile_texts \
                 (language, title, tagline, summary, location, highlights) \
                 VALUES ($1, $2, $3, $4, $5, $6) \
                 ON CONFLICT (language) DO UPDATE SET title = EXCLUDED.title, \
                     tagline = EXCLUDED.tagline, summary = EXCLUDED.summary, \
                     location = EXCLUDED.location, highlights = EXCLUDED.highlights, \
                     updated_at = now()",
            )
            .bind(language.code())
            .bind(text.title())
            .bind(text.tagline())
            .bind(text.summary())
            .bind(text.location())
            .bind(text.highlights())
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;
        }

        transaction.commit().await.map_err(RepositoryError::storage)
    }

    async fn skill_groups(&self) -> Result<Vec<SkillGroup>, RepositoryError> {
        let rows = sqlx::query_as::<_, GroupRow>(
            "SELECT g.slug, n.language, n.name FROM skill_groups g \
             JOIN skill_group_names n USING (skill_group_id) ORDER BY g.position, g.slug",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        groups(rows)
    }

    async fn save_skill_group(&self, group: &SkillGroup, at: u16) -> Result<(), RepositoryError> {
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO skill_groups (slug, position) VALUES ($1, $2) \
             ON CONFLICT (slug) DO UPDATE SET position = EXCLUDED.position \
             RETURNING skill_group_id",
        )
        .bind(group.slug().as_str())
        .bind(position(usize::from(at)))
        .fetch_one(&mut *transaction)
        .await
        .map_err(RepositoryError::storage)?;
        sqlx::query("DELETE FROM skill_group_names WHERE skill_group_id = $1")
            .bind(id)
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;

        for (language, name) in group.names() {
            sqlx::query(
                "INSERT INTO skill_group_names (skill_group_id, language, name) VALUES ($1, $2, $3)",
            )
            .bind(id)
            .bind(language.code())
            .bind(name)
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;
        }

        transaction.commit().await.map_err(RepositoryError::storage)
    }

    async fn items(&self) -> Result<Vec<CatalogueItem>, RepositoryError> {
        let rows = sqlx::query_as::<_, ItemRow>(
            "SELECT i.catalogue_item_id, i.slug, i.kind, i.organisation, i.started, i.ended, \
                 g.slug AS skill_group, i.link \
             FROM catalogue_items i LEFT JOIN skill_groups g USING (skill_group_id) \
             ORDER BY i.position, i.slug",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        let ids: Vec<Uuid> = rows.iter().map(|row| row.catalogue_item_id).collect();
        let mut parts = self.parts(&ids).await?;
        rows.into_iter().map(|row| parts.item(row)).collect()
    }

    async fn save_item(&self, item: &CatalogueItem, at: u16) -> Result<(), RepositoryError> {
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;
        let facts = item.facts();

        let group: Option<Uuid> = match &facts.group {
            Some(group) => Some(
                sqlx::query_scalar("SELECT skill_group_id FROM skill_groups WHERE slug = $1")
                    .bind(group.as_str())
                    .fetch_optional(&mut *transaction)
                    .await
                    .map_err(RepositoryError::storage)?
                    .ok_or_else(|| RepositoryError::storage(MissingGroup(group.to_string())))?,
            ),
            None => None,
        };

        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO catalogue_items \
             (slug, kind, organisation, started, ended, skill_group_id, link, position) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
             ON CONFLICT (slug) DO UPDATE SET kind = EXCLUDED.kind, \
                 organisation = EXCLUDED.organisation, started = EXCLUDED.started, \
                 ended = EXCLUDED.ended, skill_group_id = EXCLUDED.skill_group_id, \
                 link = EXCLUDED.link, position = EXCLUDED.position, updated_at = now() \
             RETURNING catalogue_item_id",
        )
        .bind(item.slug().as_str())
        .bind(item.kind().code())
        .bind(facts.organisation.as_deref())
        .bind(facts.period.map(|period| first_day(period.start())))
        .bind(facts.period.and_then(sk_kernel::Period::end).map(first_day))
        .bind(group)
        .bind(facts.link.as_deref())
        .bind(position(usize::from(at)))
        .fetch_one(&mut *transaction)
        .await
        .map_err(RepositoryError::storage)?;

        for table in [
            "DELETE FROM catalogue_item_texts WHERE catalogue_item_id = $1",
            "DELETE FROM catalogue_item_technologies WHERE catalogue_item_id = $1",
            "DELETE FROM catalogue_angle_texts WHERE catalogue_item_id = $1",
        ] {
            sqlx::query(table)
                .bind(id)
                .execute(&mut *transaction)
                .await
                .map_err(RepositoryError::storage)?;
        }

        for (language, text) in item.texts() {
            sqlx::query(
                "INSERT INTO catalogue_item_texts \
                 (catalogue_item_id, language, title, subtitle, place, summary, highlights) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7)",
            )
            .bind(id)
            .bind(language.code())
            .bind(text.title())
            .bind(text.subtitle())
            .bind(text.place())
            .bind(text.summary())
            .bind(text.highlights())
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;
        }

        for (index, technology) in facts.technologies.iter().enumerate() {
            sqlx::query(
                "INSERT INTO catalogue_item_technologies (catalogue_item_id, technology, position) \
                 VALUES ($1, $2, $3)",
            )
            .bind(id)
            .bind(technology.as_str())
            .bind(position(index))
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;
        }

        for (index, angle) in item.angles().iter().enumerate() {
            for language in sk_kernel::Language::ALL {
                let text = angle.text(language);
                sqlx::query(
                    "INSERT INTO catalogue_angle_texts \
                     (catalogue_item_id, angle, position, language, summary, highlights) \
                     VALUES ($1, $2, $3, $4, $5, $6)",
                )
                .bind(id)
                .bind(angle.name().as_str())
                .bind(position(index))
                .bind(language.code())
                .bind(text.summary())
                .bind(text.highlights())
                .execute(&mut *transaction)
                .await
                .map_err(RepositoryError::storage)?;
            }
        }

        transaction.commit().await.map_err(RepositoryError::storage)
    }

    async fn delete_item(&self, slug: &Slug) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM catalogue_items WHERE slug = $1")
            .bind(slug.as_str())
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn delete_skill_group(&self, slug: &Slug) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM skill_groups WHERE slug = $1")
            .bind(slug.as_str())
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn order_items(&self, slugs: &[Slug]) -> Result<(), RepositoryError> {
        sqlx::query(
            "UPDATE catalogue_items i SET position = o.place - 1 \
             FROM unnest($1::text[]) WITH ORDINALITY AS o (slug, place) WHERE i.slug = o.slug",
        )
        .bind(names(slugs))
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn order_skill_groups(&self, slugs: &[Slug]) -> Result<(), RepositoryError> {
        sqlx::query(
            "UPDATE skill_groups g SET position = o.place - 1 \
             FROM unnest($1::text[]) WITH ORDINALITY AS o (slug, place) WHERE g.slug = o.slug",
        )
        .bind(names(slugs))
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }
}
