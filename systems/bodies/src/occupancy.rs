//! A place's occupancy: the most people it admits, authored or derived from a building code
//! (`DECISIONS.md` `ARC-394`; design `pr-lt-a-occupancy.md` §3.2).
//!
//! ```text
//! body.occupancy   absent    no limit: today's behaviour
//!                  ibc       derived once, at seeding, from the floor and the place's role tag
//!                  1…10000   stated: a whole number of people
//! ```
//!
//! The derivation is `load = max(1, ⌊floor area ÷ occupant-load factor⌋)` over the floor rectangle
//! (gross area; the rows the code states as net are applied to the same rectangle, because a place's
//! floor is its interior and its solids are furniture). It is computed once, when the section is
//! seeded, and stored as a whole number in [`PlaceShape`](crate::PlaceShape), so a later edit of the
//! table cannot change a running save (`ARC-25`). Integer arithmetic only: 1 ft² is exactly
//! 92 903.04 mm², so a factor of `f` ft² is `f × 9 290 304 / 100` mm² and the quotient is taken exactly.
//!
//! # The table — IBC 2021 Table 1004.5, *Maximum Floor Area Allowances per Occupant*
//!
//! Read 2026-12-13 from the State of Washington's adopted text of the 2021 International Building
//! Code, WAC 51-54A-1004 (Table 1004.5 reproduced without amendment on these rows),
//! <https://lawfilesext.leg.wa.gov/Law/WAC/WAC%20%2051%20%20TITLE/WAC%20%2051%20-%2054A%20CHAPTER/WAC%20%2051%20-%2054A-1004.htm>;
//! the ICC's own public-access viewer refuses automated reads (HTTP 403 that day). Every row below
//! was read there; none is guessed.
//!
//! | Use (IBC row) | Factor | Role tags (first row that matches, in this order) |
//! | --- | --- | --- |
//! | Residential | 200 ft² gross | `residential` |
//! | Business areas | 150 ft² gross | `office`, `workplace`, `clinic` |
//! | Mercantile | 60 ft² gross | `shop`, `store`, `bakery`, `pharmacy`, `hardware` |
//! | Assembly without fixed seats, unconcentrated (tables and chairs) | 15 ft² net | `cafe`, `diner`, `restaurant` |
//! | Airport terminal, waiting areas — the closest row for a rail station hall or ticket office (Q-LTa-5) | 15 ft² gross | `station`, `ticket-office` |
//! | Library, reading rooms | 50 ft² net | `library` |
//!
//! A place tagged `outdoor` has no limit, whatever else it is tagged (checked first). A place whose
//! tags match no row has no limit either — never an accidental refusal — and `mineworld validate`
//! lists it (M2). The tag names are content vocabulary read here and nowhere else in this pack; the
//! mapping is part of the pack's version, so changing it bumps [`BodiesSystem`](crate::BodiesSystem).

use mineworld_contracts::{
    EntityType, LifecycleState, PersonId, PlaceId, Rejection, RejectionCode, Tags,
};
use mineworld_home::{home_of, residents_of};
use mineworld_kernel::WorldRead;
use mineworld_presence::{Arriving, Presence};
use serde::{Deserialize, Serialize};

use crate::component::{Floor, PlaceShape};
use crate::system::name;

/// Why an entry was refused: the place holds its limit (`ARC-394`).
pub const PLACE_FULL: RejectionCode = RejectionCode::from_static("place-full");

/// The largest stated occupancy.
pub const OCCUPANCY_MAX: u32 = 10_000;

/// The tag that makes a place outdoor: no limit.
const OUTDOOR: &str = "outdoor";

/// One row of IBC 2021 Table 1004.5 that a role tag maps to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Use {
    /// Residential: 200 ft² gross per occupant.
    Residential,
    /// Business areas: 150 ft² gross.
    Business,
    /// Mercantile: 60 ft² gross.
    Mercantile,
    /// Assembly without fixed seats, unconcentrated (tables and chairs): 15 ft² net.
    AssemblyUnconcentrated,
    /// Airport terminal, waiting areas: 15 ft² gross.
    WaitingArea,
    /// Library, reading rooms: 50 ft² net.
    LibraryReading,
}

