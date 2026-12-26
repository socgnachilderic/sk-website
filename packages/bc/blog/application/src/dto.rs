use blog_domain::{Document, Form, Language, Slug, Topic};
use chrono::{DateTime, Utc};
use sk_kernel::Place;
use uuid::Uuid;

/// A topic, named in the reader's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopicDto {
    pub slug: Slug,
    pub name: String,
}

impl TopicDto {
    pub(crate) fn of(topic: &Topic, language: Language) -> Self {
        Self {
            slug: topic.slug().clone(),
            name: topic.name(language).to_owned(),
        }
    }
}

/// A topic to filter on, and how many articles it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopicFacet {
    pub topic: TopicDto,
    pub count: usize,
}

/// An article as a card of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleCard {
    pub id: Uuid,
    pub form: Form,
    /// The language it is shown in: the reader's when the article is told
    /// in it, the other one otherwise.
    pub language: Language,
    pub slug: Slug,
    pub title: String,
    pub summary: String,
    /// When it was first published; `None` for a draft, which only the
    /// owner receives.
    pub published: Option<DateTime<Utc>>,
    pub topics: Vec<TopicDto>,
    pub featured: bool,
    /// Every language the reader may read it in, its own included, with its
    /// address there.
    pub addresses: Vec<(Language, Slug)>,
}

/// The articles a reader may see, and the topics they are filed under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleList {
    pub articles: Vec<ArticleCard>,
    /// The topics holding at least one of the reader's articles, before the
    /// topic filter, in the owner's order.
    pub topics: Vec<TopicFacet>,
}

/// A whole article in one language.
#[derive(Debug, Clone, PartialEq)]
pub struct ArticleDto {
    pub id: Uuid,
    pub form: Form,
    pub language: Language,
    pub slug: Slug,
    pub title: String,
    pub summary: String,
    pub body: Document,
    /// When readers first got it; `None` for a draft.
    pub published: Option<DateTime<Utc>>,
    /// When it was last published again, if later than the first time.
    pub revised: Option<DateTime<Utc>>,
    pub topics: Vec<TopicDto>,
    /// Where the reader finds it in the other languages it is told in.
    pub translations: Vec<(Language, Slug)>,
    /// The owner reads the draft: never published, or changed since.
    pub draft: bool,
}

/// What a reader finds at an article's address.
#[derive(Debug, Clone, PartialEq)]
pub enum ArticleLookup {
    Found(Box<ArticleDto>),
    /// The address names the article in another language, and it is not
    /// told in the reader's: where to read it instead.
    Elsewhere {
        language: Language,
        slug: Slug,
        title: String,
    },
    Missing,
}

/// Where one language of an article stands, in the owner's list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineVersion {
    pub language: Language,
    /// The draft's title.
    pub title: String,
    pub published: Option<DateTime<Utc>>,
    /// The draft differs from what readers get, or was never published.
    pub changed: bool,
}

/// An article in the owner's list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleLine {
    pub id: Uuid,
    pub form: Form,
    pub versions: Vec<LineVersion>,
    pub topics: Vec<Slug>,
    pub featured: bool,
    pub written: DateTime<Utc>,
    /// Whether it is in use, archived or in the trash.
    pub place: Place,
    /// When the trash deletes it, while it is there.
    pub deleted_at: Option<DateTime<Utc>>,
}

/// One language of an article, as the editor opens it.
#[derive(Debug, Clone, PartialEq)]
pub struct EditableVersion {
    pub language: Language,
    pub slug: Slug,
    pub title: String,
    pub summary: String,
    pub body: Document,
    pub published: Option<DateTime<Utc>>,
    pub changed: bool,
    pub written: DateTime<Utc>,
}

/// An article as the editor opens it.
#[derive(Debug, Clone, PartialEq)]
pub struct EditableArticle {
    pub id: Uuid,
    pub form: Form,
    pub versions: Vec<EditableVersion>,
    pub topics: Vec<Slug>,
    pub featured: bool,
    /// Whether it is in use, archived or in the trash, where it is left
    /// alone.
    pub place: Place,
}

/// A topic as the owner manages it: its names, and how many articles are
/// filed under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnerTopic {
    pub slug: Slug,
    pub names: Vec<(Language, String)>,
    pub articles: usize,
}

impl OwnerTopic {
    pub fn name(&self, language: Language) -> &str {
        self.names
            .iter()
            .find(|(named, _)| *named == language)
            .map_or_else(|| self.slug.as_str(), |(_, name)| name.as_str())
    }
}
