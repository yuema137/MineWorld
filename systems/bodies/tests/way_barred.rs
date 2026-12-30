//! Somebody who could not get past knows who or what is in the way until it moves (`DECISIONS.md` `ARC-432`).
//!
//! ```text
//! corridor   0,7 m wide, 9 m long, an alcove at 4.2–5.2 m. A bench runs along its middle (y = 350): whoever is on that line
//!            sits there and is pushed by nobody. So whoever sits in the corridor shuts it
//! wishes     a person here sets out for the first of their wishes that they have not reached and that is not barred to them, as
//!            soon as they do not walk: what `drive` does
//! ```

mod support;

use std::collections::BTreeMap;

use mineworld_bodies::{Anchoring, Throw, Toward, register_anchorings};
use mineworld_contracts::{
    ActionRecord, EntityType, LocalPosition, Location, Millimetres, PersonId, PlaceId, SystemId,
};
use mineworld_kernel::WorldRead;
use mineworld_movement::{Barred, Destination, DisclosedBarred, InTheWay, WalkTo, WayCleared};
use mineworld_presence::Presence;
use support::{Moved, Plan, Put, Yard, cube, encode, shape};

const BENCH: i32 = 350;
const LONG: i32 = 9_000;

struct Bench;

impl Anchoring for Bench {
    fn anchoring_of(&self) -> SystemId {
        SystemId::from_static("test-bench")
    }

    fn anchored(&self, world: &WorldRead<'_>, person: PersonId) -> bool {
        world
            .component::<Presence>(person.entity_id())
            .and_then(|there| there.location().local())
            .is_some_and(|at| at.y().value() == BENCH)
    }

    fn fixed_points(&self, _: &WorldRead<'_>, _: PlaceId) -> Vec<(String, LocalPosition)> {
        Vec::new()
    }
}

