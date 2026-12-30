//! The state this pack owns: which places open onto which, where the doorway is, and who is walking
//! where.

use mineworld_contracts::{
    EntityId, LocalPosition, Location, Millimetres, PlaceId, Tag, WorldTime,
};
use mineworld_kernel::owned_component;
use serde::{Deserialize, Serialize};

use crate::action::Destination;
use crate::system::MovementSystem;

/// A walk in progress: the walker's intention and the route the world planned for it
/// (`DECISIONS.md` `ARC-75`; step-11 SD-N2).
///
/// Owned by [`MovementSystem`], on the walker. Written when `walk-to` is resolved, at each stride of
/// the stride clock and in this pack's reactions to the walker's own arrivals; removed when the walk
/// ends. It is not a position — where the walker is stays presence's. It takes world time: the stride
/// clock (`ARC-391`) strides it once a world second at the walker's speed. Persisted and replayed like
/// every component, with the clock's ticks, so a resumed world continues the walk where it was.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Walking {
    pub(crate) destination: Destination,
    /// The instant the walk began — its `walk-started` — which ranks it against other walks (`ARC-333`
    /// R1: the earlier start ranks higher).
    pub(crate) started: WorldTime,
    /// The instant of the walk's last stride, or of its start before the first: a walker strides at
    /// most once an instant, and first at the second after `walk-to` (`ARC-391`).
    pub(crate) strode: WorldTime,
    /// The places still to enter, in order; empty in the destination's own place.
    pub(crate) legs: Vec<PlaceId>,
    /// The current leg's waypoints not yet reached, in order.
    pub(crate) waypoints: Vec<LocalPosition>,
    /// Where the current leg was planned to end; [`None`] until it is planned — after a crossing, or
    /// when it must be planned again.
    pub(crate) goal: Option<LocalPosition>,
    /// The last stride asked for: where from and where to. [`None`] before the first.
    pub(crate) progress: Option<Asked>,
    /// Consecutive steps that made less than `STALL_PROGRESS`.
    pub(crate) stalls: u32,
    /// Re-plans made so far.
    pub(crate) replans: u32,
    /// Consecutive steps spent waiting behind a walker of higher rank (`ARC-333` R2).
    pub(crate) waits: u32,
    /// Whether the last stride ended early because the walker waits for somebody (`ARC-427`): presence's
    /// `stopped-short` said until when. Then it is neither a stall nor the start of a re-plan.
    #[serde(default, skip_serializing_if = "core::ops::Not::not")]
    pub(crate) held: bool,
    /// Who stopped the last stride short, when presence's `stopped-short` named somebody.
    pub(crate) stopped_by: Option<EntityId>,
    /// Everybody and everything that stopped a stride since the last one that went as asked, the latest last (`ARC-432`): what
    /// the walk came up against, if it fails.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) stoppers: Vec<EntityId>,
    /// Who moved the walker aside since their last stride, when somebody did (`ARC-333`): the re-plan
    /// that follows is not counted toward `REPLANS_MAX`.
    pub(crate) moved_by: Option<EntityId>,
    /// For a walk to a person, where they stood when its last leg was planned to a stand point near
    /// them (`ARC-75` amendment 1); the leg is planned again when they move [`TARGET_MOVED`] from it.
    /// [`None`] for a place destination, and for a walk recorded before stand points, whose leg ends at
    /// the person and is cut [`PERSON_APPROACH`] short.
    ///
    /// [`TARGET_MOVED`]: crate::TARGET_MOVED
    /// [`PERSON_APPROACH`]: crate::PERSON_APPROACH
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) aimed_at: Option<LocalPosition>,
}

/// One stride as it was asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Asked {
    pub(crate) from: Location,
    pub(crate) to: Location,
}

owned_component! {
    component = Walking,
    owner = MovementSystem,
    component_type = "walking",
    // 2: `started`, `waits` and `moved_by` (ARC-333). 3: `strode`, the stride clock (ARC-391). 4: `held` (ARC-427),
    // `stoppers` (ARC-432).
    schema_version = 4,
}

impl Walking {
    /// Presence recorded the walker at `at` by their own stride: nothing before it is in the way any more when it
    /// went as asked.
    pub(crate) fn strode_to(&mut self, at: &Location) {
        if self.progress.is_some_and(|asked| asked.to == *at) {
            self.stoppers.clear();
        }
    }

    /// The last stride was stopped by `by`.
    pub(crate) fn came_up_against(&mut self, by: EntityId) {
        self.stoppers.retain(|other| *other != by);
        self.stoppers.push(by);
    }

    /// Where the walk goes.
    pub const fn destination(&self) -> Destination {
        self.destination
    }

    /// The instant the walk began: its `walk-started`. Of two walks, the one that began earlier ranks
    /// higher, and the lower walker's id breaks a tie (`ARC-333` R1).
    pub const fn started(&self) -> WorldTime {
        self.started
    }

