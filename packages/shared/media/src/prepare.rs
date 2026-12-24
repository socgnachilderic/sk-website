//! An image sent by the owner, made fit for a page.

use std::io::Cursor;

use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::{CompressionType, FilterType as PngFilter, PngEncoder};
use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits};

use sha2::{Digest, Sha256};
use sk_document::{ImageFormat as Format, ImageName};
use sk_kernel::Slug;

/// An image ready to keep and serve.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebImage {
    pub name: ImageName,
    pub bytes: Vec<u8>,
    /// Its size in pixels, given to the page so the text does not jump
    /// when it arrives.
    pub width: u32,
    pub height: u32,
}

/// Why an image cannot be used.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ImageError {
    #[error("the image weighs more than {} MB", WebImage::MAX_BYTES / 1_000_000)]
    TooHeavy,

    #[error("the image is larger than {side} pixels a side", side = WebImage::MAX_SIDE)]
    TooLarge,

    #[error("only JPEG, PNG and WebP images are accepted")]
    UnknownFormat,

    #[error("the image cannot be read: {0}")]
    Unreadable(String),

    #[error("the image cannot be encoded: {0}")]
    Encoding(String),
}

impl WebImage {
    /// The heaviest file accepted: a photo straight from a phone.
    pub const MAX_BYTES: usize = 20_000_000;
    /// The widest image accepted, either way.
    pub const MAX_SIDE: u32 = 10_000;
    /// The widest image kept: twice the column of text, for sharp screens.
    pub const KEPT_WIDTH: u32 = 1_600;
    /// The tallest image kept (a long screenshot).
    pub const KEPT_HEIGHT: u32 = 3_200;
    const JPEG_QUALITY: u8 = 82;
    /// What decoding may take: the largest image accepted, in RGBA.
    const MAX_ALLOC: u64 = 512 * 1024 * 1024;

    /// Reads `bytes` (JPEG, PNG or WebP), turns the picture the way its
    /// camera says, scales it down to [`Self::KEPT_WIDTH`] ×
    /// [`Self::KEPT_HEIGHT`] at most and encodes it again: PNG for a
    /// picture with transparency, else the lighter of JPEG and PNG. Nothing
    /// of the file but its pixels and what it was called (`file_name`)
    /// survives: no place, no date, no camera.
    ///
    /// Decoding is heavy work: call it from a blocking thread.
    ///
    /// # Errors
    ///
    /// [`ImageError`] for a file too heavy or too large, of another format,
    /// or damaged.
    pub fn prepare(file_name: &str, bytes: &[u8]) -> Result<Self, ImageError> {
        if bytes.len() > Self::MAX_BYTES {
            return Err(ImageError::TooHeavy);
        }

        let mut picture = decode(bytes)?;

        if picture.width() > Self::KEPT_WIDTH || picture.height() > Self::KEPT_HEIGHT {
            picture = picture.resize(Self::KEPT_WIDTH, Self::KEPT_HEIGHT, FilterType::Lanczos3);
        }

        let (format, bytes) = encode(&picture)?;
        Ok(Self {
            name: name_of(file_name, &bytes, format),
            bytes,
            width: picture.width(),
            height: picture.height(),
        })
    }
}

/// The name of `bytes`, sent as `file_name`: the same picture sent twice under
/// the same name makes one file.
fn name_of(file_name: &str, bytes: &[u8], format: Format) -> ImageName {
    let called = file_name
        .rsplit_once('.')
        .map_or(file_name, |(called, _)| called);
    let slug = Slug::from_title(called).unwrap_or_else(|| "image".parse().expect("a valid slug"));
    let hash = Sha256::digest(bytes);
    let mut hex = String::with_capacity(ImageName::DIGITS);

    for byte in &hash[..ImageName::DIGITS / 2] {
        hex.push(char::from_digit(u32::from(byte >> 4), 16).unwrap_or('0'));
        hex.push(char::from_digit(u32::from(byte & 0xf), 16).unwrap_or('0'));
    }

    ImageName::new(&slug, &hex, format).expect("a hash in hexadecimal names an image")
}

