use std::sync::Arc;

use sk_kernel::{Person, PersonalRecords, Records, RepositoryError, SearchIndex};

use super::RECRUITERS;

/// The directory's share of what the site keeps about a person: the entry
/// that suggests them to the owner. It repeats their account, so there is
/// nothing more to hand them.
#[derive(Debug)]
pub struct DirectoryRecords<S> {
    index: Arc<S>,
}

impl<S> DirectoryRecords<S> {
    pub fn new(index: Arc<S>) -> Self {
        Self { index }
    }
}

impl<S: SearchIndex> PersonalRecords for DirectoryRecords<S> {
    fn gather(
        &self,
        _person: &Person,
    ) -> impl Future<Output = Result<Records, RepositoryError>> + Send {
        std::future::ready(Ok(Records::new()))
    }

    async fn erase(&self, person: &Person) -> Result<(), RepositoryError> {
        self.index
            .remove(RECRUITERS, &person.account.to_string())
            .await
    }
}
