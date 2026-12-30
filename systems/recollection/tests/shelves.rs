//! What people see on a shelf and what they keep of it (`pr-drive-remembers-shops.md` §7, T-1, T-2, T-3, T-10 and the
//! economy's half of T-GEN; `ARC-424`), through the real loader and the real owners.
//!
//! A made-up harbour. Nothing in it is of a shipped world: other places, goods, prices, times and currency.
//!
//! ```text
//! smokery   09:10 to 17:20, goods at 13:40; tove keeps it and works there 11:00 to 13:40, which makes 5 kelp-cakes.
//!           It begins with one dried-fig at 45 and asks 120 for a kelp-cake it does not have
//! net-loft  never closes, no goods expected; nobody keeps it, and it begins with the kinds a test gives it
//! quay      opens onto both. isolde and marit stand on the quay, pell in the net-loft
//! ```

use std::collections::BTreeMap;

use mineworld_contracts::{
    Action, ActionId, ActionIntent, ActionRecord, ActionResult, EntityId, EntityKey, EntityType,
    EventEnvelope, ItemId, Location, PlaceId, WorldTime,
};
use mineworld_economy::action::{Buy, SetPrice, ShopSide};
use mineworld_economy::lesson::{LOOKED_AT, ON_SALE_AT};
use mineworld_economy::{GOODS_SEEN_KINDS_MAX, GoodsSeen};
use mineworld_kernel::SystemIdentity;
use mineworld_kernel::World;
use mineworld_movement::Move;
use mineworld_presence::audience::perceived_by;
use mineworld_presence::lesson::{Referent, SlotId};
use mineworld_recollection::{LESSONS_MAX, RecollectionSystem, Row, rows_of};
use mineworld_test_support::Scratch;
use mineworld_worldpack::WorldPack;

const HOUR: i64 = 3_600;
const MINUTE: i64 = 60;
const DAY: i64 = 86_400;
const OPENS: i64 = 9 * HOUR + 10 * MINUTE;
const GOODS: i64 = 13 * HOUR + 40 * MINUTE;

/// One look at a shelf: when, where, each kind with its price, and how many more there were.
type Look = (i64, String, Vec<(String, u64)>, u32);

/// What a test may change of the harbour.
struct Plan {
    /// The lines of `configure/economy.yaml` after the currency.
    seen: String,
    /// How many kinds the net-loft has: `curio-00` at 10, `curio-01` at 11, …
    curios: usize,
    /// The net-loft's `goods_at`, or nothing.
    loft_sign: &'static str,
    recollection: bool,
}

impl Default for Plan {
    fn default() -> Self {
        Self {
            seen: "goods_seen: on\n".to_owned(),
            curios: 0,
            loft_sign: ", goods_at: []",
            recollection: true,
        }
    }
}