fn decode(bytes: &[u8]) -> Result<DynamicImage, ImageError> {
    let unreadable = |error: &dyn std::fmt::Display| ImageError::Unreadable(error.to_string());
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|error| unreadable(&error))?;

    if !matches!(
        reader.format(),
        Some(ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::WebP)
    ) {
        return Err(ImageError::UnknownFormat);
    }

    let mut limits = Limits::default();
    limits.max_image_width = Some(WebImage::MAX_SIDE);
    limits.max_image_height = Some(WebImage::MAX_SIDE);
    limits.max_alloc = Some(WebImage::MAX_ALLOC);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(|error| match error {
        image::ImageError::Limits(_) => ImageError::TooLarge,
        error => unreadable(&error),
    })?;
    let orientation = decoder.orientation().map_err(|error| unreadable(&error))?;
    let mut picture = DynamicImage::from_decoder(decoder).map_err(|error| match error {
        image::ImageError::Limits(_) => ImageError::TooLarge,
        error => unreadable(&error),
    })?;
    picture.apply_orientation(orientation);
    Ok(picture)
}

/// The picture encoded for the page: PNG when it has transparency; else
/// the lighter of JPEG and PNG, which is JPEG for a photo and PNG for a
/// screenshot or a flat drawing, whose text JPEG would blur.
fn encode(picture: &DynamicImage) -> Result<(Format, Vec<u8>), ImageError> {
    if is_see_through(picture) {
        return Ok((
            Format::Png,
            png(&DynamicImage::ImageRgba8(picture.to_rgba8()))?,
        ));
    }

    let opaque = DynamicImage::ImageRgb8(picture.to_rgb8());
    let jpeg = jpeg(&opaque)?;
    let png = png(&opaque)?;
    Ok(if png.len() <= jpeg.len() {
        (Format::Png, png)
    } else {
        (Format::Jpeg, jpeg)
    })
}

fn png(picture: &DynamicImage) -> Result<Vec<u8>, ImageError> {
    let mut bytes = Vec::new();
    let encoder =
        PngEncoder::new_with_quality(&mut bytes, CompressionType::Best, PngFilter::Adaptive);
    picture
        .write_with_encoder(encoder)
        .map_err(|error| ImageError::Encoding(error.to_string()))?;
    Ok(bytes)
}

fn jpeg(picture: &DynamicImage) -> Result<Vec<u8>, ImageError> {
    let mut bytes = Vec::new();
    let encoder = JpegEncoder::new_with_quality(&mut bytes, WebImage::JPEG_QUALITY);
    picture
        .write_with_encoder(encoder)
        .map_err(|error| ImageError::Encoding(error.to_string()))?;
    Ok(bytes)
}

/// Whether some pixel lets the page show through.
fn is_see_through(picture: &DynamicImage) -> bool {
    picture.color().has_alpha()
        && picture
            .to_rgba8()
            .pixels()
            .any(|pixel| pixel.0[3] < u8::MAX)
}

#[cfg(test)]
mod tests {
    use image::{ImageEncoder, Rgb, RgbImage, Rgba, RgbaImage};

    use super::*;

    fn encoded(picture: &DynamicImage) -> Vec<u8> {
        let mut bytes = Vec::new();
        picture
            .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
            .expect("a PNG is written");
        bytes
    }

    fn read(bytes: &[u8]) -> DynamicImage {
        image::load_from_memory(bytes).expect("the prepared image reads back")
    }

