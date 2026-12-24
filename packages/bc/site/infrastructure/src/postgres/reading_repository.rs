use std::collections::{BTreeMap, HashMap};

use site_domain::{Book, BookText, Quote, ReadingRepository, ValidationError};
use sk_kernel::{Language, RepositoryError};
use sqlx::PgPool;
use uuid::Uuid;

use super::quote_rows::{self, TranslationRow};

/// A book keeps a passage that no quote has.
#[derive(Debug, thiserror::Error)]
#[error("no quote has the slug `{0}`")]
struct MissingQuote(String);

#[derive(Debug, sqlx::FromRow)]
struct BookRow {
    book_id: Uuid,
    slug: String,
    passage: String,
    finished: Option<i16>,
}

#[derive(Debug, sqlx::FromRow)]
struct BookTextRow {
    book_id: Uuid,
    language: String,
    title: String,
    author: String,
    note: Option<String>,
}

fn corrupted(slug: &str) -> impl Fn(ValidationError) -> RepositoryError + '_ {
    move |error| RepositoryError::CorruptedRecord(format!("book {slug}: {error}"))
}

/// [`ReadingRepository`] backed by the `books` and `book_texts` tables, and
/// the quotes they keep.
#[derive(Debug, Clone)]
pub struct PgReadingRepository {
    pool: PgPool,
}

impl PgReadingRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl ReadingRepository for PgReadingRepository {
    async fn replace_books(&self, books: &[Book]) -> Result<(), RepositoryError> {
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;
        sqlx::query("DELETE FROM books")
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;

        for (position, book) in (0_i16..).zip(books) {
            let id: Option<Uuid> = sqlx::query_scalar(
                "INSERT INTO books (slug, quote_id, finished, position) \
                 SELECT $1, quote_id, $3, $4 FROM quotes WHERE slug = $2 \
                 RETURNING book_id",
            )
            .bind(book.slug().as_str())
            .bind(book.passage().as_str())
            .bind(book.finished().and_then(|year| i16::try_from(year).ok()))
            .bind(position)
            .fetch_optional(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;
            // Dropping the transaction rolls it back.
            let id = id.ok_or_else(|| {
                RepositoryError::storage(MissingQuote(book.passage().to_string()))
            })?;

            for (language, text) in book.texts() {
                sqlx::query(
                    "INSERT INTO book_texts (book_id, language, title, author, note) \
                     VALUES ($1, $2, $3, $4, $5)",
                )
                .bind(id)
                .bind(language.code())
                .bind(text.title())
                .bind(text.author())
                .bind(text.note())
                .execute(&mut *transaction)
                .await
                .map_err(RepositoryError::storage)?;
            }
        }

        transaction.commit().await.map_err(RepositoryError::storage)
    }

    async fn books(&self) -> Result<Vec<(Book, Quote)>, RepositoryError> {
        let rows = sqlx::query_as::<_, BookRow>(
            "SELECT b.book_id, b.slug, q.slug AS passage, b.finished \
             FROM books b JOIN quotes q USING (quote_id) ORDER BY b.position, b.slug",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        let mut texts: HashMap<Uuid, Vec<BookTextRow>> = HashMap::new();

        for row in sqlx::query_as::<_, BookTextRow>(
            "SELECT book_id, language, title, author, note FROM book_texts",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        {
            texts.entry(row.book_id).or_default().push(row);
        }

        let quotes: HashMap<String, Quote> = quote_rows::quotes(
            sqlx::query_as::<_, TranslationRow>(
                "SELECT q.slug, q.original_language, t.language, t.text, t.author, t.work, \
                     t.date, t.translation_note \
                 FROM quotes q JOIN quote_translations t USING (quote_id) \
                 WHERE q.quote_id IN (SELECT quote_id FROM books) ORDER BY q.slug, t.language",
            )
            .fetch_all(&self.pool)
            .await
            .map_err(RepositoryError::storage)?,
        )?
        .into_iter()
        .map(|quote| (quote.slug().to_string(), quote))
        .collect();

        rows.into_iter()
            .map(|row| {
                let wrong = corrupted(&row.slug);
                let book_texts = texts
                    .remove(&row.book_id)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|text| {
                        let language: Language = text.language.parse().map_err(|_| {
                            RepositoryError::CorruptedRecord(format!(
                                "book {}: language {}",
                                row.slug, text.language
                            ))
                        })?;
                        let text = BookText::new(&text.title, &text.author, text.note.as_deref())
                            .map_err(&wrong)?;
                        Ok((language, text))
                    })
                    .collect::<Result<BTreeMap<_, _>, RepositoryError>>()?;
                let finished = row
                    .finished
                    .map(|year| u16::try_from(year).unwrap_or_default());
                let book = Book::new(
                    row.slug.parse().map_err(|_| {
                        RepositoryError::CorruptedRecord(format!("book slug {}", row.slug))
                    })?,
                    row.passage.parse().map_err(&wrong)?,
                    finished,
                    book_texts,
                )
                .map_err(&wrong)?;
                let quote = quotes.get(&row.passage).cloned().ok_or_else(|| {
                    RepositoryError::CorruptedRecord(format!("book {}: no passage", row.slug))
                })?;
                Ok((book, quote))
            })
            .collect()
    }
}
