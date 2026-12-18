//! The owner's public addresses, published with their consent: one place
//! for every page that points to them.

pub(crate) const GITHUB_PROFILE: &str = "https://github.com/socgnachilderic";
pub(crate) const LINKEDIN_PROFILE: &str = "https://www.linkedin.com/in/childeric-socgna/";
pub(crate) const PUBLIC_EMAIL: &str = "socgnachilderic@proton.me";
pub(crate) const SOURCE_REPOSITORY: &str = "https://github.com/socgnachilderic/sk-website";

/// The `mailto:` address of [`PUBLIC_EMAIL`].
pub(crate) fn mail_to() -> String {
    format!("mailto:{PUBLIC_EMAIL}")
}
