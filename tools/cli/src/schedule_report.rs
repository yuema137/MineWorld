//! `mineworld decisions <world> --schedule-report SAVE`: what became of each scheduled act, read from the save
//! (`pr-scheduled-acts.md` §4.2 "The skip is named", Q-SA-3).
//!
//! ```text
//! fired at T          a request of the seat's that realises the act, accepted, with the facts it caused
//!                     (a publish-notice's notice-published)
//! refused CODE        the world's journaled refusal (unknown-topic, PermissionDenied, …): final (D-SA-1)
//! not offered in its window   the window ended before the save's head with no such request
//! window open / not yet due   the save's head is inside the window, or before it
//! ```
//!
//! The band is pure and writes nothing, so the record is derived, never logged: every dispatched request of a
//! scheduled seat in the journal is offered to that seat's band ([`Scheduled::realised`]), exactly as a resumed
//! host rebuilds what it submitted. A study can therefore never mistake a missing post for a quiet day. With
//! `--json`, one document a harness reads.

use std::path::Path;

use mineworld_contracts::{ActionResult, EntityId, EventEnvelope, Rejection, WorldTime};
use mineworld_decision::{ScheduledActJson, ScheduledEntry};
use mineworld_persistence::{
    Durability, JournalEntry, Outcome, PersistError, PersistenceBackend, SqliteBackend, WorldInput,
    WorldRevision, format,
};
use mineworld_scheduled::{Scheduled, Submitted};
use mineworld_worldpack::WorldPack;
use serde::Serialize;

use crate::decisions::{self, DecisionsRequest};
use crate::{described, perceived};

/// The report, as `--json` prints it.
#[derive(Debug, Serialize)]
struct Report {
    world: String,
    /// The instant of the save's newest journal entry.
    head: i64,
    acts: Vec<ActReport>,
}