fn pack(name: &str, plan: &Plan) -> Scratch {
    let scratch = mineworld_test_support::scratch!(empty name);
    let root = scratch.path();
    for directory in ["people", "places", "items", "organizations", "configure"] {
        std::fs::create_dir_all(root.join(directory)).expect("writable");
    }
    let write = |file: &str, text: &str| std::fs::write(root.join(file), text).expect("writable");
    let curios: Vec<String> = (0..plan.curios).map(|n| format!("curio-{n:02}")).collect();
    let mut items = String::new();
    for kind in ["kelp-cake", "dried-fig"]
        .into_iter()
        .map(str::to_owned)
        .chain(curios.clone())
    {
        write(
            &format!("items/{kind}.yaml"),
            &format!("item: {{ category: food, name: {kind} }}\n"),
        );
        items += &format!("  - {kind}\n");
    }
    let keeper = if plan.recollection {
        "  - recollection\n"
    } else {
        ""
    };
    write(
        "world.yaml",
        &format!(
            "world:\n  id: {name}\n  name: A Harbour\nsystems:\n  - presence\n  - movement\n  - item\n  - inventory\n  \
             - employment\n  - economy\n{keeper}configure:\n  - economy\nplaces:\n  - quay\n  - smokery\n  - net-loft\n\
             items:\n{items}organizations:\n  - smokers\n  - netters\npopulation:\n  - isolde\n  - marit\n  - tove\n  - pell\n"
        ),
    );
    write(
        "configure/economy.yaml",
        &format!(
            "currency: {{ name: shell, symbol: sh, exponent: 0, symbol_at: after }}\n{}",
            plan.seen
        ),
    );
    write(
        "places/quay.yaml",
        "tags: [quay]\npassages:\n  - to: smokery\n  - to: net-loft\n",
    );
    write("places/smokery.yaml", "tags: [smokehouse]\n");
    write("places/net-loft.yaml", "tags: [loft]\n");
    write(
        "organizations/smokers.yaml",
        "holdings: { dried-fig: 1 }\neconomy:\n  wallet: 9000\n  shop: { at: smokery, prices: { kelp-cake: 120, dried-fig: \
         45 }, keepers: [tove], hours: [{ from: \"09:10\", until: \"17:20\" }], goods_at: [\"13:40\"] }\n",
    );
    let priced = |value: &dyn Fn(usize) -> usize| {
        curios
            .iter()
            .enumerate()
            .map(|(n, kind)| format!("{kind}: {}", value(n)))
            .collect::<Vec<_>>()
            .join(", ")
    };
    write(
        "organizations/netters.yaml",
        &format!(
            "holdings: {{ {} }}\neconomy:\n  wallet: 10\n  shop: {{ at: net-loft, prices: {{ {} }}{} }}\n",
            priced(&|_| 2),
            priced(&|n| 10 + n),
            plan.loft_sign
        ),
    );
    for (person, place, job) in [
        ("isolde", "quay", ""),
        ("marit", "quay", ""),
        (
            "tove",
            "smokery",
            "job:\n  employer: smokers\n  workplace: smokery\n  from: \"11:00\"\n  until: \"13:40\"\n  \
                             wage: 6\n  produces: { kelp-cake: 5 }\n",
        ),
        ("pell", "net-loft", ""),
    ] {
        write(
            &format!("people/{person}.yaml"),
            &format!("location: {{ place: {place} }}\neconomy: {{ wallet: 500 }}\n{job}"),
        );
    }
    scratch
}

struct Harbour {
    _files: Scratch,
    world: World,
    ids: BTreeMap<EntityKey, EntityId>,
    facts: Vec<EventEnvelope>,
    next: u64,
}

fn refusal(name: &str, plan: &Plan) -> String {
    let files = pack(name, plan);
    match WorldPack::read(files.path()) {
        Err(error) => error.to_string(),
        Ok(read) => read
            .load(WorldTime::EPOCH)
            .err()
            .expect("refused")
            .to_string(),
    }
}

impl Harbour {
    fn begun(name: &str, plan: &Plan) -> Self {
        let files = pack(name, plan);
        let loaded = WorldPack::read(files.path())
            .expect("reads")
            .load(WorldTime::EPOCH)
            .expect("loads");
        Self {
            _files: files,
            ids: loaded.ids().clone(),
            facts: loaded.genesis().to_vec(),
            world: loaded.into_running().world,
            next: 1,
        }
    }

    fn id(&self, name: &str) -> EntityId {
        self.ids[&EntityKey::new(name).expect("a key")]
    }

    fn item(&self, name: &str) -> ItemId {
        ItemId::new(self.id(name), EntityType::Item).expect("a kind")
    }

    fn advance(&mut self, at: i64) {
        let facts = self
            .world
            .advance_to(WorldTime::from_seconds(at))
            .expect("advances")
            .into_events();
        self.facts.extend(facts);
    }

    fn act<A: Action + serde::Serialize>(&mut self, who: &str, action: &A, at: i64) {
        self.advance(at);
        let now = WorldTime::from_seconds(at);
        let record = ActionRecord::new::<A>(serde_json::to_vec(action).expect("encodes"));
        let intent = ActionIntent::new(ActionId::from_raw(self.next), self.id(who), record, now);
        self.next += 1;
        let done = self.world.dispatch(&intent, now).expect("answers");
        assert!(
            !matches!(done.result(), ActionResult::Rejected(_)),
            "{who} at {at}: {:?}",
            done.result()
        );
        self.facts.extend(done.events().iter().cloned());
    }

