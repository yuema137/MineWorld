//! Looking something up through the real binary (`pr-kb1-archive.md` §8, `ARC-410`), in a copy of the Ballot Room with
//! an archive in its hall.
//!
//! ```text
//! T-21   `rule` and a client on the wire, which is how an outside agent plays, are given the same facts; the
//!        scripted seat of `--cognition` is held to the same in `lockstep_run.rs`
//! T-22   the server is killed in the middle of a look-up: resumed, it ends at the instant and with the words it had
//! ```
//!
//! Its data, each folder by name (`scripts/ci_impact.py`, `data_users`): `worlds/ballot-room/configure`,
//! `worlds/ballot-room/people`, `worlds/ballot-room/places`.

mod headless;
mod records;
mod support;

use std::path::Path;

use headless::{mineworld, stderr, stdout};
use records::{ADA, Room, each_is_that_look_up, look_ups};
use serde_json::{Value, json};
use support::{Client, Server, run_command};

const HEADLESS: &str = "a resident on `rule`";

#[test]
fn a_resident_on_rule_reads_what_is_on_record() {
    let room = Room::new("look-up-rule");
    let (world, decisions, save) = (
        room.world(),
        room.decisions("decisions-rule.yaml"),
        room.path("save"),
    );
    let output = mineworld(&[
        "run",
        &world,
        "--headless",
        "--seed",
        "7",
        "--days",
        "1",
        "--save",
        &save,
        "--decisions",
        &decisions,
    ]);
    assert!(
        output.status.success(),
        "{}\n{}",
        stderr(&output),
        stdout(&output)
    );
    let hers = look_ups(Path::new(&save), ADA);
    assert!(
        !hers.is_empty(),
        "she looked nothing up: {}",
        stdout(&output)
    );
    each_is_that_look_up(&hers, HEADLESS);

    let (status, printed) = run_command(&["replay", &world, "--save", &save]);
    assert!(status.success(), "{printed}");
}

fn look_up(actor: impl serde::Serialize) -> Value {
    json!({
        "actor": actor,
        "action_type": "look-up",
        "target": null,
        "payload": { "action_type": "look-up", "payload": {
            "collection": "hall-papers", "heading": "house-rules",
        } },
        "actor_location": null,
    })
}

/// Waits until the reader is offered `look-up` again, which nobody is during their own.
async fn read_to_the_end(window: &mut Client) {
    window
        .observation_where("look-up is offered again", |observation| {
            observation
                .affordances()
                .iter()
                .any(|offer| offer.action_type().as_str() == "look-up" && offer.is_available())
        })
        .await;
}

#[tokio::test]
async fn a_client_reads_the_same_also_when_the_server_dies_meanwhile() {
    let room = Room::new("look-up-client");
    let (world, save) = (room.world(), room.path("save"));
    // Ten world seconds a second: the 66 of a look-up leave time to kill the server within them.
    let command = [
        "server",
        &world,
        "--save",
        &save,
        "--time-scale",
        "10",
        "--cadence",
        "1",
    ];

    let mut server = Server::start(&command).await;
    let mut window = Client::connect(server.address).await;
    let (ada, _) = window.join("ada").await;
    let (action, _) = window.submit_accepted(look_up(ada)).await;
    let during = window.observation_after(action).await;
    assert!(
        during
            .affordances()
            .iter()
            .all(|offer| offer.action_type().as_str() != "look-up" || !offer.is_available()),
        "she is reading already"
    );
    read_to_the_end(&mut window).await;
    window.submit_accepted(look_up(ada)).await;
    let died = server.kill();
    assert!(died.killed(), "{died:?}");
    drop(window);
    let before = look_ups(Path::new(&save), ADA);
    assert_eq!(before.len(), 2);
    assert_eq!(
        before[1].len(),
        1,
        "it was killed before the end: {before:?}"
    );

    let mut server = Server::start(&command).await;
    let mut window = Client::connect(server.address).await;
    window.join("ada").await;
    read_to_the_end(&mut window).await;
    let died = server.kill();
    assert!(died.killed(), "{died:?}");
    drop(window);

    let hers = look_ups(Path::new(&save), ADA);
    assert_eq!(hers.len(), 2);
    each_is_that_look_up(&hers, "a client on the wire");
    let (status, printed) = run_command(&["replay", &world, "--save", &save]);
    assert!(status.success(), "{printed}");
}
