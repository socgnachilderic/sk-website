//! Web addresses written in plain text, as people paste them.

/// A run of text, and whether it is an address to follow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Run<'a> {
    pub text: &'a str,
    pub is_link: bool,
}

/// Cuts a text at its web addresses, so that they can be followed.
pub fn web_runs(text: &str) -> Vec<Run<'_>> {
    let mut runs = Vec::new();
    let mut rest = text;

    while let Some(start) = ["https://", "http://"]
        .iter()
        .filter_map(|scheme| rest.find(scheme))
        .min()
    {
        let address = &rest[start..];
        let end = address
            .find(|letter: char| letter.is_whitespace() || "<>\"«»“”".contains(letter))
            .unwrap_or(address.len());
        // What closes the sentence is not part of the address.
        let address = address[..end].trim_end_matches(['.', ',', ';', ':', '!', '?', ')', '\'']);

        if start > 0 {
            runs.push(Run {
                text: &rest[..start],
                is_link: false,
            });
        }

        runs.push(Run {
            text: address,
            is_link: true,
        });
        rest = &rest[start + address.len()..];
    }

    if !rest.is_empty() {
        runs.push(Run {
            text: rest,
            is_link: false,
        });
    }

    runs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_told_from_the_text_around_them() {
        let cut = web_runs("See https://example.com/a?b=1, then (http://example.org).");
        let links: Vec<_> = cut
            .iter()
            .filter(|run| run.is_link)
            .map(|run| run.text)
            .collect();
        assert_eq!(links, ["https://example.com/a?b=1", "http://example.org"]);
        let whole: String = cut.iter().map(|run| run.text).collect();
        assert_eq!(
            whole,
            "See https://example.com/a?b=1, then (http://example.org)."
        );
        assert_eq!(web_runs("Hello").len(), 1);
    }
}
