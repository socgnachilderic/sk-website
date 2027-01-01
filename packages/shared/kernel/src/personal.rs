use std::future::Future;

use uuid::Uuid;

use crate::RepositoryError;

/// Someone as the contexts know them: by their account, and for what was
/// written before they had one, by their address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    pub account: Uuid,
    pub first_name: String,
    pub last_name: String,
    /// The name they chose to appear under, or their own.
    pub shown_name: String,
    pub email: String,
}

impl Person {
    pub fn full_name(&self) -> String {
        format!("{} {}", self.first_name, self.last_name)
    }
}

/// What a context keeps about a person, by name.
pub type Records = serde_json::Map<String, serde_json::Value>;

/// What a context keeps about people besides their account. Everyone may
/// take a copy of it, or have it erased: a context that keeps something
/// about someone implements this port, and nothing is forgotten.
pub trait PersonalRecords: Send + Sync {
    /// Everything kept about `person`, for them to read.
    fn gather(
        &self,
        person: &Person,
    ) -> impl Future<Output = Result<Records, RepositoryError>> + Send;

    /// `person` changed their name: the copies kept follow.
    fn rename(&self, _person: &Person) -> impl Future<Output = Result<(), RepositoryError>> + Send {
        std::future::ready(Ok(()))
    }

    /// Erases what is kept about `person`, and takes their name off what
    /// must stay (a project's history). Done twice, it changes nothing more.
    fn erase(&self, person: &Person) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}

/// Two contexts' shares make one, in order.
impl<A: PersonalRecords, B: PersonalRecords> PersonalRecords for (A, B) {
    async fn gather(&self, person: &Person) -> Result<Records, RepositoryError> {
        let mut records = self.0.gather(person).await?;
        records.extend(self.1.gather(person).await?);
        Ok(records)
    }

    async fn rename(&self, person: &Person) -> Result<(), RepositoryError> {
        self.0.rename(person).await?;
        self.1.rename(person).await
    }

    async fn erase(&self, person: &Person) -> Result<(), RepositoryError> {
        self.0.erase(person).await?;
        self.1.erase(person).await
    }
}
