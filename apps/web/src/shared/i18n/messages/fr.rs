//! French. Spaces follow French typography and are written as escapes so
//! they stay visible: `\u{a0}` (no-break) before a colon, `\u{202f}` (narrow
//! no-break) before `; ? !` and inside « ».

use super::{
    FooterMessages, HeaderMessages, HomeMessages, LanguageMessages, Messages, MetaMessages,
    NotFoundMessages, ThemeMessages, UnavailableMessages,
};

pub(crate) const FR: Messages = Messages {
    meta: MetaMessages {
        job_title: "Ingénieur logiciel et architecte",
        home_title: "{name} · Ingénieur logiciel et architecte",
        description: "Ingénieur logiciel et architecte. Je conçois des systèmes métier avec ceux qui les utilisent, je les code, puis je les fais vivre en production.",
        share_description: "Des systèmes métier conçus avec leurs utilisateurs, codés et suivis en production.",
        share_image_alt: "Planche d'architecte\u{a0}: le nom, le titre et une bille qui parcourt un rail.",
    },
    header: HeaderMessages {
        skip_link: "Aller au contenu",
        home_link: "{name}, accueil",
    },
    language: LanguageMessages {
        button_label: "Langue\u{a0}: français",
        caption: "Langue · Language",
    },
    theme: ThemeMessages {
        to_dark: "Activer le thème sombre",
        to_light: "Activer le thème clair",
    },
    home: HomeMessages {
        greeting: "Bonjour, je\u{a0}suis {first_name}.",
        lede: "Ingénieur logiciel et architecte. Je conçois des systèmes métier avec ceux qui les utilisent, je les code, puis je les fais vivre en production.",
        drawing_domain: "domaine",
        drawing_dimension: "sur mesure",
    },
    footer: FooterMessages {
        summary: "Ingénieur logiciel et architecte. Des systèmes métier conçus avec leurs utilisateurs, codés et suivis en production.",
        colophon: "Dessiné sur papier, forgé en Rust, avec un soin d'artisan.",
        source_link: "Le code source est ouvert",
        follow: "Me suivre",
        back_to_top: "Retour en haut",
        copyright: "© 2026 {name}",
    },
    not_found: NotFoundMessages {
        title: "Page introuvable · {name}",
        sheet: "SKC · planche 404 / introuvable",
        label: "Erreur 404 · planche introuvable",
        heading: "La requête s'est perdue en chemin.",
        body: "Cette page n'existe pas, ou plus. Le plan, lui, est toujours là\u{a0}: reprenons depuis l'accueil.",
        back_home: "Revenir à l'accueil",
        dimension: "404 · introuvable",
        broken_rail: "rail interrompu",
        marble: "la bille · requête",
    },
    unavailable: UnavailableMessages {
        title: "Site momentanément indisponible",
        heading: "Le site revient dans un instant.",
        body: "Un incident technique empêche d'afficher cette page. Merci de réessayer dans quelques minutes.",
    },
};
