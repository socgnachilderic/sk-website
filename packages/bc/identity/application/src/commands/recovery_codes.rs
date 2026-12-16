use std::sync::Arc;

use chrono::Utc;
use identity_domain::access::{AccessRepository, RecoveryCode, RecoveryCodes};
use identity_domain::value_objects::AccountId;
use sk_kernel::{Actor, CommandHandler, Grant};

use crate::IdentityError;

/// Prints a new set of recovery codes for the owner; the previous ones stop
/// working.
#[derive(Debug, Clone)]
pub struct RenewRecoveryCodes {
    pub actor: Actor,
}

#[derive(Debug)]
pub struct RenewRecoveryCodesHandler<X> {
    access: Arc<X>,
}

impl<X> RenewRecoveryCodesHandler<X> {
    pub fn new(access: Arc<X>) -> Self {
        Self { access }
    }
}

impl<X: AccessRepository> CommandHandler<RenewRecoveryCodes> for RenewRecoveryCodesHandler<X> {
    type Output = Vec<String>;
    type Error = IdentityError;

    async fn handle(&self, command: RenewRecoveryCodes) -> Result<Vec<String>, IdentityError> {
        let owner = AccountId::from_uuid(command.actor.require(Grant::Owner)?);
        let codes = RecoveryCodes::generate();
        self.access
            .replace_recovery_codes(owner, &codes.hashes(), Utc::now())
            .await?;
        Ok(codes.codes().iter().map(RecoveryCode::printed).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::InMemoryAccessRepository;

    #[tokio::test]
    async fn the_owner_renews_every_code() {
        let access = Arc::new(InMemoryAccessRepository::default());
        let owner = AccountId::generate();
        let actor = Actor::Account {
            id: *owner.as_uuid(),
            grants: vec![Grant::Owner],
        };
        let handler = RenewRecoveryCodesHandler::new(access.clone());

        let first = handler
            .handle(RenewRecoveryCodes {
                actor: actor.clone(),
            })
            .await
            .expect("codes");
        let second = handler
            .handle(RenewRecoveryCodes { actor })
            .await
            .expect("codes");

        assert_eq!(second.len(), 10);
        assert_ne!(first, second);
        assert_eq!(
            access.unused_recovery_codes(owner).await.expect("count"),
            10
        );
    }

    #[tokio::test]
    async fn only_the_owner_renews_codes() {
        let handler = RenewRecoveryCodesHandler::new(Arc::new(InMemoryAccessRepository::default()));
        let member = Actor::Account {
            id: uuid::Uuid::new_v4(),
            grants: vec![],
        };

        for actor in [Actor::Visitor, member] {
            let result = handler.handle(RenewRecoveryCodes { actor }).await;
            assert!(matches!(result, Err(IdentityError::AccessDenied(_))));
        }
    }
}
