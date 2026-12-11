//! `seed` command: registers the users listed in a seed file.

use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, bail};
use identity_application::IdentityError;
use identity_application::commands::{
    RegisterSuperuser, RegisterSuperuserHandler, RegisterUser, RegisterUserHandler,
};
use identity_domain::UserProfile;
use identity_infrastructure::postgres::PgUserRepository;
use sk_kernel::CommandHandler;
use sqlx::PgPool;

use crate::seed_file::SeedFile;

pub(crate) async fn run(pool: PgPool, path: &Path) -> anyhow::Result<()> {
    let file = SeedFile::read(path)?;
    let users = Arc::new(PgUserRepository::new(pool));
    let register_user = RegisterUserHandler::new(users.clone());
    let register_superuser = RegisterSuperuserHandler::new(users);

    let mut failures = 0_usize;
    for user in &file.users {
        let profile = UserProfile::try_from(user)
            .with_context(|| format!("invalid user `{}` in {}", user.email(), path.display()))?;

        let result = if user.is_superuser {
            register_superuser
                .handle(RegisterSuperuser { profile })
                .await
        } else {
            register_user.handle(RegisterUser { profile }).await
        };

        match result {
            Ok(registered) => tracing::info!(email = %registered.email, "user registered"),
            Err(
                error
                @ (IdentityError::EmailAlreadyUsed(_) | IdentityError::SuperuserAlreadyExists),
            ) => {
                tracing::warn!(email = user.email(), "skipped: {error}");
            }
            Err(error) => {
                failures += 1;
                tracing::error!(email = user.email(), error = ?error, "registration failed");
            }
        }
    }

    if failures > 0 {
        bail!("{failures} user(s) could not be registered");
    }
    Ok(())
}
