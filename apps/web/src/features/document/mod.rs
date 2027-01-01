//! Documents as readers see them: the blocks of a case study or an article,
//! ready to show, and the one component that draws them; and the block
//! editor, which draws its blocks with the same elements and classes
//! (`.prose`), so what the owner writes is what is published.

pub(crate) mod editor;
#[cfg(all(test, feature = "ssr"))]
mod likeness;
mod model;
mod preview;
#[cfg(feature = "ssr")]
mod render;
mod view;

pub(crate) use model::BlockView;
pub(crate) use preview::{Preview, Problem, draw_block, list_technologies};
#[cfg(feature = "ssr")]
pub(crate) use render::{name_technologies, shown_blocks, technology_named};
pub(crate) use view::{DocumentBlocks, ReaderBlocks};
