//! Source code coloured on the server: the page receives spans with classes
//! (`hl-keyword`, `hl-string`…), which the style sheet colours after the
//! theme, light or dark. A language syntect does not know stays plain.

use std::sync::LazyLock;

use syntect::html::{ClassStyle, ClassedHTMLGenerator};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

/// The syntaxes syntect ships with, loaded once.
static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(SyntaxSet::load_defaults_newlines);

/// The classes are prefixed, so they never meet the site's own.
const STYLE: ClassStyle = ClassStyle::SpacedPrefixed { prefix: "hl-" };

/// The source as HTML, coloured when `language` is known (`rust`, `sql`,
/// `yaml`…), escaped otherwise.
pub(crate) fn highlight(language: Option<&str>, source: &str) -> String {
    let syntax = language.and_then(|language| {
        SYNTAXES
            .find_syntax_by_token(language)
            .or_else(|| SYNTAXES.find_syntax_by_name(language))
    });

    let Some(syntax) = syntax else {
        return escape(source);
    };

    let mut generator = ClassedHTMLGenerator::new_with_class_style(syntax, &SYNTAXES, STYLE);

    for line in LinesWithEndings::from(source) {
        if generator
            .parse_html_for_line_which_includes_newline(line)
            .is_err()
        {
            return escape(source);
        }
    }

    generator.finalize()
}

fn escape(source: &str) -> String {
    let mut escaped = String::with_capacity(source.len());

    for c in source.chars() {
        match c {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            c => escaped.push(c),
        }
    }

    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_a_known_language() {
        let html = highlight(Some("rust"), "fn main() { let x = \"<b>\"; }\n");

        assert!(html.contains("hl-"), "{html}");
        assert!(html.contains("&lt;b&gt;"), "{html}");
        assert!(!html.contains("<b>"), "{html}");
    }

    #[test]
    fn leaves_an_unknown_language_plain_and_escaped() {
        assert_eq!(
            highlight(Some("nolang"), "a < b && c"),
            "a &lt; b &amp;&amp; c"
        );
        assert_eq!(highlight(None, "<script>"), "&lt;script&gt;");
    }
}
