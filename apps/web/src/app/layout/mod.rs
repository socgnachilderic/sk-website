//! The frame shared by the pages: header, footer, head metadata, and the
//! guard that waits for the owner's identity.

mod account_door;
mod desk;
mod drafting;
mod early_dock;
mod footer;
mod footer_quote;
mod header;
mod language_menu;
mod language_shell;
mod links;
mod page_meta;
mod route_progress;
mod theme_toggle;
mod with_owner;
mod workshop;

pub(crate) use desk::Desk;
pub(crate) use drafting::{DraftingAids, use_readout};
#[cfg(feature = "ssr")]
pub(crate) use early_dock::EARLY_DOCK;
pub(crate) use footer::SiteFooter;
pub(crate) use header::SiteHeader;
pub(crate) use language_menu::{LanguageMenu, PageTranslations};
pub(crate) use language_shell::LanguageShell;
pub(crate) use links::{
    GITHUB_PROFILE, HEAD_LICENCE, HEAD_SOURCE, LINKEDIN_PROFILE, PUBLIC_EMAIL, SOURCE_LICENCE,
    SOURCE_REPOSITORY, mail_to, tel_to,
};
pub(crate) use page_meta::PageMeta;
pub(crate) use route_progress::RouteProgress;
pub(crate) use theme_toggle::ThemeToggle;
pub(crate) use with_owner::WithOwner;
pub(crate) use workshop::{Section, Workshop};
