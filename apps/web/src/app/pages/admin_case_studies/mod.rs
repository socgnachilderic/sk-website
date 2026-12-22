//! The case studies in the workshop: the list, drafts included, and the
//! text of one of them in the block editor, one language at a time. The
//! text is live once saved, so it is saved on demand, never by itself; the
//! rest of a case study comes from its import, which replaces the text too.

mod desk;
mod editor_page;
mod list_page;

pub(crate) use editor_page::CaseStudyEditorPage;
pub(crate) use list_page::AdminCaseStudiesPage;

use sk_kernel::Visibility;

use crate::i18n::{Locale, td_string};

/// Who may read a case study, as a pill says it, and the pill's class.
fn visibility_pill(locale: Locale, visibility: Visibility) -> (&'static str, &'static str) {
    match visibility {
        Visibility::Public => (td_string!(locale, studies.public), "read"),
        Visibility::Restricted => (td_string!(locale, studies.restricted), "warn"),
        Visibility::Private => (td_string!(locale, studies.private), "draft"),
    }
}
