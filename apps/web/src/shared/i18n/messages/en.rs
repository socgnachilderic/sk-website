//! English.

use super::{
    FooterMessages, HeaderMessages, HomeMessages, LanguageMessages, Messages, MetaMessages,
    NotFoundMessages, ThemeMessages, UnavailableMessages,
};

pub(crate) const EN: Messages = Messages {
    meta: MetaMessages {
        job_title: "Software engineer and architect",
        home_title: "{name} · Software engineer and architect",
        description: "Software engineer and architect. I design business systems with the people who use them, build them, then keep them running in production.",
        share_description: "Business systems designed with their users, built and run in production.",
        share_image_alt: "An architect's drawing: the name, the title and a marble rolling along a rail.",
    },
    header: HeaderMessages {
        skip_link: "Skip to content",
        home_link: "{name}, home",
    },
    language: LanguageMessages {
        button_label: "Language: English",
        caption: "Langue · Language",
    },
    theme: ThemeMessages {
        to_dark: "Switch to the dark theme",
        to_light: "Switch to the light theme",
    },
    home: HomeMessages {
        greeting: "Hello, I'm {first_name}.",
        lede: "Software engineer and architect. I design business systems with the people who use them, build them, then keep them running in production.",
        drawing_domain: "domain",
        drawing_dimension: "made to measure",
    },
    footer: FooterMessages {
        summary: "Software engineer and architect. Business systems designed with their users, built and run in production.",
        colophon: "Drawn on paper, forged in Rust, with a craftsman's care.",
        source_link: "The source code is open",
        follow: "Follow me",
        back_to_top: "Back to top",
        copyright: "© 2026 {name}",
    },
    not_found: NotFoundMessages {
        title: "Page not found · {name}",
        sheet: "SKC · drawing 404 / not found",
        label: "Error 404 · drawing not found",
        heading: "The request got lost on the way.",
        body: "This page does not exist, or no longer does. The plan is still here: let's start again from the home page.",
        back_home: "Back to the home page",
        dimension: "404 · not found",
        broken_rail: "broken rail",
        marble: "the marble · the request",
    },
    unavailable: UnavailableMessages {
        title: "Site temporarily unavailable",
        heading: "The site will be back in a moment.",
        body: "A technical incident prevents this page from loading. Please try again in a few minutes.",
    },
};
