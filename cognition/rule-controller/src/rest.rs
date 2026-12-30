//! The rest band: a person who stays where they are sits down where the world lets them
//! (`pr-s34d-npcs-agents-sit.md` SD-d-3, S34-d1; `DECISIONS.md` `ARC-147`).
//!
//! The world discloses facts and posture gives the verdicts; this band reads both and computes neither:
//!
//! ```text
//! my place's sit-points     disclosed by posture to whoever perceives the place: each point's key and at
//! a sit { point } offer     one complete offer per sit point, available or refused with posture's verdict
//! ```
//!
//! It acts only when I am not walking, I am part of no group activity (a member's consult stays with the
//! activity, as no doorway is drawn for it; D-d1-4, AC-FAD-1), and my day keeps me here (no agenda, or at my
//! agenda's place):
//!
//! ```text
//! 1  an available sit offer                    attempt the first, in observation order
//! 2  else the disclosed seats, nearest first   walk to the first whose offer is refused only
//!    (ties by key)                             too_far_away, or that is not offered at all (posture offers
//!                                              sit only within its offer range, Q-S34c3-3)
//! 3  else the nearest refused way-blocked      walk round to it: free and in reach, something is between
//!    a seat with a thing lying on its spot     never sought: I see it lying there (bodies' loose-objects)
//!    a seat refused for any other reason       never chosen: taken, crowded, forbidden, busy
//! both when the joint initiative roll hits this band (SITS; ARC-392, initiative.rs)
//! ```
//!
//! Seated and staying, it holds the consult on the same draw (Q-S34d1-1, ruled 2026-11-27), so a spell lasts
//! about two consults. It never decides `stand`: a seated person gets up by setting off somewhere through
//! another band, which posture turns into `stood-up { moved }` (Q-S34-4). `sit` and `stand` are decided by name
//! (`paced.rs` `DECIDED_BY_NAME`), so the offered band never draws them (`ARC-151`) — that alone ends the
//! chance `stand` people bobbed on (F-d-2).
//!
//! **Inert without posture (I-S34-6).** With no `sit` offer and no disclosed sit point this band takes no
//! draw and decides nothing, so a world without posture decides exactly as before.
//!
//! `posture` is read by its slugs and JSON, never through the pack's crate: that crate links bodies, which
//! links a market pack (`ARC-35` check 2), as `needs` is read (`needs.rs`).

use mineworld_contracts::{
    ActionRequest, Affordance, LocalPosition, Millimetres, Observation, Rejection,
};
use mineworld_decision::{Draw, PerHour};
use mineworld_movement::Destination;
use serde::Deserialize;
use serde_json::Value;

use crate::act::walk_to;
use crate::read::{distance, walks};

/// The action type posture provides to sit, by its slug.
pub const SIT: &str = "sit";

/// The action type posture provides to stand, by its slug.
pub const STAND: &str = "stand";

/// The component type posture discloses a place's sit points on, by its slug.
pub const SIT_POINTS: &str = "sit-points";

/// The component type posture discloses a seated person's row on, by its slug.
pub const POSTURE_STATE: &str = "posture-state";

/// The component type bodies discloses the things lying in a place on, by its slug.
pub const LOOSE_OBJECTS: &str = "loose-objects";

/// Posture's own refusal of a free seat in reach with something in the straight way to it, by its slug.
pub const WAY_BLOCKED: &str = "way-blocked";

/// How near a sit point a thing must lie for nobody to stand there, millimetres: bodies' `PERSON_RADIUS` and `GAP`,
/// the clearance posture's sit points keep from furniture (`ARC-147`). Bodies links a market pack, which this
/// controller may not (`ARC-35` check 2); `systems/posture/tests/resting.rs` holds the two equal.
pub const STANDING_ROOM: i64 = 260;

/// Where this band could act: how often the person sits, or sets off for a free seat, an *initiative*
/// (`ARC-392`): an even chance per 900 s consult, read as a rate. A literal, set once and never derived from
/// what it produces (`ARC-23` rule 2), like `FOLLOWS_AGENDA`.
pub(crate) const SITS: PerHour = PerHour::per_consult(50, 900);

/// Out of 100, seated and staying: how often the consult is held seated. Not converted (`ARC-392`): it is a
/// fixed share that thins the initiatives below it, whose own chances carry the consult's exposure, so a seated
/// person's rate of setting off stays invariant; scaling it too would scale those initiatives twice.
pub(crate) const STAYS_SEATED_BELOW: u64 = 50;

