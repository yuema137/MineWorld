//! A town with one shop and one ballot, written as a scratch World Pack and read by the real loader, so
//! every row here is taught by the real owners through the build's installed set.
//!
//! ```text
//! mart      the shop: bread 267, coffee 150; mart-co runs it, dee keeps it
//! home      opens onto the mart; kiosk-co sells bread there too, for the same 267
//! ann, ben  in the mart; wallet 5 000 each       carl  at home, wallet 5 000
//! ballots   #1 to enact `fines`, day 0 01:00; #2 to repeal it, day 40 01:00; each open for an hour
//! ```
//!
//! Ben is of the class `forgetful`, which a section may name. No positions: every place is one point, and a move through the door is one request.

#![allow(dead_code)]

use std::collections::BTreeMap;

use mineworld_consumption::{Drink, Eat};
use mineworld_contracts::{
    Action, ActionId, ActionIntent, ActionRecord, ActionResult, ComponentRecord, EntityId,
    EntityKey, EntityType, EventEnvelope, ItemId, LifecycleState, Location, PlaceId, WorldTime,
};
use mineworld_economy::action::{Buy, ListForSale, SetPrice, ShopSide};
use mineworld_governance::{BallotId, Choice, Vote};
use mineworld_kernel::World;
use mineworld_movement::Move;
use mineworld_presence::PerceptionProvider;
use mineworld_presence::lesson::{Referent, SlotId};
use mineworld_recollection::{RecollectionSystem, Row, rows_of};
use mineworld_test_support::Scratch;
use mineworld_worldpack::WorldPack;
use serde_json::Value;

pub const MINUTE: i64 = 60;
pub const HOUR: i64 = 3_600;
pub const DAY: i64 = 86_400;

pub const BREAD: u64 = 267;

const SYSTEMS: [&str; 7] = [
    "presence",
    "movement",
    "item",
    "inventory",
    "economy",
    "consumption",
    "governance",
];

/// The town's pack; `recollection` is its `configure/recollection.yaml`, or [`None`] for a town without
/// the pack.
pub fn pack(name: &str, recollection: Option<&str>) -> Scratch {
    let scratch = mineworld_test_support::scratch!(empty name);
    let root = scratch.path();
    for directory in ["people", "places", "items", "organizations", "configure"] {
        std::fs::create_dir_all(root.join(directory)).expect("writable");
    }
    let write = |file: &str, text: &str| std::fs::write(root.join(file), text).expect("writable");
    let mut systems: String = SYSTEMS.map(|system| format!("  - {system}\n")).concat();
    let mut configured = "  - economy\n  - governance\n  - classes\n".to_owned();
    if let Some(section) = recollection {
        systems.push_str("  - recollection\n");
        if !section.is_empty() {
            configured.push_str("  - recollection\n");
            write("configure/recollection.yaml", section);
        }
    }
    write(
        "world.yaml",
        &format!(
            "world:\n  id: {name}\n  name: A Town That Remembers\nsystems:\n{systems}configure:\n\
             {configured}places:\n  - mart\n  - home\nitems:\n  - bread\n  - coffee\norganizations:\n  \
             - mart-co\n  - kiosk-co\npopulation:\n  - ann\n  - ben\n  - carl\n  - dee\n"
        ),
    );
    write("places/mart.yaml", "tags: [shop]\n");
    write(
        "places/home.yaml",
        "tags: [home]\npassages:\n  - to: mart\n",
    );
    write(
        "items/bread.yaml",
        "item: { category: food, name: Bread }\n",
    );
    write(
        "items/coffee.yaml",
        "item: { category: drink, name: Coffee }\n",
    );
    write(
        "organizations/mart-co.yaml",
        "holdings: { bread: 40, coffee: 40 }\neconomy:\n  wallet: 1000\n  shop: { at: mart, prices: { bread: \
         267, coffee: 150 }, keepers: [dee] }\n",
    );
    write(
        "organizations/kiosk-co.yaml",
        "holdings: { bread: 40 }\neconomy:\n  wallet: 1000\n  shop: { at: home, prices: { bread: 267 }, \
         keepers: [carl] }\n",
    );
    for (person, place) in [
        ("ann", "mart"),
        ("ben", "mart"),
        ("carl", "home"),
        ("dee", "mart"),
    ] {
        write(
            &format!("people/{person}.yaml"),
            &format!(
                "tags: [{person}-kind]\nlocation: {{ place: {place} }}\neconomy: {{ wallet: 5000 }}\n"
            ),
        );
    }
    write(
        "configure/classes.yaml",
        "- class: forgetful\n  of: person\n  tag: ben-kind\n",
    );
    write(
        "configure/economy.yaml",
        "currency: { name: test coin, symbol: tc, exponent: 2, symbol_at: after }\n",
    );
    write(
        "configure/governance.yaml",
        "provisions:\n  fines:\n    title: Fines for lateness\n    quorum: 3\n    pass_permille: 501\n    \
         voting_minutes: 60\nballots:\n  - { provision: fines, change: enact, day: 0, at: \"01:00\" }\n  \
         - { provision: fines, change: repeal, day: 40, at: \"01:00\" }\n",
    );
    scratch
}

