//! How a recruiter's reading is told to the owner.

use super::SpotRead;
use crate::i18n::{Locale, td_string};

impl SpotRead {
    /// The part's name as the owner knows it.
    pub(crate) fn name(&self, locale: Locale) -> String {
        if self.kind == "hook" {
            td_string!(locale, admin.dashboard.reads.hook).to_owned()
        } else {
            self.title.clone()
        }
    }
}

/// « 4 min 12 s », « 40 s ».
pub(crate) fn duration(locale: Locale, seconds: u32) -> String {
    if seconds >= 60 {
        td_string!(
            locale,
            admin.dashboard.reads.minutes,
            minutes = seconds / 60,
            seconds = seconds % 60
        )
        .to_string()
    } else {
        td_string!(locale, admin.dashboard.reads.seconds, seconds = seconds).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_duration_reads_in_minutes_past_one() {
        assert_eq!(duration(Locale::fr, 252), "4\u{a0}min 12\u{a0}s");
        assert_eq!(duration(Locale::en, 40), "40 s");
    }

    #[test]
    fn the_hook_is_named_and_a_part_keeps_its_title() {
        let spot = |kind: &str, title: &str| SpotRead {
            kind: kind.to_owned(),
            title: title.to_owned(),
            seconds: 0,
            opens: 0,
        };
        assert_eq!(spot("hook", "").name(Locale::en), "Hook");
        assert_eq!(spot("project", "Maduka").name(Locale::fr), "Maduka");
    }
}
