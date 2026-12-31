//! Accounts: signing in with an email address or a phone number and a
//! password, a one-time code or a passkey; setting a password, registering
//! passkeys, printing the owner's recovery codes. Backed by the identity
//! bounded context.

mod api;
mod flows;
mod membership;
mod model;
mod passkey;

pub(crate) use api::{
    fetch_account, fetch_desk_access, renew_recovery_codes, request_sign_in_code, set_password,
    set_up_owner, shape_phone, sign_in_with_one_time_code, sign_in_with_password,
    sign_in_with_recovery_code, sign_out, signed_in_already,
};
pub(crate) use flows::{register_passkey, sign_in_with_passkey};
pub(crate) use membership::{
    AskToJoin, Join, JoiningView, MY_DATA_PATH, ProfileView, SaveProfile, SocialAccount,
    delete_account, fetch_joining, fetch_profile, fetch_social_accounts, remove_passkey,
};
pub(crate) use model::{
    AccessFailure, AccountView, DeskAccess, OwnerSetup, PasskeyView, PhoneShape, SetupField,
};
