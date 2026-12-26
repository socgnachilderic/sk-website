use std::collections::BTreeMap;
use std::sync::Arc;

use site_domain::{
    Book, BookText, JourneyStep, OriginalLanguage, Quote, QuoteRepository, QuoteSlug,
    QuoteTranslation, ReadingRepository,
};
use sk_kernel::{Actor, AuditNote, Audited, CommandHandler, Grant, Language, Slug, Subject};

use super::order::{Towards, free_slug, shift};
use crate::SiteError;

/// How many words of a quote name it, after its author.
const NAMING_WORDS: usize = 5;

/// Writes a quote of the library: a new one without `slug`, else the one at
/// `slug`. Answers its slug, which never changes afterwards.
#[derive(Debug, Clone)]
pub struct SaveQuote {
    pub actor: Actor,
    pub slug: Option<QuoteSlug>,
    pub original_language: OriginalLanguage,
    pub translations: Vec<(Language, QuoteTranslation)>,
}

impl SaveQuote {
    /// The author, then the first words: what the slug and the journal say.
    fn named(&self) -> String {
        self.translations
            .first()
            .map(|(_, translation)| {
                let words: Vec<&str> = translation
                    .text()
                    .split_whitespace()
                    .take(NAMING_WORDS)
                    .collect();
                format!("{} {}", translation.author(), words.join(" "))
            })
            .unwrap_or_default()
    }
}

impl Audited<QuoteSlug> for SaveQuote {
    fn audit(&self) -> AuditNote {
        let id = self.slug.as_ref().map_or("", QuoteSlug::as_str);

        let action = if self.slug.is_some() {
            "written"
        } else {
            "created"
        };

        AuditNote::new(&self.actor, action, Subject::new("quote", id)).labelled(self.named())
    }

    fn complete(note: &mut AuditNote, slug: &QuoteSlug) {
        note.subject.id = slug.to_string();
    }
}

/// Removes a quote no book keeps; the steps it illustrated lose it.
#[derive(Debug, Clone)]
pub struct RemoveQuote {
    pub actor: Actor,
    pub slug: QuoteSlug,
}

impl Audited<()> for RemoveQuote {
    fn audit(&self) -> AuditNote {
        AuditNote::new(&self.actor, "removed", Subject::new("quote", &self.slug))
            .labelled(self.slug.to_string())
    }
}

/// Gives a step of the home page's journey its quote, or none.
#[derive(Debug, Clone)]
pub struct IllustrateStep {
    pub actor: Actor,
    pub step: JourneyStep,
    pub quote: Option<QuoteSlug>,
}

impl Audited<()> for IllustrateStep {
    fn audit(&self) -> AuditNote {
        let quote = self.quote.as_ref().map_or("—", QuoteSlug::as_str);
        AuditNote::new(
            &self.actor,
            "illustrated",
            Subject::new("journey_step", &self.step),
        )
        .labelled(format!("{}: {quote}", self.step))
    }
}

/// Writes a book of the reading notebook: a new one, put first, without
/// `slug`, else the one at `slug`. Answers its slug, which its address on
/// the page keeps.
#[derive(Debug, Clone)]
pub struct SaveBook {
    pub actor: Actor,
    pub slug: Option<Slug>,
    pub passage: QuoteSlug,
    pub finished: Option<u16>,
    pub texts: BTreeMap<Language, BookText>,
}

impl SaveBook {
    fn title(&self) -> &str {
        self.texts.values().next().map_or("", BookText::title)
    }
}

impl Audited<Slug> for SaveBook {
    fn audit(&self) -> AuditNote {
        let id = self.slug.as_ref().map_or("", Slug::as_str);

        let action = if self.slug.is_some() {
            "written"
        } else {
            "created"
        };

        AuditNote::new(&self.actor, action, Subject::new("book", id)).labelled(self.title())
    }

    fn complete(note: &mut AuditNote, slug: &Slug) {
        note.subject.id = slug.to_string();
    }
}

/// Removes a book; its quote stays in the library.
#[derive(Debug, Clone)]
pub struct RemoveBook {
    pub actor: Actor,
    pub slug: Slug,
}

impl Audited<()> for RemoveBook {
    fn audit(&self) -> AuditNote {
        AuditNote::new(&self.actor, "removed", Subject::new("book", &self.slug))
            .labelled(self.slug.to_string())
    }
}

/// Moves a book by one place in the notebook.
#[derive(Debug, Clone)]
pub struct MoveBook {
    pub actor: Actor,
    pub slug: Slug,
    pub towards: Towards,
}

impl Audited<()> for MoveBook {
    fn audit(&self) -> AuditNote {
        AuditNote::new(&self.actor, "moved", Subject::new("book", &self.slug))
            .labelled(self.slug.to_string())
    }
}

/// The owner's hand on the library of quotes and on the books that keep
/// them.
#[derive(Debug)]
pub struct LibraryCommandHandler<Q, R> {
    quotes: Arc<Q>,
    reading: Arc<R>,
}

impl<Q, R> LibraryCommandHandler<Q, R> {
    pub fn new(quotes: Arc<Q>, reading: Arc<R>) -> Self {
        Self { quotes, reading }
    }
}

