mod access;
mod account_page;
mod admin_availability_page;
mod format;
mod home;
mod not_found_page;
mod projects;
mod resume;
mod unavailable_page;

pub(crate) use access::{AdminEntrance, SetUpPage, SignInPage};
pub(crate) use account_page::AccountPage;
pub(crate) use admin_availability_page::AdminAvailabilityPage;
pub(crate) use home::HomePage;
pub(crate) use not_found_page::NotFoundPage;
pub(crate) use projects::{CaseStudyPage, ProjectsPage, TechnologyPage};
pub(crate) use resume::ResumePage;
pub(crate) use unavailable_page::UnavailablePage;
