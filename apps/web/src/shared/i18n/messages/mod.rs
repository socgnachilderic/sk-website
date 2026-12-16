//! Every string of the interface, once per language.
//!
//! Each language is a constant of the same struct, so a missing translation
//! does not compile. Variable parts are written `{name}` and filled with
//! [`fill`]; the tests check that both languages use the same ones.

mod en;
mod fr;

pub(crate) use en::EN;
pub(crate) use fr::FR;

#[derive(Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub(crate) struct Messages {
    pub(crate) meta: MetaMessages,
    pub(crate) header: HeaderMessages,
    pub(crate) language: LanguageMessages,
    pub(crate) theme: ThemeMessages,
    pub(crate) home: HomeMessages,
    pub(crate) footer: FooterMessages,
    pub(crate) not_found: NotFoundMessages,
    pub(crate) unavailable: UnavailableMessages,
}

/// What search engines and link previews read.
#[derive(Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub(crate) struct MetaMessages {
    pub(crate) job_title: &'static str,
    /// `{name}`
    pub(crate) home_title: &'static str,
    pub(crate) description: &'static str,
    pub(crate) share_description: &'static str,
    pub(crate) share_image_alt: &'static str,
}

#[derive(Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub(crate) struct HeaderMessages {
    pub(crate) skip_link: &'static str,
    /// `{name}`
    pub(crate) home_link: &'static str,
}

#[derive(Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub(crate) struct LanguageMessages {
    /// Names the button, which only shows the language code.
    pub(crate) button_label: &'static str,
    pub(crate) caption: &'static str,
}

#[derive(Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub(crate) struct ThemeMessages {
    pub(crate) to_dark: &'static str,
    pub(crate) to_light: &'static str,
}

#[derive(Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub(crate) struct HomeMessages {
    /// `{first_name}`. In French, a no-break space keeps « je » with its verb
    /// when the heading wraps.
    pub(crate) greeting: &'static str,
    pub(crate) lede: &'static str,
    pub(crate) drawing_domain: &'static str,
    pub(crate) drawing_dimension: &'static str,
}

#[derive(Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub(crate) struct FooterMessages {
    pub(crate) summary: &'static str,
    pub(crate) colophon: &'static str,
    pub(crate) source_link: &'static str,
    pub(crate) follow: &'static str,
    pub(crate) back_to_top: &'static str,
    /// `{name}`
    pub(crate) copyright: &'static str,
}

#[derive(Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub(crate) struct NotFoundMessages {
    /// `{name}`
    pub(crate) title: &'static str,
    pub(crate) sheet: &'static str,
    pub(crate) label: &'static str,
    pub(crate) heading: &'static str,
    pub(crate) body: &'static str,
    pub(crate) back_home: &'static str,
    pub(crate) dimension: &'static str,
    pub(crate) broken_rail: &'static str,
    pub(crate) marble: &'static str,
}

/// Shown when the site cannot read the owner's profile.
#[derive(Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub(crate) struct UnavailableMessages {
    pub(crate) title: &'static str,
    pub(crate) heading: &'static str,
    pub(crate) body: &'static str,
}

/// Replaces the `{key}` placeholder of a message.
pub(crate) fn fill(template: &str, key: &str, value: &str) -> String {
    template.replace(&format!("{{{key}}}"), value)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use serde_json::Value;

    use super::*;

    const NO_BREAK_SPACE: char = '\u{a0}';
    const NARROW_NO_BREAK_SPACE: char = '\u{202f}';

    /// Every message of a language, keyed by its path (`home.greeting`).
    fn flatten(messages: &Messages) -> BTreeMap<String, String> {
        fn walk(prefix: &str, value: Value, into: &mut BTreeMap<String, String>) {
            match value {
                Value::Object(fields) => {
                    for (key, value) in fields {
                        let path = if prefix.is_empty() {
                            key
                        } else {
                            format!("{prefix}.{key}")
                        };
                        walk(&path, value, into);
                    }
                }
                Value::String(text) => {
                    into.insert(prefix.to_owned(), text);
                }
                other => panic!("{prefix} is not a string: {other}"),
            }
        }
        let mut into = BTreeMap::new();
        walk(
            "",
            serde_json::to_value(messages).expect("messages serialise"),
            &mut into,
        );
        into
    }

    fn placeholders(text: &str) -> Vec<&str> {
        text.split('{')
            .skip(1)
            .filter_map(|rest| rest.split_once('}').map(|(name, _)| name))
            .collect()
    }

    #[test]
    fn no_message_is_empty() {
        for messages in [&FR, &EN] {
            for (key, text) in flatten(messages) {
                assert!(!text.trim().is_empty(), "{key} is empty");
            }
        }
    }

    #[test]
    fn both_languages_use_the_same_placeholders() {
        let english = flatten(&EN);
        for (key, french) in flatten(&FR) {
            assert_eq!(placeholders(&french), placeholders(&english[&key]), "{key}");
        }
    }

    #[test]
    fn french_messages_follow_french_typography() {
        for (key, text) in flatten(&FR) {
            let characters: Vec<char> = text.chars().collect();
            for (index, &character) in characters.iter().enumerate() {
                let before = index.checked_sub(1).map(|previous| characters[previous]);
                let after = characters.get(index + 1).copied();
                match character {
                    ':' => assert_eq!(before, Some(NO_BREAK_SPACE), "{key}: space before « : »"),
                    ';' | '?' | '!' | '»' => {
                        assert_eq!(
                            before,
                            Some(NARROW_NO_BREAK_SPACE),
                            "{key}: space before {character}"
                        );
                    }
                    '«' => assert_eq!(after, Some(NARROW_NO_BREAK_SPACE), "{key}: space after «"),
                    '"' => panic!("{key}: use « » quotation marks"),
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn fill_replaces_every_occurrence_of_the_placeholder() {
        assert_eq!(fill("{name}, {name}!", "name", "Ada"), "Ada, Ada!");
        assert_eq!(
            fill("Hello, {first_name}.", "name", "Ada"),
            "Hello, {first_name}."
        );
    }
}
