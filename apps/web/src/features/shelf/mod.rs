//! Where the owner's work stands (in use, archived, in the trash) and the
//! moves between, as the workshop's lists and pages show them; the same for
//! every kind of work that has a shelf (articles, presentations).

use serde::{Deserialize, Serialize};

/// Where a piece of work stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(crate) enum ShelfPlace {
    Current,
    Archived,
    Trashed,
}

/// A move on the shelf the owner asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum ShelfMove {
    Archive,
    Unarchive,
    Trash,
    Restore,
    /// For good, from the trash only.
    Delete,
}

#[cfg(feature = "ssr")]
impl ShelfPlace {
    /// Whether a list's filter keeps work standing here: the archive and
    /// the trash have their own, every other filter shows work in use.
    pub(crate) fn kept_by(self, filter: &str) -> bool {
        match filter {
            ARCHIVED => self == Self::Archived,
            TRASH => self == Self::Trashed,
            _ => self == Self::Current,
        }
    }
}

/// The filters of the archive and of the trash, in every list with a shelf.
pub(crate) const ARCHIVED: &str = "archived";
pub(crate) const TRASH: &str = "trash";

#[cfg(feature = "ssr")]
impl From<sk_kernel::Place> for ShelfPlace {
    fn from(place: sk_kernel::Place) -> Self {
        match place {
            sk_kernel::Place::Current => Self::Current,
            sk_kernel::Place::Archived => Self::Archived,
            sk_kernel::Place::Trashed => Self::Trashed,
        }
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;

    #[test]
    fn the_archive_and_the_trash_keep_to_their_own_filter() {
        assert!(ShelfPlace::Current.kept_by("published"));
        assert!(!ShelfPlace::Archived.kept_by("all"));
        assert!(ShelfPlace::Archived.kept_by(ARCHIVED));
        assert!(!ShelfPlace::Trashed.kept_by(ARCHIVED));
        assert!(ShelfPlace::Trashed.kept_by(TRASH));
    }
}