/// One scheduled act and what became of it.
#[derive(Debug, Serialize)]
struct ActReport {
    seat: String,
    #[serde(flatten)]
    act: ScheduledActJson,
    outcome: Kind,
    /// Every request of the seat's that realised the act, in journal order: one, unless a hosted seat's lost
    /// answer let a second through (§4.3, N3), which this lists rather than hides.
    attempts: Vec<Attempt>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
enum Kind {
    Fired,
    Refused,
    NotOffered,
    WindowOpen,
    NotYetDue,
}

/// One request that realised an act.
#[derive(Debug, Serialize)]
struct Attempt {
    at: i64,
    /// `accepted`, or the refusal's code.
    answer: String,
    /// The facts the request caused, as `<event type> <id>`.
    caused: Vec<String>,
}

/// Prints the report.
pub fn report(request: &DecisionsRequest<'_>, save: &Path) -> Result<(), String> {
    let pack = WorldPack::read_with(request.world, request.roots).map_err(described)?;
    let resolved = decisions::resolve(&pack, &request.args)?;
    perceived::check_save(save, pack.id())?;
    let loaded = pack.load(WorldTime::EPOCH).map_err(described)?;
    let seats: Vec<(String, EntityId, Scheduled)> = resolved
        .seats()
        .iter()
        .filter_map(|seat| {
            let band = Scheduled::new(seat.scheduled.clone())?;
            Some(
                loaded
                    .id(&seat.seat)
                    .map(|id| (seat.seat.to_string(), id, band)),
            )
        })
        .collect::<Option<_>>()
        .ok_or_else(|| "[mineworld] a scheduled seat is not a person of the world".to_owned())?;
    let backend = SqliteBackend::open(save, Durability::ProcessCrash).map_err(damaged)?;
    let mut attempts: Vec<Vec<Vec<Attempt>>> = seats
        .iter()
        .map(|(_, _, band)| band.acts().iter().map(|_| Vec::new()).collect())
        .collect();
    let head = read_journal(&backend, &seats, &mut attempts).map_err(damaged)?;
    let report = Report {
        world: pack.id().to_owned(),
        head,
        acts: seats
            .iter()
            .zip(attempts)
            .flat_map(|((seat, _, band), attempts)| {
                band.acts()
                    .iter()
                    .zip(attempts)
                    .map(|(entry, attempts)| ActReport {
                        seat: seat.clone(),
                        act: ScheduledActJson::of(entry, resolved.file()),
                        outcome: kind(entry, &attempts, head),
                        attempts,
                    })
                    .collect::<Vec<_>>()
            })
            .collect(),
    };
    if request.json {
        let text = serde_json::to_string_pretty(&report).map_err(|error| {
            format!("[mineworld] the schedule report did not serialize: {error}")
        })?;
        println!("{text}");
    } else {
        print(&pack, save, &report);
    }
    Ok(())
}

/// One pass over the journal: each dispatched request of a scheduled seat offered to its band; the instant of
/// the newest entry.
fn read_journal(
    backend: &SqliteBackend,
    seats: &[(String, EntityId, Scheduled)],
    attempts: &mut [Vec<Vec<Attempt>>],
) -> Result<i64, PersistError> {
    let mut head = 0;
    for stored in backend.revisions_after(WorldRevision::from_raw(0))? {
        let stored = stored?;
        head = stored.at;
        let entry: JournalEntry = format::decode(&stored.entry, "journal entry")?;
        let WorldInput::Dispatch { intent, at } = &entry.input else {
            continue;
        };
        let Some(k) = seats.iter().position(|(_, id, _)| *id == intent.actor()) else {
            continue;
        };
        // Matched afresh each time, so a second request realising one act is listed, not hidden.
        let Some(index) = seats[k]
            .2
            .realised(intent.payload(), *at, &Submitted::new())
        else {
            continue;
        };
        let caused = stored
            .facts
            .iter()
            .map(|row| {
                let fact: EventEnvelope = format::decode(&row.bytes, "fact")?;
                Ok(format!("{} {}", fact.event_type(), row.id))
            })
            .collect::<Result<_, PersistError>>()?;
        attempts[k][index].push(Attempt {
            at: at.seconds(),
            answer: answer(&entry.outcome),
            caused,
        });
    }
    Ok(head)
}

fn answer(outcome: &Outcome) -> String {
    match outcome {
        Outcome::Dispatched(ActionResult::Accepted { .. }) => "accepted".to_owned(),
        Outcome::Dispatched(ActionResult::Rejected(Rejection::System { code, .. })) => {
            code.as_str().to_owned()
        }
        Outcome::Dispatched(ActionResult::Rejected(reason)) => format!("{reason:?}"),
        Outcome::Dispatched(ActionResult::Unavailable) => "unavailable".to_owned(),
        _ => "faulted".to_owned(),
    }
}

fn kind(entry: &ScheduledEntry, attempts: &[Attempt], head: i64) -> Kind {
    let start = entry.instant().seconds();
    let end = start + entry.window().seconds();
    match attempts.first() {
        Some(_) if attempts.iter().any(|attempt| attempt.answer == "accepted") => Kind::Fired,
        Some(_) => Kind::Refused,
        None if head > end => Kind::NotOffered,
        None if head >= start => Kind::WindowOpen,
        None => Kind::NotYetDue,
    }
}

fn print(pack: &WorldPack, save: &Path, report: &Report) {
    println!(
        "{} ({}): scheduled acts in {}, head at {}",
        pack.name(),
        report.world,
        save.display(),
        report.head
    );
    for act in &report.acts {
        let what = act
            .act
            .fields
            .get("topic")
            .and_then(serde_json::Value::as_str)
            .map_or_else(
                || act.act.act.clone(),
                |topic| format!("{} on {topic}", act.act.act),
            );
        let outcome = match act.outcome {
            Kind::Fired | Kind::Refused => act
                .attempts
                .iter()
                .map(|attempt| match attempt.answer.as_str() {
                    "accepted" => {
                        format!("fired at {} ({})", attempt.at, attempt.caused.join(", "))
                    }
                    code => format!("refused {code} at {}", attempt.at),
                })
                .collect::<Vec<_>>()
                .join("; "),
            Kind::NotOffered => "not offered in its window".to_owned(),
            Kind::WindowOpen => "window open at the save's head".to_owned(),
            Kind::NotYetDue => "not yet due at the save's head".to_owned(),
        };
        println!(
            "  {:<10} day {} {} +{} min {what} ({}:{}:{}): {outcome}",
            act.seat,
            act.act.day,
            act.act.at,
            act.act.window_minutes,
            act.act.source.file,
            act.act.source.line,
            act.act.source.column
        );
    }
}

fn damaged(error: PersistError) -> String {
    format!("[mineworld] {error}")
}
