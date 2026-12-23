//! The YAML file listing quotes and the journey steps they illustrate (see
//! `content-example/quotes.yaml`).

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::Context;
use serde::Deserialize;
use site_application::commands::ImportQuotes;
use site_domain::{JourneyStep, Quote, QuoteSlug, QuoteTranslation};
use sk_kernel::Language;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct QuotesFile {
    #[serde(default)]
    quotes: Vec<QuoteEntry>,
    /// Step slug → quote slug.
    journey: Option<BTreeMap<String, String>>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct QuoteEntry {
    slug: String,
    original_language: String,
    /// Language code → text.
    texts: BTreeMap<String, TextEntry>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TextEntry {
    text: String,
    author: String,
    work: Option<String>,
    date: Option<String>,
    translation_note: Option<String>,
}

impl QuotesFile {
    pub(crate) fn read(path: &Path) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read {}", path.display()))?;
        serde_norway::from_str(&content)
            .with_context(|| format!("{} is not a valid quotes file", path.display()))
    }

    /// Validates every entry and turns the file into the import command.
    pub(crate) fn into_command(self) -> anyhow::Result<ImportQuotes> {
        let quotes = self
            .quotes
            .into_iter()
            .map(QuoteEntry::into_quote)
            .collect::<anyhow::Result<Vec<_>>>()?;
        let journey = self
            .journey
            .map(|steps| {
                steps
                    .into_iter()
                    .map(|(step, slug)| {
                        let step = step.parse::<JourneyStep>()?;
                        let slug = slug.parse::<QuoteSlug>()?;
                        Ok((step, slug))
                    })
                    .collect::<anyhow::Result<Vec<_>>>()
            })
            .transpose()
            .context("invalid journey")?;

        Ok(ImportQuotes { quotes, journey })
    }
}

impl QuoteEntry {
    fn into_quote(self) -> anyhow::Result<Quote> {
        let context = || format!("invalid quote `{}`", self.slug);
        let translations = self
            .texts
            .iter()
            .map(|(language, text)| {
                let language = language.parse::<Language>()?;
                let translation = QuoteTranslation::new(
                    &text.text,
                    &text.author,
                    text.work.as_deref(),
                    text.date.as_deref(),
                    text.translation_note.as_deref(),
                )?;
                Ok((language, translation))
            })
            .collect::<anyhow::Result<Vec<_>>>()
            .with_context(context)?;

        Quote::new(
            self.slug.parse().with_context(context)?,
            self.original_language.parse().with_context(context)?,
            translations,
        )
        .with_context(context)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> ImportQuotes {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content-example/quotes.yaml");
        QuotesFile::read(&path)
            .expect("example file parses")
            .into_command()
            .expect("example file is valid")
    }

    #[test]
    fn the_example_file_gives_every_step_a_quote_in_both_languages() {
        let command = example();

        let steps: Vec<JourneyStep> = command
            .journey
            .expect("the example sets the journey")
            .into_iter()
            .map(|(step, _)| step)
            .collect();
        let mut expected = JourneyStep::ALL.to_vec();
        expected.sort();
        let mut sorted = steps.clone();
        sorted.sort();
        assert_eq!(sorted, expected);

        for quote in &command.quotes {
            for language in Language::ALL {
                assert!(
                    quote.translation(language).is_some(),
                    "{} has no {language} text",
                    quote.slug()
                );
            }
        }
    }

    #[test]
    fn reports_the_quote_at_fault() {
        let file: QuotesFile = serde_norway::from_str(
            "quotes:\n  - slug: gall\n    original_language: en\n    texts:\n      fr:\n        text: Un système\n        author: John Gall\n",
        )
        .expect("valid YAML");

        let error = file.into_command().expect_err("a French text needs a note");

        assert_eq!(error.to_string(), "invalid quote `gall`");
    }
}
