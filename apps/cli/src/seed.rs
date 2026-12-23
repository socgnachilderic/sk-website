//! `seed` command: registers the accounts listed in a seed file; the one
//! marked `is_superuser` becomes the owner.

use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, bail};
use identity_application::IdentityError;
use identity_application::commands::{
    RegisterMember, RegisterMemberHandler, RegisterOwner, RegisterOwnerHandler,
};
use identity_domain::Profile;
use identity_infrastructure::postgres::PgAccountRepository;
use sk_kernel::CommandHandler;
use sqlx::PgPool;

use crate::seed_file::SeedFile;

pub(crate) async fn run(pool: PgPool, path: &Path) -> anyhow::Result<()> {
    let file = SeedFile::read(path)?;
    let users = Arc::new(PgAccountRepository::new(pool));
    let register_member = RegisterMemberHandler::new(users.clone());
    let register_owner = RegisterOwnerHandler::new(users);

    let mut failures = 0_usize;

    for user in &file.users {
        let profile = Profile::try_from(user)
            .with_context(|| format!("invalid user `{}` in {}", user.email(), path.display()))?;

        let result = if user.is_superuser {
            register_owner.handle(RegisterOwner { profile }).await
        } else {
            register_member.handle(RegisterMember { profile }).await
        };

        match result {
            Ok(registered) => tracing::info!(email = %registered.email, "user registered"),
            Err(
                error @ (IdentityError::EmailAlreadyUsed(_) | IdentityError::OwnerAlreadyExists),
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
