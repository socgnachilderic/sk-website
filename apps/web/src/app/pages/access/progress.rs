//! Where a sign-in, or a setup, stands.

/// Where a sign-in stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Progress {
    Idle,
    Asking,
    Refused,
    Granted,
}
