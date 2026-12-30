//! The 2D reference client (`clients/2d`, step-13 S12 PR 13a), run for real against a real or a stub
//! server: AC-W1 … AC-W7 and AC-W10 of step-13 §14.2.
//!
//! Every test here starts Godot, so every test is `#[ignore]`d: `cargo test` reports them as ignored,
//! never as passed, on a machine without Godot (a test not run is not a pass). Run them with
//!
//! ```text
//! cargo test -p mineworld-cli --test client_2d -- --ignored --test-threads=1
//! ```
//!
//! Oracles are independent of the client: the save's fact log, another connection's observation,
//! `/status`, and what the stub knows it said. The client's own `[PASS]` lines are required as well,
//! but never alone.

mod godot2d;
mod headless;
mod support;

use std::time::Duration;

use godot2d::{Drive, MARKET_TOWN, StubScript, World, evidence, passed, places, stub, tagged};
use headless::Tables;
use mineworld_contracts::{ActionRequest, ActionResult, Causation, Event, EventEnvelope};
use mineworld_movement::WalkStarted;
use mineworld_persistence::format;
use mineworld_presence::{Arrived, PersonEnteredPlace};
use mineworld_server::{WirePayload, differing_fields};
use serde_json::Value;
use support::{Client, SaveDir, stride, talk};

/// `--agent alice`, the save, and nothing else: a hosted market-town as the operator runs it.
fn hosted(save: &SaveDir) -> Vec<String> {
    vec![
        "server".into(),
        MARKET_TOWN.into(),
        "--agent".into(),
        "alice".into(),
        "--save".into(),
        save.path().into(),
    ]
}

fn args(owned: &[String]) -> Vec<&str> {
    owned.iter().map(String::as_str).collect()
}

/// A save's facts, decoded.
fn facts(save: &SaveDir) -> Vec<EventEnvelope> {
    Tables::read(std::path::Path::new(save.path()))
        .facts
        .iter()
        .map(|(_, bytes)| format::decode(bytes, "fact").expect("a fact"))
        .collect()
}

