//! The résumé: the owner's profile, experiences, education and skills,
//! read from the `resume` context, told from an angle by `?angle=…`, and
//! printed on A4 as it is.

mod angles;
mod entry;
mod entry_list;
mod print_button;
mod resume_head;
mod resume_page;
mod skills;

pub(crate) use resume_page::ResumePage;
