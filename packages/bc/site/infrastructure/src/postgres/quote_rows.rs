use site_domain::{JourneyStep, Quote, QuoteTranslation, ValidationError};
use sk_kernel::{Language, RepositoryError};

/// A quote's text in one language, joined with the quote it belongs to.
#[derive(Debug, sqlx::FromRow)]
pub(super) struct TranslationRow {
    slug: String,
    original_language: String,
    language: String,
    text: String,
    author: String,
    work: Option<String>,
    date: Option<String>,
    translation_note: Option<String>,
}

/// A translation of the quote carried by a journey step.
#[derive(Debug, sqlx::FromRow)]
pub(super) struct JourneyRow {
    step: String,
    #[sqlx(flatten)]
    translation: TranslationRow,
}

fn corrupted(slug: &str) -> impl Fn(ValidationError) -> RepositoryError + '_ {
    move |error| RepositoryError::CorruptedRecord(format!("quote {slug}: {error}"))
}

/// Rebuilds the quotes from their translations, which must come grouped by
/// quote.
pub(super) fn quotes(rows: Vec<TranslationRow>) -> Result<Vec<Quote>, RepositoryError> {
    let mut quotes = Vec::new();
    let mut rows = rows.into_iter().peekable();

    while let Some(first) = rows.next() {
        let slug = first.slug.clone();
        let original_language = first.original_language.clone();
        let mut translations = vec![first];

        while let Some(next) = rows.next_if(|row| row.slug == slug) {
            translations.push(next);
        }

        quotes.push(quote(&slug, &original_language, translations)?);
    }

    Ok(quotes)
}

fn quote(
    slug: &str,
    original_language: &str,
    rows: Vec<TranslationRow>,
) -> Result<Quote, RepositoryError> {
    let translations = rows
        .into_iter()
        .map(|row| {
            let language = row.language.parse::<Language>().map_err(|error| {
                RepositoryError::CorruptedRecord(format!("quote {slug}: {error}"))
            })?;
            let translation = QuoteTranslation::new(
                &row.text,
                &row.author,
                row.work.as_deref(),
                row.date.as_deref(),
                row.translation_note.as_deref(),
            )
            .map_err(corrupted(slug))?;
            Ok((language, translation))
        })
        .collect::<Result<Vec<_>, RepositoryError>>()?;

    Quote::new(
        slug.parse().map_err(corrupted(slug))?,
        original_language.parse().map_err(corrupted(slug))?,
        translations,
    )
    .map_err(corrupted(slug))
}

/// Rebuilds the journey from its rows, which must come grouped by step, and
/// puts the steps in journey order.
pub(super) fn journey(rows: Vec<JourneyRow>) -> Result<Vec<(JourneyStep, Quote)>, RepositoryError> {
    let mut journey = Vec::new();
    let mut rows = rows.into_iter().peekable();

    while let Some(first) = rows.next() {
        let step = first.step.clone();
        let mut translations = vec![first.translation];

        while let Some(next) = rows.next_if(|row| row.step == step) {
            translations.push(next.translation);
        }

        let parsed = step.parse::<JourneyStep>().map_err(|error| {
            RepositoryError::CorruptedRecord(format!("journey step {step}: {error}"))
        })?;

        for quote in quotes(translations)? {
            journey.push((parsed, quote));
        }
    }

    journey.sort_by_key(|(step, _)| *step);
    Ok(journey)
}
