//! A presentation as it was sent (`/{lang}/presentation/{id}`), read by the
//! recruiter invited to it while their access lasts, and by the owner. A
//! visitor holding the invitation's link opens it with one click; anyone
//! whose access ended is told how to reach the owner again.

mod access_notice;
mod entry_panel;
mod presentation_page;
mod reading_tracker;
mod sent_part;
mod sent_sheet;

pub(crate) use entry_panel::EntryPanel;
pub(crate) use presentation_page::PresentationPage;
pub(crate) use sent_sheet::SentPaper;
