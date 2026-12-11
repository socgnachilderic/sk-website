use std::sync::Arc;

use identity_domain::UserRepository;
use sk_kernel::QueryHandler;

use crate::{IdentityError, UserDto};

/// Reads the profile of the website owner (the superuser), if registered.
#[derive(Debug, Clone, Copy, Default)]
pub struct GetOwnerProfile;

#[derive(Debug)]
pub struct GetOwnerProfileHandler<R> {
    users: Arc<R>,
}

impl<R> GetOwnerProfileHandler<R> {
    pub fn new(users: Arc<R>) -> Self {
        Self { users }
    }
}

impl<R: UserRepository> QueryHandler<GetOwnerProfile> for GetOwnerProfileHandler<R> {
    type Output = Option<UserDto>;
    type Error = IdentityError;

    async fn handle(&self, _query: GetOwnerProfile) -> Result<Option<UserDto>, IdentityError> {
        let owner = self.users.find_superuser().await?;
        Ok(owner.as_ref().map(UserDto::from))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{InMemoryUserRepository, profile};
    use identity_domain::User;

    #[tokio::test]
    async fn returns_nothing_without_superuser() {
        let users = Arc::new(InMemoryUserRepository::with(vec![User::register(profile(
            "ada@example.com",
        ))]));

        let owner = GetOwnerProfileHandler::new(users)
            .handle(GetOwnerProfile)
            .await
            .expect("query succeeds");

        assert_eq!(owner, None);
    }

    #[tokio::test]
    async fn returns_the_superuser_profile() {
        let users = Arc::new(InMemoryUserRepository::with(vec![
            User::register(profile("ada@example.com")),
            User::register_superuser(profile("owner@example.com")),
        ]));

        let owner = GetOwnerProfileHandler::new(users)
            .handle(GetOwnerProfile)
            .await
            .expect("query succeeds");

        assert_eq!(owner.map(|o| o.email), Some("owner@example.com".to_owned()));
    }
}
