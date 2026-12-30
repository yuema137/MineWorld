//! The stride clock: walks take world time (`DECISIONS.md` `ARC-391`).
//!
//! Every walker strides once a world second, at most their walking speed, in `ARC-333` rank order —
//! the earlier `walk-started` first, the lower id on a tie. Nobody asks for a stride: the clock is
//! this pack's own `Process`, so `run`, lockstep, the server and both clients walk at the same speed
//! of world time, because no host paces it (`INV-RP-1`).
//!
//! ```text
//! walk-to (a new walker)     one more stride-clock tick, due at now + 1
//! a tick's wake at T         the highest-ranked walker who has not strided at T strides:
//!                              walk::step as for every stride (stall, re-plan, arrive …)
//!                              Stride → reachable + presence's arrivals → Walking (strode = T); a stride
//!                                       into a place that does not admit the walker → walk-ended
//!                                       { turned-away } (`ARC-394`), nobody moves
//!                              End    → walk-ended, Walking removed, this tick ends
//!                            otherwise the tick is due again at T + 1
//! a walk ending elsewhere    (arrived, stopped by `move`) one tick ends: the lowest id
//! ```
//!
//! **Why one tick per walker, not one Process for the world.** Each stride must see the strides
//! ranked above it: a walker's arrival is presence's fact, reduced only after the call that stated it
//! returns, and the arrival resolvers a world installs resolve the next walker's stride against the
//! positions presence holds. The kernel reduces each wake fully before the next wake at the same
//! instant, so one wake per stride is what lets walker *k + 1* see walker *k*. A tick is anonymous — it strides whoever ranks highest
//! among those not yet strided at its instant — so the order is the rank and never the kernel's
//! scheduling sequence. There are exactly as many ticks as walkers: none in an idle world, which
//! therefore costs nothing.

use mineworld_contracts::{
    EntityId, EntityType, Location, PersonId, PlaceId, ProcessId, ProcessTypeId, WorldTime,
};
use mineworld_kernel::{
    Emission, KernelError, Process, ProcessKind, ProcessStart, SystemIdentity, WorldRead, WorldView,
};

use crate::barred::{self, Failed};
use crate::codec;
use crate::component::Walking;
use crate::event::{Ended, walk_ended};
use crate::gait::walking_speed;
use crate::reach;
use crate::system::{MovementSystem, arrived, reachable, turned_away};
use crate::walk::{self, Step};

/// One tick of the stride clock: owned, as a type, by [`MovementSystem`].
pub struct StrideClock;

impl ProcessKind for StrideClock {
    const PROCESS_TYPE: ProcessTypeId = ProcessTypeId::from_static("stride-clock");
    type Owner = MovementSystem;
}

/// The clock's ticks: running Processes of [`StrideClock`], with when each is next due.
fn ticks<'a>(world: &'a WorldRead<'a>) -> impl Iterator<Item = &'a Process> + 'a {
    world.processes().filter(|process| {
        *process.owner() == MovementSystem::ID
            && *process.process_type() == StrideClock::PROCESS_TYPE
    })
}

/// How many people are walking.
fn walkers(world: &WorldRead<'_>) -> usize {
    world.component_count::<Walking>()
}

/// One second after `now`.
fn next_second(now: WorldTime) -> WorldTime {
    WorldTime::from_seconds(now.seconds() + 1)
}

/// A person set out who was not walking: one more tick, due at the next second — their first stride.
pub(crate) fn wind(world: &mut WorldView<'_, MovementSystem>) -> Result<(), KernelError> {
    let due = next_second(world.at());
    world.start_process(
        ProcessStart::<StrideClock>::new(codec::encode(&()))
            .ending_at(due)
            .uninterruptible(),
    )?;
    Ok(())
}

/// A walk ended outside a tick's own wake (most often the walker's own arrival): one tick fewer, the lowest id.
///
/// Ticks wake in id order at every instant: they are wound while requests are dispatched, which the kernel refuses
/// while work is due at that instant, and each is due again in the order it woke. So the lowest id has already woken at
/// this instant if any tick has, and every walker still to stride at it keeps a tick due now.
///
/// This holds only while the dispatch of `walk-to` is the one caller of [`wind`]. A walk started inside a wake or a
/// reaction would wind a tick among ticks still due, out of that order, and the tick to end would need choosing again.
pub(crate) fn unwind(world: &mut WorldView<'_, MovementSystem>) -> Result<(), KernelError> {
    let lowest = ticks(&world.read()).map(Process::id).min();
    if let Some(tick) = lowest {
        world.end_process::<StrideClock>(tick)?;
    }
    Ok(())
}