/// Every mapped row, in the order a place's tags are matched against them, with its factor in square
/// feet and the role tags it covers.
const ROWS: [(Use, u64, &[&str]); 6] = [
    (Use::Residential, 200, &["residential"]),
    (Use::Business, 150, &["office", "workplace", "clinic"]),
    (
        Use::Mercantile,
        60,
        &["shop", "store", "bakery", "pharmacy", "hardware"],
    ),
    (
        Use::AssemblyUnconcentrated,
        15,
        &["cafe", "diner", "restaurant"],
    ),
    (Use::WaitingArea, 15, &["station", "ticket-office"]),
    (Use::LibraryReading, 50, &["library"]),
];

/// 1 ft² is 9 290 304 / 100 mm², exactly (0.3048 m to the foot).
const MM2_PER_FT2_TIMES_100: u64 = 9_290_304;

/// How a place's limit was set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Basis {
    /// Stated by the author.
    Stated,
    /// Derived from IBC 2021 Table 1004.5, by this use.
    #[serde(rename = "ibc-2021")]
    Ibc2021(Use),
    /// Derived from IBC 2021 Table 1004.5 by this use, and capped at what the place's furnished floor
    /// holds under `ARC-340`'s rule, which was the smaller (`ARC-394`, design DEV-a-7 ruling A).
    #[serde(rename = "ibc-2021-floor")]
    Ibc2021Floor(Use),
}

/// A place's occupancy limit, resolved: the most non-resident people it admits, and how that number
/// was set. Stored in the place's shape; never recomputed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Occupancy {
    load: u32,
    basis: Basis,
}

impl Occupancy {
    /// A limit of `load` people, set by `basis`.
    pub(crate) const fn new(load: u32, basis: Basis) -> Self {
        Self { load, basis }
    }

    /// The limit: a whole number of people, at least 1.
    pub const fn load(&self) -> u32 {
        self.load
    }

    /// How it was set.
    pub const fn basis(&self) -> Basis {
        self.basis
    }
}

/// `body.occupancy` as authored: `ibc`, or a whole number of people in `1 ..= 10 000`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(try_from = "Written")]
#[schemars(with = "Written")]
pub enum AuthoredOccupancy {
    /// Derive the limit from the floor and the place's role tag (IBC 2021 Table 1004.5).
    Ibc,
    /// State it.
    Stated(u32),
}

/// The two forms as written.
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(untagged)]
enum Written {
    /// A whole number of people, 1 to 10000.
    People(#[schemars(range(min = 1, max = 10_000))] i64),
    /// `ibc`: derive it from the floor and the place's role tag.
    Derived(Ibc),
}

/// The literal `ibc`.
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
enum Ibc {
    /// Derive from IBC 2021 Table 1004.5.
    Ibc,
}

impl TryFrom<Written> for AuthoredOccupancy {
    type Error = String;

