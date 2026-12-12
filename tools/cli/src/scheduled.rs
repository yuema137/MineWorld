//! Scheduled acts, for the hosts: each seat's band, the acts it has already submitted, rebuilt from the
//! journal, and `run`'s `--pace` check (`pr-scheduled-acts.md` §§4.1, 4.2, D-SA-1).
//!
//! ```text
//! bands        one band per seat that has acts, in roster order; a seat without acts is never wrapped
//! rebuild      one streamed pass over a save's journal: every dispatched request of a seat with acts that
//!              realises one of them, so a resumed host never submits that act again (a refusal is final)
//! check_pace   a pace longer than the shortest window could put no lattice consult in it
//! ```

use mineworld_contracts::{ActionRecord, EntityId, SimDuration, WorldTime};
use mineworld_decision::ResolvedDecisions;
use mineworld_persistence::{
    JournalEntry, PersistError, PersistenceBackend, SqliteBackend, WorldInput, WorldRevision,
    format,
};
use mineworld_scheduled::{Scheduled, Submitted};

/// One seat's band and the acts it has already submitted.
#[derive(Debug, Clone)]
pub struct SeatSchedule {
    pub band: Scheduled,
    pub submitted: Submitted,
}

impl SeatSchedule {
    /// A request of this seat's was dispatched at `at`: if it realises one of its acts, that act is submitted.
    pub fn record(&mut self, record: &ActionRecord, at: WorldTime) {
        if let Some(index) = self.band.realised(record, at, &self.submitted) {
            self.submitted.insert(index);
        }
    }
}

/// Each seat's band, in roster order; `None` for a seat without acts.
pub fn bands(resolved: &ResolvedDecisions) -> Vec<Option<SeatSchedule>> {
    resolved
        .seats()
        .iter()
        .map(|seat| {
            Scheduled::new(seat.scheduled.clone()).map(|band| SeatSchedule {
                band,
                submitted: Submitted::new(),
            })
        })
        .collect()
}

/// Refuses a pace longer than the shortest window of any scheduled act: a lattice that coarse could put no
/// consult in it (§4.1). A closed window as long as the pace always holds a lattice instant.
pub fn check_pace(
    resolved: &ResolvedDecisions,
    schedules: &[Option<SeatSchedule>],
    pace: SimDuration,
) -> Result<(), String> {
    let shortest = schedules
        .iter()
        .zip(resolved.seats())
        .filter_map(|(schedule, seat)| {
            let (window, entry) = schedule.as_ref()?.band.shortest_window()?;
            Some((window, entry.clone(), seat.seat.clone()))
        })
        .min_by_key(|(window, _, _)| window.seconds());
    match shortest {
        Some((window, entry, seat)) if pace.seconds() > window.seconds() => Err(format!(
            "[mineworld] --pace {}: longer than the {}-minute window of {seat}'s scheduled act at day {} {} \
             ({}:{}:{}), so no consult could fall in it; pass a pace of at most {} s",
            pace.seconds(),
            entry.window_minutes,
            entry.day,
            entry.clock(),
            resolved.file(),
            entry.at.line,
            entry.at.column,
            window.seconds(),
        )),
        _ => Ok(()),
    }
}

/// Every seat's submitted acts from a save's journal (D-SA-1): each dispatched request of a seat, in revision
/// order, handed to `record(k, request, at)` — which offers it to seat `k`'s band, if it has one.
/// `observers[k]` is seat `k`'s entity.
pub fn rebuild(
    backend: &SqliteBackend,
    observers: &[EntityId],
    mut record: impl FnMut(usize, &ActionRecord, WorldTime),
) -> Result<(), PersistError> {
    for stored in backend.revisions_after(WorldRevision::from_raw(0))? {
        let entry: JournalEntry = format::decode(&stored?.entry, "journal entry")?;
        let WorldInput::Dispatch { intent, at } = &entry.input else {
            continue;
        };
        if let Some(k) = observers
            .iter()
            .position(|observer| *observer == intent.actor())
        {
            record(k, intent.payload(), *at);
        }
    }
    Ok(())
}
