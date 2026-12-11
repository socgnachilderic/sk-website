//! Value objects: immutable, compared by value, valid by construction.

mod birthdate;
mod email;
mod job_title;
mod location;
mod person_name;
mod phone_number;
mod user_id;

pub use birthdate::Birthdate;
pub use email::Email;
pub use job_title::JobTitle;
pub use location::Location;
pub use person_name::PersonName;
pub use phone_number::PhoneNumber;
pub use user_id::UserId;