impl<Q: QuoteRepository, R: ReadingRepository> LibraryCommandHandler<Q, R> {
    async fn books(&self) -> Result<Vec<Book>, SiteError> {
        Ok(self
            .reading
            .books()
            .await?
            .into_iter()
            .map(|(book, _)| book)
            .collect())
    }

    async fn check_quote(&self, slug: &QuoteSlug) -> Result<(), SiteError> {
        match self.quotes.find(slug).await? {
            Some(_) => Ok(()),
            None => Err(SiteError::Unknown(slug.to_string())),
        }
    }
}

impl<Q: QuoteRepository, R: ReadingRepository> CommandHandler<SaveQuote>
    for LibraryCommandHandler<Q, R>
{
    type Output = QuoteSlug;
    type Error = SiteError;

    async fn handle(&self, command: SaveQuote) -> Result<QuoteSlug, SiteError> {
        command.actor.require(Grant::Owner)?;

        let slug = if let Some(slug) = &command.slug {
            self.check_quote(slug).await?;
            slug.clone()
        } else {
            let known = self.quotes.all().await?;
            free_slug(&command.named(), |slug| {
                known
                    .iter()
                    .any(|quote| quote.slug().as_str() == slug.as_str())
            })?
            .as_str()
            .parse()?
        };

        let quote = Quote::new(
            slug.clone(),
            command.original_language,
            command.translations,
        )?;
        self.quotes.save(&quote).await?;
        Ok(slug)
    }
}

impl<Q: QuoteRepository, R: ReadingRepository> CommandHandler<RemoveQuote>
    for LibraryCommandHandler<Q, R>
{
    type Output = ();
    type Error = SiteError;

    async fn handle(&self, command: RemoveQuote) -> Result<(), SiteError> {
        command.actor.require(Grant::Owner)?;
        self.check_quote(&command.slug).await?;

        if let Some(book) = self
            .books()
            .await?
            .iter()
            .find(|book| *book.passage() == command.slug)
        {
            return Err(SiteError::QuoteInUse {
                book: book.text(Language::French).title().to_owned(),
            });
        }

        self.quotes.delete(&command.slug).await?;
        Ok(())
    }
}

impl<Q: QuoteRepository, R: ReadingRepository> CommandHandler<IllustrateStep>
    for LibraryCommandHandler<Q, R>
{
    type Output = ();
    type Error = SiteError;

    async fn handle(&self, command: IllustrateStep) -> Result<(), SiteError> {
        command.actor.require(Grant::Owner)?;

        if let Some(quote) = &command.quote {
            self.check_quote(quote).await?;
        }

        let mut journey: BTreeMap<JourneyStep, QuoteSlug> = self
            .quotes
            .journey()
            .await?
            .into_iter()
            .map(|(step, quote)| (step, quote.slug().clone()))
            .collect();

        match command.quote {
            Some(quote) => journey.insert(command.step, quote),
            None => journey.remove(&command.step),
        };

        let journey: Vec<_> = journey.into_iter().collect();
        self.quotes.set_journey(&journey).await?;
        Ok(())
    }
}

impl<Q: QuoteRepository, R: ReadingRepository> CommandHandler<SaveBook>
    for LibraryCommandHandler<Q, R>
{
    type Output = Slug;
    type Error = SiteError;

    async fn handle(&self, command: SaveBook) -> Result<Slug, SiteError> {
        command.actor.require(Grant::Owner)?;
        self.check_quote(&command.passage).await?;
        let mut books = self.books().await?;
        let title = command.title().to_owned();

        let place = match &command.slug {
            Some(slug) => Some(
                books
                    .iter()
                    .position(|book| book.slug() == slug)
                    .ok_or_else(|| SiteError::Unknown(slug.to_string()))?,
            ),
            None => None,
        };

        let slug = match command.slug {
            Some(slug) => slug,
            None => free_slug(&title, |slug| books.iter().any(|book| book.slug() == slug))?,
        };

        let book = Book::new(
            slug.clone(),
            command.passage,
            command.finished,
            command.texts,
        )?;

        match place {
            Some(place) => books[place] = book,
            None => books.insert(0, book),
        }

        self.reading.replace_books(&books).await?;
        Ok(slug)
    }
}

impl<Q: QuoteRepository, R: ReadingRepository> CommandHandler<RemoveBook>
    for LibraryCommandHandler<Q, R>
{
    type Output = ();
    type Error = SiteError;

    async fn handle(&self, command: RemoveBook) -> Result<(), SiteError> {
        command.actor.require(Grant::Owner)?;
        let mut books = self.books().await?;
        let before = books.len();
        books.retain(|book| *book.slug() != command.slug);

        if books.len() == before {
            return Err(SiteError::Unknown(command.slug.to_string()));
        }

        self.reading.replace_books(&books).await?;
        Ok(())
    }
}

