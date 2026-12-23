//! How far the drawing has gone.

use super::super::{Method, Progress};
use super::script::Script;

/// How far the drawing has gone: the arrows inked, the one the marble runs
/// along, the one that was refused, and the one being drawn, with how much
/// of it is drawn (in percent).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(in crate::app::pages::access) struct Trace {
    pub(super) inked: usize,
    pub(super) current: Option<usize>,
    pub(super) refused: Option<usize>,
    pub(super) partial: Option<(usize, u8)>,
}

impl Trace {
    fn at(inked: usize, current: Option<usize>) -> Self {
        Self {
            inked,
            current,
            ..Self::default()
        }
    }

    fn refused(inked: usize) -> Self {
        Self::refused_at(inked, inked)
    }

    fn refused_at(inked: usize, refused: usize) -> Self {
        Self {
            inked,
            refused: Some(refused),
            ..Self::default()
        }
    }

    /// The drawing for a sign-in by `method` at `progress`, the identifier
    /// typed or not, the code sent or not.
    pub(in crate::app::pages::access) fn of(
        method: Method,
        progress: Progress,
        identified: bool,
        sent: bool,
    ) -> Self {
        let waiting = identified.then_some(0);
        let all = Script::SignIn(method).messages().len();

        match (method, progress) {
            (_, Progress::Granted) => Self::at(all, None),
            (Method::Code, Progress::Idle) if sent => Self::at(3, Some(3)),
            (_, Progress::Idle) => Self::at(0, waiting),
            (Method::Code, Progress::Asking) if sent => Self::at(4, Some(4)),
            (Method::Password | Method::Code, Progress::Asking) => Self::at(1, Some(1)),
            (Method::Passkey, Progress::Asking) => Self::at(2, Some(2)),
            (Method::Password, Progress::Refused) => Self::refused(2),
            (Method::Code, Progress::Refused) if !sent => Self::refused(1),
            (Method::Code | Method::Passkey, Progress::Refused) => Self::refused(4),
        }
    }
}

impl Trace {
    /// The drawing for the setup at `progress`: while the sheet is filled
    /// in, the first arrow is drawn a part for each of the `parts` groups
    /// `filled`. A refusal comes from the identity provider (it has the
    /// email with another password) or from the site (a field).
    pub(in crate::app::pages::access) fn set_up(
        progress: Progress,
        filled: usize,
        parts: usize,
        by_provider: bool,
    ) -> Self {
        match progress {
            Progress::Idle if filled >= parts => Self::at(0, Some(0)),
            Progress::Idle => {
                let percent = u8::try_from(filled * 100 / parts.max(1)).unwrap_or(100);
                Self {
                    partial: Some((0, percent)),
                    ..Self::default()
                }
            }
            Progress::Asking => Self::at(1, Some(1)),
            Progress::Refused if by_provider => Self::refused(2),
            Progress::Refused => Self::refused_at(1, 3),
            Progress::Granted => Self::at(4, None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_setup_is_drawn_while_the_sheet_is_filled_in() {
        assert_eq!(
            Trace::set_up(Progress::Idle, 2, 4, false).partial,
            Some((0, 50))
        );
        assert_eq!(Trace::set_up(Progress::Idle, 4, 4, false).current, Some(0));
        let site = Trace::set_up(Progress::Refused, 4, 4, false);
        assert_eq!((site.inked, site.refused), (1, Some(3)));
        let provider = Trace::set_up(Progress::Refused, 4, 4, true);
        assert_eq!((provider.inked, provider.refused), (2, Some(2)));
    }

    #[test]
    fn the_marble_waits_for_an_identifier() {
        let idle = Trace::of(Method::Password, Progress::Idle, false, false);
        let named = Trace::of(Method::Password, Progress::Idle, true, false);

        assert_eq!(idle.current, None);
        assert_eq!(named.current, Some(0));
    }

    #[test]
    fn a_code_sent_inks_the_way_to_the_inbox_and_back() {
        let sent = Trace::of(Method::Code, Progress::Idle, true, true);

        assert_eq!(sent.inked, 3);
        assert_eq!(sent.current, Some(3));
    }

    #[test]
    fn a_sign_in_granted_inks_every_arrow() {
        for method in Method::ALL {
            let trace = Trace::of(method, Progress::Granted, true, true);
            assert_eq!(trace.inked, Script::SignIn(method).messages().len());
            assert_eq!(trace.current, None);
        }
    }

    #[test]
    fn a_refusal_marks_an_arrow_that_exists() {
        for method in Method::ALL {
            for sent in [false, true] {
                let trace = Trace::of(method, Progress::Refused, true, sent);
                let refused = trace.refused.expect("an arrow is refused");
                assert!(refused < Script::SignIn(method).messages().len());
            }
        }
    }
}
