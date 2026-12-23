//! Checks on `locales/<locale>/<namespace>.json` that `leptos_i18n` does not
//! make: both languages hold the same namespaces with the same keys and
//! placeholders, no string is empty, and French strings follow French
//! typography.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use serde_json::Value;

/// Each namespace's file in `locale`, by name.
fn namespaces(locale: &str) -> BTreeMap<String, PathBuf> {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("locales")
        .join(locale);
    fs::read_dir(&folder)
        .unwrap_or_else(|error| panic!("{}: {error}", folder.display()))
        .map(|entry| entry.expect("a readable entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .map(|path| {
            let name = path
                .file_stem()
                .and_then(|name| name.to_str())
                .expect("a namespace is named in UTF-8")
                .to_owned();
            (name, path)
        })
        .collect()
}

/// Every string of one namespace file, keyed by its path (`home.lede`).
fn strings(namespace: &str, file: &PathBuf) -> BTreeMap<String, String> {
    let text =
        fs::read_to_string(file).unwrap_or_else(|error| panic!("{}: {error}", file.display()));
    flatten(namespace, &text)
}

/// Every string of `locale`, across the namespaces.
fn all(locale: &str) -> BTreeMap<String, String> {
    namespaces(locale)
        .iter()
        .flat_map(|(namespace, file)| strings(namespace, file))
        .collect()
}

const NO_BREAK_SPACE: char = '\u{a0}';
const NARROW_NO_BREAK_SPACE: char = '\u{202f}';

/// Every string of a namespace file, keyed by its path (`home.lede`).
fn flatten(namespace: &str, file: &str) -> BTreeMap<String, String> {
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
        namespace,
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
fn both_languages_hold_the_same_namespaces_with_the_same_keys() {
    let (french_files, english_files) = (namespaces("fr"), namespaces("en"));
    assert!(
        french_files.contains_key("header"),
        "locales/fr/header.json is missing"
    );
    assert_eq!(
        french_files.keys().collect::<Vec<_>>(),
        english_files.keys().collect::<Vec<_>>()
    );

    for (namespace, french_file) in &french_files {
        let french: Vec<String> = strings(namespace, french_file).into_keys().collect();
        let english: Vec<String> = strings(namespace, &english_files[namespace])
            .into_keys()
            .collect();
        assert_eq!(french, english, "{namespace}");
    }
}

#[test]
fn no_string_is_empty() {
    for locale in ["fr", "en"] {
        for (key, text) in all(locale) {
            assert!(!text.trim().is_empty(), "{key} is empty");
        }
    }
}

/// The same names, in any order: a date reads day first in French, month
/// first in English.
#[test]
fn both_languages_use_the_same_placeholders() {
    let english = all("en");

    for (key, french) in all("fr") {
        let (mut french, mut english) = (placeholders(&french), placeholders(&english[&key]));
        french.sort_unstable();
        english.sort_unstable();
        assert_eq!(french, english, "{key}");
    }
}

#[test]
fn french_strings_follow_french_typography() {
    for (key, text) in all("fr") {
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
