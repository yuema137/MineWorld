//! What a remembered shelf does to a person's days, on a run (`pr-drive-remembers-shops.md` §7, T-5, T-6, T-7, T-9 and
//! T-GEN; `ARC-424`).
//!
//! Herring Quay is made up here. No shipped world has its places, its foods, its prices or its times:
//!
//! ```text
//! smokery   06:20 to 19:40, a sign that says 11:30; Ole works there 08:30 to 11:30, which makes 4 herrings at 90.
//!           It begins with none
//! stall     never closes, expects no goods, has rye-pies at 300
//! wharf     opens onto both and onto the loft, where Nia lives, begins the day at 07:00, very hungry, with 100, and is
//!           paid 50 at 10:00 for looking after the nets there
//! ```
//!
//! Nia goes home whenever nothing is more pressing, so a shop she visits again she walked to again.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use mineworld_contracts::{
    ActionRequest, EntityId, EntityKey, EntityType, EventEnvelope, ItemId, Observation, WorldTime,
};
use mineworld_decision::{Consult, Lattice, ModelId, Occasions, PerHour, SeatModel};
use mineworld_drive::{TakesCompany, View};
use mineworld_economy::action::{SetPrice, ShopSide};
use mineworld_rule_controller::act::request;
use mineworld_test_support::Scratch;
use mineworld_worldpack::{PackRoots, WorldPack};
use serde_json::Value;

use super::drive_tests::{Asked, HOUR, OFF, Watch, driven_in, stated, watched};
use super::occasion_tests::{assert_same, facts, log, run_to, scratch};

const MINUTE: i64 = 60;
const DAY: i64 = 24 * HOUR;
/// 07:00, when the world begins.
const BEGINS: i64 = 7 * HOUR;

/// What a test may change of Herring Quay.
struct Plan {
    seen: bool,
    /// Where Nia begins, lives and works.
    nia_at: &'static str,
    /// Ole keeps the stall, and is a seat.
    ole_keeps: bool,
}

const QUAY: Plan = Plan {
    seen: true,
    nia_at: "loft",
    ole_keeps: false,
};

/// From which strength on she takes company is nothing these tests read.
fn view_of(seen: &Observation<Value>) -> View {
    View::of(seen, TakesCompany::AsSought)
}

