//! Sit points written from a place's own furniture (S34-c3 SD-c3-3, SD-c3-4): the rule S34-c applies by hand
//! (SD-c-1's open front, SD-c-2's one person per 600 mm), applied by a tool, so a place's seats come from its
//! data and never from hand placement.
//!
//! ```text
//! for each furnishing whose kind the seating catalogue names as a bench, in key order:
//!     its box      the rectangle bounding the solids that name it
//!     its front    the box side whose outward normal is the furnishing's facing (a multiple of 90 000)
//!     n            floor(front length / pitch) seats, centred, numbered from the seated person's left
//!     each seat    PERSON_RADIUS + GAP out from the front, facing the furnishing's facing,
//!                  key <furnishing>.<i>, group <furnishing>
//!     kept when    inside the floor by that margin, that far from every solid, a spacing from every
//!                  doorway point and from every seat kept before it; otherwise dropped, named, never moved
//! ```
//!
//! Which kinds are seats is data: the catalogue (`systems/posture/seating.yaml`, [`SEATING_CATALOGUE`]), read
//! only by the generator, never by the server. No kind, key or world is named in this code.

use mineworld_bodies::{FurnishingKey, FurnishingKind, GAP, PERSON_RADIUS, PlaceShape};
use mineworld_contracts::{EntityKey, LocalPosition, Millidegrees, Millimetres, PlaceId};
use mineworld_kernel::WorldRead;
use mineworld_movement::Passages;
use serde::Deserialize;

use crate::key::{SitGroupKey, SitPointKey};
use crate::point::{InvalidSitPoints, SIT_POINT_SPACING, SitPoint, SitPoints};

/// The seating catalogue this repository ships, as text: which furnishing kinds are seats, and how.
pub const SEATING_CATALOGUE: &str = include_str!("../seating.yaml");

/// One person per this many millimetres of bench, unless the catalogue row says otherwise (SD-c-2).
pub const DEFAULT_PITCH: Millimetres = Millimetres::new(600);

/// The pitches a catalogue row may set, in millimetres: no closer than two seated people may sit
/// ([`SIT_POINT_SPACING`]), no wider than a generous armchair.
pub const PITCH_BOUNDS: std::ops::RangeInclusive<i32> = 510..=1_200;

/// How a seat is laid out on a furnishing of a kind. Only benches exist (Q-S34c3-6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SeatForm {
    /// People sit side by side along the front face, one per pitch.
    Bench,
}

/// One catalogue row: a furnishing kind that is a seat.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeatingRow {
    /// The furnishing kind, as bodies' `furnishings` name it.
    pub kind: FurnishingKind,
    /// How seats are laid out on it.
    pub form: SeatForm,
    /// Millimetres per person along the front; [`DEFAULT_PITCH`] when absent.
    #[serde(default)]
    pub pitch: Option<i32>,
}

/// The seating catalogue: which furnishing kinds are seats. Later rows override earlier ones by kind, so a
/// world's own file (`--seating`) adds kinds or changes one without editing this repository's.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Seating {
    rows: Vec<SeatingRow>,
}

/// Why a catalogue is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InvalidSeating {
    /// A row's pitch lies outside [`PITCH_BOUNDS`].
    #[error("the seating row for {} sets pitch {pitch} mm; it must be 510 to 1200 mm", kind.as_str())]
    Pitch {
        /// The row's kind.
        kind: FurnishingKind,
        /// The pitch it set.
        pitch: i32,
    },
}

impl Seating {
    /// A catalogue from its rows, each pitch checked.
    ///
    /// # Errors
    ///
    /// [`InvalidSeating::Pitch`] for a pitch outside [`PITCH_BOUNDS`].
    pub fn new(rows: Vec<SeatingRow>) -> Result<Self, InvalidSeating> {
        for row in &rows {
            if let Some(pitch) = row.pitch
                && !PITCH_BOUNDS.contains(&pitch)
            {
                return Err(InvalidSeating::Pitch {
                    kind: row.kind.clone(),
                    pitch,
                });
            }
        }
        Ok(Self { rows })
    }