    fn try_from(written: Written) -> Result<Self, String> {
        match written {
            Written::Derived(Ibc::Ibc) => Ok(Self::Ibc),
            Written::People(people) => u32::try_from(people)
                .ok()
                .filter(|people| (1..=OCCUPANCY_MAX).contains(people))
                .map(Self::Stated)
                .ok_or_else(|| {
                    format!(
                        "an occupancy is `ibc` or a whole number of people from 1 to \
                         {OCCUPANCY_MAX}, not {people}"
                    )
                }),
        }
    }
}

/// The IBC row a place with these tags uses: [`None`] for an outdoor place and for one whose tags
/// match no row.
pub(crate) fn use_of(tags: &Tags) -> Option<Use> {
    let has = |tag: &str| tags.iter().any(|t| t.as_str() == tag);
    if has(OUTDOOR) {
        return None;
    }
    ROWS.iter()
        .find(|(_, _, mapped)| mapped.iter().any(|tag| has(tag)))
        .map(|(used, _, _)| *used)
}

/// The factor of `used`, in square feet.
fn factor_ft2(used: Use) -> u64 {
    ROWS.iter()
        .find(|(row, _, _)| *row == used)
        .map_or(0, |(_, ft2, _)| *ft2)
}

/// The derived load of a floor under `used`: `max(1, ⌊area ÷ factor⌋)`, exactly.
pub(crate) fn derived_load(floor: Floor, used: Use) -> u32 {
    let wide = u64::from((floor.max().x().value() - floor.min().x().value()).unsigned_abs());
    let deep = u64::from((floor.max().y().value() - floor.min().y().value()).unsigned_abs());
    let area_mm2 = u128::from(wide) * u128::from(deep);
    let per_person = u128::from(factor_ft2(used) * MM2_PER_FT2_TIMES_100);
    let load = (area_mm2 * 100) / per_person;
    u32::try_from(load).unwrap_or(u32::MAX).max(1)
}

/// The most people a furnished floor holds under `ARC-340`'s rule — `4 · (n − 1) + 1` points of the
/// 650 mm grid, free of its solids, for `n` people: `⌊(capacity − 1) / 4⌋ + 1`.
pub(crate) fn floor_holds(shape: &PlaceShape) -> u32 {
    let capacity = shape.room().capacity();
    u32::try_from(capacity.saturating_sub(1) / 4 + 1).unwrap_or(u32::MAX)
}

/// The limit an authored occupancy resolves to on a place with this shape and these tags: a stated
/// number as stated; `ibc` derived by the place's row — capped at what its furnished floor holds
/// (`ARC-394`; DEV-a-7 ruling A: a building code's load may pack people tighter than a floor with
/// tables in it can) — or no limit where no row applies.
pub(crate) fn resolved(
    authored: AuthoredOccupancy,
    shape: &PlaceShape,
    tags: &Tags,
) -> Option<Occupancy> {
    match authored {
        AuthoredOccupancy::Stated(people) => Some(Occupancy::new(people, Basis::Stated)),
        AuthoredOccupancy::Ibc => use_of(tags).map(|used| {
            let code = derived_load(shape.floor(), used);
            let floor = floor_holds(shape);
            if floor < code {
                Occupancy::new(floor, Basis::Ibc2021Floor(used))
            } else {
                Occupancy::new(code, Basis::Ibc2021(used))
            }
        }),
    }
}

/// What `mineworld validate` says about a place whose `occupancy: ibc` resolves to no limit, or
/// [`None`] when it has one.
pub(crate) fn unmapped_note(authored: AuthoredOccupancy, tags: &Tags) -> Option<String> {
    if authored != AuthoredOccupancy::Ibc || use_of(tags).is_some() {
        return None;
    }
    let outdoor = tags.iter().any(|t| t.as_str() == OUTDOOR);
    Some(if outdoor {
        "occupancy: ibc on an outdoor place: no limit".to_owned()
    } else {
        format!(
            "occupancy: ibc, but no role tag maps to an IBC 2021 Table 1004.5 use (tags: {}): no \
             limit",
            tags.iter()
                .map(|t| t.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )
    })
}

/// The living Persons whose presence is in `place`, with or without a position: everyone present,
/// residents included.
fn present(world: &WorldRead<'_>, place: PlaceId) -> usize {
    world
        .components::<Presence>()
        .filter(|(_, presence)| presence.location().place() == place)
        .filter(|(person, _)| {
            world.entity(*person).is_some_and(|entity| {
                entity.entity_type() == EntityType::Person
                    && entity.lifecycle() != LifecycleState::Destroyed
            })
        })
        .count()
}

/// A place's **effective** limit (design §3.2, Q-LTa-3 B): `load + residents` for a place someone
/// lives in, `load` otherwise. The residents are read at the moment of the question, from `home`'s
/// published read API, so nothing is stored and the count follows `home` exactly.
fn limit(world: &WorldRead<'_>, place: PlaceId, occupancy: Occupancy) -> usize {
    usize::try_from(occupancy.load()).unwrap_or(usize::MAX) + residents_of(world, place).len()
}

/// Whether `place` admits `arriving` (design §3.3, §3.3a): admitted where the place has no limit; a resident
/// always admitted to their own home (M2); a walker passing through — their walk enters the place next and goes
/// on — admitted when the next place admits them and while the floor has room (DEV-a-9); anyone stopping refused
/// `place-full` once the people present, residents included, reach the effective limit. Reads only this pack's
/// [`PlaceShape`], presence's published [`Presence`], movement's `Walking` (by type) and `home`'s `home_of` /
/// `residents_of`; writes nothing.
pub(crate) fn admits(world: &WorldRead<'_>, arriving: &Arriving) -> Result<(), Rejection> {
    let person = arriving.person();
    let place = arriving.to().place();
    let walking = world.component::<mineworld_movement::Walking>(person.entity_id());
    let route = walking
        .map(mineworld_movement::Walking::legs)
        .filter(|legs| legs.first() == Some(&place))
        .map_or(&[][..], |legs| &legs[1..]);
    admits_along(world, person, place, route)
}

/// [`admits`] for `person` entering `place` with `onward` the places their walk goes on to after it, in order.
fn admits_along(
    world: &WorldRead<'_>,
    person: PersonId,
    place: PlaceId,
    onward: &[PlaceId],
) -> Result<(), Rejection> {
    let Some(shape) = world.component::<PlaceShape>(place.entity_id()) else {
        return Ok(());
    };
    let Some(occupancy) = shape.occupancy() else {
        return Ok(());
    };
    if home_of(world, person) == Some(place) {
        return Ok(());
    }
    let full = |detail: String| Rejection::System {
        code: PLACE_FULL,
        detail: Some(detail),
    };
    if let Some((next, rest)) = onward.split_first() {
        // Passing through (§3.3a): the place's limit is for people who stop; its floor is for everyone.
        let floor = usize::try_from(floor_holds(shape)).unwrap_or(usize::MAX);
        if present(world, place) + residents_absent(world, place) >= floor {
            return Err(full(format!(
                "{} holds as many as its floor holds, {floor}",
                name(world, place.entity_id())
            )));
        }
        return admits_along(world, person, *next, rest);
    }
    let limit = limit(world, place, occupancy);
    if present(world, place) >= limit {
        return Err(full(format!(
            "{} holds its occupancy of {limit}",
            name(world, place.entity_id())
        )));
    }
    Ok(())
}

/// The residents of `place` whose presence is elsewhere: each may still arrive (§3.4).
fn residents_absent(world: &WorldRead<'_>, place: PlaceId) -> usize {
    residents_of(world, place)
        .into_iter()
        .filter(|resident| {
            world
                .component::<Presence>(resident.entity_id())
                .is_none_or(|presence| presence.location().place() != place)
        })
        .count()
}

/// The most people `place` can ever hold, which its floor must have room for (design §3.4,
/// amending `ARC-340`): `min(reach, limit + residents)` for a place with a limit — non-residents are
/// admitted only while fewer than the effective limit are present, and every resident may still
/// arrive — and `reach` for a place without one.
pub(crate) fn held(
    world: &WorldRead<'_>,
    place: PlaceId,
    shape: &PlaceShape,
    reach: usize,
) -> usize {
    match shape.occupancy() {
        None => reach,
        Some(occupancy) => {
            let residents = residents_of(world, place).len();
            reach.min(limit(world, place, occupancy).saturating_add(residents))
        }
    }
}

/// The non-residents authored into `place` beyond its effective limit, as `(non-residents, limit)`
/// (design §3.4, F-a-3; DEV-a-1 ruling A): [`None`] when they fit, or the place has no limit. Asked
/// once, at genesis, when every home is known; otherwise the first resident to walk in could find
/// no free point (E3).
pub(crate) fn over_occupied(
    world: &WorldRead<'_>,
    place: PlaceId,
    shape: &PlaceShape,
) -> Option<(usize, usize)> {
    let occupancy = shape.occupancy()?;
    let non_residents = world
        .components::<Presence>()
        .filter(|(_, presence)| presence.location().place() == place)
        .filter_map(|(person, _)| PersonId::new(person, EntityType::Person).ok())
        .filter(|person| {
            world
                .entity(person.entity_id())
                .is_some_and(|entity| entity.lifecycle() != LifecycleState::Destroyed)
        })
        .filter(|person| home_of(world, *person) != Some(place))
        .count();
    let limit = limit(world, place, occupancy);
    (non_residents > limit).then_some((non_residents, limit))
}

#[cfg(test)]
mod tests {
    use super::*;
    use mineworld_contracts::Tag;

    fn tags(names: &[&str]) -> Tags {
        Tags::new(names.iter().map(|name| Tag::new(*name).expect("a tag")))
    }

    fn floor(x: i32, y: i32) -> Floor {
        serde_json::from_value(
            serde_json::json!({ "min": { "x": 0, "y": 0 }, "max": { "x": x, "y": y } }),
        )
        .expect("a floor")
    }

    /// The rooms of the design's §2.3, by hand: area in m² ÷ factor in m² (ft² × 0.09290304), floored.
    #[test]
    fn the_measured_rooms_load_as_computed_by_hand() {
        // Market Town store, 7.9 × 7.35 m = 58.065 m²; mercantile 5.574 m² → 10.41 → 10.
        assert_eq!(derived_load(floor(7_900, 7_350), Use::Mercantile), 10);
        // Market Town workplace, 9 × 7 = 63 m²; business 13.935 m² → 4.52 → 4.
        assert_eq!(derived_load(floor(9_000, 7_000), Use::Business), 4);
        // Lakeside bakery, 8 × 6 = 48 m²; mercantile → 8.61 → 8.
        assert_eq!(derived_load(floor(8_000, 6_000), Use::Mercantile), 8);
        // Lakeside boathouse, 12 × 6 = 72 m²; residential 18.581 m² → 3.87 → 3.
        assert_eq!(derived_load(floor(12_000, 6_000), Use::Residential), 3);
        // A 75 m² flat (D-LT-4's reference) → 4.03 → 4.
        assert_eq!(derived_load(floor(10_000, 7_500), Use::Residential), 4);
        // Exactly one factor: 15 ft² = 1.39354 m², a 1 000 × 1 393.5456 mm floor is not quite one →
        // floored to 0, raised to 1; and 10 ft² of floor holds 1 under any row.
        assert_eq!(
            derived_load(floor(1_000, 1_000), Use::AssemblyUnconcentrated),
            1
        );
        // A café of 85.9 m² (Market Town) → 61.6 → 61.
        assert_eq!(
            derived_load(floor(10_000, 8_590), Use::AssemblyUnconcentrated),
            61
        );
    }

    fn shape_of(x: i32, y: i32) -> PlaceShape {
        shaped(x, y, &[])
    }

    /// A floor `x` × `y` with these solids `(x0, y0, x1, y1)`, each 700 mm high.
    fn shaped(x: i32, y: i32, solids: &[(i32, i32, i32, i32)]) -> PlaceShape {
        let solids: Vec<serde_json::Value> = solids
            .iter()
            .map(|(a, b, c, d)| {
                serde_json::json!({
                    "min": { "x": a, "y": b }, "max": { "x": c, "y": d }, "height": 700
                })
            })
            .collect();
        serde_json::from_value(serde_json::json!({
            "floor": { "min": { "x": 0, "y": 0 }, "max": { "x": x, "y": y } },
            "solids": solids,
        }))
        .expect("a shape")
    }

    /// DEV-a-7 ruling A, by hand: Market Town's café floor, 8 320 × 10 320 mm, has `(⌊7 820 / 650⌋ + 1) ×
    /// (⌊9 820 / 650⌋ + 1) = 13 × 16 = 208` free points with no solids, so it holds `⌊207 / 4⌋ + 1 = 52`;
    /// IBC's tables and chairs give 61 (85.9 m² ÷ 1.394), so the stored limit is 52, capped. Furnished with a
    /// 3 m × 10 m block along one wall the floor holds less; a shop (load 10) is under its floor and kept.
    #[test]
    fn a_derived_load_is_capped_at_what_the_furnished_floor_holds() {
        let cafe = tags(&["cafe"]);
        assert_eq!(
            resolved(AuthoredOccupancy::Ibc, &shape_of(8_320, 10_320), &cafe),
            Some(Occupancy::new(
                52,
                Basis::Ibc2021Floor(Use::AssemblyUnconcentrated)
            ))
        );
        // The block covers x 0–3 000: free columns are those at x ≥ 3 250, ⌊(7 820 − 3 000) / 650⌋ + 1 = 8
        // (x = 3 500 … 8 050 from the lattice at 250 + 650 k that clear the solid by 250): 8 × 16 = 128
        // points, ⌊127 / 4⌋ + 1 = 32.
        let furnished = shaped(8_320, 10_320, &[(0, 0, 3_000, 10_320)]);
        assert_eq!(floor_holds(&furnished), 32);
        assert_eq!(
            resolved(AuthoredOccupancy::Ibc, &furnished, &cafe),
            Some(Occupancy::new(
                32,
                Basis::Ibc2021Floor(Use::AssemblyUnconcentrated)
            ))
        );
        assert_eq!(
            resolved(
                AuthoredOccupancy::Ibc,
                &shape_of(7_900, 7_350),
                &tags(&["shop"])
            ),
            Some(Occupancy::new(10, Basis::Ibc2021(Use::Mercantile))),
            "a load under what the floor holds is kept, uncapped"
        );
        assert_eq!(
            resolved(
                AuthoredOccupancy::Stated(500),
                &shape_of(8_320, 10_320),
                &cafe
            ),
            Some(Occupancy::new(500, Basis::Stated)),
            "a stated number is never capped"
        );
    }

    #[test]
    fn a_role_tag_maps_to_the_first_matching_row_and_outdoor_wins() {
        assert_eq!(use_of(&tags(&["store", "shop"])), Some(Use::Mercantile));
        assert_eq!(
            use_of(&tags(&["apartments", "residential"])),
            Some(Use::Residential)
        );
        assert_eq!(
            use_of(&tags(&["residential", "shop"])),
            Some(Use::Residential),
            "the first row in table order wins"
        );
        assert_eq!(use_of(&tags(&["station", "outdoor"])), None);
        assert_eq!(
            use_of(&tags(&["hall"])),
            None,
            "an unmapped tag has no limit"
        );
        assert_eq!(use_of(&tags(&[])), None);
    }

    #[test]
    fn an_unmapped_ibc_place_resolves_to_no_limit_and_is_noted() {
        let hall = tags(&["hall", "public"]);
        assert_eq!(
            resolved(AuthoredOccupancy::Ibc, &shape_of(9_000, 12_000), &hall),
            None
        );
        assert!(unmapped_note(AuthoredOccupancy::Ibc, &hall).is_some());
        assert_eq!(unmapped_note(AuthoredOccupancy::Stated(3), &hall), None);
        assert_eq!(
            resolved(
                AuthoredOccupancy::Stated(3),
                &shape_of(9_000, 12_000),
                &hall
            ),
            Some(Occupancy::new(3, Basis::Stated))
        );
        assert_eq!(
            unmapped_note(AuthoredOccupancy::Ibc, &tags(&["shop"])),
            None
        );
    }
}
