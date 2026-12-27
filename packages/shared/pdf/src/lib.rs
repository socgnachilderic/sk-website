//! Typesets a document into a PDF with Typst, and draws the figures written
//! in it as SVG ([`draw`]). The world a document compiles in holds only
//! what it is given: the template, the data it reads as `data.json`, its
//! images and its fonts. No file is read from disk, no package is fetched
//! and no system font is looked up, so a document always comes out the same.

mod figure;

use typst::diag::{FileError, FileResult, SourceDiagnostic};
use typst::foundations::{Bytes, Datetime, Duration};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};
use typst_layout::PagedDocument;

pub use figure::draw;

/// What a document is made from.
#[derive(Debug, Clone, Copy)]
pub struct Document<'a> {
    /// The Typst source of the template.
    pub template: &'a str,
    /// What the template reads with `json("data.json")`.
    pub data: &'a [u8],
    /// The images the template may show, each by its name at the root.
    pub images: &'a [(String, Vec<u8>)],
    /// Every font the template may use: TrueType or OpenType files.
    pub fonts: &'a [&'static [u8]],
}

/// Why a document could not be typeset.
#[derive(Debug, thiserror::Error)]
pub enum PdfError {
    #[error("the template does not compile: {0}")]
    Template(String),
    #[error("the document cannot be written as PDF: {0}")]
    Export(String),
    #[error("{0}")]
    Figure(String),
}

/// Typesets `document` into the bytes of a PDF file.
///
/// # Errors
///
/// [`PdfError::Template`] when the template fails on its data, and
/// [`PdfError::Export`] when the laid-out pages cannot be written.
pub fn typeset(document: Document<'_>) -> Result<Vec<u8>, PdfError> {
    let world = Sheet::new(document);
    let pages = typst::compile::<PagedDocument>(&world)
        .output
        .map_err(|errors| PdfError::Template(described(&errors)))?;
    typst_pdf::pdf(&pages, &typst_pdf::PdfOptions::default())
        .map_err(|errors| PdfError::Export(described(&errors)))
}

fn described(errors: &[SourceDiagnostic]) -> String {
    errors
        .iter()
        .map(|error| error.message.as_str())
        .collect::<Vec<_>>()
        .join("; ")
}

/// The world a document compiles in.
struct Sheet {
    library: LazyHash<Library>,
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
    main: Source,
    /// The data, then the images.
    files: Vec<(FileId, Bytes)>,
}

impl Sheet {
    fn new(document: Document<'_>) -> Self {
        let fonts = document
            .fonts
            .iter()
            .flat_map(|file| Font::iter(Bytes::new(*file)))
            .collect::<Vec<_>>();
        Self {
            library: LazyHash::new(Library::default()),
            book: LazyHash::new(FontBook::from_fonts(&fonts)),
            fonts,
            main: Source::new(
                file("main.typ").expect("a plain name is a valid path"),
                document.template.to_owned(),
            ),
            files: std::iter::once(("data.json", document.data))
                .chain(
                    document
                        .images
                        .iter()
                        .map(|(name, bytes)| (name.as_str(), bytes.as_slice())),
                )
                .filter_map(|(name, bytes)| Some((file(name)?, Bytes::new(bytes.to_vec()))))
                .collect(),
        }
    }
}

/// The identifier of a file at the root of the project, when its name is one.
fn file(name: &str) -> Option<FileId> {
    let path = VirtualPath::new(format!("/{name}")).ok()?;
    Some(RootedPath::new(VirtualRoot::Project, path).intern())
}

impl World for Sheet {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &self.book
    }

    fn main(&self) -> FileId {
        self.main.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main.id() {
            Ok(self.main.clone())
        } else {
            Err(FileError::NotSource)
        }
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        if let Some((_, bytes)) = self.files.iter().find(|(file, _)| *file == id) {
            Ok(bytes.clone())
        } else if id == self.main.id() {
            Ok(Bytes::from_string(self.main.clone()))
        } else {
            Err(FileError::AccessDenied)
        }
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.get(index).cloned()
    }

    fn today(&self, _offset: Option<Duration>) -> Option<Datetime> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_template_reads_its_data_and_comes_out_as_a_pdf() {
        let pdf = typeset(Document {
            template: "#let data = json(\"data.json\")\n#data.greeting",
            data: br#"{"greeting": "Bonjour"}"#,
            images: &[],
            fonts: &[],
        })
        .expect("a valid template typesets");
        assert!(pdf.starts_with(b"%PDF-"));
    }

    #[test]
    fn text_from_the_data_is_never_read_as_markup() {
        let pdf = typeset(Document {
            template: "#let data = json(\"data.json\")\n#data.text",
            data: br##"{"text": "#panic(\"read as code\")"}"##,
            images: &[],
            fonts: &[],
        });
        assert!(pdf.is_ok());
    }

    #[test]
    fn a_template_cannot_read_anything_else() {
        let error = typeset(Document {
            template: "#read(\"/etc/hostname\")",
            data: b"{}",
            images: &[],
            fonts: &[],
        })
        .expect_err("files outside the world are out of reach");
        assert!(matches!(error, PdfError::Template(_)));
    }
}