    fn goes(&mut self, who: &str, place: &str, at: i64) {
        let place = PlaceId::new(self.id(place), EntityType::Place).expect("a place");
        self.act(who, &Move::new(Location::in_place(place)), at);
    }

    /// Every look `who` was told of: when, where, what as (kind, price), how many more.
    fn looks(&self, who: &str) -> Vec<Look> {
        let named = |id: EntityId| {
            self.ids
                .iter()
                .find(|(_, known)| **known == id)
                .expect("known")
                .0
                .as_str()
                .to_owned()
        };
        perceived_by(&self.facts, self.id(who), None)
            .filter(|fact| fact.event_type().as_str() == "goods-seen")
            .map(|fact| {
                let seen: GoodsSeen = serde_json::from_slice(
                    fact.payload().payload_for::<GoodsSeen>().expect("its type"),
                )
                .expect("decodes");
                (
                    fact.at().seconds(),
                    named(seen.place().entity_id()),
                    seen.on_sale()
                        .iter()
                        .map(|kind| (named(kind.item().entity_id()), kind.price()))
                        .collect(),
                    seen.more(),
                )
            })
            .collect()
    }

    fn last_look(&self, who: &str) -> (Vec<(String, u64)>, u32) {
        let (_, _, kinds, more) = self.looks(who).pop().expect("a look");
        (kinds, more)
    }

    fn row(&self, who: &str, subject: &str, slot: &SlotId) -> Option<Row> {
        rows_of(&self.world.read(), self.id(who))
            .iter()
            .find(|row| *row.subject() == Referent::Entity(self.id(subject)) && row.slot() == slot)
            .cloned()
    }
}

fn kinds(of: &[(&str, u64)]) -> Vec<(String, u64)> {
    of.iter()
        .map(|(kind, price)| ((*kind).to_owned(), *price))
        .collect()
}

/// T-1: entering a closed shop shows nothing; the opening, and entering an open one, shows its shelf, to that person alone; a
/// shop of one's own shows nothing one could buy; an empty one says so.
#[test]
fn whoever_enters_an_open_shop_sees_its_shelf_and_nobody_else_does() {
    let mut harbour = Harbour::begun("shelves-enter", &Plan::default());
    harbour.goes("isolde", "smokery", 8 * HOUR);
    assert!(harbour.looks("isolde").is_empty(), "it is closed");
    harbour.goes("marit", "smokery", OPENS + HOUR);
    let fig = kinds(&[("dried-fig", 45)]);
    assert_eq!(
        harbour.looks("isolde"),
        [(OPENS, "smokery".to_owned(), fig.clone(), 0)],
        "she stood inside when it opened, and is not told again when Marit comes"
    );
    assert_eq!(
        harbour.looks("marit"),
        [(OPENS + HOUR, "smokery".to_owned(), fig, 0)]
    );
    assert_eq!(
        harbour.last_look("tove"),
        (Vec::new(), 0),
        "it is her own shop"
    );
    harbour.goes("isolde", "quay", OPENS + 2 * HOUR);
    harbour.goes("isolde", "net-loft", OPENS + 2 * HOUR + 1);
    assert_eq!(harbour.last_look("isolde"), (Vec::new(), 0));
    assert_eq!(
        harbour.looks("pell")[0].0,
        1,
        "he was in the open shop when the world began"
    );
}

