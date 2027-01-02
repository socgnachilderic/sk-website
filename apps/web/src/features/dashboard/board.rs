//! Draws the dashboard from what the use cases return: a pure function of
//! the presentations, what was sent from them, the invitations, the visits
//! and the moment, so that every rule is tested without a database.

use std::cmp::Reverse;

use chrono::{DateTime, Duration, Utc};
use client_application::ContactRequestDto;
use identity_application::invitations::InvitationDto;
use resume_application::presentation::PresentationDto;
use resume_application::sent::SentSummaryDto;
use sk_kernel::Place;

use super::model::{
    CircuitView, DashboardView, EntryView, Event, ReadView, ReaderMark, SiteView, TodoView,
};
use crate::features::invitations::SpotRead;
use crate::shared::i18n::{Date, Moment};

/// A visit this recent makes a return worth telling.
const RECENT: Duration = Duration::days(7);
/// An access ending this soon is worth extending.
const ENDING: Duration = Duration::days(7);
/// A link unopened this long is worth sending again.
const UNOPENED: Duration = Duration::days(2);
/// Lines of the journal.
const JOURNAL: usize = 6;

/// Everything the dashboard is drawn from.
#[derive(Debug)]
pub(crate) struct Ledger {
    pub(crate) presentations: Vec<PresentationDto>,
    /// What was sent, with the presentation it was sent from.
    pub(crate) sent: Vec<(String, SentSummaryDto)>,
    pub(crate) invitations: Vec<InvitationDto>,
    pub(crate) site: SiteView,
    pub(crate) waiting: Waiting,
}

/// The people who wrote and wait for the owner.
#[derive(Debug, Default)]
pub(crate) struct Waiting {
    /// Every request, answered or not.
    pub(crate) requests: Vec<ContactRequestDto>,
    pub(crate) threads: Vec<UnreadThread>,
    /// Comments waiting to be published.
    pub(crate) comments: usize,
    /// Comments readers reported.
    pub(crate) reported: usize,
}

/// A project's thread, and how much of it the owner has not read.
#[derive(Debug)]
pub(crate) struct UnreadThread {
    pub(crate) project: String,
    pub(crate) name: String,
    pub(crate) organisation: String,
    pub(crate) count: usize,
}

/// An invitation with the visits made through it, the latest first.
struct Followed<'a> {
    invitation: &'a InvitationDto,
    /// The presentation it was sent from.
    presentation: Option<&'a str>,
    title: &'a str,
    visits: Vec<DateTime<Utc>>,
}

impl Followed<'_> {
    fn live(&self) -> bool {
        matches!(self.invitation.state, "sent" | "opened")
    }

    fn last_visit(&self) -> Option<DateTime<Utc>> {
        self.visits.first().copied()
    }
}

/// Draws the dashboard as it stands at `now`.
pub(crate) fn draw(ledger: &Ledger, now: DateTime<Utc>) -> DashboardView {
    let followed = follow(ledger);
    DashboardView {
        now: Moment::from(now),
        circuit: circuit(ledger, &followed),
        todo: todo(ledger, &followed, now),
        journal: journal(ledger, &followed),
        site: ledger.site.clone(),
        visits: visits(&followed),
        reads: reads(ledger, &followed),
    }
}

