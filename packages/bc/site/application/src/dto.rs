use serde::{Deserialize, Serialize};
use site_domain::{Book, JourneyStep, NotablePost, QuoteTranslation};
use sk_kernel::Language;

/// The quote of a journey step, in the language asked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JourneyQuoteDto {
    /// The step's slug: `interface`, `api`, `domain`, `data`, `return`,
    /// `long-loop` or `response`.
    pub step: String,
    pub text: String,
    pub author: String,
    pub work: Option<String>,
    /// A year or a passage.
    pub date: Option<String>,
    /// Present when the text is a translation: who translated it, or from
    /// which language.
    pub translation_note: Option<String>,
}

impl JourneyQuoteDto {
    pub(crate) fn new(step: JourneyStep, translation: &QuoteTranslation) -> Self {
        Self {
            step: step.slug().to_owned(),
            text: translation.text().to_owned(),
            author: translation.author().to_owned(),
            work: translation.work().map(str::to_owned),
            date: translation.date().map(str::to_owned),
            translation_note: translation.translation_note().map(str::to_owned),
        }
    }
}

/// The passage kept from a book, in the language asked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PassageDto {
    pub text: String,
    pub work: Option<String>,
    pub date: Option<String>,
    pub translation_note: Option<String>,
}

/// A book of the reading notebook, in the language asked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookDto {
    pub slug: String,
    pub title: String,
    pub author: String,
    pub finished: Option<u16>,
    pub note: Option<String>,
    pub passage: PassageDto,
}

impl BookDto {
    pub(crate) fn new(book: &Book, language: Language, passage: &QuoteTranslation) -> Self {
        let text = book.text(language);
        Self {
            slug: book.slug().to_string(),
            title: text.title().to_owned(),
            author: text.author().to_owned(),
            finished: book.finished(),
            note: text.note().map(str::to_owned),
            passage: PassageDto {
                text: passage.text().to_owned(),
                work: passage.work().map(str::to_owned),
                date: passage.date().map(str::to_owned),
                translation_note: passage.translation_note().map(str::to_owned),
            },
        }
    }
}

/// A publication put forward on the home page, in the language asked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostDto {
    pub slug: String,
    /// `linkedin`, `github`, `x`, `mastodon`, `youtube` or `blog`.
    pub network: String,
    pub url: String,
    /// `YYYY-MM`.
    pub published: String,
    pub title: String,
    pub excerpt: String,
}

impl PostDto {
    pub(crate) fn new(post: &NotablePost, language: Language) -> Self {
        let text = post.text(language);
        Self {
            slug: post.slug().to_string(),
            network: post.network().code().to_owned(),
            url: post.url().to_owned(),
            published: post.published().to_string(),
            title: text.title().to_owned(),
            excerpt: text.excerpt().to_owned(),
        }
    }
}