fn town(name: &str, plan: &Plan) -> Scratch {
    let at = scratch(&format!("{name}-town"));
    let write = |file: &str, text: &str| {
        let path = at.join(file);
        std::fs::create_dir_all(path.parent().expect("a directory")).expect("writable");
        std::fs::write(path, text).expect("writable");
    };
    let (memory, seen, sign, none) = if plan.seen {
        (
            "  - recollection\n",
            "goods_seen: on\n",
            ", goods_at: [\"11:30\"]",
            ", goods_at: []",
        )
    } else {
        ("", "", "", "")
    };
    let seats = if plan.ole_keeps { "nia, ole" } else { "nia" };
    write(
        "world.yaml",
        &format!(
            "world: {{ id: {name}-town, name: Herring Quay, version: 0.1.0, license: MIT }}\nsettlement: {{ kind: none }}\n\
             begins: \"07:00\"\nsystems:\n  - presence\n  - movement\n  - schedule\n  - conversation\n  - group-activity\n  \
             - naming\n  - item\n  - inventory\n  - employment\n  - economy\n  - consumption\n  - home\n  - sleep\n  \
             - needs\n  - motivation\n{memory}configure: [economy, needs, sleep]\norganizations: [smokers, bakers, netters]\n\
             places: [wharf, smokery, stall, loft]\nitems: [herring, rye-pie]\npopulation: [nia, ole]\nseats: [{seats}]\n\
             decisions: decisions.yaml\n"
        ),
    );
    write(
        "configure/economy.yaml",
        &format!("currency: {{ name: krone, symbol: kr, exponent: 0, symbol_at: after }}\n{seen}"),
    );
    write(
        "configure/needs.yaml",
        "parameters:\n  - hunger_model: food-energy\n    energy_kcal_per_day: 2000\n    tiredness_model: three-process\n    \
         restore: { hunger: [eating], tiredness: [sleeping] }\n",
    );
    write(
        "configure/sleep.yaml",
        "parameters:\n  - { shortest_minutes: 15, longest_minutes: 840, morning_minute: 420 }\n",
    );
    write(
        "decisions.yaml",
        "models:\n  drive:\n    parameters:\n      choice:\n        act_from: { company: 0 }\n        serves:\n          company: \
             [{ walk-to: { home: own } }]\n          food: [eat, { buy: { nourishes: true } }, \
             { walk-to: { shop: open, tags: [smokehouse, booth] } }]\ndefault: drive\n",
    );
    write(
        "places/wharf.yaml",
        "tags: [wharf]\npassages:\n  - { to: smokery, here: { x: 0, y: 0 }, there: { x: 0, y: 0 } }\n  \
         - { to: stall, here: { x: 60000, y: 0 }, there: { x: 0, y: 0 } }\n  \
         - { to: loft, here: { x: 0, y: 60000 }, there: { x: 0, y: 0 } }\n",
    );
    write("places/smokery.yaml", "tags: [smokehouse]\n");
    write("places/stall.yaml", "tags: [booth]\n");
    write("places/loft.yaml", "tags: [residential]\n");
    for (kind, name) in [("herring", "Herring"), ("rye-pie", "Rye pie")] {
        write(
            &format!("items/{kind}.yaml"),
            &format!(
                "item: {{ category: food, name: {name} }}\nneeds: {{ nourishment: {{ energy_kcal: 610, serving: {{ label: \
                 \"one\", quantity: {{ unit: g, amount: 200 }} }} }} }}\n"
            ),
        );
    }
    write(
        "organizations/smokers.yaml",
        &format!(
            "economy: {{ wallet: 900, shop: {{ at: smokery, prices: {{ herring: 90 }}, hours: [{{ from: \"06:20\", until: \
             \"19:40\" }}]{sign} }} }}\n"
        ),
    );
    let keepers = if plan.ole_keeps {
        ", keepers: [ole]"
    } else {
        ""
    };
    write(
        "organizations/bakers.yaml",
        &format!(
            "holdings: {{ rye-pie: 5 }}\neconomy: {{ wallet: 0, shop: {{ at: stall, prices: {{ rye-pie: 300 }}{keepers}{none} \
             }} }}\n"
        ),
    );
    write("organizations/netters.yaml", "economy: { wallet: 900 }\n");
    let job = |employer: &str, workplace: &str, from: &str, until: &str, rest: &str| {
        format!(
            "job: {{ employer: {employer}, workplace: {workplace}, from: \"{from}\", until: \"{until}\", {rest} }}\n"
        )
    };
    let nets = job("netters", plan.nia_at, "09:00", "10:00", "wage: 50");
    let smoking = job(
        "smokers",
        "smokery",
        "08:30",
        "11:30",
        "wage: 10, produces: { herring: 4 }",
    );
    let point = "position: { x: 2000, y: 2000 }";
    write(
        "people/nia.yaml",
        &format!(
            "name: Nia\nhome: {{ place: {home} }}\nlocation: {{ place: {home}, {point} }}\neconomy: {{ wallet: 100 }}\n\
             needs: {{ food_energy: {{ initial_kcal: 500 }}, tiredness: 0 }}\n{nets}",
            home = plan.nia_at
        ),
    );
    let (oles, smoking) = if plan.ole_keeps {
        ("stall", String::new())
    } else {
        ("smokery", smoking)
    };
    write(
        "people/ole.yaml",
        &format!(
            "name: Ole\nlocation: {{ place: {oles}, {point} }}\neconomy: {{ wallet: 0 }}\n{smoking}"
        ),
    );
    at
}