/// AC-W1 and AC-W2: out of the apartments, along the street, into the café, every stride accepted,
/// the observer's place changing twice — confirmed by the save's own facts, not by the client.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_2d -- --ignored"]
async fn walks_from_the_apartments_into_the_cafe() {
    let save = SaveDir::new("2d-walk");
    let mut world = World::start(&args(&hosted(&save)), None).await;
    let (status, lines) = Drive::start(world.address, "carol", &["--drive=walk"])
        .finish()
        .await;
    assert!(status.success() && passed(&lines), "the drive passes");

    let results = tagged(&lines, "RESULT ");
    let accepted = results
        .iter()
        .filter(|r| r["result"].get("accepted").is_some())
        .count();
    assert!(
        accepted > 0 && accepted == results.len(),
        "every move accepted: {accepted} of {}",
        results.len()
    );
    let entered = &evidence(&lines, "entered")[0];
    assert!(
        entered["tags"]
            .as_array()
            .is_some_and(|tags| tags.iter().any(|t| t == "cafe")),
        "the doorway the drive chose from the disclosure led into the café: {entered}"
    );
    let visited = places(&lines);
    assert_eq!(visited.len(), 3, "apartments, street, café: {visited:?}");
    // R-PK-1: on the street, before going in, the café's doorway already reads its name — the one the
    // world's author gave it (ARC-363), read from the place's file, not from the client.
    let door = format!(
        "door to {}",
        support::names::place(std::path::Path::new(MARKET_TOWN), "cafe").default
    );
    let from_street = tagged(&lines, "SHOWN ")
        .into_iter()
        .filter(|shown| shown["place"] == visited[1].as_str())
        .collect::<Vec<_>>();
    assert!(
        from_street.iter().any(|shown| {
            shown["doorway_labels"].as_array().is_some_and(|labels| {
                labels.iter().any(|label| {
                    label["to"] == visited[2].as_str() && label["text"] == door.as_str()
                })
            })
        }),
        "from the street the café's doorway reads '{door}': {from_street:?}"
    );
    let observer = evidence(&lines, "welcome")[0]["observer"]
        .as_str()
        .expect("observer")
        .to_owned();
    world.kill();

    let facts = facts(&save);
    let mut entered = Vec::new();
    let (mut strides, mut requested) = (0, 0);
    // Since c163fec7 the drive walks by the server's route, one `walk-to` per leg, and since `ARC-391`
    // the world strides each walk itself (movement's stride clock): the client asks for nothing else. A
    // `walk-to` records the walk's start, so every accepted request is in the save as the facts its
    // result named, and the strides are arrivals the clock caused, never a request.
    let by_id: std::collections::BTreeMap<String, &EventEnvelope> =
        facts.iter().map(|f| (f.id().to_string(), f)).collect();
    let kinds: std::collections::BTreeMap<String, String> = tagged(&lines, "REQUEST ")
        .iter()
        .map(|r| {
            (
                r["token"].as_str().expect("token").to_owned(),
                r["request"]["action_type"]
                    .as_str()
                    .expect("type")
                    .to_owned(),
            )
        })
        .collect();
    let mut walks = 0;
    for result in &results {
        let ids: Vec<&str> = result["result"]["accepted"]["events"]
            .as_array()
            .expect("events")
            .iter()
            .map(|id| id.as_str().expect("an event id"))
            .collect();
        // Each fact a result names was caused by the request, or by another fact of the same
        // result (movement's `walk-ended` follows the walker's own arrival).
        let named: Vec<&EventEnvelope> = ids
            .iter()
            .map(|id| {
                let fact = by_id
                    .get(*id)
                    .unwrap_or_else(|| panic!("event {id} is in the save"));
                let caused = match fact.caused_by() {
                    Causation::Action(_) => true,
                    Causation::Event(by) => ids.contains(&by.to_string().as_str()),
                    _ => false,
                };
                assert!(caused, "event {id} was caused by the request: {result}");
                *fact
            })
            .collect();
        let has = |kind| named.iter().any(|f| *f.event_type() == kind);
        match kinds[result["token"].as_str().expect("token")].as_str() {
            "walk-to" => {
                walks += 1;
                assert!(
                    has(WalkStarted::EVENT_TYPE),
                    "a walk-to starts a walk: {result}"
                );
            }
            other => panic!("the walk drive asks only walk-to: {other}"),
        }
    }
    assert!(walks > 0, "{walks} walks");
    for fact in &facts {
        if *fact.event_type() == PersonEnteredPlace::EVENT_TYPE {
            let e: PersonEnteredPlace = serde_json::from_slice(
                fact.payload()
                    .payload_for::<PersonEnteredPlace>()
                    .expect("presence's fact"),
            )
            .expect("decodes");
            if e.person().entity_id().to_string() == observer {
                entered.push(e.place().entity_id().to_string());
            }
        } else if *fact.event_type() == Arrived::EVENT_TYPE {
            let a: Arrived = serde_json::from_slice(
                fact.payload()
                    .payload_for::<Arrived>()
                    .expect("presence's fact"),
            )
            .expect("decodes");
            // A genesis placement is not a move; a stride is the stride clock's, never a request's.
            if a.person().entity_id().to_string() == observer {
                match fact.caused_by() {
                    Causation::Process(_) => strides += 1,
                    Causation::Action(_) => requested += 1,
                    _ => {}
                }
            }
        }
    }
    assert_eq!(
        entered,
        visited[1..].to_vec(),
        "the save records the street, then the café"
    );
    assert!(strides > 0, "the world strode the walks: {strides} strides");
    assert_eq!(requested, 0, "no arrival of carol's was a request's");
}

/// F-9 and F-10, where `./mineworld-2d` starts: carol at home, played through the real input path.
/// Clicking past the room's far wall must not change the drawn floor; a click on the door, or walking
/// onto it with the keys, must take her out to the place the doorway leads to — confirmed by the
/// save's own `person-entered-place`, not by the client.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_2d -- --ignored"]
async fn leaves_home_by_its_door_and_the_room_stays_put() {
    for exit in ["click", "keys"] {
        let save = SaveDir::new(&format!("2d-home-{exit}"));
        let mut world = World::start(&args(&hosted(&save)), None).await;
        let (status, lines) = Drive::start(
            world.address,
            "carol",
            &["--drive=home", &format!("--exit={exit}")],
        )
        .finish()
        .await;
        assert!(
            status.success() && passed(&lines),
            "{exit}: the drive passes"
        );
        let observer = evidence(&lines, "welcome")[0]["observer"]
            .as_str()
            .expect("observer")
            .to_owned();
        let visited = places(&lines);
        world.kill();
        let mut entered = Vec::new();
        for fact in &facts(&save) {
            if *fact.event_type() == PersonEnteredPlace::EVENT_TYPE {
                let e: PersonEnteredPlace = serde_json::from_slice(
                    fact.payload()
                        .payload_for::<PersonEnteredPlace>()
                        .expect("presence's fact"),
                )
                .expect("decodes");
                if e.person().entity_id().to_string() == observer {
                    entered.push(e.place().entity_id().to_string());
                }
            }
        }
        assert_eq!(visited.len(), 2, "{exit}: home, then out: {visited:?}");
        assert_eq!(
            entered,
            visited[1..].to_vec(),
            "{exit}: the save records the one crossing"
        );
    }
}