/// T-2: the first of two sold says nothing, the last one does, once; so do goods that arrive and a new price.
#[test]
fn a_shelf_that_changes_is_seen_once_by_those_inside() {
    let mut harbour = Harbour::begun(
        "shelves-change",
        &Plan {
            curios: 2,
            ..Plan::default()
        },
    );
    let curio = harbour.item("curio-00");
    harbour.advance(30);
    let both = kinds(&[("curio-00", 10), ("curio-01", 11)]);
    assert_eq!(
        harbour.looks("pell"),
        [(1, "net-loft".to_owned(), both, 0)],
        "one look at the whole shelf, not one for each thing laid out"
    );
    let before = 1;
    harbour.act("pell", &Buy::new(curio, 10), 60);
    assert_eq!(harbour.looks("pell").len(), before, "one is left");
    harbour.act("pell", &Buy::new(curio, 10), 120);
    assert_eq!(harbour.looks("pell").len(), before + 1);
    assert_eq!(harbour.last_look("pell"), (kinds(&[("curio-01", 11)]), 0));

    harbour.goes("isolde", "smokery", 10 * HOUR);
    harbour.advance(GOODS);
    let looks = harbour.looks("isolde");
    assert_eq!(looks.last().expect("a look").0, GOODS);
    assert_eq!(
        harbour.last_look("isolde").0.len(),
        2,
        "Tove's shift made kelp-cakes"
    );
    let cake = harbour.item("kelp-cake");
    harbour.act(
        "tove",
        &SetPrice::new(cake, 95, Some(ShopSide::Shop)),
        GOODS + HOUR,
    );
    assert_eq!(harbour.looks("isolde").len(), looks.len() + 1);
    assert!(
        harbour
            .last_look("isolde")
            .0
            .contains(&("kelp-cake".to_owned(), 95))
    );
}

/// T-2, T-10: a goods time at which nothing comes is a look too, or whoever waits inside would never know.
#[test]
fn a_goods_time_that_brings_nothing_is_seen_by_those_inside() {
    let mut harbour = Harbour::begun("shelves-late", &Plan::default());
    harbour.goes("tove", "quay", HOUR);
    harbour.goes("isolde", "smokery", 10 * HOUR);
    harbour.advance(GOODS + HOUR);
    assert_eq!(harbour.looks("isolde").last().expect("a look").0, GOODS);
    assert_eq!(
        harbour.last_look("isolde").0,
        kinds(&[("dried-fig", 45)]),
        "nobody worked"
    );
}

/// T-3: a kind that is gone keeps its old row, which no longer belongs to the last look.
#[test]
fn what_is_gone_is_known_to_be_gone_and_still_remembered() {
    let mut harbour = Harbour::begun("shelves-gone", &Plan::default());
    harbour.goes("isolde", "smokery", OPENS + 60);
    let look = harbour
        .row("isolde", "smokery", &LOOKED_AT)
        .expect("her look");
    let fig = harbour
        .row("isolde", "dried-fig", &ON_SALE_AT)
        .expect("the fig");
    assert_eq!(look.value().read::<u32>(), Some(1));
    assert_eq!(fig.value().read::<u64>(), Some(45));
    assert_eq!(fig.key(), Some(&Referent::Entity(harbour.id("smokery"))));
    assert_eq!(look.cites()[1], fig.cites()[1], "of one look");

    harbour.act(
        "isolde",
        &Buy::new(harbour.item("dried-fig"), 45),
        OPENS + 120,
    );
    let look = harbour
        .row("isolde", "smokery", &LOOKED_AT)
        .expect("the new look");
    let old = harbour
        .row("isolde", "dried-fig", &ON_SALE_AT)
        .expect("still held");
    assert_eq!(look.value().read::<u32>(), Some(0));
    assert_ne!(look.cites()[1], old.cites()[1]);
}

