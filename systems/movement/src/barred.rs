//! What a walker came up against, for as long as it still stands there (`DECISIONS.md` `ARC-432`).
//!
//! ```text
//! a walk fails      stalled, no-route on the way, turned-away: one entry for its destination, naming everybody
//!                   and everything that stopped it since its last stride that went as asked and is still
//!                   within a stride; nobody named: a wall; everybody gone: no entry
//! it ends           I leave the place · I have moved · whoever or whatever is named has moved, or left ·
//!                   somebody comes out of the full place
//! moved             my or their OWN acts, all put together, brought us `shift_mm`; or we are a stride from
//!                   the spot, whatever moved us. A push by somebody who comes past is no act of one's own,
//!                   and neither is a walk that failed
//! told              the entry to the walker alone (`barred`); `way-cleared` when it ends by somebody else
//! ```
//!
//! It is a record of what just happened to a body, not a belief and not a memory. It takes no option away: a
//! walk along a barred way is still accepted. There is no waiting time and no count of tries.

use mineworld_contracts::{
    Causation, EntityId, EntityType, Event, EventEnvelope, EventSchemaVersion, EventTypeId,
    LocalPosition, Location, Millimetres, PersonId, PlaceId, SystemId, Visibility,
};
use mineworld_kernel::{
    Emission, KernelError, SystemIdentity, WorldRead, WorldView, owned_component,
};
use serde::{Deserialize, Serialize};

use crate::action::Destination;
use crate::codec;
use crate::component::Walking;
use crate::event::Ended;
use crate::gait::walking_speed;
use crate::settings::{BarredSettings, settings};
use crate::system::MovementSystem;
use crate::walk::{distance2, person_in, presence, square};
use crate::wayfinder;

/// The ways that are barred to a person, the oldest first: at most `barred.entries`, one for each destination.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Barred(Vec<BarredWay>);

owned_component! {
    component = Barred,
    owner = MovementSystem,
    component_type = "barred",
    schema_version = 1,
}

/// One way that is barred.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BarredWay {
    destination: Destination,
    /// Where I stood when a walk of mine last failed.
    me: Mark,
    /// The person I was walking up to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    towards: Option<Mark>,
    /// Who and what is in the way; empty: a wall.
    by: Vec<Cause>,
}

/// What is in the way.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Cause {
    Person(Mark),
    Thing {
        thing: EntityId,
        lay: Location,
    },
    /// This place takes nobody more.
    Full(PlaceId),
}

/// A person, the spot where they stood, and what has moved them since.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Mark {
    person: PersonId,
    stood: Location,
    last: Location,
    /// Where their own acts have brought them, all put together, in millimetres.
    own: Offset,
    /// The same of a walk that is still going on: it counts once it ends other than by failing.
    walked: Offset,
}

/// A way in millimetres on each axis. Ways add up: 30 out and 30 back is nothing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Offset(i64, i64, i64);

impl Offset {
    fn between(from: &Location, to: &Location) -> Self {
        let (Some(a), Some(b)) = (from.local(), to.local()) else {
            return Self::default();
        };
        let axis = |a: Millimetres, b: Millimetres| i64::from(b.value()) - i64::from(a.value());
        Self(axis(a.x(), b.x()), axis(a.y(), b.y()), axis(a.z(), b.z()))
    }

    const fn plus(self, other: Self) -> Self {
        Self(self.0 + other.0, self.1 + other.1, self.2 + other.2)
    }

    /// Whether this way is at least `length` long.
    fn is(self, length: Millimetres) -> bool {
        let square_of = |v: i64| i128::from(v) * i128::from(v);
        square_of(self.0) + square_of(self.1) + square_of(self.2) >= square(length)
    }
}

/// What moved somebody.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MovedBy {
    /// An act of their own: a `move`, sitting down.
    Themself,
    /// A stride of their walk.
    TheirWalk,
    /// Somebody else: a push, making room. A deliberate shove is not told apart from an act of their own by the
    /// `arrived` it causes, and opens the way like one: one try more.
    Another,
}

impl MovedBy {
    fn of(arrived: &EventEnvelope, person: PersonId) -> Self {
        let another = |other: &EntityId| *other != person.entity_id();
        if arrived.participants().iter().any(another) {
            Self::Another
        } else if matches!(arrived.caused_by(), Causation::Process(_)) {
            Self::TheirWalk
        } else {
            Self::Themself
        }
    }
}

