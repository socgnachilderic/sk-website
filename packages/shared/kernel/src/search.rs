use std::future::Future;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::{Actor, RepositoryError, Visibility};

/// What a text is searched by: lowercase, without accents, with its spaces
/// and dashes folded into single spaces, so that `Ngaoundéré`, `ngaoundere`
/// and `NGAOUNDERE` meet, as do `Saint-Louis` and `saint louis`.
pub fn search_key(text: &str) -> String {
    let folded: String = text
        .nfd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .map(|c| {
            if c == '-' || c == '\'' || c == '’' {
                ' '
            } else {
                c
            }
        })
        .collect();
    folded.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Something findable, as an index keeps it: a context hands it over each
/// time the thing changes, and the index answers searches with its title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchDocument {
    /// The index it belongs to, named by its context (`recruiters`).
    pub index: &'static str,
    /// Its identifier in that context.
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    /// Every text it is found by, besides its title.
    pub terms: Vec<String>,
    /// Who may find it: a search never returns what its reader may not see.
    pub visibility: Visibility,
}

/// A search in one index, on behalf of a reader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchQuery {
    pub index: &'static str,
    /// What was typed.
    pub text: String,
    pub reader: Actor,
    pub limit: u16,
}

impl SearchQuery {
    /// The fewest letters worth searching for: below, every row matches.
    pub const SHORTEST: usize = 2;

    /// Whether the text is long enough to search.
    pub fn is_worth_running(&self) -> bool {
        search_key(&self.text).chars().count() >= Self::SHORTEST
    }
}

/// What a search found, best match first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
}

/// A search engine: PostgreSQL today, a dedicated engine (Meilisearch) once
/// the public site searches. Contexts depend on this port only.
pub trait SearchIndex: Send + Sync {
    /// Adds the documents, or replaces those with the same index and id.
    fn upsert(
        &self,
        documents: Vec<SearchDocument>,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn remove(
        &self,
        index: &'static str,
        id: &str,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Empties an index before it is built again from its context.
    fn clear(
        &self,
        index: &'static str,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Matches by the start of a word first, then anywhere, then by
    /// resemblance; only what `query.reader` may see.
    fn search(
        &self,
        query: SearchQuery,
    ) -> impl Future<Output = Result<Vec<SearchHit>, RepositoryError>> + Send;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accents_case_and_dashes_do_not_matter() {
        assert_eq!(search_key("Ngaoundéré"), "ngaoundere");
        assert_eq!(search_key("  Saint-Louis "), "saint louis");
        assert_eq!(search_key("L’Haÿ-les-Roses"), "l hay les roses");
        assert_eq!(search_key("Côte d'Ivoire"), "cote d ivoire");
    }

    #[test]
    fn a_letter_alone_is_not_searched() {
        let query = |text: &str| SearchQuery {
            index: "recruiters",
            text: text.to_owned(),
            reader: Actor::Visitor,
            limit: 8,
        };

        assert!(!query(" é ").is_worth_running());
        assert!(query("ad").is_worth_running());
    }
}
