use serde::{Deserialize, Serialize};

use crate::i18n::Locale;

/// The same thing told in each language of the site, as a form holds it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Bilingual<T> {
    pub(crate) french: T,
    pub(crate) english: T,
}

impl<T> Bilingual<T> {
    pub(crate) fn get(&self, locale: Locale) -> &T {
        match locale {
            Locale::fr => &self.french,
            Locale::en => &self.english,
        }
    }

    pub(crate) fn get_mut(&mut self, locale: Locale) -> &mut T {
        match locale {
            Locale::fr => &mut self.french,
            Locale::en => &mut self.english,
        }
    }

    /// The first language whose text is not `complete`.
    pub(crate) fn missing(&self, complete: impl Fn(&T) -> bool) -> Option<Locale> {
        Locale::ALL
            .into_iter()
            .find(|locale| !complete(self.get(*locale)))
    }
}

#[cfg(feature = "ssr")]
impl<T: Default> Bilingual<T> {
    /// From the texts a context gives; a language it lacks is blank.
    pub(crate) fn of(texts: impl IntoIterator<Item = (sk_kernel::Language, T)>) -> Self {
        let mut told = Self::default();

        for (language, text) in texts {
            *told.get_mut(language.into()) = text;
        }

        told
    }

    /// Each language's text as a context takes it.
    pub(crate) fn each<U, E, C: FromIterator<(sk_kernel::Language, U)>>(
        &self,
        convert: impl Fn(&T) -> Result<U, E>,
    ) -> Result<C, E> {
        Locale::ALL
            .into_iter()
            .map(|locale| Ok((locale.into(), convert(self.get(locale))?)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_names_the_first_language_left_blank() {
        let mut title = Bilingual::<String>::default();
        let written = |text: &String| !text.is_empty();
        assert_eq!(title.missing(written), Some(Locale::fr));
        "Titre".clone_into(title.get_mut(Locale::fr));
        assert_eq!(title.missing(written), Some(Locale::en));
        "Title".clone_into(title.get_mut(Locale::en));
        assert_eq!(title.missing(written), None);
    }
}