/// AC-W10: the same walk asks the world for exactly the same things whatever draws it; and a click
/// asks for the point clicked, in both projections.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_2d -- --ignored"]
async fn the_requests_do_not_depend_on_the_presentation() {
    let mut transcripts: Vec<(String, Vec<ActionRequest<WirePayload>>)> = Vec::new();
    for presentation in [
        "--variant=town",
        "--variant=full",
        "--variant=people",
        "--variant=procedural",
        "--presentation=none",
    ] {
        let save = SaveDir::new(&format!("2d-i5-{}", presentation.replace(['-', '='], "")));
        let world = World::start(&args(&hosted(&save)), None).await;
        let (status, lines) = Drive::start(world.address, "carol", &["--drive=walk", presentation])
            .finish()
            .await;
        assert!(
            status.success() && passed(&lines),
            "{presentation}: the drive passes"
        );
        let requests = tagged(&lines, "REQUEST ")
            .into_iter()
            .map(|r| serde_json::from_value(r["request"].clone()).expect("a legal ActionRequest"))
            .collect();
        transcripts.push((presentation.to_owned(), requests));
    }
    let (reference_name, reference) = &transcripts[0];
    for (name, requests) in &transcripts[1..] {
        assert_eq!(
            requests.len(),
            reference.len(),
            "{name} sent as many requests as {reference_name}"
        );
        for (i, (a, b)) in reference.iter().zip(requests).enumerate() {
            assert!(
                differing_fields(a, b).is_empty(),
                "{name} request {i} differs: {:?}",
                differing_fields(a, b)
            );
        }
    }
    for presentation in ["--variant=town", "--presentation=none"] {
        let save = SaveDir::new("2d-click");
        let world = World::start(&args(&hosted(&save)), None).await;
        let (status, lines) =
            Drive::start(world.address, "carol", &["--drive=click", presentation])
                .finish()
                .await;
        assert!(
            status.success() && passed(&lines),
            "{presentation}: a click asks for the clicked point"
        );
    }
}

