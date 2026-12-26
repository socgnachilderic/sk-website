//! The owner's résumé as they edit it: their profile, the items of their
//! career catalogue in both languages with the angles they are told from,
//! and the groups their skills are shown in.

mod api;
mod model;

pub(crate) use api::{
    fetch_catalogue, move_item, move_skill_group, remove_item, remove_skill_group, save_item,
    save_profile, save_skill_group,
};
pub(crate) use model::{
    AngleEntry, AngleText, CatalogueView, GroupEntry, ItemEntry, Kind, ProfileText,
};
