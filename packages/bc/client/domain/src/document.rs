//! What the client and the owner hand each other about a project:
//! specifications, mock-ups, minutes. A document handed over again keeps its
//! earlier versions.

use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::error::line;
use crate::{Author, ProjectId, ValidationError};

/// Names a document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DocumentId(Uuid);

impl DocumentId {
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl fmt::Display for DocumentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for DocumentId {
    type Err = uuid::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value.parse().map(Self)
    }
}

/// The files a project takes: what people read, nothing that runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileFormat {
    Pdf,
    Docx,
    Xlsx,
    Pptx,
    Odt,
    Ods,
    Odp,
    Png,
    Jpeg,
    Webp,
    Text,
    Markdown,
    Csv,
    Zip,
}

impl FileFormat {
    pub const ALL: [Self; 14] = [
        Self::Pdf,
        Self::Docx,
        Self::Xlsx,
        Self::Pptx,
        Self::Odt,
        Self::Ods,
        Self::Odp,
        Self::Png,
        Self::Jpeg,
        Self::Webp,
        Self::Text,
        Self::Markdown,
        Self::Csv,
        Self::Zip,
    ];

    /// How its files end.
    pub fn extension(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Docx => "docx",
            Self::Xlsx => "xlsx",
            Self::Pptx => "pptx",
            Self::Odt => "odt",
            Self::Ods => "ods",
            Self::Odp => "odp",
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::Webp => "webp",
            Self::Text => "txt",
            Self::Markdown => "md",
            Self::Csv => "csv",
            Self::Zip => "zip",
        }
    }

    pub fn media_type(self) -> &'static str {
        match self {
            Self::Pdf => "application/pdf",
            Self::Docx => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            Self::Xlsx => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            Self::Pptx => {
                "application/vnd.openxmlformats-officedocument.presentationml.presentation"
            }
            Self::Odt => "application/vnd.oasis.opendocument.text",
            Self::Ods => "application/vnd.oasis.opendocument.spreadsheet",
            Self::Odp => "application/vnd.oasis.opendocument.presentation",
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Webp => "image/webp",
            Self::Text => "text/plain; charset=utf-8",
            Self::Markdown => "text/markdown; charset=utf-8",
            Self::Csv => "text/csv; charset=utf-8",
            Self::Zip => "application/zip",
        }
    }

    pub fn named(extension: &str) -> Option<Self> {
        let extension = extension.to_ascii_lowercase();

        if extension == "jpeg" {
            return Some(Self::Jpeg);
        }

        Self::ALL
            .into_iter()
            .find(|format| format.extension() == extension)
    }

    /// Whether `bytes` begin as such a file does: a name proves nothing.
    fn fits(self, bytes: &[u8]) -> bool {
        match self {
            Self::Pdf => bytes.starts_with(b"%PDF-"),
            Self::Png => bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
            Self::Jpeg => bytes.starts_with(b"\xff\xd8\xff"),
            Self::Webp => bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP"),
            Self::Text | Self::Markdown | Self::Csv => {
                !bytes.contains(&0) && std::str::from_utf8(bytes).is_ok()
            }
            // Office files are archives too.
            Self::Docx
            | Self::Xlsx
            | Self::Pptx
            | Self::Odt
            | Self::Ods
            | Self::Odp
            | Self::Zip => bytes.starts_with(b"PK\x03\x04"),
        }
    }
}

/// A file as it was sent, once checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SentFile {
    /// Its name, without what it ends with.
    pub title: String,
    pub format: FileFormat,
    pub bytes: Vec<u8>,
}

impl SentFile {
    pub const HEAVIEST: usize = 25 * 1024 * 1024;

    /// # Errors
    ///
    /// [`ValidationError`] when it is empty or too heavy, of a kind the
    /// projects do not take, or not what its name says.
    pub fn check(name: &str, bytes: Vec<u8>) -> Result<Self, ValidationError> {
        // Some browsers send a whole path.
        let name = name.rsplit(['/', '\\']).next().unwrap_or(name);
        let (title, extension) = name.rsplit_once('.').ok_or(ValidationError::FileRefused)?;
        let format = FileFormat::named(extension).ok_or(ValidationError::FileRefused)?;

        if bytes.len() > Self::HEAVIEST {
            return Err(ValidationError::FileTooHeavy);
        }

        if bytes.is_empty() || !format.fits(&bytes) {
            return Err(ValidationError::FileRefused);
        }

        let title: String = title
            .chars()
            .map(|letter| if letter.is_control() { ' ' } else { letter })
            .take(Document::LONGEST_NAME)
            .collect();
        Ok(Self {
            title: line("document", &title, Document::LONGEST_NAME)?,
            format,
            bytes,
        })
    }
}