/// AC-W3, `AC-3` end to end: the client is killed mid-walk; the world goes on and carol is moved by
/// somebody else; the relaunched client is told the same world, a later revision, and draws carol
/// where the world now has her.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_2d -- --ignored"]
async fn killed_mid_walk_and_relaunched() {
    let save = SaveDir::new("2d-relaunch");
    // `--hold 0`: since S11-B a dropped connection's seat is held for its resume (30 s by default),
    // and this test's "somebody else" must be able to take carol the moment the client dies — as
    // before S11-B, which is what AC-W3 states (step-13 §15.12 E-13).
    let mut arguments = hosted(&save);
    arguments.extend(["--hold".to_owned(), "0".to_owned()]);
    let world = World::start(&args(&arguments), None).await;
    let mut drive = Drive::start(world.address, "carol", &["--drive=walk"]);
    drive
        .until("an accepted stride on the street", |lines| {
            let street_at = lines
                .iter()
                .position(|l| l.starts_with("PLACE ") && l.contains("street"));
            street_at.is_some_and(|at| {
                lines[at..]
                    .iter()
                    .any(|l| l.starts_with("RESULT ") && l.contains("accepted"))
            })
        })
        .await;
    let instance = evidence(&drive.lines(), "welcome")[0]["instance"].clone();
    let killed = drive.kill();
    assert!(!killed.success(), "the client died, not exited");
    let before = world.status().await;

    // The world goes on: the wanderer walks up to Alice and speaks; her agent answers.
    let mut wanderer = Client::connect(world.address).await;
    let (me, _) = wanderer.join("wanderer").await;
    let seen = wanderer.observation().await;
    let alice = support::tagged(&seen, "barista").expect("alice is in the café");
    let place = seen.self_location().expect("placed").place().entity_id();
    let to = seen
        .entity(alice)
        .and_then(|e| e.location())
        .and_then(|l| l.local())
        .expect("alice's position");
    // Since the café has bodies (step-11 §19) the table between the wanderer and Alice and the counter
    // in front of her are solids: the wanderer walks to the counter's customer side next to her
    // (`ac15_one_alice.rs` ALSO_NEXT_TO_ALICE, 1.3 m east of her and in front of the counter), the
    // world routing the walk round the table (`walk-to`, ARC-75) and the wanderer pacing it.
    let next_to_alice = (to.x().value() + 1_300, 6_200);
    wanderer.walk_there(me, place, Some(next_to_alice)).await;
    wanderer
        .talk_accepted(talk(me, alice, "Busy morning?"), alice)
        .await;

    // And somebody moves carol: a connection to her seat, one stride, then gone. Her walk went on
    // without the client (the world walks it, `ARC-391`) until this `move` ends it; where she then is
    // is the world's to say (bodies may stop a stride short), so it is read back from the world.
    let mut other = Client::connect(world.address).await;
    let (carol, _) = other.join("carol").await;
    let her = other.observation().await;
    let at = her.self_location().expect("placed");
    let local = at.local().expect("a position");
    let (_, result) = other
        .submit(stride(
            carol,
            at.place().entity_id(),
            local.x().value() + 700,
            local.y().value() - 900,
        ))
        .await;
    assert!(
        matches!(result, ActionResult::Accepted { .. }),
        "the stride is accepted: {result:?}"
    );
    let placed = other
        .observation_where("carol where the move left her, her walk ended", |seen| {
            seen.entity(carol).is_some_and(|me| {
                !me.components()
                    .iter()
                    .any(|record| record.component_type().as_str() == "walking")
            }) && seen.self_location().and_then(|at| at.local()) != Some(local)
        })
        .await;
    let moved_to = placed
        .self_location()
        .and_then(|at| at.local())
        .map(|local| (local.x().value(), local.y().value()))
        .expect("placed");
    other.disconnect().await;
    wanderer.disconnect().await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    let after = world.status().await;
    assert!(
        after["revision"].as_u64() > before["revision"].as_u64(),
        "the revision advanced while the client was dead"
    );
    assert!(
        after["at"].as_i64() >= before["at"].as_i64(),
        "the clock did not go back"
    );

    let (status, lines) = Drive::start(world.address, "carol", &["--drive=seated"])
        .finish()
        .await;
    assert!(
        status.success() && passed(&lines),
        "the relaunched client passes its own checks"
    );
    let welcome = &evidence(&lines, "welcome")[0];
    assert_eq!(welcome["instance"], instance, "the same world");
    assert!(
        welcome["revision"].as_f64() >= after["revision"].as_f64(),
        "told a revision no earlier than the world's after the kill: {welcome} vs {after}"
    );
    // Placed from its first observation: a client that started from anything it remembered would
    // have to be corrected by the reconciliation rule, and that correction is visible.
    assert!(
        evidence(&lines, "reconciled").is_empty(),
        "drawn where the world said from the first frame"
    );
    let me_now = &evidence(&lines, "self")[0];
    assert_eq!(
        me_now["drawn_local"]["x"].as_i64(),
        Some(i64::from(moved_to.0)),
        "drawn where the world put carol"
    );
    assert_eq!(
        me_now["drawn_local"]["y"].as_i64(),
        Some(i64::from(moved_to.1)),
        "drawn where the world put carol"
    );
}