/// The corridor, with a door to `west` at one end and to `east` at the other.
fn corridor(people: &[(&'static str, (i32, i32))]) -> Plan {
    register_anchorings(vec![Box::new(Bench)]);
    let walls = [
        ((0, 700, 4_200, 1_600), 2_500),
        ((5_200, 700, LONG, 1_600), 2_500),
    ];
    let mut plan = Plan::room(shape((0, 0, LONG, 1_600), &walls), people);
    plan.places.push(("west", None));
    plan.places.push(("east", None));
    plan.passages = vec![
        (("room", (400, BENCH)), ("west", (0, 0))),
        (("room", (LONG - 400, BENCH)), ("east", (0, 0))),
    ];
    plan.with_bypass = true;
    plan
}

struct Day {
    yard: Yard,
    wishes: BTreeMap<&'static str, Vec<Destination>>,
    /// Who set out, and in which second.
    tries: Vec<(&'static str, usize)>,
    cleared: Vec<WayCleared>,
    second: usize,
}

impl Day {
    fn new(plan: &Plan) -> Self {
        Self {
            yard: Yard::new(plan),
            wishes: BTreeMap::new(),
            tries: Vec::new(),
            cleared: Vec::new(),
            second: 0,
        }
    }

    fn spot(&self, x: i32) -> Destination {
        Destination::Place(self.yard.at("room", (x, BENCH)))
    }

    fn place(&self, key: &str) -> Destination {
        Destination::Place(Location::in_place(self.yard.places[key]))
    }

    fn person(&self, key: &str) -> PersonId {
        PersonId::new(self.yard.people[key], EntityType::Person).expect("a person")
    }

    fn wish(&mut self, who: &'static str, wishes: Vec<Destination>) {
        self.wishes.insert(who, wishes);
    }

    fn barred(&self, who: &str) -> Vec<(Destination, Vec<InTheWay>)> {
        let seen = self.yard.observation(who);
        let me = seen.entity(self.yard.people[who]).expect("sees themself");
        me.components()
            .iter()
            .filter_map(|record| record.payload_for::<Barred>().ok())
            .flat_map(|told| {
                let told: DisclosedBarred =
                    serde_json::from_value(told.clone()).expect("movement's encoding");
                told.ways().to_vec()
            })
            .map(|way| (way.destination(), way.by().to_vec()))
            .collect()
    }

    fn reached(&self, who: &str, wish: Destination) -> bool {
        let here = self.yard.location(who);
        match wish {
            Destination::Place(to) => {
                here.place() == to.place() && (to.local().is_none() || to.local() == here.local())
            }
            _ => false,
        }
    }

    fn note(&mut self, moved: &Moved) {
        for event in &moved.events {
            if let Ok(bytes) = event.payload().payload_for::<WayCleared>() {
                self.cleared
                    .push(serde_json::from_slice(bytes).expect("movement's encoding"));
            }
        }
    }

    fn pass(&mut self, seconds: usize) {
        for _ in 0..seconds {
            for (who, wishes) in &self.wishes {
                let barred = self.barred(who);
                let next = wishes.iter().find(|wish| {
                    !self.reached(who, **wish) && barred.iter().all(|(way, _)| way != *wish)
                });
                if let (false, Some(to)) = (self.yard.walking(who), next) {
                    let walk = ActionRecord::new::<WalkTo>(encode(&WalkTo::new(*to)));
                    let asked = self.yard.submit(who, walk);
                    assert!(asked.accepted(), "{who}: {:?}", asked.result);
                    self.tries.push((who, self.second));
                }
            }
            let moved = self.yard.tick();
            self.note(&moved);
            self.second += 1;
        }
    }

    fn step(&mut self, who: &str, (x, y): (i32, i32)) {
        let to = self.yard.at("room", (x, y));
        let moved = self.yard.walk(who, to);
        assert!(moved.accepted(), "{who}: {:?}", moved.result);
        assert_eq!(self.yard.point(who), Some((x, y)), "{who} gets there");
        self.note(&moved);
    }

    fn walk(&mut self, who: &str, to: Destination) {
        let walk = ActionRecord::new::<WalkTo>(encode(&WalkTo::new(to)));
        assert!(self.yard.submit(who, walk).accepted());
    }

    /// `by` moves `who` to `x` on the bench, against their will.
    fn push(&mut self, who: &str, x: i32, by: &str) {
        let put = Put {
            person: self.person(who),
            to: self.yard.at("room", (x, BENCH)),
            by: Some(self.person(by)),
        };
        let moved = self.yard.submit(by, ActionRecord::new::<Put>(encode(&put)));
        assert!(moved.accepted(), "{:?}", moved.result);
        self.note(&moved);
    }

    fn tries_of(&self, who: &str) -> usize {
        self.tries
            .iter()
            .filter(|(walker, _)| *walker == who)
            .count()
    }
}

/// Ola at 1 m, Kari on the bench at 4 m; he wants to 7 m. After ten seconds he has tried once.
fn shut_in() -> Day {
    let mut day = Day::new(&corridor(&[
        ("ola", (1_000, BENCH)),
        ("kari", (4_000, BENCH)),
    ]));
    day.wish("ola", vec![day.spot(7_000)]);
    day.pass(10);
    assert_eq!(day.tries_of("ola"), 1);
    day
}

fn named(day: &Day, who: &str) -> InTheWay {
    InTheWay::Person {
        person: day.person(who),
        stood: day.yard.location(who),
    }
}

#[test]
fn he_tries_once_and_knows_who_sits_there() {
    let mut day = shut_in();
    assert_eq!(
        day.barred("ola"),
        [(day.spot(7_000), vec![named(&day, "kari")])]
    );
    assert_eq!(day.barred("kari"), [], "nobody tells her");
    day.pass(3_600);
    assert_eq!(day.tries_of("ola"), 1);
}

#[test]
fn everything_behind_one_person_is_tried_once_each() {
    let mut day = Day::new(&corridor(&[
        ("ola", (1_000, BENCH)),
        ("kari", (4_000, BENCH)),
    ]));
    day.wish(
        "ola",
        vec![day.spot(7_000), day.spot(6_000), day.place("east")],
    );
    day.pass(3_600);
    assert_eq!(day.tries_of("ola"), 3, "{:?}", day.tries);
}

/// Between two doors, somebody at each. His walk to the second carries him five metres and fails; he does not go back to
/// find the first one shut again.
#[test]
fn two_doors_with_somebody_at_each_are_tried_once_each() {
    let mut day = Day::new(&corridor(&[
        ("ola", (3_000, BENCH)),
        ("kari", (1_200, BENCH)),
        ("per", (7_800, BENCH)),
    ]));
    day.wish("ola", vec![day.place("west"), day.place("east")]);
    day.pass(3_600);
    assert_eq!(day.tries_of("ola"), 2, "{:?}", day.tries);
    assert_eq!(day.barred("ola").len(), 2);
}

/// Two who meet get past each other; with Per on the bench between them, each finds it shut once.
#[test]
fn two_who_want_past_each_other_do_not_try_for_ever() {
    for (between, tries) in [(None, 1), (Some(("per", (3_000, BENCH))), 1)] {
        let mut people = vec![("ola", (1_000, BENCH)), ("kari", (5_800, BENCH))];
        people.extend(between);
        let mut day = Day::new(&corridor(&people));
        day.wish("ola", vec![day.spot(7_000)]);
        day.wish("kari", vec![day.spot(1_500)]);
        day.pass(3_600);
        assert_eq!(day.reached("ola", day.spot(7_000)), between.is_none());
        assert_eq!(day.reached("kari", day.spot(1_500)), between.is_none());
        assert_eq!((day.tries_of("ola"), day.tries_of("kari")), (tries, tries));
    }
}

/// She tries to walk on, gets no further than Per, and has not gone.
#[test]
fn her_own_failed_try_opens_nothing() {
    let mut day = Day::new(&corridor(&[
        ("ola", (1_000, BENCH)),
        ("kari", (4_000, BENCH)),
        ("per", (4_700, BENCH)),
    ]));
    day.wish("ola", vec![day.spot(7_000)]);
    day.pass(10);
    let out = day.place("east");
    day.walk("kari", out);
    day.pass(60);
    let (x, _) = day.yard.point("kari").expect("stands");
    assert!(
        (4_100..4_300).contains(&x) && !day.yard.walking("kari"),
        "{x}"
    );
    assert_eq!(day.tries_of("ola"), 1);
}

/// A push is no act of hers, and her own millimetre does not turn it into one.
#[test]
fn being_pushed_a_little_opens_nothing() {
    let mut day = shut_in();
    day.push("kari", 4_200, "ola");
    day.pass(10);
    day.step("kari", (4_201, BENCH));
    day.pass(60);
    assert_eq!(day.tries_of("ola"), 1);
    for _ in 0..7 {
        day.push("kari", 4_001, "ola");
        day.pass(5);
        day.push("kari", 4_201, "ola");
        day.pass(5);
    }
    assert_eq!(day.tries_of("ola"), 1);
    // Thirty out and thirty back are nothing.
    for x in [4_231, 4_201] {
        day.step("kari", (x, BENCH));
    }
    // 49 mm of her own, put together, are nothing; the fiftieth is something.
    day.step("kari", (4_249, BENCH));
    day.pass(5);
    assert_eq!(day.tries_of("ola"), 1);
    day.step("kari", (4_250, BENCH));
    assert_eq!(day.cleared.len(), 1);
    day.pass(10);
    assert_eq!(day.tries_of("ola"), 2);
}

#[test]
fn being_pushed_a_stride_away_opens_the_way() {
    let mut day = shut_in();
    day.push("kari", 5_339, "ola");
    day.pass(5);
    assert_eq!(day.tries_of("ola"), 1);
    day.push("kari", 5_340, "ola");
    day.pass(5);
    assert_eq!(day.tries_of("ola"), 2);
}

/// Within two seconds of her going he sets out, and gets there. He is told once.
fn goes_on(day: &mut Day, went: usize, to: Destination) {
    day.pass(3);
    assert_eq!(day.tries_of("ola"), 2, "{:?}", day.tries);
    let set_out = day.tries.last().expect("a try").1;
    assert!(set_out <= went + 2, "{set_out}, she went at {went}");
    day.pass(40);
    assert!(day.reached("ola", to), "{:?}", day.yard.point("ola"));
    assert_eq!(day.tries_of("ola"), 2);
    assert_eq!(day.cleared.len(), 1);
    assert_eq!(day.cleared[0].person(), day.person("ola"));
    assert_eq!(day.cleared[0].destinations(), [to]);
}

#[test]
fn she_steps_aside() {
    let mut day = shut_in();
    day.step("kari", (4_700, BENCH));
    day.step("kari", (4_700, 1_200));
    let (went, to) = (day.second, day.spot(7_000));
    goes_on(&mut day, went, to);
}

#[test]
fn she_walks_out_through_the_door() {
    let mut day = shut_in();
    let out = day.place("east");
    day.walk("kari", out);
    let (went, to) = (day.second, day.spot(7_000));
    goes_on(&mut day, went, to);
}

/// Nobody inside hears her go: he is told that the way is clear, and sets out.
#[test]
fn she_is_through_the_door_in_one_step() {
    let mut day = Day::new(&corridor(&[
        ("ola", (6_500, BENCH)),
        ("kari", (8_100, BENCH)),
    ]));
    let to = day.place("east");
    day.wish("ola", vec![to]);
    day.pass(10);
    assert_eq!(day.tries_of("ola"), 1);
    let out = Location::in_place(day.yard.places["east"]).with_local(support::local((0, 0)));
    let moved = day.yard.walk("kari", out);
    assert!(moved.accepted(), "{:?}", moved.result);
    day.note(&moved);
    let went = day.second;
    goes_on(&mut day, went, to);
}

/// She walks three metres on and is stopped for good by Per: a walk that failed, but she has gone.
#[test]
fn she_gets_some_of_the_way() {
    let mut day = Day::new(&corridor(&[
        ("ola", (1_000, BENCH)),
        ("kari", (4_000, BENCH)),
        ("per", (7_800, BENCH)),
    ]));
    day.wish("ola", vec![day.spot(6_000)]);
    day.pass(10);
    assert_eq!(day.tries_of("ola"), 1);
    let out = day.place("east");
    day.walk("kari", out);
    let went = day.second;
    let to = day.spot(6_000);
    goes_on(&mut day, went + 1, to);
}

/// He walks up to Per, who is shut in behind Kari: one try. Per moves over, and he tries again.
#[test]
fn somebody_he_cannot_get_to() {
    let mut day = Day::new(&corridor(&[
        ("ola", (1_000, BENCH)),
        ("kari", (4_000, BENCH)),
        ("per", (6_000, BENCH)),
    ]));
    day.wish("ola", vec![Destination::Person(day.person("per"))]);
    day.pass(600);
    assert_eq!(day.tries_of("ola"), 1);
    day.step("per", (6_100, BENCH));
    day.pass(60);
    assert_eq!(day.tries_of("ola"), 2);
}

/// While he walks, Kari throws a carton into the corridor and shuts it. He knows which, and where it lies, until it lies
/// elsewhere.
#[test]
fn a_thing_in_the_way() {
    let mut plan = corridor(&[("ola", (1_000, BENCH)), ("kari", (7_400, BENCH))]);
    plan.objects = vec![("carton", cube(300), "room", (6_600, BENCH))];
    let mut day = Day::new(&plan);
    let to = day.spot(6_000);
    day.wish("ola", vec![to]);
    day.pass(1);
    let carton = day.yard.items["carton"];
    let throw = |day: &mut Day, who: &str, x| {
        let toward = Toward::new(Millimetres::new(x), Millimetres::new(BENCH));
        let throw = Throw::new(carton, Some(toward));
        let moved = day
            .yard
            .submit(who, ActionRecord::new::<Throw>(encode(&throw)));
        assert!(moved.accepted(), "{:?}", moved.result);
    };
    throw(&mut day, "kari", 4_400);
    day.pass(600);
    let (x, y, _) = day.yard.object("carton");
    let lay = InTheWay::Thing {
        thing: carton.entity_id(),
        lay: day.yard.at("room", (x, y)),
    };
    assert_eq!(day.barred("ola"), [(to, vec![lay])]);
    assert_eq!(day.tries_of("ola"), 1);
    throw(&mut day, "ola", 6_800);
    assert_eq!(day.barred("ola"), []);
    day.pass(30);
    assert_eq!(day.tries_of("ola"), 2);
    assert!(day.reached("ola", to), "{:?}", day.yard.point("ola"));
}

/// The café is full: one try at its door, until somebody comes out of it to where he waits.
#[test]
fn a_full_place() {
    register_anchorings(vec![Box::new(Bench)]);
    let cafe = serde_json::json!({
        "floor": { "min": { "x": 0, "y": 0 }, "max": { "x": 6_000, "y": 5_000 } },
        "solids": [],
        "occupancy": { "load": 1, "basis": "stated" },
    });
    let mut day = Day::new(&Plan {
        places: vec![
            ("street", Some(shape((0, 0, 20_000, 6_000), &[]))),
            ("cafe", Some(serde_json::from_value(cafe).expect("a shape"))),
        ],
        people: vec![
            ("ola", "street", Some((3_000, 1_000))),
            ("kari", "cafe", Some((3_000, 3_000))),
        ],
        passages: vec![(("street", (3_000, 5_600)), ("cafe", (3_000, 400)))],
        ..Plan::default()
    });
    let (cafe, street) = (day.place("cafe"), day.place("street"));
    day.wish("ola", vec![cafe]);
    day.pass(600);
    assert_eq!(day.tries_of("ola"), 1);
    let full = InTheWay::Full {
        place: day.yard.places["cafe"],
    };
    assert_eq!(day.barred("ola"), [(cafe, vec![full])]);
    day.walk("kari", street);
    day.pass(60);
    assert_eq!(day.tries_of("ola"), 2);
    assert!(day.reached("ola", cafe));
}

/// Somebody shut in by seven who stand close together between furniture, none of whom can step aside (#1276). Without knowing
/// it, one person in a research town set out 668 times in an hour from here.
#[test]
fn shut_in_by_a_crowd_he_tries_once() {
    let people = [
        ("he", (2_049, 1_796)),
        ("b", (2_050, 800)),
        ("c", (2_550, 1_550)),
        ("d", (2_450, 2_200)),
        ("e", (1_939, 1_301)),
        ("f", (2_150, 250)),
        ("g", (1_500, 1_600)),
        ("h", (1_600, 2_250)),
    ];
    let solids = [
        ((2_360, 460, 8_020, 900), 470),
        ((0, 2_110, 340, 4_510), 840),
        ((751, 0, 1_153, 746), 2_070),
        ((2_360, 950, 8_020, 1_290), 765),
        ((2_938, 1_436, 3_382, 1_884), 751),
        ((23, 1_126, 897, 1_994), 845),
    ];
    let mut plan = Plan::room(shape((0, 0, 8_320, 6_000), &solids), &people);
    plan.places.push(("street", None));
    plan.passages = vec![(("room", (1_610, 400)), ("street", (0, 0)))];
    let mut day = Day::new(&plan);
    let street = day.place("street");
    day.wish("he", vec![street]);
    day.pass(600);
    assert_eq!(day.tries.len(), 1, "{:?}", day.tries);
    assert_eq!(day.barred("he").len(), 1, "and knows it");
}
