//! S30-f §5.11 (`pr-s30f-attribute-consumers.md`): one fixture world, one hand-written oracle. Through the
//! real `mineworld server`, the observations Bob and Alice receive, read by the model crate's typed reader
//! and composition (the decision model's surface and the reference every other surface is held to): Bob's
//! glance and inspect list of Alice, Alice's who-I-am, how-I-speak and own sheet, the absences
//! (X-S30-4), and the masked variant (AC-f-8). The Python, 2D and 3D surfaces are compared with the same
//! oracle by their own tests.

mod headless;
mod support;

use std::path::Path;

use headless::fresh;
use mineworld_attributes_model::disclosed::{
    compose, compose_in, inspect, inspect_in, sheet, sheet_in,
};
use mineworld_attributes_model::{Disclosed, Locale, Traits};
use mineworld_contracts::{Component, EntityId, EntityType};
use mineworld_naming::DisplayName;
use mineworld_server::WireObservation;
use serde_json::Value;
use support::{Client, Server};

const WORLD: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/attributes-consumers"
);
const MASKED: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/attributes-consumers.masked.yaml"
);
const ORACLE: &str = include_str!("fixtures/attributes-consumers.expected.json");
const ENTITIES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../entities");

/// The budgets of §5.4.
const GLANCE: usize = 160;
const ABOUT: usize = 600;
const MANNER: usize = 160;

fn oracle() -> Value {
    serde_json::from_str(ORACLE).expect("the oracle is JSON")
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .expect("a list")
        .iter()
        .map(|item| item.as_str().expect("a string").to_owned())
        .collect()
}

/// The perceived person whose disclosed display name is `name`.
fn person_named(observation: &WireObservation, name: &str) -> EntityId {
    observation
        .entities()
        .iter()
        .filter(|entity| matches!(entity.entity_type(), EntityType::Person))
        .find(|entity| {
            entity.components().iter().any(|record| {
                *record.component_type() == DisplayName::COMPONENT_TYPE
                    && record.payload().get("name").and_then(Value::as_str) == Some(name)
            })
        })
        .map(|entity| entity.id())
        .unwrap_or_else(|| panic!("{name} is perceived"))
}

fn disclosed(observation: &WireObservation, subject: EntityId) -> Disclosed {
    Disclosed::of(observation.entity(subject).expect("perceived"))
}

/// Everything `observation` discloses about `subject`, as text, for the absence checks.
fn everything_about(observation: &WireObservation, subject: EntityId) -> String {
    serde_json::to_string(
        &observation
            .entity(subject)
            .map(|entity| entity.components().to_vec()),
    )
    .expect("encodes")
}

fn assert_absent(surface: &str, haystack: &str, absent: &Value) {
    for needle in strings(&absent["ids"])
        .into_iter()
        .chain(strings(&absent["texts"]))
    {
        assert!(
            !haystack.contains(&needle),
            "{surface}: '{needle}' must not appear"
        );
    }
}

async fn seated(server: &Server, seat: &str) -> WireObservation {
    let mut client = Client::connect(server.address).await;
    client.join(seat).await;
    client.observation().await
}

/// AC-f-1, AC-f-2, AC-f-3, AC-f-7, AC-f-12.
#[tokio::test]
async fn bob_and_alice_see_what_the_oracle_says_and_nothing_private() {
    let oracle = oracle();
    let server = Server::start(&["server", WORLD, "--packs", ENTITIES]).await;

    let bobs = seated(&server, "bob").await;
    let alice = person_named(&bobs, "Alice Moreau");
    let of_alice = disclosed(&bobs, alice);
    assert_eq!(
        compose(of_alice.entries(), Some("observed"), Some(GLANCE)),
        oracle["alice_seen_by_bob"]["glance"]
            .as_str()
            .expect("glance")
    );
    assert_eq!(
        inspect(of_alice.entries()),
        strings(&oracle["alice_seen_by_bob"]["inspect"])
    );
    let carol = person_named(&bobs, "Carol Okafor");
    assert_eq!(
        compose(
            disclosed(&bobs, carol).entries(),
            Some("observed"),
            Some(GLANCE)
        ),
        oracle["carol_seen_by_bob"]["glance"]
            .as_str()
            .expect("glance")
    );
    assert_absent(
        "Bob's observation of Alice",
        &everything_about(&bobs, alice),
        &oracle["absent_from_bob"],
    );

    let own = seated(&server, "alice").await;
    let me = disclosed(&own, own.observer());
    assert_eq!(
        compose(me.entries(), Some("prompt"), Some(ABOUT)),
        oracle["alice_own"]["about"].as_str().expect("about")
    );
    assert_eq!(
        compose(me.entries(), Some("speech"), Some(MANNER)),
        oracle["alice_own"]["manner"].as_str().expect("manner")
    );
    assert_eq!(sheet(me.entries()), strings(&oracle["alice_own"]["sheet"]));
    assert_absent(
        "Alice's own observation",
        &everything_about(&own, own.observer()),
        &oracle["absent_from_alice_own"],
    );
    let bob = person_named(&own, "Bob Achterberg");
    assert_eq!(
        compose(
            disclosed(&own, bob).entries(),
            Some("observed"),
            Some(GLANCE)
        ),
        oracle["bob_seen_by_alice"]["glance"]
            .as_str()
            .expect("glance")
    );
    assert_absent(
        "Alice's observation of Bob",
        &everything_about(&own, bob),
        &oracle["absent_from_alice"],
    );
}

