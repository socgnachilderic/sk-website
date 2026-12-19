//! Audience bounded context — application layer.
//!
//! Counting a page read of the public site, and the owner's report of the
//! traffic over a period, through the [`TrafficRepository`] port.
//!
//! [`TrafficRepository`]: audience_domain::TrafficRepository

mod count;
mod error;
mod report;
#[cfg(test)]
mod testing;

pub use count::{CountPageView, CountPageViewHandler, Counted};
pub use error::AudienceError;
pub use report::{GetTraffic, GetTrafficHandler, SlotDto, TrafficReport};