    /// The instant of the walk's last stride, or of its start before the first. While the stride clock asks for
    /// a stride this is still earlier than now; afterwards, and for whatever else moves the walker, it is not.
    pub const fn strode(&self) -> WorldTime {
        self.strode
    }

    /// The places still to enter, in order.
    pub fn legs(&self) -> &[PlaceId] {
        &self.legs
    }

    /// The current leg's waypoints not yet reached, in order.
    pub fn waypoints(&self) -> &[LocalPosition] {
        &self.waypoints
    }
}

/// The most entries a person's [`Ways`] holds: the nearest by doorway count, then by [`PlaceId`].
pub const DISCLOSED_WAYS: usize = 32;

/// The way from where a person stands to one place, as movement knows it (`ARC-281`): how many
/// doorways it crosses and how long its straight segments are. A **lower bound** of the route — a side
/// whose doorway position is not modelled contributes 0, and detours round furniture or people are not
/// counted. Not a duration either, but one follows from it: a walker covers their `gait` speed each
/// world second, so a way takes at least `ceil(length / speed) + doors` seconds (`ARC-281` as amended
/// by `ARC-391`).
///
/// It also says **what kind of place** it leads to, by the place's tags: a person knows where the cafés and
/// the parks of their town are. Never who is there, what is in stock or what is happening (`ARC-281` note of
/// 2026-12-23).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Way {
    /// Where it leads.
    pub place: PlaceId,
    /// The doorways it crosses.
    pub doors: u8,
    /// The sum of its straight segments, in millimetres.
    pub length: Millimetres,
    /// The tags of `place` as they stand now, in [`Tag`] order; empty when it has none, and in a record
    /// written before ways carried them.
    #[serde(default)]
    pub tags: Vec<Tag>,
}

/// `ways`: the way to each place a person can reach, disclosed to that person about themself and
/// never stored (`ARC-281`). Ascending by (doors, place), at most [`DISCLOSED_WAYS`]; the place the
/// person stands in is not listed. Not a permission and not a route: every stride is still checked,
/// and `walk-to` still plans its own route through the wayfinders.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Ways(pub Vec<Way>);

owned_component! {
    component = Ways,
    owner = MovementSystem,
    component_type = "ways",
    schema_version = 1,
}

/// One way out of a place: the place it leads to, and where the doorway is on each side.
///
/// Both positions are optional for the reason a [`Location`](mineworld_contracts::Location)'s
/// refinement is: a semantic world says only *the café opens onto the street*, and a world that
/// models position says where the door is. When a side is known, a person must be within a stride
/// of it to pass — which is what makes entering a place a walk through a door rather than a jump.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Passage {
    to: PlaceId,
    here: Option<LocalPosition>,
    there: Option<LocalPosition>,
}

impl Passage {
    /// A way from this place to `to`, with the doorway at `here` in this place's frame and at
    /// `there` in `to`'s.
    pub const fn new(
        to: PlaceId,
        here: Option<LocalPosition>,
        there: Option<LocalPosition>,
    ) -> Self {
        Self { to, here, there }
    }

    /// The place it leads to.
    pub const fn to(&self) -> PlaceId {
        self.to
    }

    /// The doorway, in this place's frame, if the world models it.
    pub const fn here(&self) -> Option<LocalPosition> {
        self.here
    }

    /// The same doorway, in the other place's frame, if the world models it.
    pub const fn there(&self) -> Option<LocalPosition> {
        self.there
    }
}

/// Every way out of one place, ordered by the place each leads to.
///
/// Owned by [`MovementSystem`] and written only while it reduces a
/// [`PassageOpened`](crate::PassageOpened), so the topology is a projection of the log like every
/// other state. It is a fact about where one can *walk*; a later system that opens and closes doors
/// reads it or replaces it with its own.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Passages {
    leads_to: Vec<Passage>,
}

owned_component! {
    component = Passages,
    owner = MovementSystem,
    component_type = "passages",
    schema_version = 1,
}

impl Passages {
    /// The way to `place`, if this place opens onto it.
    pub fn to(&self, place: PlaceId) -> Option<&Passage> {
        self.leads_to.iter().find(|passage| passage.to == place)
    }

    /// Every way out, in [`PlaceId`] order.
    pub fn iter(&self) -> impl Iterator<Item = &Passage> {
        self.leads_to.iter()
    }

    /// Records `passage`, replacing any earlier one to the same place and keeping the order.
    pub(crate) fn open(&mut self, passage: Passage) {
        match self
            .leads_to
            .binary_search_by_key(&passage.to, |existing| existing.to)
        {
            Ok(index) => self.leads_to[index] = passage,
            Err(index) => self.leads_to.insert(index, passage),
        }
    }
}
