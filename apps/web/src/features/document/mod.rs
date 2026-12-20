//! Documents as readers see them: the blocks of a case study or an article,
//! ready to show, and the one component that draws them. The editor draws its
//! blocks with the same elements and classes (`.prose`), so what the owner
//! writes is what is published.

mod model;
#[cfg(feature = "ssr")]
mod render;
mod view;

pub(crate) use model::BlockView;
#[cfg(feature = "ssr")]
pub(crate) use render::shown_blocks;
pub(crate) use view::DocumentBlocks;
