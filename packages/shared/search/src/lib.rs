//! Adapters of the search port ([`sk_kernel::SearchIndex`]).
//!
//! [`PgSearchIndex`] keeps the documents in PostgreSQL (`search_documents`)
//! and finds them by trigrams on their folded text: enough for the
//! administration's suggestions, with no service to run. A dedicated engine
//! will join it once the public site searches.

use sk_kernel::{
    RepositoryError, SearchDocument, SearchHit, SearchIndex, SearchQuery, Visibility, search_key,
};
use sqlx::PgPool;

/// How closely a text must resemble a word of a document to be found when
/// it appears nowhere as such (a typo): `word_similarity`, from 0 to 1.
const RESEMBLANCE: f32 = 0.4;

#[derive(Debug, Clone)]
pub struct PgSearchIndex {
    pool: PgPool,
}

impl PgSearchIndex {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct HitRow {
    document_id: String,
    title: String,
    subtitle: Option<String>,
}

/// The folded text a document is searched by: its title, then its terms.
fn searched_text(document: &SearchDocument) -> String {
    std::iter::once(&document.title)
        .chain(&document.terms)
        .map(|text| search_key(text))
        .filter(|key| !key.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// `LIKE` reads `%`, `_` and `\` as patterns: they are escaped.
fn escaped(key: &str) -> String {
    key.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

impl SearchIndex for PgSearchIndex {
    async fn upsert(&self, documents: Vec<SearchDocument>) -> Result<(), RepositoryError> {
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;

        for document in &documents {
            sqlx::query(
                "INSERT INTO search_documents \
                     (index_name, document_id, title, subtitle, search_text, visibility) \
                 VALUES ($1, $2, $3, $4, $5, $6) \
                 ON CONFLICT (index_name, document_id) DO UPDATE SET \
                     title = EXCLUDED.title, subtitle = EXCLUDED.subtitle, \
                     search_text = EXCLUDED.search_text, visibility = EXCLUDED.visibility, \
                     updated_at = now()",
            )
            .bind(document.index)
            .bind(&document.id)
            .bind(&document.title)
            .bind(&document.subtitle)
            .bind(searched_text(document))
            .bind(document.visibility.code())
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;
        }

        transaction.commit().await.map_err(RepositoryError::storage)
    }

    async fn remove(&self, index: &'static str, id: &str) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM search_documents WHERE index_name = $1 AND document_id = $2")
            .bind(index)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn clear(&self, index: &'static str) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM search_documents WHERE index_name = $1")
            .bind(index)
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn search(&self, query: SearchQuery) -> Result<Vec<SearchHit>, RepositoryError> {
        if !query.is_worth_running() {
            return Ok(Vec::new());
        }

        let key = search_key(&query.text);
        let admitted: Vec<&str> = Visibility::ALL
            .into_iter()
            .filter(|visibility| visibility.admits(&query.reader))
            .map(Visibility::code)
            .collect();
        // The start of a word first, then anywhere in the text, then what
        // merely resembles it; ties by title.
        let rows: Vec<HitRow> = sqlx::query_as(
            "SELECT document_id, title, subtitle FROM search_documents \
             WHERE index_name = $1 AND visibility = ANY($2) \
               AND (search_text LIKE '%' || $3 || '%' ESCAPE '\\' \
                    OR word_similarity($4, search_text) >= $5) \
             ORDER BY (' ' || search_text) LIKE '% ' || $3 || '%' ESCAPE '\\' DESC, \
                      search_text LIKE '%' || $3 || '%' ESCAPE '\\' DESC, \
                      word_similarity($4, search_text) DESC, title \
             LIMIT $6",
        )
        .bind(query.index)
        .bind(&admitted)
        .bind(escaped(&key))
        .bind(&key)
        .bind(RESEMBLANCE)
        .bind(i64::from(query.limit))
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(rows
            .into_iter()
            .map(|row| SearchHit {
                id: row.document_id,
                title: row.title,
                subtitle: row.subtitle,
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_document_is_searched_by_its_folded_title_and_terms() {
        let document = SearchDocument {
            index: "recruiters",
            id: "1".to_owned(),
            title: "Adèle Martin".to_owned(),
            subtitle: None,
            terms: vec![
                "ADA@ACME.example".to_owned(),
                String::new(),
                "Acmé-Group".to_owned(),
            ],
            visibility: Visibility::Private,
        };

        assert_eq!(
            searched_text(&document),
            "adele martin ada@acme.example acme group"
        );
    }

    #[test]
    fn patterns_typed_are_taken_literally() {
        assert_eq!(escaped(r"50%_a\b"), r"50\%\_a\\b");
    }
}
