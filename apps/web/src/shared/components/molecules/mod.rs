//! Molecules: fields made of atoms and a behaviour, and the parts every
//! workshop page is built from (its heading, its cards), each one
//! self-contained.

mod card;
mod combobox;
mod date_picker;
mod page_head;
mod search_menu;

pub(crate) use card::Card;
pub(crate) use combobox::{Choice, Combobox};
pub(crate) use date_picker::{DatePicker, today};
pub(crate) use page_head::PageHead;
pub(crate) use search_menu::SearchMenu;