impl Mark {
    fn new(person: PersonId, at: Location) -> Self {
        Self {
            person,
            stood: at,
            last: at,
            own: Offset::default(),
            walked: Offset::default(),
        }
    }

    fn follow(&mut self, to: Location, by: MovedBy) {
        let way = Offset::between(&self.last, &to);
        match by {
            MovedBy::Themself => self.own = self.own.plus(way),
            MovedBy::TheirWalk => self.walked = self.walked.plus(way),
            MovedBy::Another => {}
        }
        self.last = to;
    }

    /// Their walk is over. Its strides are their own act unless it failed.
    fn walk_over(&mut self, failed: bool) {
        let walked = std::mem::take(&mut self.walked);
        if !failed {
            self.own = self.own.plus(walked);
        }
    }

    fn acted(&self, shift: Millimetres) -> bool {
        self.own.is(shift)
    }

    fn carried(&self, stride: Millimetres) -> bool {
        self.last.place() != self.stood.place()
            || Offset::between(&self.stood, &self.last).is(stride)
    }
}

impl BarredWay {
    /// Every person this entry watches besides its walker.
    fn others(&mut self) -> impl Iterator<Item = &mut Mark> {
        let by = self.by.iter_mut().filter_map(|cause| match cause {
            Cause::Person(mark) => Some(mark),
            Cause::Thing { .. } | Cause::Full(_) => None,
        });
        by.chain(self.towards.iter_mut())
    }

    fn ended_by_me(&self, limits: &Limits, walking: bool) -> bool {
        // On my way to another place I come past, and that alone opens nothing: a walk that fails would else
        // make me forget the first place, and I would go round for ever. Where nobody is named, nobody else can end
        // the entry, so there my own way counts at once.
        self.me.last.place() != self.me.stood.place()
            || self.me.acted(limits.shift)
            || self.me.carried(limits.stride) && (!walking || self.by.is_empty())
    }

    fn ended_by_others(&self, world: &WorldRead<'_>, limits: &Limits) -> bool {
        let gone = |mark: &Mark| mark.acted(limits.shift) || mark.carried(limits.stride);
        self.towards.as_ref().is_some_and(gone)
            || self.by.iter().any(|cause| match cause {
                Cause::Person(mark) => gone(mark),
                Cause::Thing { thing, lay } => !lies_there(world, *thing, lay, limits.shift),
                Cause::Full(_) => false,
            })
    }
}

/// Whether `thing` still lies where it lay, less than `shift` from it.
fn lies_there(world: &WorldRead<'_>, thing: EntityId, lay: &Location, shift: Millimetres) -> bool {
    wayfinder::lies_at(world, thing)
        .is_some_and(|now| now.place() == lay.place() && !Offset::between(lay, &now).is(shift))
}

/// What counts as having moved, for one walker.
struct Limits {
    shift: Millimetres,
    stride: Millimetres,
}

impl Limits {
    fn of(world: &WorldRead<'_>, walker: EntityId) -> Self {
        Self {
            shift: settings(world).barred.shift_mm.length(),
            stride: walking_speed(world, walker).stride(),
        }
    }
}

/// A walk that failed: what `record` needs of it once it is over.
pub(crate) struct Failed {
    destination: Destination,
    stoppers: Vec<EntityId>,
    /// The place that did not let the walker in.
    full: Option<PlaceId>,
}

impl Failed {
    /// The walk that ended with `outcome`, when that is a failure.
    pub(crate) fn of(walking: &Walking, outcome: Ended, full: Option<PlaceId>) -> Option<Self> {
        outcome.is_failure().then(|| Self {
            destination: walking.destination(),
            stoppers: walking.stoppers.clone(),
            full,
        })
    }
}

/// Keeps what `person`, standing at `here`, came up against on the walk that just failed.
pub(crate) fn record(
    world: &mut WorldView<'_, MovementSystem>,
    person: PersonId,
    here: Location,
    failed: &Failed,
) -> Result<(), KernelError> {
    let who = person.entity_id();
    let (mut barred, way, most) = {
        let read = world.read();
        let kept = read.component::<Barred>(who).cloned().unwrap_or_default();
        let settings = settings(&read).barred;
        (
            kept,
            entry(&read, person, here, failed, settings),
            settings.entries,
        )
    };
    barred
        .0
        .retain(|kept| kept.destination != failed.destination);
    barred.0.extend(way);
    let surplus = barred.0.len().saturating_sub(most.count());
    barred.0.drain(..surplus);
    keep(world, who, barred)
}

