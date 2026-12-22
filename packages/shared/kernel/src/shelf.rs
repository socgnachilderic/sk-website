use chrono::{DateTime, Duration, Utc};

/// Where a piece of the owner's work stands: in use, archived (kept, out of
/// the way and off the site) or in the trash, where it waits
/// [`Shelf::TRASH_DAYS`] days to be restored before it is deleted for good.
///
/// Trashing keeps whether it was archived, so restoring puts it back where
/// it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Shelf {
    archived: Option<DateTime<Utc>>,
    trashed: Option<DateTime<Utc>>,
}

/// Where a piece of work stands, without its dates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Place {
    Current,
    Archived,
    Trashed,
}

/// A move the shelf refuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ShelfError {
    /// What is in the trash is restored first, or deleted for good.
    #[error("it is in the trash")]
    InTrash,
    /// Only what is in the trash is deleted for good.
    #[error("it is not in the trash")]
    NotInTrash,
}

impl Shelf {
    /// How long the trash keeps what it holds.
    pub const TRASH_DAYS: i64 = 30;

    /// Rebuilds a shelf read back from storage.
    pub fn restore(archived: Option<DateTime<Utc>>, trashed: Option<DateTime<Utc>>) -> Self {
        Self { archived, trashed }
    }

    /// When it was archived, if it is (in the trash too).
    pub fn archived(&self) -> Option<DateTime<Utc>> {
        self.archived
    }

    /// When it went to the trash, if it is there.
    pub fn trashed(&self) -> Option<DateTime<Utc>> {
        self.trashed
    }

    pub fn place(&self) -> Place {
        match (self.archived, self.trashed) {
            (_, Some(_)) => Place::Trashed,
            (Some(_), None) => Place::Archived,
            (None, None) => Place::Current,
        }
    }

    /// Whether it is in use: neither archived nor in the trash. Only such
    /// work reaches the site's readers.
    pub fn is_current(&self) -> bool {
        self.place() == Place::Current
    }

    /// Puts it away; archiving it again changes nothing.
    ///
    /// # Errors
    ///
    /// [`ShelfError::InTrash`] when it is in the trash.
    pub fn archive(&mut self, at: DateTime<Utc>) -> Result<(), ShelfError> {
        self.refuse_trashed()?;
        self.archived.get_or_insert(at);
        Ok(())
    }

    /// Takes it out of the archive.
    ///
    /// # Errors
    ///
    /// [`ShelfError::InTrash`] when it is in the trash.
    pub fn unarchive(&mut self) -> Result<(), ShelfError> {
        self.refuse_trashed()?;
        self.archived = None;
        Ok(())
    }

    /// Sends it to the trash; trashing it again keeps the first date, so the
    /// delay before it is deleted never grows.
    pub fn trash(&mut self, at: DateTime<Utc>) {
        self.trashed.get_or_insert(at);
    }

    /// Takes it out of the trash, back where it was.
    ///
    /// # Errors
    ///
    /// [`ShelfError::NotInTrash`] when it is not in the trash.
    pub fn take_out(&mut self) -> Result<(), ShelfError> {
        self.trashed
            .take()
            .map(|_| ())
            .ok_or(ShelfError::NotInTrash)
    }

    /// Whether it may be deleted for good: only from the trash.
    ///
    /// # Errors
    ///
    /// [`ShelfError::NotInTrash`] when it is not in the trash.
    pub fn check_deletable(&self) -> Result<(), ShelfError> {
        self.trashed.map(|_| ()).ok_or(ShelfError::NotInTrash)
    }

    /// When the trash deletes it by itself, if it is there.
    pub fn deleted_at(&self) -> Option<DateTime<Utc>> {
        self.trashed
            .map(|trashed| trashed + Duration::days(Self::TRASH_DAYS))
    }

    /// Whether its time in the trash is over at `now`.
    pub fn is_due(&self, now: DateTime<Utc>) -> bool {
        self.deleted_at().is_some_and(|due| due <= now)
    }

    /// The moment before which what went to the trash is due at `now`: what
    /// a storage deletes by itself.
    pub fn due_before(now: DateTime<Utc>) -> DateTime<Utc> {
        now - Duration::days(Self::TRASH_DAYS)
    }

    fn refuse_trashed(&self) -> Result<(), ShelfError> {
        match self.trashed {
            Some(_) => Err(ShelfError::InTrash),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    fn day(day: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, day, 9, 0, 0)
            .single()
            .expect("a date")
    }

    #[test]
    fn restoring_from_the_trash_puts_it_back_where_it_was() {
        let mut shelf = Shelf::default();
        shelf.archive(day(1)).expect("archived");
        shelf.trash(day(2));
        assert_eq!(shelf.place(), Place::Trashed);

        shelf.take_out().expect("taken out");

        assert_eq!(shelf.place(), Place::Archived);
        assert_eq!(shelf.archived(), Some(day(1)));
    }

    #[test]
    fn what_is_in_the_trash_is_taken_out_before_anything_else() {
        let mut shelf = Shelf::default();
        assert_eq!(shelf.check_deletable(), Err(ShelfError::NotInTrash));
        assert_eq!(shelf.take_out(), Err(ShelfError::NotInTrash));

        shelf.trash(day(1));

        assert_eq!(shelf.archive(day(2)), Err(ShelfError::InTrash));
        assert_eq!(shelf.unarchive(), Err(ShelfError::InTrash));
        assert_eq!(shelf.check_deletable(), Ok(()));
    }

    #[test]
    fn the_trash_keeps_it_thirty_days_from_the_first_time() {
        let mut shelf = Shelf::default();
        shelf.trash(day(1));
        shelf.trash(day(5));

        assert_eq!(shelf.trashed(), Some(day(1)));
        assert!(!shelf.is_due(day(30)));
        assert!(shelf.is_due(day(31)));
        assert_eq!(Shelf::due_before(day(31)), day(1));
    }
}