/// `scratch`'s town with a market in the mart on Saturdays, 08:00 to 14:00, when everything there costs a
/// tenth less. Day 2 is a Saturday.
fn with_market_days(scratch: Scratch) -> Scratch {
    let root = scratch.path();
    let world = std::fs::read_to_string(root.join("world.yaml")).expect("readable");
    let write = |file: &str, text: &str| std::fs::write(root.join(file), text).expect("writable");
    write(
        "world.yaml",
        &world
            .replace("configure:\n", "  - calendar\n  - happenings\nconfigure:\n")
            .replace(
                "  - classes\n",
                "  - classes\n  - calendar\n  - happenings\n",
            ),
    );
    write(
        "configure/calendar.yaml",
        "epoch: 2026-10-08\nutc_offset: -08:00\nlatitude: 32.7157\nlongitude: -117.1611\n",
    );
    write(
        "configure/happenings.yaml",
        "seed: 7\nkinds:\n  - { id: market-day, places: [mart], hours: \"08:00-14:00\" }\ncalendar:\n  \
         - { kind: market-day, place: mart, weekdays: [saturday] }\n",
    );
    write(
        "configure/economy.yaml",
        "currency: { name: test coin, symbol: tc, exponent: 2, symbol_at: after }\nprice_modifiers:\n  \
         - { during: market-day, shop: mart, permille: 900 }\n",
    );
    scratch
}

/// `scratch`'s town where people sleep, at home and in the shop alike.
fn with_sleep(scratch: Scratch) -> Scratch {
    let root = scratch.path();
    let world = std::fs::read_to_string(root.join("world.yaml")).expect("readable");
    std::fs::write(
        root.join("world.yaml"),
        world.replacen("configure:\n", "  - sleep\nconfigure:\n", 1),
    )
    .expect("writable");
    for place in ["mart", "home"] {
        let file = root.join(format!("places/{place}.yaml"));
        let text = std::fs::read_to_string(&file).expect("readable");
        std::fs::write(&file, text.replacen("tags: [", "tags: [residential, ", 1))
            .expect("writable");
    }
    scratch
}

/// The town begun, driven by the test.
pub struct Town {
    files: Scratch,
    pub world: World,
    pub ids: BTreeMap<EntityKey, EntityId>,
    pub facts: Vec<EventEnvelope>,
    next: u64,
}

impl Town {
    pub fn begun(name: &str, recollection: Option<&str>) -> Self {
        Self::of(pack(name, recollection))
    }

    /// A town whose one ballot is about `provision`, and whose people hold what is lasting for `days`.
    pub fn begun_with_a_rule_for(name: &str, provision: &str, days: u16) -> Self {
        let section = format!("parameters:\n  - {{ held_days: 2, lasting_held_days: {days} }}\n");
        let scratch = pack(name, Some(&section));
        std::fs::write(
            scratch.path().join("configure/governance.yaml"),
            format!(
                "provisions:\n  {provision}:\n    title: Lamps out by eleven\n    quorum: 2\n    \
                 pass_permille: 501\n    voting_minutes: 90\nballots:\n  - {{ provision: {provision}, \
                 change: enact, day: 0, at: \"01:00\" }}\n"
            ),
        )
        .expect("writable");
        Self::of(scratch)
    }

    pub fn begun_with_market_days(name: &str) -> Self {
        Self::of(with_market_days(pack(name, Some(""))))
    }

    pub fn begun_with_sleep(name: &str) -> Self {
        Self::of(with_sleep(pack(name, Some(""))))
    }

    /// `who` is dormant from here on. No System makes a Person dormant yet, so the test writes it into a
    /// snapshot and restores that, as a save would be.
    pub fn turns_dormant(&mut self, who: &str) {
        let mut snapshot = self.world.snapshot().expect("a snapshot");
        snapshot
            .entities
            .entities
            .get_mut(&self.id(who))
            .expect("the person")
            .transition_to(LifecycleState::Dormant)
            .expect("an active person may turn dormant");
        let mut world = WorldPack::read(self.files.path())
            .expect("reads")
            .compose()
            .expect("composes")
            .world;
        world.restore(snapshot).expect("restores");
        self.world = world;
    }

    fn of(scratch: Scratch) -> Self {
        let loaded = WorldPack::read(scratch.path())
            .expect("reads")
            .load(WorldTime::EPOCH)
            .expect("loads");
        let ids = loaded.ids().clone();
        let facts = loaded.genesis().to_vec();
        Self {
            files: scratch,
            world: loaded.into_running().world,
            ids,
            facts,
            next: 1,
        }
    }

    pub fn id(&self, name: &str) -> EntityId {
        self.ids[&EntityKey::new(name).expect("a key")]
    }