/// AC-W4: the server dies under a walking client and comes back on the same save and port — the
/// client re-joins on its own, is told the same world, keeps what it learned, and replays nothing;
/// then a different world on that port, and the client forgets the old layout.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_2d -- --ignored"]
async fn reconnects_to_a_restarted_world_and_to_a_replaced_one() {
    let save = SaveDir::new("2d-reconnect");
    let mut world = World::start(&args(&hosted(&save)), None).await;
    let drive = Drive::start(
        world.address,
        "carol",
        &["--drive=street", "--strides=20", "--hold=40"],
    );
    let mut known_before = 0;
    drive
        .until("the walk along the street accepted", |lines| {
            // Three `walk-to`s: out of the door, onto the street, along it (`ARC-391`: the world walks
            // each); the server is killed while the world walks the third.
            tagged(lines, "EVIDENCE ")
                .iter()
                .any(|e| e.get("self").is_some())
                && tagged(lines, "RESULT ")
                    .iter()
                    .filter(|answer| answer["result"].get("accepted").is_some())
                    .count()
                    >= 3
        })
        .await;
    if let Some(selfie) = evidence(&drive.lines(), "self").first() {
        known_before = selfie["passages"].as_u64().unwrap_or(0);
    }
    // Counted before the kill, not after it: the client sees the connection close while the kill is
    // still being reaped, and on Windows its `STATE reconnecting` line was already read by then (nightly
    // 39012891928), so a count taken after the kill skipped the very line this test looks for.
    let killed_at = drive.lines().len();
    world.kill();
    tokio::time::sleep(Duration::from_secs(2)).await;
    world.restart().await;
    let (status, lines) = drive.finish().await;
    assert!(
        status.success() && passed(&lines),
        "the drive passes after reconnecting"
    );
    let after_kill = &lines[killed_at..];
    let rejoined = after_kill
        .iter()
        .position(|l| l.starts_with("STATE seated"))
        .expect("seated again");
    let dropped = after_kill
        .iter()
        .position(|l| l.starts_with("STATE reconnecting"))
        .expect("it saw the drop");
    // The walk in progress was abandoned and nothing is replayed: this scenario asks for nothing
    // after the client saw the drop, so any request there is a replay. A stride the walker sent
    // between the kill and the client noticing it went out before the drop, and is not one; a send
    // that failed on the dead socket is the drop itself and never printed as a REQUEST
    // (`world_client.gd` `submit`, nightly 39594613270).
    assert!(rejoined > dropped, "the drop came before the new seat");
    assert!(
        !after_kill[dropped..]
            .iter()
            .any(|l| l.starts_with("REQUEST ")),
        "nothing was submitted after the drop: {:?}",
        &after_kill[dropped..]
    );
    let welcomes = evidence(&lines, "welcome");
    assert_eq!(welcomes.len(), 2, "welcomed twice");
    assert_eq!(
        welcomes[0]["instance"], welcomes[1]["instance"],
        "the same world"
    );
    let last = evidence(&lines, "self")
        .last()
        .cloned()
        .expect("a final report");
    assert!(
        known_before >= 6,
        "the street's doorways were learned: {known_before}"
    );
    assert_eq!(
        last["passages"].as_u64(),
        Some(known_before),
        "the layout was kept"
    );

    // A different world on the same address: a fresh save.
    let fresh = SaveDir::new("2d-reconnect-other");
    let address = world.address;
    world.kill();
    let drive = Drive::start(address, "carol", &["--drive=idle", "--hold=4"]);
    let _other = World::start(&args(&hosted(&fresh)), Some(address)).await;
    drive
        .until("seated", |lines| {
            lines.iter().any(|l| l.starts_with("STATE seated"))
        })
        .await;
    let (status, lines) = drive.finish().await;
    assert!(status.success(), "the idle run ends cleanly");
    let last = evidence(&lines, "self").last().cloned().expect("a report");
    assert_eq!(
        last["passages"].as_u64(),
        Some(1),
        "a fresh world: carol is home, one doorway known"
    );
}

/// AC-W5: a walk the world refuses ends the walk, and the body is drawn where the world says.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_2d -- --ignored"]
async fn a_refused_walk_ends_the_walk() {
    let (address, log) = stub(StubScript {
        reject: Some(1),
        ..StubScript::default()
    })
    .await;
    let (status, lines) = Drive::start(address, "carol", &["--drive=strides", "--strides=6"])
        .finish()
        .await;
    assert!(status.success(), "the run ends cleanly");
    let log = log.lock().expect("log");
    assert_eq!(
        log.submitted.len(),
        1,
        "nothing asked after the refused walk"
    );
    assert!(log.strides.is_empty(), "a refused walk is not walked");
    drawn_where_the_world_says(&lines, log.position);
    let reconciled = evidence(&lines, "reconciled");
    assert!(
        reconciled.iter().any(|r| r["frames"].as_u64() <= Some(1)),
        "followed within one frame: {reconciled:?}"
    );
}

