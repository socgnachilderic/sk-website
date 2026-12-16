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
    pub(crate) anchors: AnchorMessages,
    pub(crate) header: HeaderMessages,
    pub(crate) language: LanguageMessages,
    pub(crate) theme: ThemeMessages,
    pub(crate) home: HomeMessages,
    pub(crate) drafting: DraftingMessages,
    pub(crate) greeting: GreetingMessages,
    pub(crate) footer: FooterMessages,
    pub(crate) not_found: NotFoundMessages,
    pub(crate) unavailable: UnavailableMessages,
    pub(crate) dates: DateMessages,
    pub(crate) availability: AvailabilityMessages,
    pub(crate) sign_in: SignInMessages,
    pub(crate) account: AccountMessages,
    pub(crate) admin: AdminMessages,
}

/// How a day is written.
#[derive(Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub(crate) struct DateMessages {
    /// `{day}`, `{month}`, `{year}`
    pub(crate) day: &'static str,
    pub(crate) months: [&'static str; 12],
}

/// The owner's availability, on the home page and in the link preview.
#[derive(Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub(crate) struct AvailabilityMessages {
    pub(crate) heading: &'static str,
    /// (position, mission)
    pub(crate) kinds: [&'static str; 2],
    /// (available, listening, unavailable)
    pub(crate) statuses: [&'static str; 3],
    /// `{date}`
    pub(crate) updated: &'static str,
    pub(crate) every_proposal: &'static str,
    /// The start of the link preview: `{position}`, `{mission}`, `{date}`.
    pub(crate) share: &'static str,
}

/// Errors a sign-in or a registration can end with.
#[derive(Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub(crate) struct AccessErrorMessages {
    pub(crate) link_used: &'static str,
    pub(crate) link_expired: &'static str,
    pub(crate) link_unknown: &'static str,
    pub(crate) session_ended: &'static str,
    pub(crate) no_passkey: &'static str,
    pub(crate) passkey_failed: &'static str,
    pub(crate) unsupported: &'static str,
    pub(crate) recovery_code_invalid: &'static str,
    pub(crate) identifier_invalid: &'static str,
    pub(crate) invalid_credentials: &'static str,
    pub(crate) one_time_code_invalid: &'static str,
    pub(crate) phone_unavailable: &'static str,
    pub(crate) email_unavailable: &'static str,
    pub(crate) delivery_failed: &'static str,
    pub(crate) weak_password: &'static str,
    pub(crate) busy: &'static str,
    pub(crate) unexpected: &'static str,
}

#[derive(Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub(crate) struct SignInMessages {
    /// `{name}`
    pub(crate) title: &'static str,
    pub(crate) sheet: &'static str,
    pub(crate) heading: &'static str,
    pub(crate) body: &'static str,
    pub(crate) identifier_label: &'static str,
    pub(crate) identifier_hint: &'static str,
    /// Password, one-time code, passkey.
    pub(crate) methods: [&'static str; 3],
    pub(crate) password_label: &'static str,
    pub(crate) password_button: &'static str,
    pub(crate) request_code: &'static str,
    pub(crate) code_sent: &'static str,
    pub(crate) resend_code: &'static str,
    pub(crate) code_label: &'static str,
    pub(crate) code_button: &'static str,
    pub(crate) passkey_button: &'static str,
    pub(crate) waiting: &'static str,
    pub(crate) recovery_summary: &'static str,
    pub(crate) recovery_label: &'static str,
    pub(crate) recovery_button: &'static str,
    pub(crate) errors: AccessErrorMessages,
}

#[derive(Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub(crate) struct AccountMessages {
    /// `{name}`
    pub(crate) title: &'static str,
    pub(crate) sheet: &'static str,
    pub(crate) enrol_heading: &'static str,
    pub(crate) enrol_body: &'static str,
    pub(crate) device_label: &'static str,
    pub(crate) device_default: &'static str,
    pub(crate) create_passkey: &'static str,
    pub(crate) heading: &'static str,
    pub(crate) admin_link: &'static str,
    pub(crate) passkeys_heading: &'static str,
    /// `{date}`
    pub(crate) passkey_created: &'static str,
    /// `{date}`
    pub(crate) passkey_used: &'static str,
    pub(crate) passkey_never_used: &'static str,
    pub(crate) add_passkey: &'static str,
    pub(crate) passkey_added: &'static str,
    pub(crate) codes_heading: &'static str,
    /// `{count}`
    pub(crate) codes_left: &'static str,
    pub(crate) codes_warning: &'static str,
    pub(crate) renew_codes: &'static str,
    pub(crate) new_codes_heading: &'static str,
    pub(crate) new_codes_body: &'static str,
    pub(crate) print: &'static str,
    pub(crate) password_heading: &'static str,
    pub(crate) password_set: &'static str,
    pub(crate) password_none: &'static str,
    pub(crate) password_label: &'static str,
    pub(crate) password_hint: &'static str,
    pub(crate) password_button: &'static str,
    pub(crate) password_saved: &'static str,
    pub(crate) sign_out: &'static str,
}

