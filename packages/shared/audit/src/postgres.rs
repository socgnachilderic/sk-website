use chrono::{DateTime, Utc};
use sk_kernel::{
    AuditEntry, AuditTrail, GATHERING_MINUTES, JournalLine, JournalPage, JournalQuery, Page,
    RepositoryError,
};
use sqlx::PgPool;

/// The journal in PostgreSQL (`audit_entries`).
#[derive(Debug, Clone)]
pub struct PgAuditTrail {
    pool: PgPool,
}

impl PgAuditTrail {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct EntryRow {
    occurred_at: DateTime<Utc>,
    actor_id: Option<uuid::Uuid>,
    action: String,
    subject_kind: String,
    subject_id: String,
    label: String,
}

impl From<EntryRow> for JournalLine {
    fn from(row: EntryRow) -> Self {
        Self {
            actor: row.actor_id,
            action: row.action,
            kind: row.subject_kind,
            id: row.subject_id,
            label: row.label,
            occurred: row.occurred_at,
        }
    }
}

/// `ILIKE` reads `%`, `_` and `\` as patterns: they are escaped.
fn escaped(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

fn count(value: i64) -> u64 {
    u64::try_from(value).unwrap_or_default()
}

impl AuditTrail for PgAuditTrail {
    async fn record(&self, entry: AuditEntry) -> Result<(), RepositoryError> {
        let AuditEntry { note, occurred } = entry;
        // The latest line about the same thing, when it is the same change
        // by the same actor a moment ago, moves to now.
        let gathered = sqlx::query(
            "UPDATE audit_entries SET occurred_at = $1, label = $6 \
             WHERE entry_id = (SELECT entry_id FROM audit_entries \
                               WHERE subject_kind = $4 AND subject_id = $5 \
                               ORDER BY occurred_at DESC, entry_id DESC LIMIT 1) \
               AND action = $3 AND actor_id IS NOT DISTINCT FROM $2 \
               AND occurred_at > $1 - make_interval(mins => $7)",
        )
        .bind(occurred)
        .bind(note.actor)
        .bind(note.action)
        .bind(note.subject.kind)
        .bind(&note.subject.id)
        .bind(&note.label)
        .bind(i32::try_from(GATHERING_MINUTES).unwrap_or(i32::MAX))
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;

        if gathered.rows_affected() > 0 {
            return Ok(());
        }

        sqlx::query(
            "INSERT INTO audit_entries \
                 (occurred_at, actor_id, action, subject_kind, subject_id, label) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(occurred)
        .bind(note.actor)
        .bind(note.action)
        .bind(note.subject.kind)
        .bind(&note.subject.id)
        .bind(&note.label)
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn entries(&self, query: JournalQuery) -> Result<JournalPage, RepositoryError> {
        let text = escaped(query.text.trim());
        let kinds: Vec<(String, i64)> = sqlx::query_as(
            "SELECT subject_kind, count(*) FROM audit_entries \
             WHERE label ILIKE '%' || $1 || '%' ESCAPE '\\' \
             GROUP BY subject_kind ORDER BY subject_kind",
        )
        .bind(&text)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        let total = kinds
            .iter()
            .filter(|(kind, _)| query.kind.as_ref().is_none_or(|wanted| wanted == kind))
            .map(|(_, count)| *count)
            .sum::<i64>();
        let rows: Vec<EntryRow> = sqlx::query_as(
            "SELECT occurred_at, actor_id, action, subject_kind, subject_id, label \
             FROM audit_entries \
             WHERE label ILIKE '%' || $1 || '%' ESCAPE '\\' \
               AND ($2::text IS NULL OR subject_kind = $2) \
             ORDER BY occurred_at DESC, entry_id DESC \
             LIMIT $3 OFFSET $4",
        )
        .bind(&text)
        .bind(query.kind.as_deref())
        .bind(query.page.limit())
        .bind(query.page.offset())
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(JournalPage {
            entries: Page::new(
                rows.into_iter().map(JournalLine::from).collect(),
                count(total),
                query.page,
            ),
            kinds: kinds
                .into_iter()
                .map(|(kind, number)| (kind, count(number)))
                .collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patterns_typed_are_taken_literally() {
        assert_eq!(escaped("50%_"), "50\\%\\_");
    }
}
