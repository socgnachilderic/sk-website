use serde::{Deserialize, Serialize};

use crate::i18n::{Locale, td_string};
use crate::shared::i18n::Moment;

/// Where the files of the projects are sent and read; the server checks who
/// asks, each time.
pub(crate) const FILES_PATH: &str = "/client-files";
/// The heaviest file, as `client_domain::SentFile` takes it.
pub(crate) const HEAVIEST_FILE: u32 = 25 * 1024 * 1024;
/// What a file is sent as: a type another site's form cannot send.
pub(crate) const SENT_AS: &str = "application/octet-stream";
/// What the file chooser offers.
pub(crate) const TAKEN: &str =
    ".pdf,.docx,.xlsx,.pptx,.odt,.ods,.odp,.png,.jpg,.jpeg,.webp,.txt,.md,.csv,.zip";

/// A document of a project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct DocumentView {
    pub(crate) id: String,
    pub(crate) name: String,
    /// The latest first.
    pub(crate) versions: Vec<VersionView>,
}

/// A document as it was handed over once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct VersionView {
    /// The first one is 1.
    pub(crate) number: usize,
    pub(crate) at: Moment,
    /// The client's name; `None` for the owner.
    pub(crate) client: Option<String>,
    /// `pdf`, `docx`…
    pub(crate) format: String,
    /// In bytes.
    pub(crate) size: usize,
}

impl VersionView {
    /// « PDF · 1,2 Mo ».
    pub(crate) fn weighed(&self, locale: Locale) -> String {
        format!(
            "{} · {}",
            self.format.to_uppercase(),
            weight(self.size, locale)
        )
    }
}

/// A size as people read it, to the tenth of a megabyte.
fn weight(bytes: usize, locale: Locale) -> String {
    let tenths = (bytes * 10).div_ceil(1_000_000);

    if bytes < 1_000_000 {
        let thousands = bytes.div_ceil(1000);
        return td_string!(locale, documents.kilobytes, size = thousands).to_string();
    }

    let mark = match locale {
        Locale::fr => ',',
        Locale::en => '.',
    };

    let size = format!("{}{mark}{}", tenths / 10, tenths % 10);
    td_string!(locale, documents.megabytes, size = size).to_string()
}

/// Why a file was not kept, from the status the server answered.
pub(crate) fn told_refusal(status: u16, locale: Locale) -> &'static str {
    match status {
        413 => td_string!(locale, documents.too_heavy),
        415 => td_string!(locale, documents.not_taken),
        409 => td_string!(locale, documents.too_many),
        403 | 404 => td_string!(locale, documents.refused),
        _ => td_string!(locale, documents.failed),
    }
}

#[cfg(feature = "ssr")]
impl From<client_application::DocumentDto> for DocumentView {
    fn from(document: client_application::DocumentDto) -> Self {
        let mut versions: Vec<_> = document
            .versions
            .into_iter()
            .zip(1..)
            .map(|(version, number)| VersionView {
                number,
                at: version.at.into(),
                client: version.client,
                format: version.format.to_owned(),
                size: version.size,
            })
            .collect();
        versions.reverse();
        Self {
            id: document.id,
            name: document.name,
            versions,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_size_is_read_at_a_glance() {
        assert_eq!(weight(1, Locale::en), "1 KB");
        assert_eq!(weight(840_000, Locale::fr), "840\u{a0}Ko");
        assert_eq!(weight(1_210_000, Locale::fr), "1,3\u{a0}Mo");
        assert_eq!(weight(20_000_000, Locale::en), "20.0 MB");
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn the_page_offers_what_the_projects_take() {
        for format in client_domain::FileFormat::ALL {
            assert!(TAKEN.contains(&format!(".{}", format.extension())));
        }

        assert_eq!(
            usize::try_from(HEAVIEST_FILE).ok(),
            Some(client_domain::SentFile::HEAVIEST)
        );
    }
}