impl<Q: QuoteRepository, R: ReadingRepository> CommandHandler<MoveBook>
    for LibraryCommandHandler<Q, R>
{
    type Output = ();
    type Error = SiteError;

    async fn handle(&self, command: MoveBook) -> Result<(), SiteError> {
        command.actor.require(Grant::Owner)?;
        let mut books = self.books().await?;
        shift(&mut books, &command.slug, Book::slug, command.towards)?;
        self.reading.replace_books(&books).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{InMemoryQuoteRepository, InMemoryReading, book, owner, quote, slug};

    type Library = LibraryCommandHandler<InMemoryQuoteRepository, InMemoryReading>;

    struct Shelves {
        quotes: Arc<InMemoryQuoteRepository>,
        reading: Arc<InMemoryReading>,
        library: Library,
    }

    async fn shelves() -> Shelves {
        let quotes = Arc::new(InMemoryQuoteRepository::default());
        quotes.save(&quote("delphi")).await.expect("saved");
        quotes.save(&quote("gall")).await.expect("saved");
        let reading = Arc::new(InMemoryReading::default());
        reading
            .replace_books(&[book("maxims", "delphi"), book("systems", "delphi")])
            .await
            .expect("saved");
        Shelves {
            library: LibraryCommandHandler::new(quotes.clone(), reading.clone()),
            quotes,
            reading,
        }
    }

    fn new_quote(actor: Actor, slug: Option<QuoteSlug>) -> SaveQuote {
        SaveQuote {
            actor,
            slug,
            original_language: "fr".parse().expect("a code"),
            translations: vec![(
                Language::French,
                QuoteTranslation::new("La perfection est atteinte.", "Exupéry", None, None, None)
                    .expect("a text"),
            )],
        }
    }

    #[tokio::test]
    async fn a_new_quote_is_named_after_its_author_and_words() {
        let Shelves {
            library, quotes, ..
        } = shelves().await;

        let first = library
            .handle(new_quote(owner(), None))
            .await
            .expect("saved");
        let second = library
            .handle(new_quote(owner(), None))
            .await
            .expect("saved");
        library
            .handle(new_quote(owner(), Some(slug("gall"))))
            .await
            .expect("rewritten");

        assert_eq!(first.as_str(), "exupery-la-perfection-est-atteinte");
        assert_eq!(second.as_str(), "exupery-la-perfection-est-atteinte-2");
        assert_eq!(quotes.quote_count(), 4);
        assert!(
            library
                .handle(new_quote(owner(), Some(slug("nowhere"))))
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn nobody_but_the_owner_touches_the_library() {
        let Shelves { library, .. } = shelves().await;
        let visitor = library.handle(new_quote(Actor::Visitor, None)).await;
        let step = library
            .handle(IllustrateStep {
                actor: Actor::Visitor,
                step: JourneyStep::Api,
                quote: None,
            })
            .await;

        assert!(matches!(visitor, Err(SiteError::Denied(_))));
        assert!(matches!(step, Err(SiteError::Denied(_))));
    }

    #[tokio::test]
    async fn a_step_takes_a_quote_then_gives_it_back() {
        let Shelves {
            library, quotes, ..
        } = shelves().await;
        let illustrate = |step, quote: Option<&str>| IllustrateStep {
            actor: owner(),
            step,
            quote: quote.map(slug),
        };

        for step in [JourneyStep::Api, JourneyStep::Data] {
            library
                .handle(illustrate(step, Some("gall")))
                .await
                .expect("illustrated");
        }

        library
            .handle(illustrate(JourneyStep::Api, None))
            .await
            .expect("cleared");

        assert_eq!(
            quotes.journey_slugs(),
            [(JourneyStep::Data, "gall".to_owned())]
        );
        assert!(
            library
                .handle(illustrate(JourneyStep::Api, Some("nowhere")))
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn a_quote_a_book_keeps_is_not_removed() {
        let Shelves {
            library, quotes, ..
        } = shelves().await;
        let remove = |name: &str| RemoveQuote {
            actor: owner(),
            slug: slug(name),
        };

        let kept = library.handle(remove("delphi")).await;
        library.handle(remove("gall")).await.expect("removed");

        assert!(matches!(kept, Err(SiteError::QuoteInUse { .. })));
        assert_eq!(quotes.quote_count(), 1);
    }

    #[tokio::test]
    async fn books_are_added_first_moved_and_removed() {
        let Shelves {
            library, reading, ..
        } = shelves().await;
        let written = book("any", "gall");
        let added = library
            .handle(SaveBook {
                actor: owner(),
                slug: None,
                passage: slug("gall"),
                finished: Some(2024),
                texts: written.texts().clone(),
            })
            .await
            .expect("added");
        assert_eq!(added.as_str(), "know-thyself");
        assert_eq!(reading.slugs(), ["know-thyself", "maxims", "systems"]);

        library
            .handle(MoveBook {
                actor: owner(),
                slug: added.clone(),
                towards: Towards::End,
            })
            .await
            .expect("moved");
        library
            .handle(RemoveBook {
                actor: owner(),
                slug: "systems".parse().expect("a slug"),
            })
            .await
            .expect("removed");

        assert_eq!(reading.slugs(), ["maxims", "know-thyself"]);
    }
}