/// The walker who strides next at `now`: the highest-ranked among those who have not strided at it
/// (`ARC-333` R1) — a walk that began at `now` makes its first stride at the next second.
fn next_walker(world: &WorldRead<'_>, now: WorldTime) -> Option<(EntityId, Walking)> {
    world
        .components::<Walking>()
        .filter(|(_, walking)| walking.strode < now)
        .min_by_key(|(walker, walking)| (walking.started, *walker))
        .map(|(walker, walking)| (walker, walking.clone()))
}

/// A tick falling due: the next walker strides, and the tick is due again a second later — or ends,
/// with the walk it ended or when there are more ticks than walkers.
pub(crate) fn wake(
    world: &mut WorldView<'_, MovementSystem>,
    tick: &Process,
) -> Result<Vec<Emission>, KernelError> {
    let now = world.at();
    let (walker, here, strode) = {
        let read = world.read();
        let Some((walker, walking)) = next_walker(&read, now) else {
            let surplus = ticks(&read).count() > walkers(&read);
            return idle(world, tick.id(), surplus);
        };
        let person = PersonId::new(walker, EntityType::Person)?;
        match walk::presence(&read, walker) {
            Some(here) => {
                let strode = stride(&read, person, &here, &walking, now)?;
                (walker, Some((person, here)), strode)
            }
            // A walker with no presence cannot stride: the walk is dropped, as it could not go on.
            None => (walker, None, Strode::default()),
        }
    };
    // A stride costs what a `move` of the same length costs, so that changing between the two gains nothing (`ARC-431`).
    if let Some((person, here)) = here {
        reach::charge(world, person, &here, &strode.facts)?;
        if let Some(failed) = &strode.failed {
            barred::record(world, person, here, failed)?;
        }
    }
    match strode.walking {
        Some(walking) => {
            world.insert(walker, walking)?;
            world.reschedule_process::<StrideClock>(tick.id(), Some(next_second(now)))?;
        }
        None => {
            world.remove::<Walking>(walker)?;
            world.end_process::<StrideClock>(tick.id())?;
        }
    }
    Ok(strode.facts)
}

/// A tick with nobody to stride at its instant: due again, or ended when it is surplus.
fn idle(
    world: &mut WorldView<'_, MovementSystem>,
    tick: ProcessId,
    surplus: bool,
) -> Result<Vec<Emission>, KernelError> {
    if surplus {
        world.end_process::<StrideClock>(tick)?;
    } else {
        let next = next_second(world.at());
        world.reschedule_process::<StrideClock>(tick, Some(next))?;
    }
    Ok(Vec::new())
}

/// What a stride caused.
#[derive(Default)]
struct Strode {
    facts: Vec<Emission>,
    /// The walk as it goes on; [`None`] when it ended here.
    walking: Option<Walking>,
    /// The walk that ended here without getting there.
    failed: Option<Failed>,
}

impl Strode {
    /// `walking` ended with `outcome`, at the door of `full` when that place let nobody in.
    fn ended(walking: &Walking, outcome: Ended, full: Option<PlaceId>, fact: Emission) -> Self {
        Self {
            facts: vec![fact],
            walking: None,
            failed: Failed::of(walking, outcome, full),
        }
    }
}

/// One stride of `person`'s walk at `now`.
///
/// ```text
/// walk::step   End(outcome)  → walk-ended { outcome }
///              Stride        → a stride `move` would refuse → walk-ended { no-route }
///                              else presence's facts for the arrival (arrivals, the registered resolvers)
/// ```
///
/// The stride is at most the walker's speed × one second ([`walking_speed`]).
fn stride(
    world: &WorldRead<'_>,
    person: PersonId,
    here: &Location,
    walking: &Walking,
    now: WorldTime,
) -> Result<Strode, KernelError> {
    let speed = walking_speed(world, person.entity_id());
    let step = walk::step(world, person, here, walking, speed.stride());
    let (to, mut next) = match step {
        Step::End(outcome) => {
            let ended = walk_ended(person, walking.destination(), outcome, here.place());
            return Ok(Strode::ended(walking, outcome, None, ended));
        }
        Step::Stride { to, walking } => (to, *walking),
    };
    if reachable(world, here, &to).is_err() {
        // Only a wayfinder that moved a doorway's end beyond a stride of the doorway can make a
        // planned stride one `move` would refuse: the walk cannot go on this way.
        let ended = walk_ended(person, walking.destination(), Ended::NoRoute, here.place());
        return Ok(Strode::ended(walking, Ended::NoRoute, None, ended));
    }
    // A stride through a doorway into a place that does not admit the walker (full, `ARC-394`; a passer is
    // admitted along the rest of `Walking::legs`, §3.3a) ends the walk at the door: nobody moves.
    if let Some(ended) = turned_away(world, person, here, walking, to) {
        let full = Some(to.place());
        return Ok(Strode::ended(walking, Ended::TurnedAway, full, ended));
    }
    next.strode = now;
    Ok(Strode {
        facts: arrived(world, person, to)?,
        walking: Some(next),
        failed: None,
    })
}
