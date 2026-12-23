//! How dates and the facts of a project read in each language.

use crate::i18n::{Locale, td_string};

/// The short name of a month, `01` to `12`.
fn month(locale: Locale, number: &str) -> &'static str {
    match number {
        "01" => td_string!(locale, months.m01),
        "02" => td_string!(locale, months.m02),
        "03" => td_string!(locale, months.m03),
        "04" => td_string!(locale, months.m04),
        "05" => td_string!(locale, months.m05),
        "06" => td_string!(locale, months.m06),
        "07" => td_string!(locale, months.m07),
        "08" => td_string!(locale, months.m08),
        "09" => td_string!(locale, months.m09),
        "10" => td_string!(locale, months.m10),
        "11" => td_string!(locale, months.m11),
        "12" => td_string!(locale, months.m12),
        _ => "",
    }
}

/// A number with one decimal, as each language writes it: « 1,5 », "1.5".
pub(crate) fn decimal(locale: Locale, value: f64) -> String {
    let written = format!("{value:.1}");

    match locale {
        Locale::fr => written.replace('.', ","),
        Locale::en => written,
    }
}

/// `2026-11` as « nov. 2026 » or "Nov 2026".
pub(crate) fn year_month(locale: Locale, value: &str) -> String {
    match value.split_once('-') {
        Some((year, number)) => format!("{} {year}", month(locale, number)),
        None => value.to_owned(),
    }
}

/// From the start to the end, or to today while the project goes on.
pub(crate) fn period(locale: Locale, started: &str, ended: Option<&str>) -> String {
    let start = year_month(locale, started);

    match ended {
        Some(ended) => {
            let end = year_month(locale, ended);
            td_string!(locale, case_study.from_to, start = &start, end = &end).to_string()
        }
        None => td_string!(locale, case_study.until_now, start = &start).to_string(),
    }
}

/// The team's size, or « Seul ».
pub(crate) fn team(locale: Locale, size: u16) -> String {
    if size == 1 {
        td_string!(locale, case_study.solo).to_owned()
    } else {
        td_string!(locale, case_study.team_of, count = size).to_string()
    }
}

/// `personal`, `client` or `employer`, in words.
pub(crate) fn kind(locale: Locale, code: &str) -> &'static str {
    match code {
        "client" => td_string!(locale, projects.kinds.client),
        "employer" => td_string!(locale, projects.kinds.employer),
        _ => td_string!(locale, projects.kinds.personal),
    }
}

/// The kind of a part of a sent presentation, as its page and its PDF
/// name it.
pub(crate) fn part_kind(locale: Locale, kind: &str) -> &'static str {
    match kind {
        "experience" => td_string!(locale, presentation.part.experience),
        "education" => td_string!(locale, presentation.part.education),
        "skill" => td_string!(locale, presentation.part.skill),
        "certification" => td_string!(locale, presentation.part.certification),
        _ => td_string!(locale, presentation.part.project),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_decimal_reads_in_each_language() {
        assert_eq!(decimal(Locale::fr, 1.24), "1,2");
        assert_eq!(decimal(Locale::en, 0.06), "0.1");
    }

    #[test]
    fn a_period_reads_in_each_language() {
        assert_eq!(
            period(Locale::en, "2025-03", Some("2026-11")),
            "Mar 2025 – Nov 2026"
        );
        assert_eq!(
            period(Locale::fr, "2026-11", None),
            "nov. 2026 – aujourd'hui"
        );
    }

    #[test]
    fn a_team_of_one_is_solo() {
        assert_eq!(team(Locale::en, 1), "Solo");
        assert_eq!(team(Locale::fr, 4), "4 personnes");
    }
}