/// Nia's days: when she came into each shop, and when she bought and at what price, in minutes since midnight of day 1.
struct Nia {
    smokery: Vec<i64>,
    stall: Vec<i64>,
    bought: Vec<(i64, u64)>,
    ate: usize,
}

impl Nia {
    fn of(pack: &WorldPack, history: &[EventEnvelope]) -> Self {
        let loaded = pack.load(history[0].at()).expect("loads");
        let id = |key: &str| {
            let key = EntityKey::new(key).expect("a key");
            serde_json::to_value(loaded.id(&key).expect("is there")).expect("encodes")
        };
        let me = id("nia");
        let genesis = history[0].at().seconds();
        let mine = |kind: &str, whose: &str| -> Vec<(i64, Value)> {
            history
                .iter()
                .filter(|fact| fact.event_type().as_str() == kind)
                .map(|fact| {
                    let payload: Value =
                        serde_json::from_slice(fact.payload().payload()).expect("a payload");
                    ((fact.at().seconds() - genesis + BEGINS) / MINUTE, payload)
                })
                .filter(|(_, it)| it[whose] == me || it[whose]["entity"] == me)
                .collect()
        };
        let came = mine("person-entered-place", "person");
        let into = |place: &str| {
            let place = id(place);
            came.iter()
                .filter(|(_, it)| it["place"]["entity"] == place)
                .map(|(at, _)| *at)
                .collect()
        };
        Self {
            smokery: into("smokery"),
            stall: into("stall"),
            bought: mine("sold", "buyer")
                .iter()
                .map(|(at, it)| (*at, it["price"].as_u64().expect("a price")))
                .collect(),
            // A herring of 610 kcal is more than one meal, so it is eaten by the portion (`ARC-375`).
            ate: mine("items-consumed", "holder").len() + mine("portion-used", "holder").len(),
        }
    }
}

fn pack_of(town: &Path) -> WorldPack {
    let roots = PackRoots::new(Vec::new(), None).expect("no roots");
    WorldPack::read_with(town, &roots).expect("loads")
}

/// `hours` of the world with `plan`: Nia's days, what was asked, and the log.
fn lived(name: &str, plan: &Plan, hours: i64) -> (Nia, Arc<Watch>, Vec<Vec<u8>>) {
    let town = town(name, plan);
    let save = scratch(name);
    let watch = Arc::new(Watch::default());
    driven_in(town.path(), &save, &watch, OFF, hours * HOUR).expect("runs");
    let log = log(&save);
    (Nia::of(&pack_of(town.path()), &facts(&log)), watch, log)
}

/// Whether some minute of `at` is within a quarter of an hour after `from`: the walk there.
fn soon_after(at: &[i64], from: i64) -> bool {
    at.iter().any(|minute| (from..from + 15).contains(minute))
}

const GOODS: i64 = 11 * 60 + 30;
const PAID: i64 = 10 * 60;
const WAKES: i64 = 24 * 60 + 7 * 60;
const TOMORROW: i64 = 24 * 60;

/// T-6, T-7, T-GEN: she looks round both shops once. Neither has anything she can pay for, and 50 more at ten change
/// nothing. At the goods time she goes back to the smokery, buys and eats. Still hungry and with 60 left, she goes there
/// again the next day once it has opened, then once 50 more make a herring affordable, and never again to the stall.
#[test]
fn she_goes_back_when_something_she_knows_of_has_changed_and_not_before() {
    let (nia, ..) = lived("quay-days", &QUAY, 28);
    let before = |at: &[i64], until: i64| at.iter().filter(|minute| **minute < until).count();
    assert_eq!(before(&nia.smokery, GOODS), 1, "{:?}", nia.smokery);
    assert_eq!(
        nia.stall.len(),
        1,
        "a day passed, and nothing at the stall: {:?}",
        nia.stall
    );
    assert!(soon_after(&nia.smokery, GOODS), "{:?}", nia.smokery);
    assert!(soon_after(&[nia.bought[0].0], GOODS), "{:?}", nia.bought);
    assert_eq!(nia.bought[0].1, 90);
    assert!(nia.ate >= 1);
    assert_eq!(
        before(&nia.smokery, TOMORROW),
        2,
        "midnight and the evening: {:?}",
        nia.smokery
    );
    assert!(
        soon_after(&nia.smokery, WAKES),
        "it has opened: {:?}",
        nia.smokery
    );
    assert!(
        soon_after(&nia.smokery, TOMORROW + PAID),
        "{:?}",
        nia.smokery
    );
    let bought: Vec<i64> = nia.bought.iter().map(|(at, _)| *at).collect();
    assert_eq!(bought.len(), 2, "{bought:?}");
    assert!(soon_after(&bought, TOMORROW + PAID), "{bought:?}");
}