    /// This catalogue with `other`'s rows laid over it: a row of `other` replaces this one's for its kind.
    #[must_use]
    pub fn overlaid(mut self, other: Self) -> Self {
        for row in other.rows {
            self.rows.retain(|kept| kept.kind != row.kind);
            self.rows.push(row);
        }
        self
    }

    /// The row for `kind`, if the kind is a seat.
    pub fn row(&self, kind: &FurnishingKind) -> Option<&SeatingRow> {
        self.rows.iter().rev().find(|row| &row.kind == kind)
    }
}

/// A doorway point of a place, in its own frame, and the place its passage leads to: a seat on one would
/// block the door (I-c3-5), and a dropped seat names the passage (`on-doorway to <place>`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Doorway {
    /// Where the passage meets this place.
    pub at: LocalPosition,
    /// The place the passage leads to, by its key.
    pub to: EntityKey,
}

/// Why a candidate seat got no point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DropReason {
    /// The furnishing's facing is not a multiple of 90 000 millidegrees, so its box has no front side.
    NotAxisAligned,
    /// No solid names the furnishing, so it has no box.
    NoSolid,
    /// The seat lies off the floor, or nearer its edge than a person's radius and gap.
    OffFloor,
    /// The seat lies within a person's radius and gap of a solid (its index in the place's solids).
    InSolid(usize),
    /// The seat lies nearer a doorway point than the spacing: the place that doorway's passage leads to.
    OnDoorway(EntityKey),
    /// The seat lies nearer a seat kept before it than the spacing.
    TooClose(SitPointKey),
    /// The seat's key or group is not a sit-point key (too long, or a character outside the grammar).
    BadKey(String),
}

impl std::fmt::Display for DropReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAxisAligned => write!(f, "not axis-aligned"),
            Self::NoSolid => write!(f, "no solid"),
            Self::OffFloor => write!(f, "off-floor"),
            Self::InSolid(index) => write!(f, "in-solid {index}"),
            Self::OnDoorway(to) => write!(f, "on-doorway to {to}"),
            Self::TooClose(key) => write!(f, "too-close {}", key.as_str()),
            Self::BadKey(key) => write!(f, "bad-key {key}"),
        }
    }
}

/// One seat that got no point: its furnishing, its number (0 when the whole furnishing gave none), and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dropped {
    /// The furnishing's key.
    pub furnishing: FurnishingKey,
    /// The seat's number on it, from 1; 0 when the furnishing as a whole gives no seat.
    pub seat: usize,
    /// Why.
    pub reason: DropReason,
}

/// What the generator writes for one place: the kept points, every dropped seat, and the furnishing kinds it
/// met that the catalogue does not name (so an author sees them).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Generated {
    /// The kept points, built by posture's own checks.
    pub points: SitPoints,
    /// Every seat that got no point, in the order met.
    pub dropped: Vec<Dropped>,
    /// Furnishing kinds of this place that are not seats, sorted, each once.
    pub not_seats: Vec<FurnishingKind>,
}

