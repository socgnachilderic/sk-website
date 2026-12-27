//! Formulas and figures drawn on the server from the source their document
//! keeps: LaTeX as `MathML`, Typst as SVG. A drawing depends on its source
//! alone, so the last ones are kept in memory.

use std::sync::{Arc, LazyLock};

use moka::sync::Cache;
use pulldown_latex::config::{DisplayMode, RenderConfig};
use pulldown_latex::{Parser, Storage, push_mathml};
use sk_document::{Block, Document, FigureCheck, FigureProblem, MOST_WEIGHT};

use super::pdf::FONTS;

/// The drawing of a source, or why it has none.
type Drawn = Result<Arc<str>, String>;

/// The family the figures' text is set in, the site's own.
const FAMILY: &str = "Albert Sans";

/// The formulas inside Typst figures need a font of their own.
const MATH_FONT: &[u8] = include_bytes!("../../pdf/fonts/new-cm-math-regular.otf");

/// What the kept drawings may weigh together.
const KEPT_BYTES: u64 = 32 * 1024 * 1024;

static FORMULAS: LazyLock<Cache<String, Drawn>> = LazyLock::new(kept);
static DRAWINGS: LazyLock<Cache<String, Drawn>> = LazyLock::new(kept);
/// The site's type, and the mathematics of New Computer Modern.
pub(super) static FONTS_WITH_MATH: LazyLock<Vec<&'static [u8]>> =
    LazyLock::new(|| FONTS.iter().copied().chain([MATH_FONT]).collect());

fn kept() -> Cache<String, Drawn> {
    Cache::builder()
        .max_capacity(KEPT_BYTES)
        .weigher(|source: &String, drawn: &Drawn| {
            let drawn = drawn.as_ref().map_or_else(String::len, |drawn| drawn.len());
            u32::try_from(source.len() + drawn).unwrap_or(u32::MAX)
        })
        .build()
}

/// A LaTeX formula as `MathML`.
///
/// # Errors
///
/// What is wrong with the source, as the parser says it.
pub(crate) fn formula(source: &str) -> Drawn {
    FORMULAS.get_with(source.to_owned(), || {
        let storage = Storage::new();

        // Rendering would write the errors in the formula: they come first.
        if let Some(error) = Parser::new(source, &storage).find_map(Result::err) {
            return Err(error.to_string());
        }

        let mut mathml = String::new();
        let config = RenderConfig {
            display_mode: DisplayMode::Block,
            ..RenderConfig::default()
        };
        push_mathml(&mut mathml, Parser::new(source, &storage), config)
            .map_err(|error| error.to_string())?;
        Ok(mathml.into())
    })
}

/// A Typst figure as SVG.
///
/// # Errors
///
/// What is wrong with the source, as Typst says it.
pub(crate) fn drawing(source: &str) -> Drawn {
    DRAWINGS.get_with(source.to_owned(), || {
        sk_pdf::draw(source, FAMILY, &FONTS_WITH_MATH)
            .map(Arc::from)
            .map_err(|error| error.to_string())
    })
}

/// [`FigureCheck`] by drawing every figure as readers would get it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SiteFigures;

impl FigureCheck for SiteFigures {
    fn check(&self, document: &Document) -> Result<(), FigureProblem> {
        for block in document.blocks() {
            match block {
                Block::Formula { source, .. } => {
                    formula(source).map_err(FigureProblem::Broken)?;
                }
                Block::Drawing { source, .. } => {
                    let weight = drawing(source).map_err(FigureProblem::Broken)?.len();

                    if weight > MOST_WEIGHT {
                        return Err(FigureProblem::TooHeavy { weight });
                    }
                }
                _ => {}
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn figure(source: &str) -> Document {
        Document::new(vec![Block::Drawing {
            source: source.to_owned(),
            alt: String::new(),
            caption: None,
        }])
        .expect("a document")
    }

    #[test]
    fn a_formula_reads_as_mathml() {
        let mathml = formula(r"\frac{a}{b} \leq \sqrt{x}").expect("drawn");

        assert!(mathml.starts_with("<math"), "{mathml}");
        assert!(mathml.contains("<mfrac>") && mathml.contains("display=\"block\""));
        assert!(formula(r"\frac{a}{").is_err());
        assert!(formula(r"\nothinglikeit").is_err());
    }

    #[test]
    fn a_formula_never_writes_markup_of_its_own() {
        let mathml = formula(r"\text{<script>alert(1)</script>}").expect("drawn");

        assert!(!mathml.contains("<script"), "{mathml}");
    }

    #[test]
    fn a_figure_is_checked_as_readers_would_get_it() {
        assert_eq!(
            SiteFigures.check(&figure("#box(stroke: 1pt, inset: 6pt)[API] $x^2$")),
            Ok(())
        );
        assert!(matches!(
            SiteFigures.check(&figure("#box(")),
            Err(FigureProblem::Broken(_))
        ));
        assert!(matches!(
            SiteFigures.check(&figure(
                "#for i in range(4000) { place(dx: i * 1pt, circle(radius: 3pt)) }"
            )),
            Err(FigureProblem::TooHeavy { weight }) if weight > MOST_WEIGHT
        ));
    }
}