    /// A picture with the grain of a photo, which PNG cannot pack.
    fn photo(width: u32, height: u32) -> DynamicImage {
        let mut seed = 7_u32;
        DynamicImage::ImageRgb8(RgbImage::from_fn(width, height, |_, _| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            let [a, b, c, _] = seed.to_le_bytes();
            Rgb([a, b, c])
        }))
    }

    #[test]
    fn a_photo_is_kept_as_jpeg_at_its_size() {
        let image = WebImage::prepare("photo.png", &encoded(&photo(64, 48)))
            .expect("the photo is accepted");
        assert_eq!(image.name.content_type(), "image/jpeg");
        assert_eq!((image.width, image.height), (64, 48));
        assert_eq!(read(&image.bytes).width(), 64);
    }

    #[test]
    fn a_flat_picture_is_kept_as_png_and_stays_sharp() {
        let flat = DynamicImage::ImageRgb8(RgbImage::from_pixel(40, 30, Rgb([200, 80, 20])));
        let image =
            WebImage::prepare("photo.png", &encoded(&flat)).expect("the picture is accepted");
        assert_eq!(image.name.content_type(), "image/png");
        assert_eq!(
            read(&image.bytes).to_rgb8().get_pixel(3, 3).0,
            [200, 80, 20]
        );
    }

    #[test]
    fn an_opaque_picture_with_an_alpha_channel_is_opaque_still() {
        let picture = DynamicImage::ImageRgba8(RgbaImage::from_fn(64, 48, |x, y| {
            let Rgb([r, g, b]) = *photo(64, 48).to_rgb8().get_pixel(x, y);
            Rgba([r, g, b, 255])
        }));
        let image =
            WebImage::prepare("photo.png", &encoded(&picture)).expect("the picture is accepted");
        assert_eq!(image.name.content_type(), "image/jpeg");
    }

    #[test]
    fn transparency_is_kept_as_png() {
        let mut picture = RgbaImage::from_pixel(8, 8, Rgba([1, 2, 3, 255]));
        picture.put_pixel(0, 0, Rgba([0, 0, 0, 0]));
        let image = WebImage::prepare("photo.png", &encoded(&DynamicImage::ImageRgba8(picture)))
            .expect("the picture is accepted");
        assert_eq!(image.name.content_type(), "image/png");
        assert_eq!(read(&image.bytes).to_rgba8().get_pixel(0, 0).0[3], 0);
    }

    #[test]
    fn a_large_picture_is_brought_down_keeping_its_shape() {
        let wide = DynamicImage::ImageRgb8(RgbImage::new(3_200, 1_000));
        let image =
            WebImage::prepare("photo.png", &encoded(&wide)).expect("the picture is accepted");
        assert_eq!((image.width, image.height), (1_600, 500));
        assert_eq!(read(&image.bytes).width(), 1_600);
    }

    #[test]
    fn the_same_picture_gets_the_same_name() {
        let bytes = encoded(&photo(10, 10));
        assert_eq!(
            WebImage::prepare("photo.png", &bytes)
                .expect("accepted")
                .name,
            WebImage::prepare("photo.png", &bytes)
                .expect("accepted")
                .name
        );
    }

    #[test]
    fn an_image_is_named_after_its_file() {
        let bytes = encoded(&photo(10, 10));
        let name = |file| {
            let image = WebImage::prepare(file, &bytes).expect("accepted");
            image.name.as_str().to_owned()
        };
        assert!(name("L'été à Douala.v2.JPG").starts_with("l-ete-a-douala-v2-"));
        assert!(name("schéma").starts_with("schema-"));
        assert!(name("../../etc.png").starts_with("etc-"));
        assert!(name("图片.png").starts_with("image-"));
        assert!(name("").starts_with("image-"));
    }

    #[test]
    fn a_picture_too_large_is_refused() {
        let mut bytes = Vec::new();
        // Only the header matters: the size is refused before the pixels.
        let encoder = PngEncoder::new(&mut bytes);
        let width = WebImage::MAX_SIDE + 1;
        let row = vec![0_u8; width as usize];
        encoder
            .write_image(&row, width, 1, image::ExtendedColorType::L8)
            .expect("a PNG is written");
        assert_eq!(
            WebImage::prepare("photo.png", &bytes),
            Err(ImageError::TooLarge)
        );
    }

    #[test]
    fn other_files_are_refused() {
        assert_eq!(
            WebImage::prepare("photo.png", b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>"),
            Err(ImageError::UnknownFormat)
        );
        assert!(matches!(
            WebImage::prepare("photo.png", b"\x89PNG\r\n\x1a\n broken"),
            Err(ImageError::Unreadable(_))
        ));
        assert_eq!(
            WebImage::prepare("photo.png", &vec![0; WebImage::MAX_BYTES + 1]),
            Err(ImageError::TooHeavy)
        );
    }
}