/// The sit points of one place, from its `body:` shape, its doorway points and the seating catalogue.
///
/// # Errors
///
/// What [`SitPoints::new`] refuses: more points than a place holds, or a coordinate beyond the bound.
pub fn generate(
    shape: &PlaceShape,
    doorways: &[Doorway],
    seating: &Seating,
) -> Result<Generated, InvalidSitPoints> {
    let margin = i64::from(PERSON_RADIUS.value() + GAP.value());
    let spacing = i64::from(SIT_POINT_SPACING.value());
    let mut furnishings: Vec<_> = shape.furnishings().iter().collect();
    furnishings.sort_by(|a, b| a.key().cmp(b.key()));
    let mut kept: Vec<(SitPoint, i64, i64)> = Vec::new();
    let mut dropped = Vec::new();
    let mut not_seats = std::collections::BTreeSet::new();
    for furnishing in furnishings {
        let key = furnishing.key().as_str();
        let Some(row) = seating.row(furnishing.kind()) else {
            not_seats.insert(furnishing.kind().clone());
            continue;
        };
        let whole = |reason| Dropped {
            furnishing: furnishing.key().clone(),
            seat: 0,
            reason,
        };
        let Some(side) = Side::of(furnishing.facing()) else {
            dropped.push(whole(DropReason::NotAxisAligned));
            continue;
        };
        let Some(bounds) = box_of(shape, key) else {
            dropped.push(whole(DropReason::NoSolid));
            continue;
        };
        let SeatForm::Bench = row.form;
        let pitch = i64::from(row.pitch.unwrap_or(DEFAULT_PITCH.value()));
        for (seat, (x, y)) in bench_seats(bounds, side, pitch, margin)
            .into_iter()
            .enumerate()
        {
            let seat = seat + 1;
            let drop = |reason| Dropped {
                furnishing: furnishing.key().clone(),
                seat,
                reason,
            };
            if let Some(reason) = blocked(shape, doorways, &kept, (x, y), margin, spacing) {
                dropped.push(drop(reason));
                continue;
            }
            match point(key, seat, (x, y), furnishing.facing()) {
                Ok(Some(point)) => kept.push((point, x, y)),
                Ok(None) => dropped.push(drop(DropReason::BadKey(format!("{key}.{seat}")))),
                Err(error) => return Err(error),
            }
        }
    }
    Ok(Generated {
        points: SitPoints::new(kept.into_iter().map(|(point, ..)| point).collect())?,
        dropped,
        not_seats: not_seats.into_iter().collect(),
    })
}

/// The four sides of an axis-aligned box, named by the outward direction of the front face.
#[derive(Debug, Clone, Copy)]
enum Side {
    North,
    East,
    South,
    West,
}

impl Side {
    fn of(facing: Millidegrees) -> Option<Self> {
        let turned = facing.value().rem_euclid(360_000);
        match turned {
            0 => Some(Self::North),
            90_000 => Some(Self::East),
            180_000 => Some(Self::South),
            270_000 => Some(Self::West),
            _ => None,
        }
    }
}

/// `(min_x, min_y, max_x, max_y)` of the solids naming `key`, or `None` when none does.
fn box_of(shape: &PlaceShape, key: &str) -> Option<(i64, i64, i64, i64)> {
    shape
        .solids()
        .iter()
        .filter(|solid| {
            solid
                .furnishing()
                .is_some_and(|named| named.as_str() == key)
        })
        .map(|solid| {
            (
                i64::from(solid.min().x().value()),
                i64::from(solid.min().y().value()),
                i64::from(solid.max().x().value()),
                i64::from(solid.max().y().value()),
            )
        })
        .reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)))
}

/// The seats of a bench: `floor(L / pitch)` along the front, centred, `margin` out from it, ordered from the
/// seated person's left to their right.
fn bench_seats(
    (min_x, min_y, max_x, max_y): (i64, i64, i64, i64),
    side: Side,
    pitch: i64,
    margin: i64,
) -> Vec<(i64, i64)> {
    // (front line, along from, along to, outward sign, along the person's left-to-right sign)
    let (length, centre) = match side {
        Side::North | Side::South => (max_x - min_x, min_x + max_x),
        Side::East | Side::West => (max_y - min_y, min_y + max_y),
    };
    let count = length / pitch;
    (1..=count)
        .map(|seat| {
            // Twice the offset from the centre, so an odd count and an even one are both exact.
            let twice = (2 * seat - count - 1) * pitch;
            match side {
                // Facing north, the left hand is west: seats run west to east.
                Side::North => ((centre + twice) / 2, max_y + margin),
                // Facing east, the left hand is north: seats run north to south.
                Side::East => (max_x + margin, (centre - twice) / 2),
                // Facing south, the left hand is east: seats run east to west.
                Side::South => ((centre - twice) / 2, min_y - margin),
                // Facing west, the left hand is south: seats run south to north.
                Side::West => (min_x - margin, (centre + twice) / 2),
            }
        })
        .collect()
}