/// T-12: without the switch the same day is the endless walk the switch is for.
#[test]
fn without_the_switch_she_walks_from_shop_to_shop() {
    let plan = Plan {
        seen: false,
        ..QUAY
    };
    let (nia, watch, log) = lived("quay-forgetful", &plan, 4);
    assert!(
        nia.smokery.len() + nia.stall.len() > 10,
        "{:?} {:?}",
        nia.smokery,
        nia.stall
    );
    assert!(stated(&facts(&log), "goods-seen").is_empty());
    let asked = watch.asked.lock().expect("lives");
    let views = asked.iter().map(|it| view_of(&seen_by(it)));
    assert!(
        views
            .into_iter()
            .all(|view| view.nothing_for_me.is_empty() && !view.shops_have_signs)
    );
}

fn seen_by(asked: &Asked) -> Observation<Value> {
    serde_json::from_value(asked.saw.clone()).expect("an Observation")
}

/// T-5: at every decision in an open shop, what she remembers of it says what the shop offers her now.
#[test]
fn what_she_remembers_of_the_shop_she_is_in_is_what_it_offers_her() {
    let (_, watch, _) = lived("quay-agrees", &QUAY, 28);
    let asked = watch.asked.lock().expect("lives");
    let (mut nothing, mut something) = (0, 0);
    for each in asked.iter() {
        let view = view_of(&seen_by(each));
        let Some(here) = view.here.filter(|here| view.shops.get(here) == Some(&true)) else {
            continue;
        };
        if view.hands_full {
            continue;
        }
        let feeds = |offer: &&mineworld_drive::Offered| {
            offer.act == "buy"
                && offer
                    .item
                    .is_some_and(|item| view.nourishing.contains_key(&item))
        };
        let sold = view.offers.iter().any(|offer| feeds(&offer));
        assert_eq!(view.nothing_for_me.contains(&here), !sold, "at {}", each.at);
        *(if sold { &mut something } else { &mut nothing }) += 1;
    }
    assert!(
        nothing > 1 && something > 1,
        "both are met: {nothing} and {something}"
    );
}

/// T-9: the memory is the world's. Stopped or killed between a look and the next decision, at any rhythm of asking, the
/// world is the one never interrupted.
#[test]
fn stopped_killed_or_asked_more_often_the_world_is_the_same() {
    let (_, watch, whole) = lived("quay-whole", &QUAY, 28);
    let history = facts(&whole);
    let genesis = history[0].at().seconds();
    let town = town("quay-again", &QUAY);
    let run = |name: &str, watch: &Arc<Watch>, cadence, until| {
        let save = scratch(name);
        driven_in(town.path(), &save, watch, cadence, until).map(|_| save)
    };
    let often = run("quay-often", &Arc::default(), (60, Lattice::On), 28 * HOUR).expect("runs");
    assert_same(&log(&often), &whole, "asked every minute");
    let looks = history
        .iter()
        .filter(|it| it.event_type().as_str() == "goods-seen");
    for look in looks.map(|it| it.at().seconds() - genesis) {
        for stop in [look, look + 1].into_iter().filter(|stop| *stop > 0) {
            let name = format!("quay-stopped-{stop}");
            let save = run(&name, &Arc::default(), OFF, stop).expect("runs");
            driven_in(town.path(), &save, &Arc::default(), OFF, 28 * HOUR).expect("resumes");
            assert_same(&log(&save), &whole, &name);
        }
    }
    let consults = watch.asked.lock().expect("lives").len();
    for at in [2, 3, 4, 5, 6, consults / 2, consults - 1] {
        let save = scratch(&format!("quay-killed-{at}"));
        let dying = Watch::dying(at);
        let died =
            std::panic::catch_unwind(|| driven_in(town.path(), &save, &dying, OFF, 28 * HOUR));
        assert!(died.is_err(), "it lived past consult {at}");
        driven_in(town.path(), &save, &Arc::default(), OFF, 28 * HOUR).expect("resumes");
        assert_same(&log(&save), &whole, &format!("killed at consult {at}"));
    }
}

