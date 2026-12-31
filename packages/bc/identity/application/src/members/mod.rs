//! Members: a visitor becomes one with an address they prove is theirs, by
//! a link sent to it or through an account held elsewhere; anyone then keeps their
//! own account, takes a copy of what the site knows about them, or leaves.

mod account;
mod join;
#[cfg(test)]
mod tests;

pub use account::{
    AccountHandler, DeleteAccount, GatherMyData, GetMyProfile, ProfileDto, RemovePasskey,
    UpdateProfile,
};
pub use join::{
    AskToJoin, EnterWithProvider, Entered, EraseOldSignUps, Join, MembershipHandler, PreviewSignUp,
    SignUpPreview,
};