/// A copy of `from` at `to`, every file.
fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("a directory");
    for entry in std::fs::read_dir(from).expect("readable") {
        let entry = entry.expect("an entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("a type").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).expect("copied");
        }
    }
}

/// AC-f-8: under a world mask without `core.hair-colour` (and the person files without it, since a
/// masked-out attribute cannot be stated), hair colour is on no surface and the rest is unchanged.
#[tokio::test]
async fn a_masked_out_attribute_is_on_no_surface() {
    let oracle = oracle();
    let root = fresh("s30f-masked");
    let world = root.join("attributes-consumers");
    copy_tree(Path::new(WORLD), &world);
    std::fs::copy(MASKED, world.join("configure/attributes.yaml")).expect("masked configuration");
    for person in ["alice", "bob"] {
        let path = world.join(format!("people/{person}.yaml"));
        let text = std::fs::read_to_string(&path).expect("readable");
        let kept: Vec<&str> = text
            .lines()
            .filter(|line| !line.trim_start().starts_with("hair-colour:"))
            .collect();
        std::fs::write(&path, kept.join("\n") + "\n").expect("written");
    }
    let world = world.to_str().expect("utf-8").to_owned();
    let server = Server::start(&["server", &world, "--packs", ENTITIES]).await;
    let bobs = seated(&server, "bob").await;
    let alice = person_named(&bobs, "Alice Moreau");
    assert_eq!(
        compose(
            disclosed(&bobs, alice).entries(),
            Some("observed"),
            Some(GLANCE)
        ),
        oracle["masked"]["alice_seen_by_bob"]["glance"]
            .as_str()
            .expect("glance")
    );
    let own = seated(&server, "alice").await;
    for (surface, observation, subject) in [
        ("Bob's observation of Alice", &bobs, alice),
        ("Alice's own observation", &own, own.observer()),
    ] {
        assert_absent(
            surface,
            &everything_about(observation, subject),
            &oracle["masked"]["absent_everywhere"],
        );
    }
}

const ELSEWHERE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/labels-elsewhere"
);

/// S30-k1 AC-k-3 … AC-k-5 (`pr-s30k-localisation.md` §5.10): the same observations read in a locale, each
/// surface equal to its hand-written oracle; Bob's view of Alice carries no `labels` and nothing private
/// in any locale; English stays the S30-f oracle (the test above).
#[tokio::test]
async fn world_one_reads_in_zh_hans_and_fr_as_its_oracles_say() {
    let server = Server::start(&["server", WORLD, "--packs", ENTITIES]).await;
    let bobs = seated(&server, "bob").await;
    let own = seated(&server, "alice").await;
    let alice = person_named(&bobs, "Alice Moreau");
    let bob = person_named(&own, "Bob Achterberg");
    let of_alice = disclosed(&bobs, alice);
    let me = disclosed(&own, own.observer());
    let of_bob = disclosed(&own, bob);
    let about_alice = everything_about(&bobs, alice);
    assert!(
        !about_alice.contains("\"labels\""),
        "another observer's view carries no labels"
    );
    for oracle in [
        include_str!("fixtures/attributes-consumers.expected.zh_Hans.json"),
        include_str!("fixtures/attributes-consumers.expected.fr.json"),
    ] {
        let oracle: Value = serde_json::from_str(oracle).expect("the oracle is JSON");
        let locale = Locale::parse(oracle["locale"].as_str().expect("a locale")).expect("valid");
        let reading = of_alice.reading(&locale);
        assert_eq!(reading.locale(), Some(&locale), "{locale} is offered");
        assert_eq!(
            compose_in(&reading, of_alice.entries(), Some("observed"), Some(GLANCE)),
            oracle["alice_seen_by_bob"]["glance"]
                .as_str()
                .expect("glance"),
            "{locale}: Bob's glance of Alice"
        );
        assert_eq!(
            inspect_in(&reading, of_alice.entries()),
            strings(&oracle["alice_seen_by_bob"]["inspect"]),
            "{locale}: Bob's inspect list of Alice"
        );
        let mine = me.reading(&locale);
        assert_eq!(
            compose_in(&mine, me.entries(), Some("prompt"), Some(ABOUT)),
            oracle["alice_own"]["about"].as_str().expect("about"),
            "{locale}: who I am"
        );
        assert_eq!(
            compose_in(&mine, me.entries(), Some("speech"), Some(MANNER)),
            oracle["alice_own"]["manner"].as_str().expect("manner"),
            "{locale}: how I speak"
        );
        assert_eq!(
            sheet_in(&mine, me.entries()),
            strings(&oracle["alice_own"]["sheet"]),
            "{locale}: the own sheet"
        );
        assert_eq!(
            compose_in(
                &of_bob.reading(&locale),
                of_bob.entries(),
                Some("observed"),
                Some(GLANCE)
            ),
            oracle["bob_seen_by_alice"]["glance"]
                .as_str()
                .expect("glance"),
            "{locale}: Alice's glance of Bob"
        );
        for needle in strings(&oracle["absent_from_bob"]["texts"]) {
            assert!(
                !about_alice.contains(&needle),
                "{locale}: '{needle}' must not reach Bob"
            );
        }
    }
}