/// The entry for a failed walk, or none when everybody in its way has gone on, or the person it went to has.
fn entry(
    world: &WorldRead<'_>,
    person: PersonId,
    here: Location,
    failed: &Failed,
    settings: BarredSettings,
) -> Option<BarredWay> {
    let towards = match failed.destination {
        Destination::Place(_) => None,
        Destination::Person(other) => {
            Some(Mark::new(other, person_in(world, other, here.place())?))
        }
    };
    let by = match failed.full {
        Some(place) => vec![Cause::Full(place)],
        None => {
            let stride = walking_speed(world, person.entity_id()).stride();
            let mut by: Vec<Cause> = failed
                .stoppers
                .iter()
                .filter_map(|stopper| still_there(world, *stopper, &here, stride))
                .collect();
            if by.is_empty() && !failed.stoppers.is_empty() {
                return None;
            }
            by.drain(..by.len().saturating_sub(settings.causes.count()));
            by
        }
    };
    Some(BarredWay {
        destination: failed.destination,
        me: Mark::new(person, here),
        towards,
        by,
    })
}

/// `stopper` as a cause, when it is within `stride` of the walker at `here`.
fn still_there(
    world: &WorldRead<'_>,
    stopper: EntityId,
    here: &Location,
    stride: Millimetres,
) -> Option<Cause> {
    let near =
        |at: &Location| {
            at.place() == here.place()
                && at.local().zip(here.local()).is_some_and(
                    |(a, b): (LocalPosition, LocalPosition)| distance2(a, b) <= square(stride),
                )
        };
    if let Ok(person) = PersonId::new(stopper, world.entity(stopper)?.entity_type()) {
        let at = presence(world, stopper).filter(near)?;
        return Some(Cause::Person(Mark::new(person, at)));
    }
    let lay = wayfinder::lies_at(world, stopper).filter(near)?;
    Some(Cause::Thing {
        thing: stopper,
        lay,
    })
}

fn keep(
    world: &mut WorldView<'_, MovementSystem>,
    walker: EntityId,
    barred: Barred,
) -> Result<(), KernelError> {
    if barred.0.is_empty() {
        world.remove::<Barred>(walker)?;
    } else {
        world.insert(walker, barred)?;
    }
    Ok(())
}

/// Somebody has arrived somewhere: follows them in every entry that watches them, and ends those it opens.
pub(crate) fn follow(
    world: &mut WorldView<'_, MovementSystem>,
    event: &EventEnvelope,
    person: PersonId,
    to: Location,
) -> Result<Vec<Emission>, KernelError> {
    let by = MovedBy::of(event, person);
    update(world, person, |walker, way| {
        if walker == person.entity_id() {
            way.me.follow(to, by);
        }
        for mark in way.others().filter(|mark| mark.person == person) {
            mark.follow(to, by);
        }
        false
    })
}

/// `person`'s walk is over, with `outcome`.
pub(crate) fn walk_over(
    world: &mut WorldView<'_, MovementSystem>,
    person: PersonId,
    outcome: Ended,
) -> Result<Vec<Emission>, KernelError> {
    let failed = outcome.is_failure();
    update(world, person, |walker, way| {
        if walker == person.entity_id() {
            way.me.walk_over(failed);
            if failed && !way.by.is_empty() {
                way.me = Mark::new(person, way.me.last);
            }
        }
        for mark in way.others().filter(|mark| mark.person == person) {
            mark.walk_over(failed);
        }
        false
    })
}

/// `person` has come out of `from` into `into`: whoever waits there because `from` was full may try again.
pub(crate) fn came_out(
    world: &mut WorldView<'_, MovementSystem>,
    person: PersonId,
    from: PlaceId,
    into: PlaceId,
) -> Result<Vec<Emission>, KernelError> {
    update(world, person, |_, way| {
        way.me.last.place() == into && way.by.contains(&Cause::Full(from))
    })
}

