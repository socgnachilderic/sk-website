//! The name of an image a document shows, and the content it belongs to.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use sk_kernel::Slug;

/// An image's name, as the media store gives it: what its file was called,
/// the start of the hash of its bytes in lowercase hexadecimal, then its
/// format, as in `hexagonal-architecture-51c9aa3bb77d.jpg`. Thanks to the
/// hash, a name never points at other bytes, so it can be cached for good,
/// and nobody guesses the image of a draft. No other name is read, so a
/// document cannot reach another file.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ImageName(String);

/// A name that is not an image's.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` does not name an image")]
pub struct InvalidImageName(pub String);

/// The kind of content an image belongs to. Images are kept and served in a
/// folder per kind, so that whoever opens the store knows what they are for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContentKind {
    Articles,
    Workshops,
    Projects,
    /// The pages the owner tells: about, services.
    Pages,
}

/// A folder that is no kind of content's.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is no kind of content")]
pub struct UnknownContentKind(pub String);

impl ContentKind {
    pub const ALL: [Self; 4] = [Self::Articles, Self::Workshops, Self::Projects, Self::Pages];

    /// The name of its folder.
    pub fn folder(self) -> &'static str {
        match self {
            Self::Articles => "articles",
            Self::Workshops => "workshops",
            Self::Projects => "projects",
            Self::Pages => "pages",
        }
    }
}

impl FromStr for ContentKind {
    type Err = UnknownContentKind;

    fn from_str(folder: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.folder() == folder)
            .ok_or_else(|| UnknownContentKind(folder.to_owned()))
    }
}

/// What an image is kept as: JPEG for a photo, PNG for a screenshot, a
/// flat drawing or anything with transparency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    Jpeg,
    Png,
}

impl ImageFormat {
    const ALL: [Self; 2] = [Self::Jpeg, Self::Png];

    pub fn extension(self) -> &'static str {
        match self {
            Self::Jpeg => "jpg",
            Self::Png => "png",
        }
    }

    pub fn content_type(self) -> &'static str {
        match self {
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
        }
    }
}

impl ImageName {
    /// Hexadecimal digits of the hash kept in a name: 48 bits.
    pub const DIGITS: usize = 12;

    /// The name of an image of `format` called `slug`, whose hash starts
    /// with `hash`.
    ///
    /// # Errors
    ///
    /// [`InvalidImageName`] unless `hash` is [`Self::DIGITS`] lowercase
    /// hexadecimal digits.
    pub fn new(slug: &Slug, hash: &str, format: ImageFormat) -> Result<Self, InvalidImageName> {
        format!("{slug}-{hash}.{}", format.extension()).parse()
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn format(&self) -> ImageFormat {
        // A name is checked lowercase when made or read.
        match self.0.rsplit_once('.') {
            Some((_, "png")) => ImageFormat::Png,
            _ => ImageFormat::Jpeg,
        }
    }

    /// What the image is, for the `Content-Type` it is served with.
    pub fn content_type(&self) -> &'static str {
        self.format().content_type()
    }

    /// The address it is served at on the site, for a content of `kind`.
    pub fn path(&self, kind: ContentKind) -> String {
        format!("/media/{}/{}", kind.folder(), self.0)
    }
}

impl FromStr for ImageName {
    type Err = InvalidImageName;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        let parts = name
            .split_once('.')
            .and_then(|(stem, extension)| Some((stem.rsplit_once('-')?, extension)));
        let valid = parts.is_some_and(|((slug, hash), extension)| {
            slug.parse::<Slug>().is_ok()
                && hash.len() == Self::DIGITS
                && hash
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                && ImageFormat::ALL
                    .iter()
                    .any(|format| format.extension() == extension)
        });

        if valid {
            Ok(Self(name.to_owned()))
        } else {
            Err(InvalidImageName(name.to_owned()))
        }
    }
}

impl TryFrom<String> for ImageName {
    type Error = InvalidImageName;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        name.parse()
    }
}

impl From<ImageName> for String {
    fn from(name: ImageName) -> Self {
        name.0
    }
}

impl fmt::Display for ImageName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HASH: &str = "0123456789ab";

    fn slug() -> Slug {
        "l-ete-2026".parse().expect("a valid slug")
    }

    #[test]
    fn a_kind_of_content_reads_from_its_folder() {
        for kind in ContentKind::ALL {
            assert_eq!(kind.folder().parse(), Ok(kind));
        }

        assert!("backups".parse::<ContentKind>().is_err());
    }

    #[test]
    fn a_name_is_a_slug_a_hash_and_a_format() {
        let name = ImageName::new(&slug(), HASH, ImageFormat::Png).expect("a valid hash");
        assert_eq!(name.as_str(), format!("l-ete-2026-{HASH}.png"));
        assert_eq!(name.content_type(), "image/png");
        assert_eq!(
            name.path(ContentKind::Articles),
            format!("/media/articles/l-ete-2026-{HASH}.png")
        );
        assert_eq!(name.as_str().parse(), Ok(name));
        let photo = ImageName::new(&slug(), HASH, ImageFormat::Jpeg).expect("a valid hash");
        assert_eq!(photo.content_type(), "image/jpeg");
    }

    #[test]
    fn anything_else_is_refused() {
        for name in [
            "",
            "photo.jpg",
            "../../secret-0123456789ab.jpg",
            "0123456789ab.jpg",
            "-0123456789ab.jpg",
            "Photo-0123456789ab.jpg",
            "photo-0123456789ab.svg",
            "photo-0123456789AB.jpg",
            "photo-0123456789ab",
            "photo-0123456789a.jpg",
            "photo-0123456789ab.jpg.png",
        ] {
            assert!(name.parse::<ImageName>().is_err(), "{name}");
        }
    }

    #[test]
    fn a_stored_name_is_checked_when_read() {
        let read = |json: &str| serde_json::from_str::<ImageName>(json);
        assert!(read(&format!("\"photo-{HASH}.jpg\"")).is_ok());
        assert!(read("\"../etc/passwd\"").is_err());
    }
}