/// The keeper of the stall, who once, from the second `at` of the day on, asks `price` for `item`, and does nothing else.
struct Keeper {
    id: ModelId,
    item: ItemId,
    at: i64,
    price: u64,
    done: AtomicBool,
}

impl SeatModel for Keeper {
    fn id(&self) -> &ModelId {
        &self.id
    }

    fn decide(&self, consult: &Consult<'_>) -> Option<ActionRequest> {
        let seen = consult.observation;
        if seen.at().seconds().rem_euclid(DAY) < self.at || self.done.swap(true, Ordering::Relaxed)
        {
            return None;
        }
        let cheaper = SetPrice::new(self.item, self.price, Some(ShopSide::Shop));
        Some(request(seen.observer(), &cheaper))
    }

    fn busiest_draw(&self) -> PerHour {
        PerHour::ZERO
    }

    fn addressed(&self, _: EntityId, _: &EventEnvelope) -> Option<WorldTime> {
        None
    }

    fn occasions(&self) -> Occasions {
        Occasions::Perceived
    }

    fn lattice(&self) -> Lattice {
        Lattice::On
    }
}

/// T-6: she lives and works at the stall and has 150 once she is paid. At noon a rye-pie falls from 300 to 80 there, and
/// she buys it; at 160 she still cannot.
#[test]
fn something_cheaper_put_out_while_she_stands_there_is_bought() {
    const NOON: i64 = 12 * HOUR;
    let bought = |name: &str, price: u64| {
        let plan = Plan {
            nia_at: "stall",
            ole_keeps: true,
            ..QUAY
        };
        let town = town(name, &plan);
        let pack = pack_of(town.path());
        let loaded = pack.load(WorldTime::EPOCH).expect("loads");
        let pie = loaded
            .id(&EntityKey::new("rye-pie").expect("a key"))
            .expect("is there");
        let watch = Arc::new(Watch::default());
        let mut models = watched(&pack, &watch).expect("resolves");
        models[1] = Some(Arc::new(Keeper {
            id: ModelId::new("keeper").expect("an id"),
            item: ItemId::new(pie, EntityType::Item).expect("a kind"),
            at: NOON,
            price,
            done: AtomicBool::new(false),
        }));
        let save = scratch(name);
        let cadence = (900, Lattice::On);
        run_to(
            &save,
            &pack,
            &models,
            pack.occasion_providers(),
            cadence,
            6 * HOUR,
        )
        .expect("runs");
        let history = facts(&log(&save));
        assert_eq!(stated(&history, "price-set").len(), 1, "the price changed");
        Nia::of(&pack, &history).bought
    };
    let bought_at_80 = bought("quay-cheaper", 80);
    assert_eq!(bought_at_80.first().map(|(_, price)| *price), Some(80));
    assert!(
        soon_after(&[bought_at_80[0].0], NOON / MINUTE),
        "{bought_at_80:?}"
    );
    assert_eq!(bought("quay-dear", 160), []);
}
