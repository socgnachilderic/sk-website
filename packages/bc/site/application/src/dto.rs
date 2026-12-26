use serde::{Deserialize, Serialize};
use site_domain::{
    Book, CopyLine, JourneyStep, NotablePost, PageName, PageText, Quote, QuoteTranslation, SitePage,
};
use sk_document::Document;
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

/// A quote in one language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuoteTextDto {
    pub language: Language,
    pub text: String,
    pub author: String,
    pub work: Option<String>,
    pub date: Option<String>,
    pub translation_note: Option<String>,
}

/// A quote of the library as the owner manages it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnerQuoteDto {
    pub slug: String,
    /// An ISO 639 code, often of a language the site is not published in.
    pub original_language: String,
    pub texts: Vec<QuoteTextDto>,
    /// The slugs of the journey steps it illustrates.
    pub steps: Vec<String>,
    /// The slugs of the books that keep it.
    pub books: Vec<String>,
}

impl OwnerQuoteDto {
    pub(crate) fn new(
        quote: &Quote,
        journey: &[(JourneyStep, Quote)],
        books: &[(Book, Quote)],
    ) -> Self {
        Self {
            slug: quote.slug().to_string(),
            original_language: quote.original_language().as_str().to_owned(),
            texts: quote
                .translations()
                .map(|(language, text)| QuoteTextDto {
                    language,
                    text: text.text().to_owned(),
                    author: text.author().to_owned(),
                    work: text.work().map(str::to_owned),
                    date: text.date().map(str::to_owned),
                    translation_note: text.translation_note().map(str::to_owned),
                })
                .collect(),
            steps: journey
                .iter()
                .filter(|(_, carried)| carried.slug() == quote.slug())
                .map(|(step, _)| step.slug().to_owned())
                .collect(),
            books: books
                .iter()
                .filter(|(book, _)| book.passage() == quote.slug())
                .map(|(book, _)| book.slug().to_string())
                .collect(),
        }
    }
}

/// A book in one language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookTextDto {
    pub language: Language,
    pub title: String,
    pub author: String,
    pub note: Option<String>,
}

/// A book of the notebook as the owner manages it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnerBookDto {
    pub slug: String,
    /// The slug of the quote kept from it.
    pub passage: String,
    pub finished: Option<u16>,
    pub texts: Vec<BookTextDto>,
}

impl OwnerBookDto {
    pub(crate) fn new(book: &Book) -> Self {
        Self {
            slug: book.slug().to_string(),
            passage: book.passage().to_string(),
            finished: book.finished(),
            texts: book
                .texts()
                .iter()
                .map(|(language, text)| BookTextDto {
                    language: *language,
                    title: text.title().to_owned(),
                    author: text.author().to_owned(),
                    note: text.note().map(str::to_owned),
                })
                .collect(),
        }
    }
}

/// A publication in one language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostTextDto {
    pub language: Language,
    pub title: String,
    pub excerpt: String,
}

/// A publication as the owner manages it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnerPostDto {
    pub slug: String,
    pub network: String,
    pub url: String,
    /// `YYYY-MM`.
    pub published: String,
    pub texts: Vec<PostTextDto>,
}

impl OwnerPostDto {
    pub(crate) fn new(post: &NotablePost) -> Self {
        Self {
            slug: post.slug().to_string(),
            network: post.network().code().to_owned(),
            url: post.url().to_owned(),
            published: post.published().to_string(),
            texts: post
                .texts()
                .iter()
                .map(|(language, text)| PostTextDto {
                    language: *language,
                    title: text.title().to_owned(),
                    excerpt: text.excerpt().to_owned(),
                })
                .collect(),
        }
    }
}

/// A line of the site's copy the owner rewrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyLineDto {
    pub spot: String,
    pub language: Language,
    pub text: String,
}

impl CopyLineDto {
    pub(crate) fn new(line: &CopyLine) -> Self {
        Self {
            spot: line.spot().to_string(),
            language: line.language(),
            text: line.text().to_owned(),
        }
    }
}

/// A page told as a document, in one language.
#[derive(Debug, Clone, PartialEq)]
pub struct PageDto {
    pub title: String,
    pub lede: Option<String>,
    pub body: Document,
}

impl PageDto {
    pub(crate) fn new(text: &PageText) -> Self {
        Self {
            title: text.title().to_owned(),
            lede: text.lede().map(str::to_owned),
            body: text.body().clone(),
        }
    }
}

/// A page as the owner manages it: what is written of it so far.
#[derive(Debug, Clone, PartialEq)]
pub struct OwnerPageDto {
    pub name: PageName,
    pub published: bool,
    pub texts: Vec<(Language, PageDto)>,
}

impl OwnerPageDto {
    pub(crate) fn new(page: &SitePage) -> Self {
        Self {
            name: page.name(),
            published: page.is_published(),
            texts: page
                .texts()
                .iter()
                .map(|(language, text)| (*language, PageDto::new(text)))
                .collect(),
        }
    }
}