/// The action types and the destinations (x, millimetres) of what the client asked for.
fn asked(log: &godot2d::StubLog) -> Vec<(String, Option<i64>)> {
    log.submitted
        .iter()
        .map(|(_, request)| {
            let kind = request["action_type"].as_str().expect("an action type");
            let x = &request["payload"]["payload"]["to"]["place"]["local"]["x"];
            (kind.to_owned(), x.as_i64())
        })
        .collect()
}

/// #1201: `unavailable` is a plain word on the wire, not an object. A request answered with it, or with anything this
/// client does not know, is over like any refused one: the next click and the next key are asked for, and the player is
/// told each time.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_2d -- --ignored"]
async fn an_answer_that_is_no_object_ends_the_request() {
    use serde_json::json;
    let (address, log) = stub(StubScript {
        answer: Some(|n| {
            let result = match n {
                2 => json!("postponed"),
                3 => json!(7),
                4 => Value::Null,
                5 => json!({}),
                _ => json!("unavailable"),
            };
            Some(json!({ "t": "result", "action_id": n.to_string(), "result": result }))
        }),
        ..StubScript::default()
    })
    .await;
    let (status, lines) = Drive::start(address, "carol", &["--drive=plain-answers"])
        .finish()
        .await;
    assert!(status.success(), "the run ends cleanly");
    let asked = asked(&log.lock().expect("log"));
    let kinds: Vec<&str> = asked.iter().map(|(kind, _)| kind.as_str()).collect();
    let mut expected = vec!["walk-to"; 5];
    expected.push("move");
    assert_eq!(kinds.get(..6), Some(&expected[..]), "{asked:?}");
    let told: Vec<&String> = lines
        .iter()
        .filter(|line| line.starts_with("TOAST "))
        .collect();
    assert!(told.len() >= 6, "the player is told of each: {told:?}");
    for (said, why) in told.iter().zip([
        "not possible",
        "postponed",
        "unknown",
        "unknown",
        "unknown",
        "not possible",
    ]) {
        assert!(said.contains(why), "{why}: {said}");
    }
}

/// #1202: a walk refused by the request budget is held and asked for again, unless the player has opened a menu or the
/// settings, or sat down, since.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_2d -- --ignored"]
async fn a_held_walk_is_dropped_by_a_menu_and_by_sitting_down() {
    let (address, log) = stub(StubScript {
        // The first walk of each case. The fourth request is the sitting down, and the sixth the last walk asked for again.
        answer: Some(|n| {
            [1, 2, 3, 5].contains(&n).then(|| {
                serde_json::json!({ "t": "refused", "code": "rate_limited", "detail": "", "retry_after_ms": 300 })
            })
        }),
        ..StubScript::default()
    })
    .await;
    let (status, _lines) = Drive::start(address, "carol", &["--drive=held-walks"])
        .finish()
        .await;
    assert!(status.success(), "the run ends cleanly");
    let walk = |x| ("walk-to".to_owned(), Some(x));
    assert_eq!(
        asked(&log.lock().expect("log")),
        [
            walk(4000),
            walk(5000),
            walk(6000),
            ("take-seat".to_owned(), None),
            walk(7000),
            walk(7000)
        ],
        "a menu, the settings and sitting down each drop the held walk; nothing else does"
    );
}

/// AC-W5 since `ARC-391`: a walk the world ends on the way (`stalled`) is over here too — the client
/// asks for nothing more, and the body is drawn where the world left it.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_2d -- --ignored"]
async fn a_walk_the_world_ends_is_over_here() {
    let (address, log) = stub(StubScript {
        stall_after: Some(2),
        ..StubScript::default()
    })
    .await;
    let (status, lines) = Drive::start(address, "carol", &["--drive=strides", "--strides=6"])
        .finish()
        .await;
    assert!(status.success(), "the run ends cleanly");
    let log = log.lock().expect("log");
    assert_eq!(
        log.submitted.len(),
        1,
        "one walk-to, nothing after the world ended it"
    );
    assert_eq!(
        log.strides.len(),
        2,
        "the world strode twice, then stopped the walk"
    );
    assert_eq!(log.position, (5_680, 2_000), "two strides of 1.34 m east");
    drawn_where_the_world_says(&lines, log.position);
}

