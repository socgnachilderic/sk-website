//! Checks on `locales/{en,fr}.json` that `leptos_i18n` does not make: both
//! languages hold the same keys and placeholders, no string is empty, and
//! French strings follow French typography.

use std::collections::BTreeMap;

use serde_json::Value;

const FRENCH: &str = include_str!("../../../locales/fr.json");
const ENGLISH: &str = include_str!("../../../locales/en.json");

const NO_BREAK_SPACE: char = '\u{a0}';
const NARROW_NO_BREAK_SPACE: char = '\u{202f}';

/// Every string of a locale file, keyed by its path (`home.lede`).
fn flatten(file: &str) -> BTreeMap<String, String> {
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
        serde_json::from_str(file).expect("locale files are JSON"),
        &mut into,
    );
    into
}

/// The names between `{{` and `}}`.
fn placeholders(text: &str) -> Vec<&str> {
    text.split("{{")
        .skip(1)
        .filter_map(|rest| rest.split_once("}}").map(|(name, _)| name.trim()))
        .collect()
}

#[test]
fn both_languages_hold_the_same_keys() {
    let french: Vec<String> = flatten(FRENCH).into_keys().collect();
    let english: Vec<String> = flatten(ENGLISH).into_keys().collect();
    assert_eq!(french, english);
}

#[test]
fn no_string_is_empty() {
    for file in [FRENCH, ENGLISH] {
        for (key, text) in flatten(file) {
            assert!(!text.trim().is_empty(), "{key} is empty");
        }
    }
}

/// The same names, in any order: a date reads day first in French, month
/// first in English.
#[test]
fn both_languages_use_the_same_placeholders() {
    let english = flatten(ENGLISH);
    for (key, french) in flatten(FRENCH) {
        let (mut french, mut english) = (placeholders(&french), placeholders(&english[&key]));
        french.sort_unstable();
        english.sort_unstable();
        assert_eq!(french, english, "{key}");
    }
}

#[test]
fn french_strings_follow_french_typography() {
    for (key, text) in flatten(FRENCH) {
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
fn placeholders_are_read_between_double_braces() {
    assert_eq!(
        placeholders("{{ day }} {{month}} {{ year }}"),
        ["day", "month", "year"]
    );
    assert_eq!(placeholders("no placeholder"), Vec::<&str>::new());
}
