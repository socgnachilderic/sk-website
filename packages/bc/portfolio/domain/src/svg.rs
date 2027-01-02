use sk_document::Mask;

use crate::ValidationError;

/// An SVG drawing written by the owner, put as is in the page so that it
/// follows the theme's colours. It must be a lone `<svg>` that runs nothing:
/// no script, no event attribute, no foreign content, no outside reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Svg(String);

impl Svg {
    /// What makes a drawing able to run code or load something.
    const FORBIDDEN: [(&'static str, &'static str); 7] = [
        ("<script", "it holds a script"),
        ("<foreignobject", "it embeds foreign content"),
        ("<iframe", "it embeds a frame"),
        ("javascript:", "it holds a javascript: link"),
        ("<!entity", "it declares entities"),
        ("href=\"http", "it references an outside resource"),
        ("href='http", "it references an outside resource"),
    ];

    /// # Errors
    ///
    /// [`ValidationError::UnsafeSvg`] when the text is not a lone `<svg>`
    /// element or could run or load something.
    pub fn parse(source: &str) -> Result<Self, ValidationError> {
        let source = source.trim();
        let body = source
            .strip_prefix("<?xml")
            .and_then(|rest| rest.split_once("?>"))
            .map_or(source, |(_, rest)| rest.trim_start());

        if !body.starts_with("<svg") || !body.ends_with("</svg>") {
            return Err(ValidationError::UnsafeSvg {
                reason: "it is not a lone <svg> element",
            });
        }

        let lower = body.to_lowercase();

        for (pattern, reason) in Self::FORBIDDEN {
            if lower.contains(pattern) {
                return Err(ValidationError::UnsafeSvg { reason });
            }
        }

        if has_event_attribute(&lower) {
            return Err(ValidationError::UnsafeSvg {
                reason: "it holds an event attribute (on…=)",
            });
        }

        Ok(Self(body.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The drawing without the words `mask` hides: in what it writes, and in
    /// what it says to those who cannot see it.
    #[must_use]
    pub(crate) fn without(&self, mask: &Mask) -> Self {
        let mut shown = String::with_capacity(self.0.len());

        for part in self.0.split_inclusive('>') {
            let (words, tag) = part.split_at(part.find('<').unwrap_or(part.len()));
            shown.push_str(&mask.text(words));

            match tag.split_once("aria-label=\"") {
                Some((before, rest)) => {
                    let (label, after) = rest.split_once('"').unwrap_or((rest, ""));
                    shown.push_str(before);
                    shown.push_str("aria-label=\"");
                    shown.push_str(&mask.text(label));
                    shown.push('"');
                    shown.push_str(after);
                }
                None => shown.push_str(tag),
            }
        }

        Self(shown)
    }
}

/// Whether an attribute named `on…` appears: ` onload=`, `\tonclick =`.
fn has_event_attribute(lower: &str) -> bool {
    lower.match_indices("on").any(|(at, _)| {
        let before = lower[..at].chars().next_back();
        let name: String = lower[at..]
            .chars()
            .take_while(char::is_ascii_alphabetic)
            .collect();
        let after = lower[at + name.len()..].trim_start();
        before.is_some_and(char::is_whitespace) && name.len() > 2 && after.starts_with('=')
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_words_leave_the_drawing_and_its_lines_alone() {
        let drawn = Svg::parse(
            r#"<svg viewBox="0 0 4 4" aria-label="Acme's plan"><path d="M0 0h4"/><text class="acme">Acme</text></svg>"#,
        )
        .expect("a drawing");

        assert_eq!(
            drawn.without(&Mask::new(["Acme"])).as_str(),
            r#"<svg viewBox="0 0 4 4" aria-label="•••'s plan"><path d="M0 0h4"/><text class="acme">•••</text></svg>"#
        );
    }

    #[test]
    fn keeps_a_plain_drawing() {
        let source = r#"<?xml version="1.0"?>
<svg viewBox="0 0 10 10"><path d="M0 0L10 10" stroke="currentColor"/><text>done</text></svg>"#;

        let svg = Svg::parse(source).expect("a safe drawing");

        assert!(svg.as_str().starts_with("<svg"));
    }

    #[test]
    fn refuses_what_could_run_or_load() {
        for source in [
            "<svg><script>alert(1)</script></svg>",
            r#"<svg onload="alert(1)"></svg>"#,
            r#"<svg><rect onclick = "x()"/></svg>"#,
            r#"<svg><a href="javascript:x()">x</a></svg>"#,
            r#"<svg><image href="https://tracker.example/p.png"/></svg>"#,
            "<svg><foreignObject><div/></foreignObject></svg>",
            "<div>not a drawing</div>",
        ] {
            assert!(Svg::parse(source).is_err(), "{source}");
        }
    }

    #[test]
    fn words_containing_on_are_fine() {
        let svg = Svg::parse(r#"<svg><text class="button">one done</text></svg>"#);
        assert!(svg.is_ok());
    }
}
