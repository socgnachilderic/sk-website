//! Value objects: immutable, compared by value, valid by construction.

mod account_id;
mod birthdate;
mod display_name;
mod email;
mod job_title;
mod location;
mod person_name;
mod phone_number;

pub use account_id::AccountId;
pub use birthdate::Birthdate;
pub use display_name::DisplayName;
pub use email::Email;
pub use job_title::JobTitle;
pub use location::Location;
pub use person_name::PersonName;
pub use phone_number::PhoneNumber;