/// Applies `change` to every entry of everybody and takes out those that have ended; `change` says of an entry whether
/// it ends now. Each walker whose way was opened by `person`, somebody else, is told once.
fn update(
    world: &mut WorldView<'_, MovementSystem>,
    person: PersonId,
    change: impl Fn(EntityId, &mut BarredWay) -> bool,
) -> Result<Vec<Emission>, KernelError> {
    let everybody: Vec<(EntityId, Barred)> = world
        .read()
        .components::<Barred>()
        .map(|(walker, barred)| (walker, barred.clone()))
        .collect();
    let mut told = Vec::new();
    for (walker, before) in everybody {
        let mut opened = Vec::new();
        let mut after = before.clone();
        {
            let read = world.read();
            let limits = Limits::of(&read, walker);
            let walking = read.component::<Walking>(walker).is_some();
            after.0.retain_mut(|way| {
                let ended = change(walker, way);
                if way.ended_by_me(&limits, walking) {
                    return false;
                }
                if ended || way.ended_by_others(&read, &limits) {
                    opened.push(way.destination);
                    return false;
                }
                true
            });
        }
        if let (false, Some(here)) = (opened.is_empty(), presence(&world.read(), walker))
            && walker != person.entity_id()
        {
            let walker = PersonId::new(walker, EntityType::Person)?;
            told.push(way_cleared(walker, opened, here.place()));
        }
        if after != before {
            keep(world, walker, after)?;
        }
    }
    Ok(told)
}

/// The ways that are barred to a person, as that person is told.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DisclosedBarred(Vec<DisclosedWay>);

/// One of them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisclosedWay {
    destination: Destination,
    stood: Location,
    by: Vec<InTheWay>,
}

/// Who or what I came up against.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum InTheWay {
    /// Somebody, and where they stand.
    Person {
        /// Who.
        person: PersonId,
        /// Where they stood.
        stood: Location,
    },
    /// A thing, and where it lies.
    Thing {
        /// Which.
        thing: EntityId,
        /// Where it lay.
        lay: Location,
    },
    /// A place that takes nobody more.
    Full {
        /// Which.
        place: PlaceId,
    },
}

impl DisclosedBarred {
    /// What `person` is told in `world`: the entries that hold as things lie now, or none at all.
    pub(crate) fn of(world: &WorldRead<'_>, person: EntityId) -> Option<Self> {
        let limits = Limits::of(world, person);
        let ways: Vec<DisclosedWay> = world
            .component::<Barred>(person)?
            .0
            .iter()
            .filter(|way| !way.ended_by_others(world, &limits))
            .map(|way| DisclosedWay {
                destination: way.destination,
                stood: way.me.stood,
                by: way.by.iter().map(InTheWay::of).collect(),
            })
            .collect();
        (!ways.is_empty()).then_some(Self(ways))
    }

    /// Each of them, the oldest first.
    pub fn ways(&self) -> &[DisclosedWay] {
        &self.0
    }
}

impl DisclosedWay {
    /// Where I could not get to.
    pub const fn destination(&self) -> Destination {
        self.destination
    }

    /// Where I stood when I gave up.
    pub const fn stood(&self) -> Location {
        self.stood
    }

    /// Who and what was in the way; nobody and nothing: a wall.
    pub fn by(&self) -> &[InTheWay] {
        &self.by
    }
}

impl InTheWay {
    fn of(cause: &Cause) -> Self {
        match cause {
            Cause::Person(mark) => Self::Person {
                person: mark.person,
                stood: mark.stood,
            },
            Cause::Thing { thing, lay } => Self::Thing {
                thing: *thing,
                lay: *lay,
            },
            Cause::Full(place) => Self::Full { place: *place },
        }
    }
}

/// Ways that were barred to a person are open again, by what somebody else did. Told to that person alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WayCleared {
    person: PersonId,
    destinations: Vec<Destination>,
}

impl Event for WayCleared {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("way-cleared");
    const OWNER: SystemId = MovementSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl WayCleared {
    /// To whom they were barred.
    pub const fn person(&self) -> PersonId {
        self.person
    }

    /// Where they lead: every one that opened in this moment.
    pub fn destinations(&self) -> &[Destination] {
        &self.destinations
    }
}

fn way_cleared(person: PersonId, destinations: Vec<Destination>, place: PlaceId) -> Emission {
    Emission::new::<WayCleared>(
        codec::encode(&WayCleared {
            person,
            destinations,
        }),
        Visibility::Participants,
    )
    .about(vec![person.entity_id()])
    .with_participants(vec![person.entity_id()])
    .at_place(place)
}
