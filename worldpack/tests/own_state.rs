//! What people are told of their own state (`own-state`, `ARC-421`), in worlds loaded off the disk with the packs a
//! server runs: Market Town, and a harbour of two people with other things and other money.

use std::path::{Path, PathBuf};

use mineworld_contracts::{Component, EntityKey, SystemId, WordingRef, WorldTime};
use mineworld_kernel::World;
use mineworld_presence::{OwnState, PerceptionProvider, observe};
use mineworld_worldpack::{PackRoots, WorldPack};

const REPOSITORY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

const HARBOUR: &[(&str, &str)] = &[
    (
        "world.yaml",
        "world:\n  id: harbour\n  name: A Harbour\nsettlement: { kind: none }\nsystems:\n  - presence\n  - movement\n  - naming\n  \
         - item\n  - inventory\n  - economy\nplaces:\n  - quay\npopulation:\n  - maren\n  - tor\nitems:\n  \
         - oar\n  - net\n  - bait\nconfigure:\n  - economy\n",
    ),
    ("places/quay.yaml", "tags: [quay]\n"),
    (
        "people/maren.yaml",
        "name: Maren\nlocation:\n  place: quay\nholdings: { oar: 2, bait: 1 }\neconomy: { wallet: 70 }\n",
    ),
    ("people/tor.yaml", "name: Tor\nlocation:\n  place: quay\n"),
    (
        "items/oar.yaml",
        "item: { category: tool, name: Ash oar }\n",
    ),
    ("items/net.yaml", "item: { category: tool, name: Net }\n"),
    ("items/bait.yaml", "item: { category: other, name: Bait }\n"),
    (
        "configure/economy.yaml",
        "currency:\n  name: cowrie\n  symbol: cw\n  exponent: 0\n  symbol_at: before\n",
    ),
];

fn key(value: &str) -> EntityKey {
    EntityKey::new(value).expect("a legal authoring key")
}

fn market_town() -> WorldPack {
    let roots = PackRoots::new(
        vec![
            PathBuf::from(REPOSITORY).join("entities"),
            PathBuf::from(REPOSITORY).join("presentation/mineworld-default"),
        ],
        None,
    )
    .expect("the repository's pack roots exist");
    let town = Path::new(REPOSITORY).join("worlds/market-town");
    WorldPack::read_with(&town, &roots).expect("the world reads")
}

/// The harbour, without the systems `left_out`, written into the scratch `name`.
fn harbour(name: &str, left_out: &[&str]) -> WorldPack {
    let guard = mineworld_test_support::scratch!(empty name);
    let directory = guard.path().join("harbour");
    for (file, contents) in HARBOUR {
        if left_out
            .iter()
            .any(|system| *file == format!("configure/{system}.yaml"))
        {
            continue;
        }
        let mut written = (*contents).to_owned();
        for system in left_out {
            written = written.replace(&format!("  - {system}\n"), "");
            assert_eq!(
                *system, "economy",
                "the only pack this harbour can do without"
            );
            written = written
                .replace("configure:\n", "")
                .replace("economy: { wallet: 70 }\n", "");
        }
        let path = directory.join(file);
        std::fs::create_dir_all(path.parent().expect("a directory")).expect("writable");
        std::fs::write(path, written).expect("a writable scratch file");
    }
    WorldPack::read(&directory).expect("the harbour reads")
}

/// A world begun at midnight.
struct Begun {
    world: World,
    providers: Vec<Box<dyn PerceptionProvider>>,
    ids: std::collections::BTreeMap<EntityKey, mineworld_contracts::EntityId>,
}

impl Begun {
    fn new(pack: &WorldPack) -> Self {
        let mut assembled = pack.assemble().expect("assembles");
        assembled
            .world
            .genesis(WorldTime::EPOCH, assembled.facts)
            .expect("begins");
        Self {
            world: assembled.world,
            providers: assembled.providers,
            ids: assembled.ids,
        }
    }

    /// What `observer` is told of the state of `subject`, with the keys of the kinds and the bare amounts in it.
    fn told(&self, observer: &str, subject: &str) -> Vec<String> {
        let providers: Vec<&dyn PerceptionProvider> =
            self.providers.iter().map(AsRef::as_ref).collect();
        let observer = self.ids[&key(observer)];
        let seen = observe(&self.world, observer, WorldTime::EPOCH, &providers);
        let Some(entity) = seen.entity(self.ids[&key(subject)]) else {
            return Vec::new();
        };
        entity
            .components()
            .iter()
            .filter(|record| *record.component_type() == OwnState::COMPONENT_TYPE)
            .flat_map(|record| {
                let state: OwnState =
                    serde_json::from_value(record.payload().clone()).expect("decodes");
                state.0
            })
            .map(|line| {
                let mut text = line.words.text().to_owned();
                for (index, reference) in line.words.refs().iter().enumerate() {
                    text = text.replace(&format!("{{{index}}}"), &self.filled(reference));
                }
                text
            })
            .collect()
    }

    fn filled(&self, reference: &WordingRef) -> String {
        match reference {
            WordingRef::Kind(id) => {
                let named = self
                    .ids
                    .iter()
                    .find(|(_, each)| each.raw().to_string() == *id);
                named.expect("an authored kind").0.as_str().to_owned()
            }
            WordingRef::Amount { value, .. } => value.to_string(),
            other => panic!("neither a kind nor an amount: {other:?}"),
        }
    }
}

#[test]
fn alice_of_market_town_is_told_what_she_carries_and_owns_and_nobody_else_is() {
    let town = Begun::new(&market_town());
    assert_eq!(
        town.told("alice", "alice"),
        ["With me: 2 × coffee, croissant.", "My money: 1000000."]
    );
    for other in ["bob", "wanderer"] {
        assert_eq!(town.told(other, "alice"), Vec::<String>::new(), "{other}");
    }
}

/// `Ash oar` before `Bait`: by the name of the kind, and not by the order in which it was written or what it is for.
#[test]
fn a_harbour_with_other_things_and_other_money_is_told_the_same_way() {
    let quay = Begun::new(&harbour("own-state-told", &[]));
    assert_eq!(
        quay.told("maren", "maren"),
        ["With me: 2 × oar, bait.", "My money: 70."]
    );
    assert_eq!(quay.told("tor", "tor")[0], "With me: nothing.");
    assert_eq!(
        quay.told("tor", "maren"),
        Vec::<String>::new(),
        "beside her"
    );
}

#[test]
fn a_pack_left_out_or_disabled_takes_its_line_along() {
    let without = Begun::new(&harbour("own-state-left-out", &["economy"]));
    assert_eq!(without.told("maren", "maren"), ["With me: 2 × oar, bait."]);
    let mut quay = Begun::new(&harbour("own-state-disabled", &[]));
    for system in ["economy", "inventory"] {
        quay.world
            .disable(&SystemId::from_static(system))
            .expect("nothing enabled needs it");
        let rest = quay.told("maren", "maren");
        let expected: &[&str] = if system == "economy" {
            &["With me: 2 × oar, bait."]
        } else {
            &[]
        };
        assert_eq!(rest, expected, "without {system}");
    }
}