/// The client's last report draws its own body at `position` (millimetres).
fn drawn_where_the_world_says(lines: &[String], position: (i64, i64)) {
    let selfie = evidence(lines, "self").last().cloned().expect("a report");
    assert_eq!(
        selfie["drawn_local"]["x"].as_i64(),
        Some(position.0),
        "drawn where the world says: {selfie}"
    );
    assert_eq!(
        selfie["drawn_local"]["y"].as_i64(),
        Some(position.1),
        "drawn where the world says: {selfie}"
    );
}

/// AC-W6: an observation that moves the player is followed at once, and never answered by a move.
/// The walk under way goes on as the world's own (`ARC-391`): the client asks for nothing at all.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_2d -- --ignored"]
async fn a_teleport_is_followed_not_argued_with() {
    let (address, log) = stub(StubScript {
        teleport_after: Some(2),
        ..StubScript::default()
    })
    .await;
    let (status, lines) = Drive::start(address, "carol", &["--drive=strides", "--strides=2"])
        .finish()
        .await;
    assert!(status.success() && passed(&lines), "the run passes");
    let log = log.lock().expect("log");
    let (at, to) = log.teleported.expect("the stub teleported the player");
    assert!(
        log.submitted.iter().all(|(when, _)| *when < at),
        "no request answered the teleport: {:?}",
        log.submitted
    );
    let reconciled = evidence(&lines, "reconciled");
    let followed = reconciled
        .iter()
        .find(|r| r["local"]["y"].as_i64() == Some(to.1))
        .expect("followed the teleport");
    assert!(
        followed["frames"].as_u64() <= Some(1),
        "within one frame: {followed}"
    );
}

/// A stub run of `--drive=strides --strides=3` from the stub's (3 000, 2 000): a walk 5.7 m east, to
/// (8 700, 2 000). Returns every request the stub received, the strides it walked (each with when,
/// relative to the first request), and the client's lines.
async fn three_strides(
    script: StubScript,
) -> (Vec<Value>, Vec<(Duration, (i64, i64))>, Vec<String>) {
    let (address, log) = stub(script).await;
    let (status, lines) = Drive::start(address, "carol", &["--drive=strides", "--strides=3"])
        .finish()
        .await;
    assert!(
        status.success() && passed(&lines),
        "the run passes: {lines:?}"
    );
    let log = log.lock().expect("log");
    let first = log
        .submitted
        .first()
        .map(|(when, _)| *when)
        .expect("a request");
    let requests = log.submitted.iter().map(|(_, r)| r.clone()).collect();
    let strides = log
        .strides
        .iter()
        .map(|(when, at)| (when.duration_since(first), *at))
        .collect();
    (requests, strides, lines)
}

/// `ADOPTION.md` §4.2, step-11 SD-N12, `ARC-391`: going somewhere is one `walk-to` naming the
/// destination, and nothing else — the world walks it. The client splits nothing, names no point but
/// the destination, and follows the walk to its end.
fn one_walk_to(requests: &[Value], destination: (i64, i64), lines: &[String]) {
    let types: Vec<&str> = requests
        .iter()
        .map(|r| r["action_type"].as_str().unwrap_or(""))
        .collect();
    assert_eq!(
        types,
        ["walk-to"],
        "one walk-to and nothing else: {requests:?}"
    );
    let to = &requests[0]["payload"]["payload"]["to"]["place"]["local"];
    let asked = (to["x"].as_i64().expect("x"), to["y"].as_i64().expect("y"));
    assert!(
        (asked.0 - destination.0).abs() <= 1 && (asked.1 - destination.1).abs() <= 1,
        "the walk asks for {asked:?}, the destination is {destination:?}"
    );
    drawn_where_the_world_says(lines, destination);
}

/// An unobstructed walk: 5.7 m at 1.34 m per world second is five strides of the world's, the body
/// ends at the destination, and the client asked for none of them.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_2d -- --ignored"]
async fn a_walk_is_one_walk_to_the_world_strides() {
    let (requests, strides, lines) = three_strides(StubScript::default()).await;
    one_walk_to(&requests, (8_700, 2_000), &lines);
    assert_eq!(strides.len(), 5, "five strides: {strides:?}");
    assert_eq!(strides.last().map(|s| s.1), Some((8_700, 2_000)), "arrived");
}