fn visits(followed: &[Followed<'_>]) -> Vec<Moment> {
    let mut visits: Vec<Moment> = followed
        .iter()
        .flat_map(|followed| followed.visits.iter().copied().map(Moment::from))
        .collect();
    visits.sort_unstable_by(|a, b| b.cmp(a));
    visits
}

fn reads(ledger: &Ledger, followed: &[Followed<'_>]) -> Vec<ReadView> {
    let mut reads: Vec<ReadView> = followed
        .iter()
        .filter_map(|followed| {
            let (_, sent) = ledger
                .sent
                .iter()
                .find(|(_, sent)| sent.id == followed.invitation.resource)?;
            let spots = SpotRead::of(sent, followed.invitation.account);
            Some(ReadView {
                invitation: followed.invitation.id.clone(),
                recruiter: followed.invitation.recruiter.clone(),
                company: followed.invitation.company.clone(),
                title: followed.title.to_owned(),
                live: followed.live(),
                visits: followed.visits.len(),
                last: followed.last_visit().map(Moment::from),
                spots,
            })
        })
        .collect();
    reads.sort_by_key(|read| Reverse(read.last));
    reads
}

fn follow(ledger: &Ledger) -> Vec<Followed<'_>> {
    ledger
        .invitations
        .iter()
        .map(|invitation| {
            let sent = ledger
                .sent
                .iter()
                .find(|(_, sent)| sent.id == invitation.resource);
            let mut visits: Vec<DateTime<Utc>> = sent
                .into_iter()
                .flat_map(|(_, sent)| &sent.views)
                .filter(|view| view.account == invitation.account)
                .map(|view| view.viewed_at)
                .collect();
            visits.sort_unstable_by(|a, b| b.cmp(a));
            Followed {
                invitation,
                presentation: sent.map(|(presentation, _)| presentation.as_str()),
                title: sent.map_or(invitation.label.as_str(), |(_, sent)| sent.title.as_str()),
                visits,
            }
        })
        .collect()
}

fn circuit(ledger: &Ledger, followed: &[Followed<'_>]) -> CircuitView {
    let mut returning: Vec<&Followed<'_>> = followed
        .iter()
        .filter(|followed| followed.visits.len() > 1)
        .collect();
    returning.sort_unstable_by_key(|followed| Reverse(followed.last_visit()));
    CircuitView {
        composed: ledger
            .presentations
            .iter()
            .filter(|presentation| presentation.place != Place::Trashed)
            .count(),
        never_sent: never_sent(ledger).count(),
        invitations: followed.len(),
        waiting: followed
            .iter()
            .filter(|followed| followed.invitation.state == "sent")
            .map(|followed| short_name(&followed.invitation.recruiter))
            .collect(),
        opened: followed
            .iter()
            .filter(|followed| followed.invitation.opened_at.is_some())
            .count(),
        reread: returning.len(),
        readers: returning
            .iter()
            .map(|followed| ReaderMark {
                name: short_name(&followed.invitation.recruiter),
                live: followed.live(),
            })
            .collect(),
    }
}

fn never_sent(ledger: &Ledger) -> impl Iterator<Item = &PresentationDto> {
    ledger
        .presentations
        .iter()
        // Archived or in the trash, it no longer waits to be sent.
        .filter(|presentation| presentation.place == Place::Current)
        .filter(|presentation| !ledger.sent.iter().any(|(from, _)| *from == presentation.id))
}

fn todo(ledger: &Ledger, followed: &[Followed<'_>], now: DateTime<Utc>) -> Vec<TodoView> {
    let today = Date::from(now);
    let mut returns: Vec<&Followed<'_>> = followed
        .iter()
        .filter(|followed| {
            followed.visits.len() > 1
                && followed
                    .last_visit()
                    .is_some_and(|last| now - last <= RECENT)
        })
        .collect();
    returns.sort_unstable_by_key(|followed| Reverse(followed.last_visit()));
    let mut ending: Vec<&Followed<'_>> = followed
        .iter()
        .filter(|followed| {
            let left = followed.invitation.expires_at - now;
            followed.live() && left > Duration::zero() && left <= ENDING
        })
        .collect();
    ending.sort_unstable_by_key(|followed| followed.invitation.expires_at);
    let mut unopened: Vec<&Followed<'_>> = followed
        .iter()
        .filter(|followed| {
            followed.invitation.state == "sent" && now - followed.invitation.created_at >= UNOPENED
        })
        .collect();
    unopened.sort_unstable_by_key(|followed| followed.invitation.created_at);

    let returns = returns.into_iter().filter_map(|followed| {
        Some(TodoView::Reread {
            presentation: followed.presentation?.to_owned(),
            recruiter: followed.invitation.recruiter.clone(),
            title: followed.title.to_owned(),
            company: followed.invitation.company.clone(),
            visits: followed.visits.len(),
            last: Date::from(followed.last_visit()?),
        })
    });
    let ending = ending.into_iter().map(|followed| {
        let expires = Date::from(followed.invitation.expires_at);
        TodoView::Expiring {
            invitation: followed.invitation.id.clone(),
            recruiter: followed.invitation.recruiter.clone(),
            company: followed.invitation.company.clone(),
            expires,
            days_left: expires.epoch_days() - today.epoch_days(),
        }
    });
    let unopened = unopened.into_iter().map(|followed| TodoView::Unopened {
        invitation: followed.invitation.id.clone(),
        recruiter: followed.invitation.recruiter.clone(),
        company: followed.invitation.company.clone(),
        invited: Date::from(followed.invitation.created_at),
    });
    let drafts = never_sent(ledger).map(|presentation| TodoView::NeverSent {
        presentation: presentation.id.clone(),
        title: presentation.title.clone(),
    });
    let unstated = (!ledger.site.availability_stated).then_some(TodoView::Unstated);
    waiting(&ledger.waiting)
        .chain(returns)
        .chain(ending)
        .chain(unopened)
        .chain(drafts)
        .chain(unstated)
        .collect()
}

/// Who waits for an answer: a prospect first, the one who has waited the
/// longest before the others, then the clients, then the readers.
fn waiting(waiting: &Waiting) -> impl Iterator<Item = TodoView> {
    let mut requests: Vec<&ContactRequestDto> = waiting
        .requests
        .iter()
        .filter(|request| request.state == "received")
        .collect();
    requests.sort_unstable_by_key(|request| request.received_at);
    let requests = requests.into_iter().map(|request| TodoView::Request {
        person: format!("{} {}", request.first_name, request.last_name),
        company: request.company.clone(),
        received: Date::from(request.received_at),
    });
    let threads = waiting
        .threads
        .iter()
        .filter(|thread| thread.count > 0)
        .map(|thread| TodoView::Messages {
            project: thread.project.clone(),
            name: thread.name.clone(),
            organisation: thread.organisation.clone(),
            count: thread.count,
        });
    let reported = (waiting.reported > 0).then_some(TodoView::Reported {
        count: waiting.reported,
    });
    let comments = (waiting.comments > 0).then_some(TodoView::Comments {
        count: waiting.comments,
    });
    requests.chain(threads).chain(reported).chain(comments)
}

fn journal(ledger: &Ledger, followed: &[Followed<'_>]) -> Vec<EntryView> {
    let mut events: Vec<(DateTime<Utc>, Event)> = Vec::new();

    for (_, sent) in &ledger.sent {
        events.push((
            sent.sent_at,
            Event::Frozen {
                title: sent.title.clone(),
            },
        ));
    }

    for followed in followed {
        events.push((
            followed.invitation.created_at,
            Event::Invited {
                recruiter: followed.invitation.recruiter.clone(),
                company: followed.invitation.company.clone(),
            },
        ));

        for visit in &followed.visits {
            events.push((
                *visit,
                Event::Read {
                    recruiter: followed.invitation.recruiter.clone(),
                    title: followed.title.to_owned(),
                    latest: false,
                },
            ));
        }
    }

    // The latest first; an invitation after the freeze it comes with.
    events.sort_by(|(a, first), (b, second)| b.cmp(a).then_with(|| rank(first).cmp(&rank(second))));

    if let Some((_, Event::Read { latest, .. })) = events
        .iter_mut()
        .find(|(_, event)| matches!(event, Event::Read { .. }))
    {
        *latest = true;
    }

    events
        .into_iter()
        .take(JOURNAL)
        .map(|(moment, event)| EntryView {
            at: Moment::from(moment),
            event,
        })
        .collect()
}

/// Among events at the same moment, which is told first.
fn rank(event: &Event) -> u8 {
    match event {
        Event::Read { .. } => 0,
        Event::Invited { .. } => 1,
        Event::Frozen { .. } => 2,
    }
}

/// « Ada M. » for « Ada Martin ».
fn short_name(full: &str) -> String {
    let mut words = full.split_whitespace();
    let first = words.next().unwrap_or_default();

    match words.next().and_then(|last| last.chars().next()) {
        Some(initial) => format!("{first} {}.", initial.to_uppercase()),
        None => first.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;
    use resume_application::sent::ViewDto;
    use sk_kernel::Language;
    use uuid::Uuid;

    use super::*;

    fn at(day: u32, hour: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, day, hour, 0, 0)
            .single()
            .expect("a valid moment")
    }

    fn presentation(id: &str, title: &str) -> PresentationDto {
        PresentationDto {
            id: id.to_owned(),
            language: Language::French,
            title: title.to_owned(),
            hook: None,
            selections: Vec::new(),
            place: Place::Current,
            deleted_at: None,
        }
    }

    fn invitation(recruiter: &str, resource: Uuid, state: &'static str) -> InvitationDto {
        InvitationDto {
            id: Uuid::new_v4().to_string(),
            resource,
            label: "label".to_owned(),
            company: Some("Acme".to_owned()),
            account: Uuid::new_v4(),
            recruiter: recruiter.to_owned(),
            email: "someone@example.com".to_owned(),
            created_at: at(10, 9),
            expires_at: at(31, 23),
            opened_at: (state == "opened").then(|| at(10, 12)),
            state,
        }
    }

    fn sent(id: Uuid, title: &str, views: Vec<ViewDto>) -> SentSummaryDto {
        SentSummaryDto {
            id,
            title: title.to_owned(),
            sent_at: at(10, 9),
            views,
            downloads: Vec::new(),
            spots: Vec::new(),
            readings: Vec::new(),
        }
    }

    /// Two presentations, one sent to Ada (who came back) and Jonas (who
    /// never opened his link).
    fn ledger() -> Ledger {
        let snapshot = Uuid::new_v4();
        let ada = invitation("Ada Martin", snapshot, "opened");
        let jonas = invitation("Jonas Weber", snapshot, "sent");
        let views = vec![
            ViewDto {
                account: ada.account,
                viewed_at: at(17, 18),
            },
            ViewDto {
                account: ada.account,
                viewed_at: at(18, 9),
            },
        ];
        Ledger {
            presentations: vec![
                presentation("acme", "Backend chez Acme"),
                presentation("fintech", "Lead technique"),
            ],
            sent: vec![(
                "acme".to_owned(),
                sent(snapshot, "Backend chez Acme", views),
            )],
            invitations: vec![ada, jonas],
            site: SiteView {
                availability_stated: true,
                case_studies: 5,
                catalogue: 14,
                books: 3,
            },
            waiting: Waiting::default(),
        }
    }

    #[test]
    fn the_circuit_counts_each_step() {
        let board = draw(&ledger(), at(18, 12));
        let circuit = board.circuit;
        assert_eq!((circuit.composed, circuit.never_sent), (2, 1));
        assert_eq!(
            (circuit.invitations, circuit.opened, circuit.reread),
            (2, 1, 1)
        );
        assert_eq!(circuit.waiting, vec!["Jonas W.".to_owned()]);
        assert_eq!(circuit.readers[0].name, "Ada M.");
        assert!(circuit.readers[0].live);
        assert_eq!(circuit.opened_share(), Some(50));
    }

    #[test]
    fn a_recent_return_comes_first_then_the_rest_in_order() {
        let board = draw(&ledger(), at(18, 12));
        let kinds: Vec<&str> = board
            .todo
            .iter()
            .map(|todo| match todo {
                TodoView::Request { .. }
                | TodoView::Messages { .. }
                | TodoView::Reported { .. }
                | TodoView::Comments { .. } => "someone waits",
                TodoView::Reread { .. } => "reread",
                TodoView::Expiring { .. } => "expiring",
                TodoView::Unopened { .. } => "unopened",
                TodoView::NeverSent { .. } => "never sent",
                TodoView::Unstated => "unstated",
            })
            .collect();
        assert_eq!(kinds, ["reread", "unopened", "never sent"]);

        let TodoView::Reread { visits, last, .. } = &board.todo[0] else {
            panic!("a return first");
        };

        assert_eq!((*visits, last.day), (2, 18));
    }

    #[test]
    fn whoever_waits_for_an_answer_comes_before_the_applications() {
        let request = |name: &str, day, state| ContactRequestDto {
            id: name.to_owned(),
            first_name: name.to_owned(),
            last_name: "Hopper".to_owned(),
            email: "someone@example.com".to_owned(),
            company: None,
            need: "A tool".to_owned(),
            language: Language::English,
            received_at: at(day, 9),
            state,
            decided_at: None,
            organisation: None,
        };
        let thread = |project: &str, count| UnreadThread {
            project: project.to_owned(),
            name: "Stock".to_owned(),
            organisation: "Acme".to_owned(),
            count,
        };
        let mut ledger = ledger();
        ledger.waiting = Waiting {
            requests: vec![
                request("Late", 17, "received"),
                request("Early", 12, "received"),
                request("Answered", 11, "accepted"),
            ],
            threads: vec![thread("read", 0), thread("unread", 2)],
            comments: 3,
            reported: 1,
        };

        let board = draw(&ledger, at(18, 12));

        assert!(
            matches!(&board.todo[0], TodoView::Request { person, .. } if person == "Early Hopper")
        );
        assert!(
            matches!(&board.todo[1], TodoView::Request { person, .. } if person == "Late Hopper")
        );
        assert!(
            matches!(&board.todo[2], TodoView::Messages { project, count: 2, .. } if project == "unread")
        );
        assert_eq!(board.todo[3], TodoView::Reported { count: 1 });
        assert_eq!(board.todo[4], TodoView::Comments { count: 3 });
        assert!(matches!(&board.todo[5], TodoView::Reread { .. }));
    }

    #[test]
    fn an_old_return_and_a_fresh_link_are_left_alone() {
        let mut fresh = ledger();
        fresh.sent[0].1.views.clear();
        let board = draw(&fresh, at(11, 12));
        assert!(
            board
                .todo
                .iter()
                .all(|todo| matches!(todo, TodoView::NeverSent { .. }))
        );
        let later = draw(&ledger(), at(30, 12));
        assert!(
            !later
                .todo
                .iter()
                .any(|todo| matches!(todo, TodoView::Reread { .. }))
        );
    }

    #[test]
    fn an_access_ending_within_a_week_is_to_extend() {
        let board = draw(&ledger(), at(28, 12));
        let ending: Vec<i64> = board
            .todo
            .iter()
            .filter_map(|todo| match todo {
                TodoView::Expiring { days_left, .. } => Some(*days_left),
                _ => None,
            })
            .collect();
        assert_eq!(ending, [3, 3]);
    }

    #[test]
    fn an_unstated_availability_is_to_state() {
        let mut ledger = ledger();
        ledger.site.availability_stated = false;
        let board = draw(&ledger, at(18, 12));
        assert_eq!(board.todo.last(), Some(&TodoView::Unstated));
    }

    #[test]
    fn the_journal_tells_the_latest_first_and_marks_the_last_visit() {
        let board = draw(&ledger(), at(18, 12));
        let first = &board.journal[0];
        assert_eq!(first.at.utc().day.day, 18);
        assert!(
            matches!(&first.event, Event::Read { latest: true, recruiter, .. } if recruiter == "Ada Martin")
        );
        assert!(matches!(
            &board.journal[1].event,
            Event::Read { latest: false, .. }
        ));
        // The freeze and both invitations share a moment: invitations first.
        let tail: Vec<bool> = board.journal[2..]
            .iter()
            .map(|entry| matches!(entry.event, Event::Frozen { .. }))
            .collect();
        assert_eq!(tail, [false, false, true]);
    }

    #[test]
    fn each_reader_s_time_is_told_part_by_part() {
        use resume_application::sent::{ReadingDto, SpotDto};

        let mut ledger = ledger();
        let ada = ledger.invitations[0].account;
        let (_, sent) = &mut ledger.sent[0];
        sent.spots = vec![
            SpotDto {
                spot: "hook".to_owned(),
                kind: "hook",
                title: String::new(),
            },
            SpotDto {
                spot: "section-0".to_owned(),
                kind: "project",
                title: "Maduka".to_owned(),
            },
        ];
        let reading = |account, spot: &str, seconds, opens| ReadingDto {
            account,
            spot: spot.to_owned(),
            seconds,
            opens,
            last_at: at(18, 9),
        };
        sent.readings = vec![
            reading(ada, "hook", 12, 0),
            reading(ada, "section-0", 95, 1),
            reading(Uuid::new_v4(), "section-0", 400, 0),
        ];

        let board = draw(&ledger, at(18, 12));

        assert_eq!(board.visits.len(), 2);
        assert!(board.visits[0] > board.visits[1], "the latest first");
        let read = &board.reads[0];
        assert_eq!(read.recruiter, "Ada Martin");
        assert_eq!(read.seconds(), 107);
        assert_eq!(read.coverage(), (2, 2));
        let lingered = read.lingered().expect("a part read");
        assert_eq!((lingered.title.as_str(), lingered.opens), ("Maduka", 1));
        let jonas = &board.reads[1];
        assert_eq!((jonas.seconds(), jonas.last), (0, None));
    }

    #[test]
    fn a_short_name_keeps_the_first_name_and_an_initial() {
        assert_eq!(short_name("Ada Martin"), "Ada M.");
        assert_eq!(short_name("ada  de la Tour"), "ada D.");
        assert_eq!(short_name("Cher"), "Cher");
    }
}
