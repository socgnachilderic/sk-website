//! The publications of the owner's social networks put forward on the home
//! page, read from the site bounded context. Links out only: no network's
//! widget, script or tracker is ever loaded.

mod api;
mod model;

pub(crate) use api::fetch_notable_posts;
pub(crate) use model::PostView;
