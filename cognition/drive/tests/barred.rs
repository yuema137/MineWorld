//! A way that is barred is none to choose (`DECISIONS.md` `ARC-432`, `MODULE_SPEC` §5.1): the next want, or the next place
//! that serves the same one, has its turn, for as long as the world says so.

mod support;

use mineworld_contracts::EntityId;
use serde_json::{Value, json};
use support::{BO, CAFE, STREET, Scene, did};

const TEA_ROOM: u64 = 71;

fn to_place(place: u64) -> Value {
    json!({ "place": { "place": typed(place, "place"), "local": null, "facing": null } })
}

fn typed(id: u64, entity_type: &str) -> Value {
    json!({ "entity": EntityId::from_raw(id), "entity_type": entity_type })
}

/// What movement tells of the ways that are barred: somebody unknown stands in each.
fn barred(ways: &[Value]) -> Value {
    let stood = json!({ "place": typed(STREET, "place"), "local": null, "facing": null });
    ways.iter()
        .map(|to| {
            json!({ "destination": to, "stood": stood,
                "by": [{ "person": { "person": typed(99, "person"), "stood": stood } }] })
        })
        .collect()
}

fn hungry() -> Scene {
    Scene::at(STREET)
        .urge("food", 3)
        .door(CAFE, &["cafe"])
        .door(TEA_ROOM, &["cafe"])
        .shop(CAFE, true, &[])
        .shop(TEA_ROOM, true, &[])
        .open_offer("walk-to", None)
}

#[test]
fn a_barred_place_is_left_out_and_the_other_has_its_turn() {
    let first = hungry().chosen().expect("goes somewhere");
    let went = first.1.expect("to a place");
    let other = if went == CAFE { TEA_ROOM } else { CAFE };
    let once = hungry().record("barred", 1, barred(&[to_place(went)]));
    assert_eq!(once.chosen(), did("walk-to", Some(other)));
    let both = hungry().record("barred", 1, barred(&[to_place(went), to_place(other)]));
    assert_eq!(both.chosen(), None, "stays");
}

/// A spot in a place that is barred says nothing about the place.
#[test]
fn a_barred_spot_leaves_its_place_open() {
    let went = hungry().chosen().expect("goes somewhere");
    let mut spot = to_place(went.1.expect("to a place"));
    spot["place"]["local"] = json!({ "x": 4_000, "y": 350, "z": 0 });
    let scene = hungry().record("barred", 1, barred(&[spot]));
    assert_eq!(scene.chosen(), Some(went));
}

#[test]
fn somebody_he_cannot_get_to_is_not_walked_up_to() {
    let lonely = || {
        Scene::at(STREET)
            .urge("company", 3)
            .across_the_room(BO)
            .open_offer("walk-to", None)
    };
    assert_eq!(lonely().chosen(), did("walk-to", Some(BO)));
    let to_bo = json!({ "person": typed(BO, "person") });
    let scene = lonely().record("barred", 1, barred(&[to_bo]));
    assert_eq!(scene.chosen(), None);
}