/// The draw index this band uses: new, independent of every other band's (0-6, 8-15).
pub(crate) const REST_DRAW: u64 = 16;

/// A sit point of my place, as posture discloses it: its key, and where a seated person is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seat {
    /// The point's key, the name a `sit` payload carries.
    pub key: String,
    /// The seated person's position on the place's floor.
    pub at: LocalPosition,
}

#[derive(Deserialize)]
struct DisclosedPoint {
    key: String,
    at: DisclosedSpot,
}

#[derive(Deserialize)]
struct DisclosedSpot {
    x: i32,
    y: i32,
}

/// The sit points my place discloses, in the order disclosed; none in a world without posture.
pub fn seats(observation: &Observation<Value>) -> Vec<Seat> {
    let Some(here) = observation.self_location() else {
        return Vec::new();
    };
    let Some(record) = observation
        .entity(here.place().entity_id())
        .and_then(|place| {
            place
                .components()
                .iter()
                .find(|record| record.component_type().as_str() == SIT_POINTS)
        })
    else {
        return Vec::new();
    };
    // A `sit-points` record this controller cannot read (another schema version) offers it no seat to walk
    // to: the person still sits on an available `sit` offer, which carries its own request, and a test
    // over the shipped worlds (`posture_life`, AC-d-3) fails loudly if seats stop being read at all.
    let points: Vec<DisclosedPoint> = match serde_json::from_value(record.payload().clone()) {
        Ok(points) => points,
        Err(_unreadable) => return Vec::new(),
    };
    points
        .into_iter()
        .map(|point| Seat {
            key: point.key,
            at: LocalPosition::on_ground(
                Millimetres::new(point.at.x),
                Millimetres::new(point.at.y),
            ),
        })
        .collect()
}

/// The sit point a complete `sit` offer names, by its payload's `point`; none for any other offer.
pub fn sit_point(affordance: &Affordance<Value>) -> Option<&str> {
    if affordance.action_type().as_str() != SIT {
        return None;
    }
    affordance.payload()?.get("point")?.as_str()
}

/// What the rest rule chose, before any draw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rest {
    /// Attempt the available complete `sit` offer at this index of the observation's affordances.
    Sit(usize),
    /// Walk to this free seat, out of reach or out of offer range.
    SeekSeat(Seat),
}

/// The first available complete `sit` offer, as its index in the observation's affordances.
pub fn available_sit(observation: &Observation<Value>) -> Option<usize> {
    observation
        .affordances()
        .iter()
        .position(|affordance| affordance.is_available() && sit_point(affordance).is_some())
}

