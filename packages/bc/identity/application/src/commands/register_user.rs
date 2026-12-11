use std::sync::Arc;

use identity_domain::{User, UserProfile, UserRepository};
use sk_kernel::CommandHandler;

use crate::{IdentityError, UserDto};

/// Registers a new member. Each email address belongs to one user only.
#[derive(Debug, Clone)]
pub struct RegisterUser {
    pub profile: UserProfile,
}

#[derive(Debug)]
pub struct RegisterUserHandler<R> {
    users: Arc<R>,
}

impl<R> RegisterUserHandler<R> {
    pub fn new(users: Arc<R>) -> Self {
        Self { users }
    }
}

impl<R: UserRepository> CommandHandler<RegisterUser> for RegisterUserHandler<R> {
    type Output = UserDto;
    type Error = IdentityError;

    async fn handle(&self, command: RegisterUser) -> Result<UserDto, IdentityError> {
        let email = &command.profile.email;
        if self.users.find_by_email(email).await?.is_some() {
            return Err(IdentityError::EmailAlreadyUsed(email.clone()));
        }

        let user = User::register(command.profile);
        self.users.insert(&user).await?;

        Ok(UserDto::from(&user))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{InMemoryUserRepository, profile};

    #[tokio::test]
    async fn registers_a_member() {
        let users = Arc::new(InMemoryUserRepository::default());
        let handler = RegisterUserHandler::new(users.clone());

        let user = handler
            .handle(RegisterUser {
                profile: profile("ada@example.com"),
            })
            .await
            .expect("registration succeeds");

        assert_eq!(user.email, "ada@example.com");
        assert!(!user.is_superuser);
        assert_eq!(users.len(), 1);
    }

    #[tokio::test]
    async fn rejects_an_email_already_used() {
        let users = Arc::new(InMemoryUserRepository::default());
        let handler = RegisterUserHandler::new(users.clone());
        let command = RegisterUser {
            profile: profile("ada@example.com"),
        };
        handler
            .handle(command.clone())
            .await
            .expect("first registration succeeds");

        let result = handler.handle(command).await;

        assert!(matches!(result, Err(IdentityError::EmailAlreadyUsed(_))));
        assert_eq!(users.len(), 1);
    }
}
