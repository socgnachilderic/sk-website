//! Sent presentations and articles as PDF files: the Typst templates of
//! `apps/web/pdf/` over the content as its page shows it, in the site's own type
//! (`apps/web/pdf/fonts.sh` makes the fonts), and the address that hands
//! the file to its reader.

mod article;
mod download;
mod formula;
mod sheet;

use resume_application::sent::{PresentationTypesetter, SentPresentationDto, TypesetError};
use sk_kernel::Language;

use crate::features::invitations::SentPresentationView;
use crate::i18n::Locale;
pub(super) use article::routes as article_routes;
pub(super) use download::{attachment, download, reader};
use sheet::Sheet;

const TEMPLATE: &str = concat!(
    include_str!("../../../pdf/base.typ"),
    include_str!("../../../pdf/presentation.typ"),
);

/// The site's own type, as fonts Typst reads.
pub(super) const FONTS: &[&[u8]] = &[
    include_bytes!("../../../pdf/fonts/albert-sans-latin-400.ttf"),
    include_bytes!("../../../pdf/fonts/albert-sans-latin-600.ttf"),
    include_bytes!("../../../pdf/fonts/albert-sans-latin-700.ttf"),
    include_bytes!("../../../pdf/fonts/albert-sans-latin-ext-400.ttf"),
    include_bytes!("../../../pdf/fonts/albert-sans-latin-ext-600.ttf"),
    include_bytes!("../../../pdf/fonts/albert-sans-latin-ext-700.ttf"),
    include_bytes!("../../../pdf/fonts/familjen-grotesk-latin-700.ttf"),
    include_bytes!("../../../pdf/fonts/familjen-grotesk-latin-ext-700.ttf"),
    include_bytes!("../../../pdf/fonts/martian-mono-latin-400.ttf"),
    include_bytes!("../../../pdf/fonts/martian-mono-latin-500.ttf"),
    include_bytes!("../../../pdf/fonts/martian-mono-latin-ext-400.ttf"),
    include_bytes!("../../../pdf/fonts/martian-mono-latin-ext-500.ttf"),
];

/// Typesets a sent presentation in the name of its author.
#[derive(Debug, Clone)]
pub(crate) struct TypstPresentation {
    /// The owner's full name, at the head of the page.
    pub(crate) name: String,
    pub(crate) email: &'static str,
    /// The owner's phone, for a reader the owner opened it to.
    pub(crate) phone: Option<String>,
    /// The site's public origin, for the links.
    pub(crate) origin: String,
}

impl TypstPresentation {
    /// The file's data, as the template reads it.
    fn data(&self, presentation: SentPresentationDto) -> Result<Vec<u8>, TypesetError> {
        let locale = match presentation.language {
            Language::French => Locale::fr,
            Language::English => Locale::en,
        };

        let mut presentation = SentPresentationView::from(presentation);
        presentation.phone.clone_from(&self.phone);
        let sheet = Sheet::of(presentation, locale, &self.name, self.email, &self.origin);
        serde_json::to_vec(&sheet).map_err(|error| TypesetError(error.to_string()))
    }
}

impl PresentationTypesetter for TypstPresentation {
    async fn typeset(&self, presentation: SentPresentationDto) -> Result<Vec<u8>, TypesetError> {
        let data = self.data(presentation)?;
        // Laying out pages is work for a thread of its own, not the runtime's.
        tokio::task::spawn_blocking(move || {
            sk_pdf::typeset(sk_pdf::Document {
                template: TEMPLATE,
                data: &data,
                images: &[],
                fonts: FONTS,
            })
        })
        .await
        .map_err(|error| TypesetError(error.to_string()))?
        .map_err(|error| TypesetError(error.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};
    use resume_domain::{SentItem, SentProfile, SentProject, SentSection, SnapshotContent};

    use super::*;

    fn presentation() -> SentPresentationDto {
        SentPresentationDto {
            id: "0193f0c2-0000-7000-8000-000000000000".to_owned(),
            language: Language::French,
            title: "Backend chez Acme".to_owned(),
            sent_at: Utc
                .with_ymd_and_hms(2026, 12, 19, 9, 0, 0)
                .single()
                .expect("a date"),
            content: SnapshotContent {
                version: SnapshotContent::VERSION,
                hook: Some("Des systèmes « fiables » ; #pas de balisage".to_owned()),
                profile: Some(SentProfile {
                    title: "Ingénieur logiciel".to_owned(),
                    tagline: "Applications métier".to_owned(),
                    summary: "Cinq ans de systèmes en production.".to_owned(),
                }),
                sections: vec![
                    SentSection::Item(SentItem {
                        kind: "experience".to_owned(),
                        title: "Technical Lead".to_owned(),
                        subtitle: None,
                        organisation: Some("Acme".to_owned()),
                        place: Some("Douala".to_owned()),
                        started: Some("2022-01".to_owned()),
                        ended: None,
                        summary: Some("Une équipe de six.".to_owned()),
                        highlights: vec!["Paiements".to_owned()],
                        technologies: vec![],
                    }),
                    SentSection::Project(SentProject {
                        slug: "sk-website".to_owned(),
                        title: "sk-website".to_owned(),
                        tagline: "Ce site, en Rust.".to_owned(),
                        started: "2026-12".to_owned(),
                        technologies: vec!["Rust".to_owned()],
                    }),
                ],
            },
        }
    }

    #[tokio::test]
    async fn a_sent_presentation_comes_out_as_a_pdf_in_the_site_s_type() {
        let typesetter = TypstPresentation {
            name: "Childéric SOCGNA".to_owned(),
            email: "owner@example.com",
            phone: Some("+33 1 23 45 67 89".to_owned()),
            origin: "https://example.com".to_owned(),
        };
        let pdf = typesetter
            .typeset(presentation())
            .await
            .expect("the template typesets a presentation");
        assert!(pdf.starts_with(b"%PDF-"));
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.contains("AlbertSans"), "the site's fonts are embedded");
        assert!(text.contains("https://example.com/fr/projects/sk-website"));
        assert!(text.contains("tel:+33123456789"), "the phone is a link");
    }
}
