//! Clients in the workshop: what prospects ask for, accepted (which opens an
//! organisation's space) or declined, and the organisations with their
//! people.

mod accept;
mod clients_page;
mod decline;
mod member;
mod request;
mod requests_page;

pub(crate) use clients_page::AdminClientsPage;
pub(crate) use requests_page::AdminRequestsPage;