/// Why the seat at `(x, y)` may not be kept, if it may not.
fn blocked(
    shape: &PlaceShape,
    doorways: &[Doorway],
    kept: &[(SitPoint, i64, i64)],
    (x, y): (i64, i64),
    margin: i64,
    spacing: i64,
) -> Option<DropReason> {
    let floor = shape.floor();
    let (fx0, fy0) = (
        i64::from(floor.min().x().value()),
        i64::from(floor.min().y().value()),
    );
    let (fx1, fy1) = (
        i64::from(floor.max().x().value()),
        i64::from(floor.max().y().value()),
    );
    if x < fx0 + margin || x > fx1 - margin || y < fy0 + margin || y > fy1 - margin {
        return Some(DropReason::OffFloor);
    }
    for (index, solid) in shape.solids().iter().enumerate() {
        let (sx0, sy0) = (
            i64::from(solid.min().x().value()),
            i64::from(solid.min().y().value()),
        );
        let (sx1, sy1) = (
            i64::from(solid.max().x().value()),
            i64::from(solid.max().y().value()),
        );
        let dx = (sx0 - x).max(0).max(x - sx1);
        let dy = (sy0 - y).max(0).max(y - sy1);
        if dx * dx + dy * dy < margin * margin {
            return Some(DropReason::InSolid(index));
        }
    }
    for door in doorways {
        let dx = i64::from(door.at.x().value()) - x;
        let dy = i64::from(door.at.y().value()) - y;
        if dx * dx + dy * dy < spacing * spacing {
            return Some(DropReason::OnDoorway(door.to.clone()));
        }
    }
    kept.iter()
        .find(|(_, kx, ky)| (kx - x) * (kx - x) + (ky - y) * (ky - y) < spacing * spacing)
        .map(|(point, ..)| DropReason::TooClose(point.key().clone()))
}

/// The sit point for seat `seat` of furnishing `key`, or `None` when its key or group breaks the grammar.
fn point(
    key: &str,
    seat: usize,
    (x, y): (i64, i64),
    facing: Millidegrees,
) -> Result<Option<SitPoint>, InvalidSitPoints> {
    let (Ok(point_key), Ok(group)) = (
        SitPointKey::new(format!("{key}.{seat}")),
        SitGroupKey::new(key.to_owned()),
    ) else {
        return Ok(None);
    };
    // `blocked` kept the seat only inside the floor, whose corners are `i32` millimetres, so it fits.
    let millimetres = |value: i64| {
        Millimetres::new(i32::try_from(value).expect("a kept seat lies inside the i32 floor"))
    };
    SitPoint::new(
        point_key,
        millimetres(x),
        millimetres(y),
        Millidegrees::new(facing.value().rem_euclid(360_000)),
        Some(group),
    )
    .map(Some)
}

/// The doorway points of `place` in a begun world: the `here` of each of its passages (movement's
/// `passages`), named by the place the passage leads to. A seat on one would block the door (I-c3-5).
///
/// This includes a doorway written only in a neighbour's file: movement opens every passage on both
/// sides (`passage-opened` gives each place its own [`Passage`](mineworld_movement::Passage), `here` and `there` swapped), so the
/// neighbour's `there` is this place's own `here`, and reading other places' components would only repeat
/// it (`tests/generate.rs`, the inbound-doorway case).
pub fn doorways(world: &WorldRead<'_>, place: PlaceId) -> Vec<Doorway> {
    world
        .component::<Passages>(place.entity_id())
        .into_iter()
        .flat_map(Passages::iter)
        .filter_map(|passage| {
            let at = passage.here()?;
            // Movement opens a passage only between two places that exist (`is_place`).
            let to = world
                .entity(passage.to().entity_id())
                .expect("a passage leads to a place that exists")
                .key()
                .clone();
            Some(Doorway { at, to })
        })
        .collect()
}

/// [`generate`] for `place` of a begun world: its `body:` shape and its doorways as the world holds them.
/// `None` when the place has no shape (a world without bodies, or a place without a `body:` section).
///
/// # Errors
///
/// As [`generate`].
pub fn generate_in(
    world: &WorldRead<'_>,
    place: PlaceId,
    seating: &Seating,
) -> Option<Result<Generated, InvalidSitPoints>> {
    let shape = world.component::<PlaceShape>(place.entity_id())?;
    Some(generate(shape, &doorways(world, place), seating))
}
