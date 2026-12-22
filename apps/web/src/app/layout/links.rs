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

/// The `tel:` address of a phone number as it is written. The owner's
/// number is never public: only recruiters receive it (`server::owner`).
pub(crate) fn tel_to(phone: &str) -> String {
    let digits: String = phone
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '+')
        .collect();
    format!("tel:{digits}")
}

/// The licence of the repository: all rights reserved.
pub(crate) const SOURCE_LICENCE: &str =
    "https://github.com/socgnachilderic/sk-website/blob/main/LICENSE";

/// The work the 3D character's head comes from, and its licence (CC BY 4.0
/// asks for this credit).
pub(crate) const HEAD_SOURCE: &str =
    "https://sketchfab.com/3d-models/base-mesh-01-7fd03337ae85486192094b506722375c";
pub(crate) const HEAD_LICENCE: &str = "https://creativecommons.org/licenses/by/4.0/";
