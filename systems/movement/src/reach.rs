//! How far a person's own steps may still carry them now (`DECISIONS.md` `ARC-431`).
//!
//! ```text
//! fastest pace   own walking speed × fastest_to_walking_permille ÷ 1 000                 mm a world second
//! at most        MAX_STRIDE + fastest pace × reach_seconds                              after standing still
//! grows          by the fastest pace each world second, never above that
//! an own step    `move`: refused `too-fast` when longer than the reach; else it takes off how far the
//!                person really went. A stride of a walk takes off the same and is never refused.
//! moved by somebody else, or sat down                                                    takes nothing off
//! ```
//!
//! Integers and the world's own time only: the time scale and the wall clock play no part (`INV-RP-2`).

use mineworld_contracts::{EntityId, Location, PersonId, Rejection, RejectionCode, WorldTime};
use mineworld_kernel::{Emission, KernelError, WorldRead, WorldView, owned_component};
use mineworld_presence::Arrived;
use serde::{Deserialize, Serialize};

use crate::action::MAX_STRIDE;
use crate::codec;
use crate::component::Passages;
use crate::gait::walking_speed;
use crate::settings::settings;
use crate::system::MovementSystem;
use crate::walk::{ceil_root, distance2};

/// Why a `move` is refused that is longer than the person's reach now: part of this pack's public
/// vocabulary, never renamed.
pub const TOO_FAST: RejectionCode = RejectionCode::from_static("too-fast");

/// The reach a person had left right after a step of their own, and when that was. A person without one has
/// their whole reach.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reach {
    left_mm: u64,
    since: WorldTime,
}

owned_component! {
    component = Reach,
    owner = MovementSystem,
    component_type = "reach",
    schema_version = 1,
}

/// What limits a person's own steps in this world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Limits {
    /// The fastest pace, in millimetres a world second.
    pace: u64,
    /// The most the reach grows to, in millimetres.
    most: u64,
}

/// The fastest `person` may go by their own steps for long, in millimetres a world second.
pub fn fastest_pace(world: &WorldRead<'_>, person: EntityId) -> u32 {
    settings(world)
        .fastest_to_walking_permille
        .of(walking_speed(world, person))
}

fn limits(world: &WorldRead<'_>, person: EntityId) -> Limits {
    let pace = u64::from(fastest_pace(world, person));
    let seconds = u64::from(settings(world).reach_seconds.value());
    Limits {
        pace,
        most: u64::from(MAX_STRIDE.value().unsigned_abs()) + pace * seconds,
    }
}

impl Limits {
    /// The reach at `now` of a person whose own steps left `reach`.
    fn at(self, reach: Option<Reach>, now: WorldTime) -> u64 {
        let Some(reach) = reach else {
            return self.most;
        };
        let passed = now.seconds().saturating_sub(reach.since.seconds());
        let grown = self.pace.saturating_mul(u64::try_from(passed).unwrap_or(0));
        self.most.min(reach.left_mm.saturating_add(grown))
    }
}

/// How far a step goes, in millimetres rounded up.
///
/// ```text
/// both ends have a point            the distance; through a doorway, to it and from it added
/// no point anywhere                 0: such a world models no distance
/// a point known on one side only    MAX_STRIDE, the longest a step can be
/// ```
fn length(world: &WorldRead<'_>, from: &Location, to: &Location) -> u64 {
    let halves = if from.place() == to.place() {
        vec![(from.local(), to.local())]
    } else {
        let passage = world
            .component::<Passages>(from.place().entity_id())
            .and_then(|passages| passages.to(to.place()).copied());
        vec![
            (from.local(), passage.and_then(|passage| passage.here())),
            (passage.and_then(|passage| passage.there()), to.local()),
        ]
    };
    if halves.iter().all(|half| *half == (None, None)) {
        return 0;
    }
    halves
        .into_iter()
        .map(|(a, b)| Some(ceil_root(distance2(a?, b?))))
        .sum::<Option<i128>>()
        .map_or(u64::from(MAX_STRIDE.value().unsigned_abs()), |length| {
            u64::try_from(length).unwrap_or(u64::MAX)
        })
}

/// Refuses a step of `person`'s own from `from` to `to` that is longer than their reach now.
pub(crate) fn within(
    world: &WorldRead<'_>,
    person: EntityId,
    from: &Location,
    to: &Location,
) -> Result<(), Rejection> {
    let left = limits(world, person).at(world.component::<Reach>(person).copied(), world.at());
    let asked = length(world, from, to);
    if asked <= left {
        return Ok(());
    }
    Err(Rejection::System {
        code: TOO_FAST,
        detail: Some(format!("{asked} mm asked, {left} mm within reach")),
    })
}

/// Where `person` themself arrives by `facts`, not whoever made room for them.
fn own_arrival(facts: &[Emission], person: PersonId) -> Option<Location> {
    facts
        .iter()
        .filter(|fact| fact.event_type() == &<Arrived as mineworld_contracts::Event>::EVENT_TYPE)
        .filter_map(|fact| codec::event_payload::<Arrived>(fact.record()).ok())
        .find(|arrived| arrived.person() == person)
        .map(|arrived| arrived.location())
}

/// Takes off `person`'s reach how far `facts` carry them from `from`, down to nothing.
pub(crate) fn charge(
    world: &mut WorldView<'_, MovementSystem>,
    person: PersonId,
    from: &Location,
    facts: &[Emission],
) -> Result<(), KernelError> {
    let who = person.entity_id();
    let reach = {
        let read = world.read();
        let Some(to) = own_arrival(facts, person) else {
            return Ok(());
        };
        let went = length(&read, from, &to);
        if went == 0 {
            return Ok(());
        }
        let left = limits(&read, who).at(read.component::<Reach>(who).copied(), read.at());
        Reach {
            left_mm: left.saturating_sub(went),
            since: read.at(),
        }
    };
    world.insert(who, reach)?;
    Ok(())
}
