//! A figure or a diagram written in Typst, drawn as an SVG that sits in a
//! page: as large as its content, on no background, its black ink taking the
//! colour of the text around it, so it follows the theme.

use typst::WorldExt;
use typst::diag::SourceDiagnostic;
use typst::layout::Abs;
use typst_layout::PagedDocument;
use typst_svg::SvgOptions;

use crate::{Document, PdfError, Sheet};

/// What comes before the owner's source, on lines of its own.
const SETTING: &str = "\
#set page(width: auto, height: auto, margin: 6pt, fill: none)
#set text(size: 11pt)
";

/// Typst's results kept from the last figures: enough to draw one again
/// while it is being written, without holding every figure ever drawn.
const KEPT_DRAWINGS: usize = 5;

/// Draws `source` with `fonts`, the first of them setting its text.
///
/// # Errors
///
/// [`PdfError::Figure`] with what Typst says and the line it is about when
/// the source does not compile, or when it holds a link that runs code.
pub fn draw(source: &str, family: &str, fonts: &[&'static [u8]]) -> Result<String, PdfError> {
    let template = format!("{SETTING}#set text(font: \"{family}\")\n{source}");
    let world = Sheet::new(Document {
        template: &template,
        data: b"{}",
        images: &[],
        fonts,
    });
    let pages = typst::compile::<PagedDocument>(&world).output;
    comemo::evict(KEPT_DRAWINGS);
    let pages = pages.map_err(|errors| {
        PdfError::Figure(
            errors
                .iter()
                .map(|error| told(&world, error))
                .collect::<Vec<_>>()
                .join("; "),
        )
    })?;
    let svg = typst_svg::svg_merged(&pages, &SvgOptions::default(), Abs::pt(8.0));

    // Text is drawn as shapes: these words can only come from a link.
    if svg.contains("javascript:") {
        return Err(PdfError::Figure("a link may not run code".to_owned()));
    }

    Ok(svg
        .replace("\"#000000\"", "\"currentColor\"")
        .replace("\"#000\"", "\"currentColor\""))
}

/// What Typst says, and the line of the owner's source it is about.
fn told(world: &Sheet, error: &SourceDiagnostic) -> String {
    let before = SETTING.lines().count() + 1;
    let line = world.range(error.span).and_then(|range| {
        let line = world.main.text()[..range.start].matches('\n').count() + 1;
        line.checked_sub(before).filter(|line| *line > 0)
    });
    line.map_or_else(
        || error.message.to_string(),
        |line| format!("{line}: {}", error.message),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAMILY: &str = "Any";

    #[test]
    fn a_figure_takes_the_colour_of_the_text_around_it() {
        let svg = draw("#rect(width: 20pt, height: 10pt)", FAMILY, &[]).expect("drawn");

        assert!(svg.starts_with("<svg"), "{svg}");
        assert!(svg.contains("currentColor"), "{svg}");
        assert!(!svg.contains("#000"), "{svg}");
    }

    #[test]
    fn a_mistake_is_told_with_its_line() {
        let error = draw("#let a = 1\n#nothing-like-it", FAMILY, &[]).expect_err("refused");

        assert!(
            error.to_string().starts_with("2: unknown variable"),
            "{error}"
        );
    }

    #[test]
    fn a_figure_reads_no_file_and_runs_nothing() {
        for source in [
            "#read(\"/etc/hostname\")",
            "#link(\"javascript:alert(1)\")[#rect()]",
        ] {
            assert!(draw(source, FAMILY, &[]).is_err(), "{source}");
        }
    }
}
