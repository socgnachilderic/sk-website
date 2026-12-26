//! The owner's articles and workshops: the list, where each language stands, whether the
//! home page puts it forward, and a dialog that starts a new one and opens
//! it in the editor; and the topics they are filed under.

mod article_row;
mod article_table;
mod list_page;
mod new_form;
mod tabs;
mod topics;
mod words;

pub(crate) use list_page::{AdminArticlesPage, AdminWorkshopsPage};
pub(crate) use topics::AdminTopicsPage;
