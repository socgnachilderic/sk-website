//! The way into the administration, under `/admin/auth`: signing in, a sheet
//! with the form beside tracing paper where the sign-in is drawn as a
//! sequence diagram while it happens, and the setup while the site has no
//! owner. A signed-in visitor finds no form here until they sign out.

mod entrance;
mod progress;
mod sequence;
mod setup;
mod sign_in;
mod torn_edge;

pub(crate) use entrance::AdminEntrance;
use progress::Progress;
pub(crate) use setup::SetUpPage;
use sign_in::Method;
pub(crate) use sign_in::SignInPage;
use torn_edge::TornEdge;
