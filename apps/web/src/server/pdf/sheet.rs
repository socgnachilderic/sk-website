//! What the PDF's template reads as `data.json`: the presentation as its
//! page shows it, every word already written in the presentation's
//! language.

use serde::Serialize;

use crate::app::layout::tel_to;
use crate::app::pages::format;
use crate::app::routes::Detail;
use crate::features::invitations::{SentPart, SentPresentationView};
use crate::i18n::{Locale, td_string};

#[derive(Debug, Serialize)]
pub(super) struct Sheet {
    lang: &'static str,
    label: String,
    name: String,
    title: Option<String>,
    tagline: Option<String>,
    email: &'static str,
    /// The owner's phone: a PDF is only ever made for its reader.
    phone: Option<Phone>,
    sent: String,
    hook: Option<String>,
    profile_heading: &'static str,
    summary: Option<String>,
    parts_heading: &'static str,
    parts: Vec<Part>,
    site: String,
    site_label: String,
}

#[derive(Debug, Serialize)]
struct Phone {
    text: String,
    href: String,
}

#[derive(Debug, Serialize)]
struct Part {
    kind: &'static str,
    /// The lines under the kind: the period, then the place.
    when: Vec<String>,
    title: String,
    /// The case study, for a project.
    link: Option<String>,
    /// Where it was: the organisation and what was done there.
    at: Option<String>,
    summary: Option<String>,
    highlights: Vec<String>,
    tags: Vec<String>,
}

impl Sheet {
    pub(super) fn of(
        presentation: SentPresentationView,
        locale: Locale,
        name: &str,
        email: &'static str,
        origin: &str,
    ) -> Self {
        Self {
            lang: locale.code(),
            label: presentation.title,
            name: name.to_owned(),
            title: presentation.profile_title,
            tagline: presentation.profile_tagline,
            phone: presentation.phone.as_deref().map(|text| Phone {
                href: tel_to(text),
                text: text.to_owned(),
            }),
            email,
            sent: td_string!(
                locale,
                presentation.sent_on,
                date = &presentation.sent.written(locale)
            )
            .to_string(),
            hook: presentation.hook,
            profile_heading: td_string!(locale, resume.profile),
            summary: presentation.profile_summary,
            parts_heading: td_string!(locale, presentation.parts_heading),
            parts: presentation
                .parts
                .into_iter()
                .map(|part| Part::of(part, locale, origin))
                .collect(),
            site: format!("{origin}/{}", locale.code()),
            site_label: origin
                .split_once("://")
                .map_or(origin, |(_, host)| host)
                .to_owned(),
        }
    }
}

impl Part {
    fn of(part: SentPart, locale: Locale, origin: &str) -> Self {
        match part {
            SentPart::Item {
                kind,
                title,
                subtitle,
                organisation,
                place,
                started,
                ended,
                summary,
                highlights,
            } => {
                let at = match (organisation, subtitle) {
                    (Some(organisation), Some(subtitle)) => {
                        Some(format!("{organisation} · {subtitle}"))
                    }
                    (organisation, subtitle) => organisation.or(subtitle),
                };

                Self {
                    kind: format::part_kind(locale, &kind),
                    when: started
                        .map(|started| format::period(locale, &started, ended.as_deref()))
                        .into_iter()
                        .chain(place)
                        .collect(),
                    title,
                    link: None,
                    at,
                    summary,
                    highlights,
                    tags: Vec::new(),
                }
            }
            SentPart::Project {
                slug,
                title,
                tagline,
                started,
                technologies,
            } => Self {
                kind: format::part_kind(locale, "project"),
                when: vec![format::period(locale, &started, None)],
                title,
                link: Some(format!("{origin}{}", Detail::CaseStudy.path(locale, &slug))),
                at: None,
                summary: Some(tagline),
                highlights: Vec::new(),
                tags: technologies,
            },
        }
    }
}