/// A thing lying in my place, as bodies discloses it: its shape and where its centre is.
#[derive(Deserialize)]
struct Lying {
    shape: Shape,
    at: DisclosedSpot,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Shape {
    /// Half its width and half its depth.
    Box {
        x: i32,
        y: i32,
    },
    Ball(i32),
}

impl Lying {
    /// Whether it leaves nobody room to stand at `spot`.
    fn covers(&self, spot: LocalPosition) -> bool {
        let (half_x, half_y) = match self.shape {
            Shape::Box { x, y } => (x, y),
            Shape::Ball(radius) => (radius, radius),
        };
        let gap = |a: i32, b: i32, half: i32| {
            ((i64::from(a) - i64::from(b)).abs() - i64::from(half)).max(0)
        };
        let dx = gap(spot.x().value(), self.at.x, half_x);
        let dy = gap(spot.y().value(), self.at.y, half_y);
        dx * dx + dy * dy < STANDING_ROOM * STANDING_ROOM
    }
}

/// The things I see lying in my place; none in a world without bodies, or in a listing I cannot read.
fn things(observation: &Observation<Value>) -> Vec<Lying> {
    observation
        .self_location()
        .and_then(|here| observation.entity(here.place().entity_id()))
        .and_then(|place| {
            place
                .components()
                .iter()
                .find(|record| record.component_type().as_str() == LOOSE_OBJECTS)
        })
        .and_then(|record| serde_json::from_value(record.payload().clone()).ok())
        .unwrap_or_default()
}

/// The disclosed seat worth walking to: the nearest refused only `too_far_away` or not offered; when there
/// is none, the nearest refused `way-blocked`. Ties by key. A seat refused for any other reason is never
/// chosen, nor one with a thing lying where I would stand: I see it, and setting off again each time the
/// rest band is drawn would not move it.
pub fn seat_to_seek(observation: &Observation<Value>) -> Option<Seat> {
    let from = observation.self_location()?.local()?;
    let things = things(observation);
    let mut seats: Vec<(bool, Seat)> = seats(observation)
        .into_iter()
        .filter(|seat| !things.iter().any(|thing| thing.covers(seat.at)))
        .filter_map(|seat| {
            let offer = observation
                .affordances()
                .iter()
                .find(|affordance| sit_point(affordance) == Some(seat.key.as_str()));
            let blocked = match offer.map(Affordance::unavailable_reason) {
                None | Some(Some(Rejection::TooFarAway)) => false,
                Some(Some(Rejection::System { code, .. })) if code.as_str() == WAY_BLOCKED => true,
                Some(_) => return None,
            };
            Some((blocked, seat))
        })
        .collect();
    seats.sort_by(|(a_blocked, a), (b_blocked, b)| {
        a_blocked
            .cmp(b_blocked)
            .then_with(|| distance(from, a.at).cmp(&distance(from, b.at)))
            .then_with(|| a.key.cmp(&b.key))
    });
    seats.into_iter().next().map(|(_, seat)| seat)
}

/// The rest rule's choice at this observation, before any draw: an available sit, else a free seat to walk
/// to; nothing when I am walking or the world offers no seat.
pub fn choose(observation: &Observation<Value>) -> Option<Rest> {
    // Seated, posture offers no `sit`: every disclosed seat would read "not offered", so a seated person
    // seeks no seat (Q-S34d1-1 ruling; see `seated`).
    if walks(observation) || seated(observation) {
        return None;
    }
    available_sit(observation)
        .map(Rest::Sit)
        .or_else(|| seat_to_seek(observation).map(Rest::SeekSeat))
}

/// Whether posture discloses me seated: my own `posture-state` record, read by slug.
pub fn seated(observation: &Observation<Value>) -> bool {
    observation
        .entity(observation.observer())
        .is_some_and(|me| {
            me.components()
                .iter()
                .any(|record| record.component_type().as_str() == POSTURE_STATE)
        })
}

/// The request a rest choice submits: the offer's own request, or a `walk-to` the seat's position.
/// `Some(None)` when my walk already goes there.
pub fn request(observation: &Observation<Value>, rest: &Rest) -> Option<Option<ActionRequest>> {
    match rest {
        Rest::Sit(index) => {
            let offer = observation.affordances().get(*index)?;
            Some(offer.request(observation.observer(), encoded))
        }
        Rest::SeekSeat(seat) => {
            let here = *observation.self_location()?;
            Some(walk_to(observation, Destination::Place(here.with_local(seat.at)))?.request())
        }
    }
}

/// Seated and staying: whether this consult is held seated, on the rest draw — a fixed share, never converted
/// (`ARC-392`, D-b-4; operator ruling 2026-11-27 on Q-S34d1-1, "坐姿按推荐"). Checked before the joint initiative
/// roll, which it thins.
pub(crate) fn holds_seat(observation: &Observation<Value>, draw: &Draw, staying: bool) -> bool {
    staying && seated(observation) && draw.below(100, REST_DRAW) < STAYS_SEATED_BELOW
}

/// What the rest band would do if the joint initiative roll hits it (`initiative.rs`): staying, not seated, with
/// a seat to sit on or walk to — its request, `Some(None)` when already on my way there. `None`: no range.
pub(crate) fn sits(
    observation: &Observation<Value>,
    staying: bool,
) -> Option<Option<ActionRequest>> {
    if !staying || seated(observation) {
        return None;
    }
    request(observation, &choose(observation)?)
}

/// The rest band alone, as its tests read it: the seated hold, else a sit on the rest draw at `SITS · elapsed`.
#[cfg(test)]
pub(crate) fn band(
    observation: &Observation<Value>,
    draw: &Draw,
    staying: bool,
    elapsed: mineworld_contracts::SimDuration,
) -> Option<Option<ActionRequest>> {
    if holds_seat(observation, draw, staying) {
        return Some(None);
    }
    let sat = sits(observation, staying)?;
    (draw.ppm(REST_DRAW) < mineworld_decision::chance_ppm(SITS, elapsed)).then_some(sat)
}

/// This controller's payload encoding for an offered affordance, as `offered.rs`'s.
fn encoded(payload: &Value) -> Vec<u8> {
    serde_json::to_vec(payload).expect("a JSON value is JSON-representable")
}
