//! F-Ni-3: where a person moved by somebody else may land ([`Starts`]), against the wayfinder's own
//! answers, in every shaped place of every shipped world.
//!
//! ```text
//! sample      pairs (was, at) near solids, where a body stands legally (a radius inside the floor and
//!             from every solid): `was` within 600 mm of a solid's edge, `at` within GIVE_WAY_MAX of
//!             `was` and within 600 mm of a solid's edge — where nudges, give-ways and shoves land
//! property    whenever the rule lets a person standing at `was` land at `at`, the public wayfinder
//!             (`route_in`) plans from `at` back to `was`, and to every reference point — the floor's
//!             centre and its four corners — that it plans to from `was`: a move by somebody else
//!             never cuts a person off from anywhere they could walk to before
//! ```
//!
//! The pairs come from a fixed 64-bit LCG, so every run checks the same points.

use std::path::{Path, PathBuf};

use mineworld_contracts::{LocalPosition, Millimetres};
use mineworld_movement::RouteAnswer;

use super::{Starts, route_in};
use crate::component::PlaceShape;
use crate::doorway::GIVE_WAY_MAX;
use crate::geometry::{PERSON_RADIUS, Point};
use crate::section::Body;

/// Every shaped place of every world under `worlds/`, by its file's path.
fn shipped_places() -> Vec<(PathBuf, PlaceShape)> {
    #[derive(serde::Deserialize)]
    struct File {
        body: Option<Body>,
    }
    let worlds = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../worlds");
    let mut files: Vec<_> = std::fs::read_dir(&worlds)
        .expect("the worlds directory")
        .filter_map(Result::ok)
        .map(|world| world.path().join("places"))
        .filter(|places| places.is_dir())
        .flat_map(|places| {
            std::fs::read_dir(places)
                .expect("a places directory")
                .filter_map(Result::ok)
                .map(|entry| entry.path())
        })
        .filter(|path| path.extension().is_some_and(|ext| ext == "yaml"))
        .collect();
    files.sort();
    files
        .into_iter()
        .filter_map(|path| {
            let text = std::fs::read_to_string(&path).expect("a place file");
            match serde_saphyr::from_str::<File>(&text).ok()?.body? {
                Body::Place(shape, _) => Some((path, shape)),
                Body::Object { .. } => None,
            }
        })
        .collect()
}

/// A deterministic generator (a 64-bit LCG).
struct Cases(u64);

impl Cases {
    fn below(&mut self, n: i64) -> i64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        i64::try_from((self.0 >> 33) % n.unsigned_abs()).expect("small")
    }

    /// A point within `band` of `area`'s edge, outside it or in it.
    fn near(&mut self, min: Point, max: Point, band: i32) -> Point {
        let x = i64::from(min.x - band) + self.below(i64::from(max.x - min.x + 2 * band) + 1);
        let y = i64::from(min.y - band) + self.below(i64::from(max.y - min.y + 2 * band) + 1);
        Point::new(
            i32::try_from(x).expect("on the floor"),
            i32::try_from(y).expect("on the floor"),
        )
    }
}

fn on_ground(p: Point) -> LocalPosition {
    LocalPosition::on_ground(Millimetres::new(p.x), Millimetres::new(p.y))
}

fn routes(shape: &PlaceShape, from: Point, to: Point) -> bool {
    matches!(
        route_in(shape, &[], on_ground(from), on_ground(to), None),
        RouteAnswer::Waypoints(_)
    )
}

const BAND: i32 = 600;
const PAIRS_PER_PLACE: usize = 120;

#[test]
fn a_person_moved_by_somebody_else_is_never_cut_off() {
    let places = shipped_places();
    assert!(
        places.len() >= 20,
        "the shipped shaped places: {}",
        places.len()
    );
    let mut cases = Cases(0x0F_4E_13);
    let (mut accepted, mut refused) = (0_usize, 0_usize);
    for (path, shape) in &places {
        let file = path.display();
        let room = shape.room();
        if room.solids.is_empty() {
            continue;
        }
        let starts = Starts::new(&room, &[]);
        let floor = room.floor;
        let references = [
            Point::new(
                (floor.min.x + floor.max.x) / 2,
                (floor.min.y + floor.max.y) / 2,
            ),
            floor.min,
            Point::new(floor.max.x, floor.min.y),
            floor.max,
            Point::new(floor.min.x, floor.max.y),
        ];
        let near_a_solid = |cases: &mut Cases| {
            let index =
                usize::try_from(cases.below(i64::try_from(room.solids.len()).expect("few")))
                    .expect("an index");
            let (area, _) = room.solids[index];
            cases.near(area.min, area.max, BAND)
        };
        let reach = i64::from(GIVE_WAY_MAX.value());
        let mut pairs = 0;
        let mut tries = 0;
        while pairs < PAIRS_PER_PLACE && tries < 200 * PAIRS_PER_PLACE {
            tries += 1;
            let was = near_a_solid(&mut cases);
            let at = near_a_solid(&mut cases);
            let (dx, dy) = (i64::from(at.x - was.x), i64::from(at.y - was.y));
            if dx * dx + dy * dy > reach * reach
                || !room.admits(was, PERSON_RADIUS.value())
                || !room.admits(at, PERSON_RADIUS.value())
            {
                continue;
            }
            pairs += 1;
            if !starts.lands(was, at) {
                refused += 1;
                continue;
            }
            accepted += 1;
            assert!(
                routes(shape, at, was),
                "{file}: landed at {at:?} from {was:?}, and no route leads back"
            );
            for reference in references {
                if routes(shape, was, reference) {
                    assert!(
                        routes(shape, at, reference),
                        "{file}: moved from {was:?} to {at:?}, cut off from {reference:?}"
                    );
                }
            }
        }
    }
    println!("landings: {accepted} accepted, {refused} refused");
    assert!(
        accepted > 1_000 && refused > 0,
        "{accepted} accepted, {refused} refused"
    );
}

/// The exact spot of F-Ni-3 on Market Town's street: the wanderer, idle at (180, 2 323) in a walker's
/// way, may not be moved to (1 350, 2 300), inside the pocket the planner's grown table and bollard
/// seal off, though that point passes the start snap; a point beside him in the open may be.
#[test]
fn the_wanderer_may_not_be_moved_into_the_street_pocket() {
    let (_, street) = shipped_places()
        .into_iter()
        .find(|(path, _)| {
            path.ends_with(Path::new("market-town").join("places").join("street.yaml"))
        })
        .expect("Market Town's street");
    let room = street.room();
    let starts = Starts::new(&room, &[]);
    let (was, pocket) = (Point::new(180, 2_323), Point::new(1_350, 2_300));
    assert!(
        routes(&street, pocket, Point::new(1_900, 2_300)),
        "a route starts in the pocket"
    );
    assert!(
        !routes(&street, pocket, Point::new(0, 2_800)),
        "and leads nowhere else"
    );
    assert!(!starts.lands(was, pocket), "so nobody is moved there");
    assert!(
        starts.lands(was, Point::new(450, 2_150)),
        "the open pavement beside him"
    );
}