/// A document as it was handed over once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    /// Names its file in the store.
    pub file: Uuid,
    pub at: DateTime<Utc>,
    pub by: Author,
    pub format: FileFormat,
    /// In bytes.
    pub size: usize,
}

/// A document of a project, with all its versions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    id: DocumentId,
    project: ProjectId,
    name: String,
    /// The oldest first; never empty.
    versions: Vec<Version>,
}

impl Document {
    pub const LONGEST_NAME: usize = 160;
    /// How many files a project holds, every version counted.
    pub const MOST_FILES: usize = 500;

    /// Hands over a document for the first time.
    pub fn first(project: ProjectId, file: &SentFile, by: Author, now: DateTime<Utc>) -> Self {
        Self {
            id: DocumentId::generate(),
            project,
            name: file.title.clone(),
            versions: vec![version(file, by, now)],
        }
    }

    /// A document as stored.
    ///
    /// # Errors
    ///
    /// [`ValidationError`] when its name is blank or too long, or when it
    /// was never handed over.
    pub fn restore(
        id: DocumentId,
        project: ProjectId,
        name: &str,
        versions: Vec<Version>,
    ) -> Result<Self, ValidationError> {
        if versions.is_empty() {
            return Err(ValidationError::Empty { field: "versions" });
        }

        Ok(Self {
            id,
            project,
            name: line("document", name, Self::LONGEST_NAME)?,
            versions,
        })
    }

    /// Hands it over again: the earlier versions stay.
    pub fn renew(&mut self, file: &SentFile, by: Author, now: DateTime<Utc>) {
        self.versions.push(version(file, by, now));
    }

    /// Whether a file sent as `title` is this document, handed over again.
    pub fn is_called(&self, title: &str) -> bool {
        self.name.to_lowercase() == title.to_lowercase()
    }

    pub fn id(&self) -> DocumentId {
        self.id
    }

    pub fn project(&self) -> ProjectId {
        self.project
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn versions(&self) -> &[Version] {
        &self.versions
    }

    /// The version people count as `number`: the first one is 1.
    pub fn version(&self, number: usize) -> Option<&Version> {
        self.versions.get(number.checked_sub(1)?)
    }

    /// Where the file of a version lies in the store.
    pub fn key(&self, version: &Version) -> String {
        format!(
            "clients/{}/{}/{}.{}",
            self.project,
            self.id,
            version.file,
            version.format.extension()
        )
    }
}

fn version(file: &SentFile, by: Author, now: DateTime<Utc>) -> Version {
    Version {
        file: Uuid::new_v4(),
        at: now,
        by,
        format: file.format,
        size: file.bytes.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PDF: &[u8] = b"%PDF-1.7 a specification";

    #[test]
    fn a_file_must_be_what_its_name_says() {
        let file = SentFile::check("C:\\docs\\Cahier des charges.PDF", PDF.to_vec());
        let file = file.expect("a document");
        assert_eq!(file.title, "Cahier des charges");
        assert_eq!(file.format, FileFormat::Pdf);

        for (name, bytes) in [
            ("run.exe", b"MZ".to_vec()),
            ("page.html", b"<script>".to_vec()),
            ("drawing.svg", b"<svg/>".to_vec()),
            ("no-extension", PDF.to_vec()),
            ("photo.png", PDF.to_vec()),
            ("notes.txt", vec![b'a', 0, b'b']),
            ("empty.txt", Vec::new()),
        ] {
            assert_eq!(
                SentFile::check(name, bytes),
                Err(ValidationError::FileRefused),
                "{name}"
            );
        }

        assert!(SentFile::check(".pdf", PDF.to_vec()).is_err());
        assert_eq!(
            SentFile::check("big.txt", vec![b'a'; SentFile::HEAVIEST + 1]),
            Err(ValidationError::FileTooHeavy)
        );
    }

    #[test]
    fn a_document_handed_over_again_keeps_its_versions() {
        let now = Utc::now();
        let file = SentFile::check("Mock-up.pdf", PDF.to_vec()).expect("a document");
        let mut document = Document::first(ProjectId::generate(), &file, Author::Owner, now);
        document.renew(&file, Author::Owner, now);

        assert!(document.is_called("mock-UP") && !document.is_called("Mock"));
        let keys: Vec<_> = [1, 2]
            .into_iter()
            .filter_map(|number| document.version(number))
            .map(|version| document.key(version))
            .collect();
        assert_eq!(keys.len(), 2);
        assert_ne!(keys[0], keys[1]);
        assert_eq!(document.version(0), None);
        assert_eq!(document.version(3), None);
    }

    #[test]
    fn every_format_is_found_by_its_extension() {
        for format in FileFormat::ALL {
            assert_eq!(FileFormat::named(format.extension()), Some(format));
        }

        assert_eq!(FileFormat::named("JPEG"), Some(FileFormat::Jpeg));
    }
}
