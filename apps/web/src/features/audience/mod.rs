//! How much the public site is read, counted without following anyone.
//! Backed by the audience bounded context.

mod api;
mod counter;
mod model;
mod series;

pub(crate) use api::fetch_traffic;
pub(crate) use counter::TrafficCounter;
pub(crate) use model::{SlotView, TrafficView};
pub(crate) use series::{DayPoint, Series};