/// AC-k-3: a second world adds its languages and translates its own attribute with files only; a locale
/// is selected by the §5.6 rule.
#[tokio::test]
async fn world_two_reads_its_own_attribute_in_every_offered_locale() {
    let oracle: Value =
        serde_json::from_str(include_str!("fixtures/labels-elsewhere.expected.json"))
            .expect("the oracle is JSON");
    let server = Server::start(&["server", ELSEWHERE, "--packs", ENTITIES]).await;
    let tomas = seated(&server, "tomas").await;
    let ines = seated(&server, "ines").await;
    let of_ines = disclosed(&tomas, person_named(&tomas, "Ines Duarte"));
    let of_tomas = disclosed(&ines, person_named(&ines, "Tomas Lind"));
    for (block, key) in [
        (&of_ines, "ines_seen_by_tomas"),
        (&of_tomas, "tomas_seen_by_ines"),
    ] {
        for (locale, expected) in oracle[key].as_object().expect("per locale") {
            let reading = block.reading(&Locale::parse(locale).expect("valid"));
            assert_eq!(
                compose_in(&reading, block.entries(), Some("observed"), Some(GLANCE)),
                expected.as_str().expect("a glance"),
                "{key} in {locale}"
            );
        }
    }
    for (wanted, chosen) in oracle["selection"].as_object().expect("selection") {
        let reading = of_ines.reading(&Locale::parse(wanted).expect("valid"));
        assert_eq!(
            reading.locale().map_or("en", Locale::as_str),
            chosen.as_str().expect("a locale"),
            "{wanted} selects {chosen}"
        );
    }
}

/// The bytes of everything `observation` discloses about `subject` in its `traits` component.
fn traits_bytes(observation: &WireObservation, subject: EntityId) -> usize {
    observation
        .entity(subject)
        .and_then(|entity| {
            entity
                .components()
                .iter()
                .find(|record| *record.component_type() == Traits::COMPONENT_TYPE)
                .map(|record| {
                    serde_json::to_string(record.payload())
                        .expect("encodes")
                        .len()
                })
        })
        .unwrap_or(0)
}

/// AC-k-9 (R-k-2): Bob's view of Alice and Alice's own block, without label files and with zh_Hans and fr
/// offered; Bob's view stays under 2 048 B. The sizes are printed for the ledger (`--nocapture`).
#[tokio::test]
async fn bobs_view_of_alice_stays_under_2048_bytes_with_locales_offered() {
    let root = fresh("s30k-sizes");
    let bare = root.join("attributes-consumers");
    copy_tree(Path::new(WORLD), &bare);
    std::fs::remove_dir_all(bare.join("labels")).expect("the labels are removed");
    let bare = bare.to_str().expect("utf-8").to_owned();
    for (case, world) in [("no locale", bare.as_str()), ("zh_Hans + fr", WORLD)] {
        let server = Server::start(&["server", world, "--packs", ENTITIES]).await;
        let bobs = seated(&server, "bob").await;
        let observed = traits_bytes(&bobs, person_named(&bobs, "Alice Moreau"));
        let own = seated(&server, "alice").await;
        let holder = traits_bytes(&own, own.observer());
        eprintln!("AC-k-9 {case}: Bob's view of Alice {observed} B; Alice's own block {holder} B");
        assert!(
            observed > 0 && holder > 0,
            "{case}: both blocks are disclosed"
        );
        assert!(observed < 2048, "{case}: Bob's view is {observed} B");
    }
}
