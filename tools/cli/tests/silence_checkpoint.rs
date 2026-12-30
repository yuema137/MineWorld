//! MC-1's checkpoint on the real binary (T-9, `pr-mc1-conversation-world.md` §2.2): two people of a made-up world,
//! played over the socket, in a parlour that opens onto a lane.
//!
//! ```text
//! Ann speaks, Bob says nothing        silence, `unanswered { ann, bob }`; her regard for him -10; she wants company more
//! Ann speaks, Bob answers             silence, nobody unanswered
//! Bob is in mid-line, Ann leaves      `departed { ann, walked_out }` at once; his regard for her -15
//! Bob is asleep, Ann speaks to him    silence, nobody unanswered
//! killed and started again, replayed  the same facts, byte for byte
//! ```

mod support;

use std::path::Path;

use mineworld_contracts::{EntityId, EntityType, PersonId};
use mineworld_relationships::Acquaintances;
use mineworld_server::WireObservation;
use mineworld_test_support::Scratch;
use serde_json::{Value, json};
use support::{Client, SaveDir, Server, run_command, talk, walk_to};

const WORLD: &str = r#"
world: { id: silence, name: Silence, version: 0.1.0, license: MIT }
mineworld: "^0.1"
systems: [presence, movement, conversation, relationships, sleep, motivation]
configure: [conversation]
places: [parlour, lane]
population: [ann, bob]
seats: [ann, bob]
settlement: { kind: none }
"#;

/// The silence that ends a conversation there, in world seconds, and how fast they live.
const GAP: &str = "parameters: [{ gap: 20 }]\n";
const FAST: &str = "4";
/// Forty words: a line of about twelve world seconds.
const LONG: &str = "I was going to tell you about the garden and the bees and the long summer we had when we were \
                    young and nobody had yet thought of selling the house to the man who came about the piano";

fn silence(name: &str) -> Scratch {
    let scratch = mineworld_test_support::scratch!(name);
    let root = scratch.join("silence");
    let write = |file: &str, text: &str| {
        let path = root.join(file);
        std::fs::create_dir_all(path.parent().expect("a directory")).expect("created");
        std::fs::write(path, text).expect("written");
    };
    write("world.yaml", WORLD);
    write("configure/conversation.yaml", GAP);
    let way = "passages: [{ to: lane, here: { x: 0, y: 0 }, there: { x: 0, y: 0 } }]";
    write(
        "places/parlour.yaml",
        &format!("tags: [residential]\n{way}\n"),
    );
    write("places/lane.yaml", "tags: [street]\n");
    for (person, x) in [("ann", 400), ("bob", 1_400)] {
        let text = format!(
            "tags: [{person}]\nlocation: {{ place: parlour, position: {{ x: {x}, y: 0 }} }}\n"
        );
        write(&format!("people/{person}.yaml"), &text);
    }
    scratch
}

/// The payload of the observer's own record of this kind.
fn own<'a>(seen: &'a WireObservation, kind: &str) -> Option<&'a Value> {
    let me = seen.entity(seen.observer())?;
    let mut records = me.components().iter();
    let record = records.find(|record| record.component_type().as_str() == kind)?;
    Some(record.payload())
}

/// The observer's regard for `whom`, 0 before they have met.
fn regard(seen: &WireObservation, whom: EntityId) -> i32 {
    let whom = PersonId::new(whom, EntityType::Person).expect("a person");
    own(seen, "acquaintances")
        .and_then(|known| serde_json::from_value::<Acquaintances>(known.clone()).ok())
        .and_then(|known| known.of(whom).map(|values| values.regard()))
        .unwrap_or(0)
}

/// How much the observer wants company, 0 … 1 000.
fn company(seen: &WireObservation) -> i64 {
    let motives = own(seen, "motives").expect("motives")["motives"].as_array();
    let company = motives
        .into_iter()
        .flatten()
        .find(|motive| motive["id"] == json!("company"));
    company.expect("a wish for company")["intensity"]
        .as_i64()
        .expect("a number")
}

/// Every end of a conversation Ann has perceived, from the save: how, and who was left unanswered.
fn ends(world: &Path, save: &str) -> Vec<(Value, Value)> {
    let world = world.to_str().expect("a path");
    let (status, printed) = run_command(&[
        "perceived",
        world,
        "--save",
        save,
        "--person",
        "ann",
        "--json",
    ]);
    assert!(status.success(), "{printed}");
    printed
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|fact| fact.to_string().contains("\"conversation-ended\""))
        .map(|fact| {
            let ended = payload(&fact);
            (ended["how"].clone(), ended["unanswered"].clone())
        })
        .collect()
}

/// The object inside `fact` that carries `how`, wherever the wire form keeps it.
fn payload(fact: &Value) -> &Value {
    fn find(node: &Value) -> Option<&Value> {
        match node {
            Value::Object(fields) if fields.contains_key("how") => Some(node),
            Value::Object(fields) => fields.values().find_map(find),
            Value::Array(items) => items.iter().find_map(find),
            _ => None,
        }
    }
    find(fact).expect("how it ended")
}