#[derive(Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub(crate) struct AdminMessages {
    /// `{name}`
    pub(crate) availability_title: &'static str,
    pub(crate) sheet: &'static str,
    pub(crate) availability_heading: &'static str,
    pub(crate) availability_body: &'static str,
    pub(crate) never_stated: &'static str,
    pub(crate) save: &'static str,
    pub(crate) saved: &'static str,
    pub(crate) back_to_account: &'static str,
    pub(crate) failed: &'static str,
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

/// Fragment identifiers of the home page's sections, in the page's language.
#[derive(Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub(crate) struct AnchorMessages {
    pub(crate) work: &'static str,
    pub(crate) path: &'static str,
    pub(crate) method: &'static str,
    pub(crate) contact: &'static str,
}

#[derive(Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub(crate) struct HeaderMessages {
    pub(crate) skip_link: &'static str,
    /// `{name}`
    pub(crate) home_link: &'static str,
    pub(crate) navigation: &'static str,
    pub(crate) work: &'static str,
    pub(crate) path: &'static str,
    pub(crate) method: &'static str,
    pub(crate) contact: &'static str,
    pub(crate) open_menu: &'static str,
    pub(crate) close_menu: &'static str,
    /// The title block of the drawing sheet, beside the logo on the first
    /// screen.
    pub(crate) sheet: &'static str,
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

/// The journey of a request, told by the home page.
#[derive(Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub(crate) struct HomeMessages {
    /// Written then erased in turn by the heading's pencil. The first,
    /// `{first_name}`, is the one read without animation; in French a
    /// no-break space keeps « je » with its verb when it wraps.
    pub(crate) phrases: [&'static str; 4],
    pub(crate) lede: &'static str,
    pub(crate) contact_button: &'static str,
    pub(crate) scroll_hint: &'static str,
    pub(crate) skip_intro: &'static str,
    pub(crate) interface: ChapterMessages,
    pub(crate) api: ChapterMessages,
    /// Gherkin lines as (keyword, rest): feature, scenario, then the steps.
    pub(crate) gherkin: [(&'static str, &'static str); 5],
    pub(crate) domain: ChapterMessages,
    /// (value, label)
    pub(crate) figures: [(&'static str, &'static str); 2],
    pub(crate) practices: [&'static str; 5],
    pub(crate) data: ChapterMessages,
    pub(crate) back: ChapterMessages,
    /// (period, step)
    pub(crate) log: [(&'static str, &'static str); 5],
    pub(crate) long_loop: ChapterMessages,
    pub(crate) method_steps: [&'static str; 9],
    pub(crate) response: ChapterMessages,
    pub(crate) contact: ContactMessages,
    pub(crate) drawing: DrawingMessages,
}

/// A step of the journey: its layer, its heading and what it says.
#[derive(Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub(crate) struct ChapterMessages {
    pub(crate) layer: &'static str,
    pub(crate) heading: &'static str,
    pub(crate) body: &'static str,
}

#[derive(Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub(crate) struct ContactMessages {
    pub(crate) layer: &'static str,
    pub(crate) heading: &'static str,
    pub(crate) body: &'static str,
    pub(crate) signoff: &'static str,
    /// `{first_name}`
    pub(crate) signature: &'static str,
    pub(crate) github: &'static str,
}

/// Words drawn in the circuit. The drawing is decorative: screen readers
/// skip it.
#[derive(Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub(crate) struct DrawingMessages {
    pub(crate) interface: &'static str,
    pub(crate) api: &'static str,
    pub(crate) domain: &'static str,
    pub(crate) contexts: [&'static str; 3],
    /// The domain event, on two lines.
    pub(crate) event: [&'static str; 2],
    pub(crate) data: &'static str,
    pub(crate) facts: &'static str,
    pub(crate) trace: &'static str,
    pub(crate) next: &'static str,
    pub(crate) persona: &'static str,
    /// The screen once the response is back, under « 200 OK ».
    pub(crate) answered: &'static str,
    /// The event-storming notes that fold into the circuit on a first visit.
    pub(crate) notes: [&'static str; 9],
    /// The product's long loop, around the circuit.
    pub(crate) product_loop: [&'static str; 9],
}

/// The construction layer, shown with the D key.
#[derive(Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub(crate) struct DraftingMessages {
    pub(crate) construction_on: &'static str,
}

/// A word for those who open the developer tools, and the tab title.
#[derive(Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub(crate) struct GreetingMessages {
    pub(crate) console_title: &'static str,
    /// `{source}`, `{contact}`
    pub(crate) console_body: &'static str,
    /// `{name}`
    pub(crate) tab_ready: &'static str,
    pub(crate) tab_waiting: &'static str,
    pub(crate) tab_back: &'static str,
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
    /// Before the title of the work the 3D character's head comes from.
    pub(crate) head_credit: &'static str,
    /// After the title: its author, then the licence.
    pub(crate) head_credit_author: &'static str,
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
                Value::Array(items) => {
                    for (index, item) in items.into_iter().enumerate() {
                        walk(&format!("{prefix}.{index}"), item, into);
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

    /// The same names, in any order: a date reads day first in French, month
    /// first in English.
    #[test]
    fn both_languages_use_the_same_placeholders() {
        let english = flatten(&EN);
        for (key, french) in flatten(&FR) {
            let (mut french, mut english) = (placeholders(&french), placeholders(&english[&key]));
            french.sort_unstable();
            english.sort_unstable();
            assert_eq!(french, english, "{key}");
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
