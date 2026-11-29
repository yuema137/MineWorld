//! AC-PDN-2 (`pr-pdn-place-display-names.md` §5, `DECISIONS.md` `ARC-363`): a place's name reaches exactly
//! the observers its tags reach, in the shipped worlds that name their places, over a hosted day.
//!
//! The real server hosts Market Town and Social Café with every seat driven in-server (`--town`) at 3 600
//! world seconds per wall second. At three moments across one world day every seat is joined (taking it
//! over for one observation) and its observation is checked:
//!
//! - it carries a place's `display-name` iff it lists that place's entity record with tags (route 1);
//! - the `door-names` record is about the observer's place only, and names exactly the destinations of
//!   that place's `passages` (route 2; every place of these worlds is named);
//! - no other component of any entity carries any authored place name (no third route).
//!
//! The names are read from the worlds' own place files, never from the code under test.

mod support;

use std::collections::BTreeSet;
use std::time::Duration;

use mineworld_contracts::EntityType;
use mineworld_server::WireObservation;
use serde_json::Value;
use support::{Client, Server};

const WORLDS: [&str; 2] = ["market-town", "social-cafe"];

fn world(key: &str) -> String {
    format!("{}/../../worlds/{key}", env!("CARGO_MANIFEST_DIR"))
}

/// Every default name and form a world's place files author.
fn authored_names(key: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let places = std::path::Path::new(&world(key)).join("places");
    for entry in std::fs::read_dir(places).expect("a places directory") {
        let text = std::fs::read_to_string(entry.expect("an entry").path()).expect("reads");
        let file: Value = serde_saphyr::from_str(&text).expect("a place file");
        match &file["name"] {
            Value::String(name) => {
                names.insert(name.clone());
            }
            Value::Object(long) => {
                names.insert(long["default"].as_str().expect("a default").to_owned());
                for form in long["forms"]
                    .as_object()
                    .into_iter()
                    .flat_map(|f| f.values())
                {
                    names.insert(form.as_str().expect("a form").to_owned());
                }
            }
            other => panic!("{key}: every shipped place is named, found {other}"),
        }
    }
    names
}

fn component<'a>(
    observation: &'a WireObservation,
    entity: mineworld_contracts::EntityId,
    kind: &str,
) -> Option<&'a Value> {
    observation
        .entity(entity)?
        .components()
        .iter()
        .find(|record| record.component_type().as_str() == kind)
        .map(|record| record.payload())
}

fn targets(payload: Option<&Value>) -> BTreeSet<String> {
    payload
        .and_then(|p| p["leads_to"].as_array())
        .into_iter()
        .flatten()
        .filter_map(|entry| entry["to"]["entity"].as_str().map(str::to_owned))
        .collect()
}

/// The three claims of the module comment, for one observation.
fn check(key: &str, seat: &str, observation: &WireObservation, names: &BTreeSet<String>) {
    let places: Vec<_> = observation
        .entities()
        .iter()
        .filter(|entity| entity.entity_type() == EntityType::Place)
        .collect();
    assert_eq!(
        places.len(),
        1,
        "{key}/{seat}: one perceived place, its own"
    );
    let here = places[0];
    assert!(!here.tags().is_empty(), "{key}/{seat}: the place's tags");
    for entity in observation.entities() {
        let named = component(observation, entity.id(), "display-name").is_some();
        if entity.entity_type() == EntityType::Place {
            assert!(
                named,
                "{key}/{seat}: the place it sees with its tags is named"
            );
        }
        if entity.id() != here.id() {
            assert!(
                component(observation, entity.id(), "door-names").is_none(),
                "{key}/{seat}: door names only about the observer's place"
            );
        }
    }
    assert_eq!(
        targets(component(observation, here.id(), "door-names")),
        targets(component(observation, here.id(), "passages")),
        "{key}/{seat}: a door name over exactly the doorways with to_tags"
    );
    for entity in observation.entities() {
        for record in entity.components() {
            let kind = record.component_type().as_str();
            if kind == "display-name" || kind == "door-names" {
                continue;
            }
            let text = record.payload().to_string();
            let leaked: Vec<_> = names
                .iter()
                .filter(|name| text.contains(name.as_str()))
                .collect();
            assert!(leaked.is_empty(), "{key}/{seat}: {kind} carries {leaked:?}");
        }
    }
}

#[tokio::test]
async fn a_place_name_reaches_exactly_the_observers_its_tags_reach_over_a_hosted_day() {
    for key in WORLDS {
        let names = authored_names(key);
        let pack = world(key);
        let server = Server::start(&[
            "server",
            &pack,
            "--town",
            "--time-scale",
            "3600",
            "--solo",
            "--hold",
            "0",
        ])
        .await;
        let seats: Vec<String> = server.status().await["seats"]
            .as_array()
            .expect("seats")
            .iter()
            .map(|seat| seat.as_str().expect("a seat").to_owned())
            .collect();
        assert!(!seats.is_empty(), "{key}: seats");
        let mut checked = 0;
        for moment in 0..3 {
            if moment > 0 {
                // 12 wall seconds: 12 world hours apart.
                tokio::time::sleep(Duration::from_secs(12)).await;
            }
            for seat in &seats {
                let mut client = Client::connect(server.address).await;
                client.join(seat).await;
                let observation = client.observation().await;
                check(key, seat, &observation, &names);
                checked += 1;
            }
        }
        assert_eq!(checked, 3 * seats.len());
    }
}
