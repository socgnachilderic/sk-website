use std::sync::Arc;

use identity_domain::{User, UserProfile, UserRepository};
use sk_kernel::CommandHandler;

use crate::{IdentityError, UserDto};

/// Registers the owner of the website. There can be only one superuser.
#[derive(Debug, Clone)]
pub struct RegisterSuperuser {
    pub profile: UserProfile,
}

#[derive(Debug)]
pub struct RegisterSuperuserHandler<R> {
    users: Arc<R>,
}

impl<R> RegisterSuperuserHandler<R> {
    pub fn new(users: Arc<R>) -> Self {
        Self { users }
    }
}

impl<R: UserRepository> CommandHandler<RegisterSuperuser> for RegisterSuperuserHandler<R> {
    type Output = UserDto;
    type Error = IdentityError;

    async fn handle(&self, command: RegisterSuperuser) -> Result<UserDto, IdentityError> {
        if self.users.find_superuser().await?.is_some() {
            return Err(IdentityError::SuperuserAlreadyExists);
        }

        let email = &command.profile.email;
        if self.users.find_by_email(email).await?.is_some() {
            return Err(IdentityError::EmailAlreadyUsed(email.clone()));
        }

        let user = User::register_superuser(command.profile);
        self.users.insert(&user).await?;

        Ok(UserDto::from(&user))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{RegisterUser, RegisterUserHandler};
    use crate::testing::{InMemoryUserRepository, profile};

    #[tokio::test]
    async fn registers_the_superuser() {
        let users = Arc::new(InMemoryUserRepository::default());
        let handler = RegisterSuperuserHandler::new(users);

        let user = handler
            .handle(RegisterSuperuser {
                profile: profile("owner@example.com"),
            })
            .await
            .expect("registration succeeds");

        assert!(user.is_superuser);
    }

    #[tokio::test]
    async fn refuses_a_second_superuser() {
        let users = Arc::new(InMemoryUserRepository::default());
        let handler = RegisterSuperuserHandler::new(users.clone());
        handler
            .handle(RegisterSuperuser {
                profile: profile("owner@example.com"),
            })
            .await
            .expect("first superuser is registered");

        let result = handler
            .handle(RegisterSuperuser {
                profile: profile("other@example.com"),
            })
            .await;

        assert!(matches!(result, Err(IdentityError::SuperuserAlreadyExists)));
        assert_eq!(users.len(), 1);
    }

    #[tokio::test]
    async fn refuses_an_email_used_by_a_member() {
        let users = Arc::new(InMemoryUserRepository::default());
        RegisterUserHandler::new(users.clone())
            .handle(RegisterUser {
                profile: profile("ada@example.com"),
            })
            .await
            .expect("member is registered");

        let result = RegisterSuperuserHandler::new(users)
            .handle(RegisterSuperuser {
                profile: profile("ada@example.com"),
            })
            .await;

        assert!(matches!(result, Err(IdentityError::EmailAlreadyUsed(_))));
    }
}
