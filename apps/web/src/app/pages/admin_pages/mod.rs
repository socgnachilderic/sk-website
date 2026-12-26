//! The site's own pages in the workshop. The home and method pages keep
//! their structure: the owner rewrites their lines. The about and services
//! pages are documents, written in the block editor and found by readers
//! once published.

mod copy_desk;
mod editor_page;
mod list_page;
mod page_desk;

pub(crate) use editor_page::PageEditorPage;
pub(crate) use list_page::AdminPagesPage;