    pub fn item(&self, name: &str) -> ItemId {
        ItemId::new(self.id(name), EntityType::Item).expect("an item")
    }

    pub fn advance(&mut self, at: i64) {
        let facts = self
            .world
            .advance_to(WorldTime::from_seconds(at))
            .expect("advances")
            .into_events();
        self.facts.extend(facts);
    }

    /// `who` does `action` at `at`; it must be accepted.
    pub fn act<A: Action + serde::Serialize>(&mut self, who: &str, action: &A, at: i64) {
        self.act_on(who, None, action, at);
    }

    /// As [`Self::act`], aimed at the person `target` when one is named.
    pub fn act_on<A: Action + serde::Serialize>(
        &mut self,
        who: &str,
        target: Option<&str>,
        action: &A,
        at: i64,
    ) {
        self.advance(at);
        let mut intent = intent(self.next, self.id(who), action, at);
        if let Some(target) = target {
            intent = intent.with_target(self.id(target));
        }
        self.next += 1;
        let done = self
            .world
            .dispatch(&intent, WorldTime::from_seconds(at))
            .expect("dispatch answers");
        assert!(
            !matches!(done.result(), ActionResult::Rejected(_)),
            "{who} at {at}: {:?}",
            done.result()
        );
        self.facts.extend(done.events().iter().cloned());
    }

    pub fn buys(&mut self, who: &str, item: &str, price: u64, at: i64) {
        self.act(who, &Buy::new(self.item(item), price), at);
    }

    /// `who` buys one from the person `seller`.
    pub fn buys_from(&mut self, who: &str, seller: &str, item: &str, price: u64, at: i64) {
        self.act_on(who, Some(seller), &Buy::new(self.item(item), price), at);
    }

    /// `who` offers one of their own for `price`.
    pub fn offers(&mut self, who: &str, item: &str, price: u64, at: i64) {
        self.act(who, &ListForSale::new(self.item(item), price, None), at);
    }

    /// `who` asks another price for one of their own.
    pub fn asks(&mut self, who: &str, item: &str, price: u64, at: i64) {
        self.act(who, &SetPrice::new(self.item(item), price, None), at);
    }

    pub fn eats(&mut self, who: &str, item: &str, at: i64) {
        self.act(who, &Eat::new(self.item(item)), at);
    }

    pub fn drinks(&mut self, who: &str, item: &str, at: i64) {
        self.act(who, &Drink::new(self.item(item)), at);
    }

    /// The keeper asks another price in the shop.
    pub fn reprices(&mut self, item: &str, price: u64, at: i64) {
        let set = SetPrice::new(self.item(item), price, Some(ShopSide::Shop));
        self.act("dee", &set, at);
    }

    pub fn goes(&mut self, who: &str, place: &str, at: i64) {
        let place = PlaceId::new(self.id(place), EntityType::Place).expect("a place");
        self.act(who, &Move::new(Location::in_place(place)), at);
    }

    pub fn votes(&mut self, who: &str, ballot: u32, choice: Choice, at: i64) {
        self.act(who, &Vote::new(BallotId::new(ballot), choice), at);
    }

    pub fn rows(&self, who: &str) -> Vec<Row> {
        rows_of(&self.world.read(), self.id(who)).to_vec()
    }

    /// Every row `who` holds in `slot`.
    pub fn in_slot(&self, who: &str, slot: &SlotId) -> Vec<Row> {
        let mut rows = self.rows(who);
        rows.retain(|row| row.slot() == slot);
        rows
    }

    /// `who`'s row about `subject` in `slot`.
    pub fn row(&self, who: &str, subject: &Referent, slot: &SlotId) -> Option<Row> {
        self.rows(who)
            .into_iter()
            .find(|row| row.subject() == subject && row.slot() == slot)
    }

    pub fn about(&self, name: &str) -> Referent {
        Referent::Entity(self.id(name))
    }

    /// What `observer` is shown of `subject`'s recollection.
    pub fn shown(&self, observer: &str, subject: &str) -> Vec<ComponentRecord<Value>> {
        RecollectionSystem.discloses(&self.world.read(), self.id(observer), self.id(subject))
    }

    /// The sentences `who` is shown, with their references as `{n}`.
    pub fn sentences(&self, who: &str) -> Vec<String> {
        self.shown(who, who)
            .iter()
            .flat_map(|record| {
                record.payload()["rows"]
                    .as_array()
                    .expect("rows")
                    .iter()
                    .map(|row| {
                        row["wording"]["text"]
                            .as_str()
                            .expect("every row is worded")
                            .to_owned()
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    }
}

pub fn intent<A: Action + serde::Serialize>(
    id: u64,
    actor: EntityId,
    action: &A,
    at: i64,
) -> ActionIntent {
    ActionIntent::new(
        ActionId::from_raw(id),
        actor,
        ActionRecord::new::<A>(serde_json::to_vec(action).expect("encodes")),
        WorldTime::from_seconds(at),
    )
}