/// T-1, T-GEN: the world says how much one look states, up to what one fact may teach.
#[test]
fn a_look_states_as_many_kinds_as_the_world_says() {
    for (name, setting, on_sale, stated) in [
        ("shelves-two", "goods_seen_kinds: 2\n", 3, 2),
        ("shelves-default", "", 33, 32),
        ("shelves-most", "goods_seen_kinds: 63\n", 64, 63),
    ] {
        let harbour = {
            let mut harbour = Harbour::begun(
                name,
                &Plan {
                    seen: format!("goods_seen: on\n{setting}"),
                    curios: on_sale,
                    ..Plan::default()
                },
            );
            harbour.goes("isolde", "net-loft", HOUR);
            harbour
        };
        let (kinds, more) = harbour.last_look("isolde");
        assert_eq!((kinds.len(), more), (stated, 1), "{name}");
        let look = harbour
            .row("isolde", "net-loft", &LOOKED_AT)
            .expect("her look");
        assert_eq!(
            look.value().read::<usize>(),
            Some(on_sale),
            "{name}: it counts what it leaves out"
        );
        let held = rows_of(&harbour.world.read(), harbour.id("isolde"))
            .iter()
            .filter(|row| *row.slot() == ON_SALE_AT)
            .count();
        assert_eq!(held, stated, "{name}");
    }
    assert_eq!(
        usize::from(GOODS_SEEN_KINDS_MAX) + 1,
        LESSONS_MAX,
        "the kinds and the look itself"
    );
}

/// T-10: what the loader refuses, and what it takes.
#[test]
fn a_shop_that_gives_no_reason_to_come_back_is_refused_where_people_remember_shelves() {
    let silent = refusal(
        "shelves-silent",
        &Plan {
            loft_sign: "",
            ..Plan::default()
        },
    );
    for said in ["net-loft", "`hours`", "`goods_at`", "[]"] {
        assert!(silent.contains(said), "{said}: {silent}");
    }
    let alone = refusal(
        "shelves-alone",
        &Plan {
            recollection: false,
            ..Plan::default()
        },
    );
    assert!(alone.contains(RecollectionSystem::ID.as_str()), "{alone}");
    for (name, seen, said) in [
        (
            "shelves-none",
            "goods_seen: on\ngoods_seen_kinds: 0\n",
            "1 to 63",
        ),
        (
            "shelves-many",
            "goods_seen: on\ngoods_seen_kinds: 64\n",
            "1 to 63",
        ),
        ("shelves-idle", "goods_seen_kinds: 5\n", "goods_seen: on"),
    ] {
        let refused = refusal(
            name,
            &Plan {
                seen: seen.to_owned(),
                ..Plan::default()
            },
        );
        assert!(refused.contains(said), "{name}: {refused}");
    }
}

/// T-12: without the switch nobody is told, nothing is kept, no shop has a sign, and a silent shop is no fault.
#[test]
fn without_the_switch_there_are_no_looks_and_no_signs() {
    let mut harbour = Harbour::begun(
        "shelves-off",
        &Plan {
            seen: String::new(),
            curios: 3,
            loft_sign: "",
            ..Plan::default()
        },
    );
    harbour.goes("isolde", "smokery", OPENS + 60);
    harbour.advance(DAY);
    assert!(
        !harbour
            .facts
            .iter()
            .any(|fact| fact.event_type().as_str() == "goods-seen")
    );
    assert!(harbour.row("isolde", "smokery", &LOOKED_AT).is_none());
    assert!(
        !harbour
            .world
            .read()
            .processes()
            .any(|process| process.process_type().as_str() == "shelf")
    );
    assert!(!signs(&harbour).contains("sign"));
}

fn signs(harbour: &Harbour) -> String {
    use mineworld_economy::EconomySystem;
    use mineworld_presence::PerceptionProvider;
    let isolde = harbour.id("isolde");
    let told = EconomySystem.discloses(&harbour.world.read(), isolde, isolde);
    let stock = told
        .iter()
        .find(|record| record.component_type().as_str() == "shop-stock")
        .expect("told");
    stock.payload().to_string()
}

/// Everybody reads every sign, from anywhere, in one sentence of the world's own times.
#[test]
fn a_sign_says_when_it_is_open_and_when_goods_arrive() {
    let harbour = Harbour::begun("shelves-signs", &Plan::default());
    let signs = signs(&harbour);
    for said in [
        "Open 09:10 to 17:20. New goods at 13:40.",
        "Always open. No new goods are expected.",
    ] {
        assert!(signs.contains(said), "{signs}");
    }
}
