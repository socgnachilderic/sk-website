use serde::{Deserialize, Serialize};

use crate::i18n::{Locale, scope_locale, td_string};
use crate::shared::i18n::Date;

/// What the owner may be available for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Kind {
    Position,
    Mission,
}

impl Kind {
    #[cfg(feature = "ssr")]
    pub(crate) const ALL: [Self; 2] = [Self::Position, Self::Mission];

    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::Position => "position",
            Self::Mission => "mission",
        }
    }

    pub(crate) fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Position => td_string!(locale, availability.kinds.position),
            Self::Mission => td_string!(locale, availability.kinds.mission),
        }
    }

    #[cfg(feature = "ssr")]
    fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.code() == code)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Status {
    Available,
    Listening,
    Unavailable,
}

impl Status {
    pub(crate) const ALL: [Self; 3] = [Self::Available, Self::Listening, Self::Unavailable];

    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::Available => "available",
            Self::Listening => "listening",
            Self::Unavailable => "unavailable",
        }
    }

    /// How warm the status is: the warmest of several gives the dot of a
    /// line that sums them up.
    const fn warmth(self) -> u8 {
        match self {
            Self::Available => 2,
            Self::Listening => 1,
            Self::Unavailable => 0,
        }
    }

    pub(crate) fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Available => td_string!(locale, availability.statuses.available),
            Self::Listening => td_string!(locale, availability.statuses.listening),
            Self::Unavailable => td_string!(locale, availability.statuses.unavailable),
        }
    }

    #[cfg(feature = "ssr")]
    fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|status| status.code() == code)
    }
}

/// The availability for one kind of work; `None` until the owner states it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct AvailabilityView {
    pub(crate) kind: Kind,
    pub(crate) status: Option<Status>,
    pub(crate) updated: Option<Date>,
}

#[cfg(feature = "ssr")]
impl AvailabilityView {
    /// Both kinds, stated or not, in order.
    pub(crate) fn both(stated: Vec<resume_application::AvailabilityDto>) -> Vec<Self> {
        Kind::ALL
            .into_iter()
            .map(|kind| {
                stated.iter().find(|dto| dto.kind == kind.code()).map_or(
                    Self {
                        kind,
                        status: None,
                        updated: None,
                    },
                    |dto| Self {
                        kind,
                        status: Status::from_code(dto.status),
                        updated: Some(dto.updated_at.into()),
                    },
                )
            })
            .collect()
    }

    pub(crate) fn from_dto(dto: &resume_application::AvailabilityDto) -> Option<Self> {
        Some(Self {
            kind: Kind::from_code(dto.kind)?,
            status: Some(Status::from_code(dto.status)?),
            updated: Some(dto.updated_at.into()),
        })
    }
}

/// What a status means for a kind of work: « à l'écoute pour une mission ».
fn phrase(kind: Kind, status: Status, locale: Locale) -> &'static str {
    let locale = scope_locale!(locale, availability.line);

    match (kind, status) {
        (Kind::Position, Status::Available) => td_string!(locale, position.available),
        (Kind::Position, Status::Listening) => td_string!(locale, position.listening),
        (Kind::Position, Status::Unavailable) => td_string!(locale, position.unavailable),
        (Kind::Mission, Status::Available) => td_string!(locale, mission.available),
        (Kind::Mission, Status::Listening) => td_string!(locale, mission.listening),
        (Kind::Mission, Status::Unavailable) => td_string!(locale, mission.unavailable),
    }
}

/// The text with its first letter in capitals.
pub(crate) fn capitalized(text: &str) -> String {
    let mut letters = text.chars();
    letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
}

/// The first screen's line: every stated availability in one sentence, with
/// the warmest status for its dot. « Disponible pour un nouveau poste, à
/// l'écoute pour une mission ».
pub(crate) fn headline(
    locale: Locale,
    availabilities: &[AvailabilityView],
) -> Option<(Status, String)> {
    let stated: Vec<(Kind, Status)> = availabilities
        .iter()
        .filter_map(|availability| Some((availability.kind, availability.status?)))
        .collect();
    let warmest = stated
        .iter()
        .map(|&(_, status)| status)
        .max_by_key(|status| status.warmth())?;
    let phrases: Vec<&str> = stated
        .into_iter()
        .map(|(kind, status)| phrase(kind, status, locale))
        .collect();
    Some((warmest, capitalized(&phrases.join(", "))))
}

/// The day of the latest statement, if any.
pub(crate) fn latest_update(availabilities: &[AvailabilityView]) -> Option<Date> {
    availabilities
        .iter()
        .filter_map(|availability| availability.updated)
        .max_by_key(|day| (day.year, day.month, day.day))
}

/// The start of the link preview, once both availabilities are stated:
/// « Nouveau poste : disponible · mission : à l'écoute (au 16 décembre 2026). »
pub(crate) fn share_line(locale: Locale, availabilities: &[AvailabilityView]) -> Option<String> {
    let status = |kind: Kind| {
        availabilities
            .iter()
            .find(|availability| availability.kind == kind)
            .and_then(|availability| availability.status)
    };
    let latest = latest_update(availabilities)?;
    Some(
        td_string!(
            locale,
            availability.share,
            position = status(Kind::Position)?.label(locale),
            mission = status(Kind::Mission)?.label(locale),
            date = latest.written(locale)
        )
        .to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stated(kind: Kind, status: Status, day: u32) -> AvailabilityView {
        AvailabilityView {
            kind,
            status: Some(status),
            updated: Some(Date {
                year: 2026,
                month: 12,
                day,
            }),
        }
    }

    #[test]
    fn the_preview_tells_both_availabilities_and_the_latest_date() {
        let both = [
            stated(Kind::Position, Status::Available, 2),
            stated(Kind::Mission, Status::Listening, 16),
        ];

        assert_eq!(
            share_line(Locale::fr, &both).as_deref(),
            Some(
                "Nouveau poste\u{a0}: disponible · mission\u{a0}: à l'écoute (au 16 décembre 2026)."
            )
        );
        assert_eq!(
            share_line(Locale::en, &both).as_deref(),
            Some("New position: available · mission: open to offers (as of December 16, 2026).")
        );
    }

    #[test]
    fn the_headline_joins_what_is_stated_with_the_warmest_dot() {
        let both = [
            stated(Kind::Position, Status::Listening, 2),
            stated(Kind::Mission, Status::Available, 16),
        ];

        assert_eq!(
            headline(Locale::fr, &both),
            Some((
                Status::Available,
                "À l'écoute pour un nouveau poste, disponible pour une mission".to_owned()
            ))
        );
        assert_eq!(
            headline(Locale::en, &both[1..]),
            Some((Status::Available, "Available for a mission".to_owned()))
        );
    }

    #[test]
    fn no_headline_before_a_statement() {
        let unstated = [AvailabilityView {
            kind: Kind::Position,
            status: None,
            updated: None,
        }];

        assert_eq!(headline(Locale::fr, &unstated), None);
    }

    #[test]
    fn the_preview_waits_for_both() {
        let one = [stated(Kind::Position, Status::Available, 2)];

        assert_eq!(share_line(Locale::fr, &one), None);
    }
}