/// The world stops the first stride halfway (a body in the way): the client asks nothing of its own
/// about it. The walk is the world's, and the client follows it until the world says it is over.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_2d -- --ignored"]
async fn a_stride_stopped_short_is_the_worlds_to_go_on_from() {
    let (requests, strides, lines) = three_strides(StubScript {
        resolve: Some((1, godot2d::Resolve::Along(0.5))),
        ..StubScript::default()
    })
    .await;
    assert_eq!(
        strides[0].1,
        (3_670, 2_000),
        "the stub stopped the stride halfway"
    );
    one_walk_to(&requests, (8_700, 2_000), &lines);
    assert_eq!(strides.len(), 5, "the walk went on: {strides:?}");
}

/// AC-W7: walking the world offers as unavailable is still asked for when the player chooses it —
/// the answer is the world's to give.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_2d -- --ignored"]
async fn an_unavailable_walk_is_still_asked_for() {
    let (address, log) = stub(StubScript {
        move_unavailable: true,
        ..StubScript::default()
    })
    .await;
    let (status, _lines) = Drive::start(address, "carol", &["--drive=strides", "--strides=1"])
        .finish()
        .await;
    assert!(status.success(), "the run ends cleanly");
    let log = log.lock().expect("log");
    assert!(!log.submitted.is_empty(), "the walk was submitted");
    let request: &Value = &log.submitted[0].1;
    assert_eq!(request["action_type"], "walk-to");
}

/// `pr-research-parity.md` §4.6, D-RP-7 (M-a6): the client draws a walk at the speed the world walks
/// it × the time scale — 1.34 m/s at scale 1, 16.08 m/s at 12 — within 5 %. Each step is divided by the
/// engine's time for the frame that drew it, and the engine's time is held against the wall clock over the
/// whole walk (`_drawn_walk` in the client's `drive.gd`). No single step may be longer than the speed allows
/// in 1/30 s, whatever its frame took. For the speed, a frame over 1/30 s is left out; when those are more
/// than the frames measured, or most of the walk went by in frames over 0.1 s, the test is INCONCLUSIVE and
/// fails, because the rest would not speak for the walk. A client that drew every walk at one constant speed
/// fails at one scale or the other.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_2d -- --ignored"]
async fn a_walk_is_drawn_at_the_worlds_speed_times_the_scale() {
    for scale in [1_u32, 12] {
        let (address, log) = stub(StubScript {
            time_scale: scale,
            ..StubScript::default()
        })
        .await;
        let (status, lines) = Drive::start(address, "carol", &["--drive=strides", "--strides=10"])
            .finish()
            .await;
        assert!(
            status.success() && passed(&lines),
            "{scale}x: the run passes"
        );
        let drawn = &evidence(&lines, "drawn_walk")[0];
        println!("MEASURED {scale}x: {drawn}");
        assert_eq!(drawn["time_scale"], scale, "{scale}x: told the scale");
        let world = drawn["world_speed_m_s"].as_f64().expect("a speed");
        assert!(
            (world - godot2d::STUB_SPEED_MM_S as f64 / 1000.0).abs() < 1e-9,
            "{scale}x: read the disclosed speed: {drawn}"
        );
        let want = world * f64::from(scale);
        let longest = drawn["longest_m"].as_f64().expect("longest_m");
        assert!(
            longest <= want / 30.0 * 1.01,
            "{scale}x: one step was {longest:.3} m long; {want:.3} m/s allows {:.3} m in 1/30 s: {drawn}",
            want / 30.0
        );
        assert!(
            drawn["stalls"].as_u64().expect("stalls") <= drawn["frames"].as_u64().expect("frames"),
            "INCONCLUSIVE: {scale}x: this machine was too slow to measure the walk: most frames took over 1/30 s: {drawn}"
        );
        assert!(
            drawn["gap_s"].as_f64().expect("gap_s") <= drawn["wall_s"].as_f64().expect("wall_s"),
            "INCONCLUSIVE: {scale}x: this machine was too slow to measure the walk: most of it went by in frames over 0.1 s: {drawn}"
        );
        let speed = drawn["speed_m_s"].as_f64().expect("a speed");
        assert!(
            drawn["frames"].as_u64() >= Some(10) && (speed - want).abs() <= 0.05 * want,
            "{scale}x: drawn at {speed:.3} m/s, the world's {want:.3} m/s ± 5 %: {drawn}"
        );
        let strides = log.lock().expect("log").strides.len();
        assert_eq!(strides, 15, "{scale}x: 19 m at 1.34 m a stride");
    }
}