fn sleep(actor: EntityId) -> Value {
    json!({
        "actor": actor,
        "action_type": "sleep",
        "target": null,
        "payload": { "action_type": "sleep", "payload": { "for": 60 } },
        "actor_location": null,
    })
}

#[tokio::test]
async fn being_ignored_and_being_walked_out_on_are_felt_and_an_answer_or_sleep_is_neither() {
    let scratch = silence("silence-world");
    let world = scratch.join("silence");
    let save = SaveDir::new("silence-save");
    let command = [
        "server",
        world.to_str().expect("a path"),
        "--save",
        save.path(),
        "--time-scale",
        FAST,
    ];
    let mut server = Server::start(&command).await;
    let mut window = Client::connect(server.address).await;
    let mut other = Client::connect(server.address).await;
    let (ann, _) = window.join("ann").await;
    let (bob, _) = other.join("bob").await;
    let seen = window.observation().await;
    let here = seen.entity(ann).and_then(|me| me.location());
    let (parlour, before) = (here.expect("somewhere").place(), company(&seen));

    window.submit_accepted(talk(ann, bob, "Hello Bob.")).await;
    let hurt = window
        .observation_where("Ann's regard moved", |seen| regard(seen, bob) != 0)
        .await;
    assert_eq!(regard(&hurt, bob), -10);
    assert!(
        company(&hurt) > before + 50,
        "{} after {before}",
        company(&hurt)
    );

    window.talk_accepted(talk(ann, bob, "Bob?"), bob).await;
    other
        .talk_accepted(talk(bob, ann, "Sorry, I was miles away."), ann)
        .await;
    let ended = |count: usize| {
        let (world, save) = (world.clone(), save.path().to_owned());
        async move {
            for _ in 0..240 {
                if ends(&world, &save).len() >= count {
                    return;
                }
                tokio::time::sleep(std::time::Duration::from_millis(250)).await;
            }
            panic!(
                "{count} conversations have not ended: {:?}",
                ends(&world, &save)
            );
        }
    };
    ended(2).await;

    window.talk_accepted(talk(ann, bob, "Tell me."), bob).await;
    other.talk_accepted(talk(bob, ann, LONG), ann).await;
    let lane = window
        .observation_where("the lane", |seen| walkable(seen).is_some())
        .await;
    let lane = walkable(&lane).expect("a way out");
    window.submit_accepted(walk_to(ann, lane, None)).await;
    let left = other
        .observation_where("Bob's regard moved", |seen| regard(seen, ann) != 0)
        .await;
    assert_eq!(regard(&left, ann), -15);

    // The pair is parted for the gap; Bob lies down, she comes back and speaks to him.
    other
        .observation_where("his line over", |seen| offers(seen, "sleep"))
        .await;
    other.submit_accepted(sleep(bob)).await;
    window
        .submit_accepted(walk_to(ann, parlour.entity_id(), Some((400, 0))))
        .await;
    window
        .observation_where("Ann may talk to Bob", |seen| {
            support::may_talk_to(seen, bob)
        })
        .await;
    window.submit_accepted(talk(ann, bob, "Good night.")).await;
    ended(4).await;

    let person = |id: EntityId| json!({ "entity": id, "entity_type": "person" });
    let all = ends(&world, save.path());
    assert_eq!(all.len(), 4, "{all:?}");
    assert_eq!(all[0].0, json!("silence"));
    assert_eq!(all[0].1["speaker"], person(ann));
    assert_eq!(all[0].1["addressee"], person(bob));
    assert_eq!(all[1], (json!("silence"), Value::Null));
    assert_eq!(
        all[2],
        (
            json!({ "departed": { "by": person(ann), "walked_out": true } }),
            Value::Null
        )
    );
    assert_eq!(all[3], (json!("silence"), Value::Null), "he was asleep");

    drop((window, other));
    assert!(server.kill().killed());
    let mut again = Server::start(&command).await;
    assert_eq!(
        ends(&world, save.path()),
        all,
        "nothing is lost or said twice"
    );
    assert!(again.kill().killed());
    let (status, printed) = run_command(&[
        "replay",
        world.to_str().expect("a path"),
        "--save",
        save.path(),
    ]);
    assert!(status.success(), "{printed}");
}

/// The place the observer has a way to.
fn walkable(seen: &WireObservation) -> Option<EntityId> {
    let ways = own(seen, "ways")?.as_array()?;
    let place = ways.first()?["place"]["entity"].as_str()?;
    serde_json::from_value(json!(place)).ok()
}

fn offers(seen: &WireObservation, action: &str) -> bool {
    seen.affordances()
        .iter()
        .any(|offer| offer.action_type().as_str() == action && offer.is_available())
}
