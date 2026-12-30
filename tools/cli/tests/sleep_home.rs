//! One sleeps at home or as an invited guest, through the real binary (`pr-lt-s-sleep-home.md` §1.2, S3;
//! `docs/DECISIONS.md` `ARC-416`), in `tests/worlds/sleep-home`: Ann lives in ash-flat, Ben in birch-flat,
//! Cy nowhere, and all three are at Ann's when the world begins, at 21:00.
//!
//! ```text
//! server     Ben asks to sleep at Ann's: refused, in his offers and at dispatch; Ann asks him to stay, he
//!            is told and she is, Cy is not; he sleeps; Cy is refused until she asks him too
//! SIGKILL    the server again: Ben still asleep with the same alarm, Cy still asked to stay
//! undisturbed a copy of that save goes to the next evening in one run; another is first opened by a server and
//!            killed again while Ben sleeps: the same facts, byte for byte, and Ben's alarm wakes him in both
//! next day   `run` takes the same save to 21:00 the day after: Cy, back at Ann's, is refused again; the save
//!            replays
//! old save   one from before `own_home_only` (`fixtures/pre-own-home/`, its SOURCE.md) is refused by name and
//!            left as it was
//! run        five days with every seat `rule`, and with every seat `motivated`: nobody asks anybody to
//!            stay, though at several of their consults somebody stood awake at home with a guest, which is
//!            when it is offered; every sleep somebody chose is at their own home; two runs are the same byte for byte
//! ```

mod headless;
mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use headless::{Tables, fresh, mineworld, stderr};
use mineworld_contracts::{
    ActionResult, EntityId, EventEnvelope, Rejection, RejectionCode, WorldTime,
};
use mineworld_persistence::format;
use mineworld_server::WireObservation;
use serde_json::{Value, json};
use support::{Client, SaveDir, Server, run_command};

const WORLD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds/sleep-home");
/// The world begins at 21:00 on day 0.
const GENESIS: i64 = 21 * 3_600;
/// Every seat decided by `motivated`; the list names no world.
const ALL_MOTIVATED: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../cognition/motivated/examples/social-cafe-all-motivated.yaml"
);

/// The entity of every person and place, by key.
fn ids() -> BTreeMap<String, EntityId> {
    let loaded = mineworld_worldpack::WorldPack::read(WORLD)
        .expect("the world reads")
        .load(WorldTime::EPOCH)
        .expect("it loads");
    loaded
        .ids()
        .iter()
        .map(|(key, id)| (key.as_str().to_owned(), *id))
        .collect()
}

fn request(actor: EntityId, target: Option<EntityId>, action: &str, payload: Value) -> Value {
    json!({
        "actor": actor,
        "action_type": action,
        "target": target,
        "payload": { "action_type": action, "payload": payload },
        "actor_location": null,
    })
}

fn sleep(actor: EntityId) -> Value {
    request(actor, None, "sleep", json!({ "for": 480 }))
}

/// Why `sleep` is refused in what this person is offered; [`None`] when it is available.
fn sleep_refusal(observation: &WireObservation) -> Option<Rejection> {
    observation
        .affordances()
        .iter()
        .find(|offer| offer.action_type().as_str() == "sleep")
        .expect("sleep is offered")
        .unavailable_reason()
        .cloned()
}

/// Whom this person is offered to ask to stay.
fn may_ask(observation: &WireObservation) -> Vec<EntityId> {
    let mut guests: Vec<EntityId> = observation
        .affordances()
        .iter()
        .filter(|offer| offer.action_type().as_str() == "invite-to-stay" && offer.is_available())
        .filter_map(|offer| offer.target())
        .collect();
    guests.sort_unstable();
    guests
}

/// A record about `subject` in this observation.
fn record(observation: &WireObservation, subject: EntityId, kind: &str) -> Option<Value> {
    observation
        .entity(subject)?
        .components()
        .iter()
        .find(|record| record.component_type().as_str() == kind)
        .map(|record| record.payload().clone())
}

async fn refused_a_bed(client: &mut Client, who: EntityId) {
    let not_my_home = Rejection::System {
        code: RejectionCode::from_static("not-my-home"),
        detail: None,
    };
    assert_eq!(
        sleep_refusal(&client.observation().await),
        Some(not_my_home.clone())
    );
    let (_, result) = client.submit(sleep(who)).await;
    assert_eq!(result, ActionResult::Rejected(not_my_home));
}

/// How many `invited-to-stay` a person perceived, over a whole save.
fn told(save: &str, person: &str) -> usize {
    let (status, printed) = run_command(&[
        "perceived",
        WORLD,
        "--save",
        save,
        "--person",
        person,
        "--json",
    ]);
    assert!(status.success(), "{printed}");
    let kinds: Vec<Value> = printed
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    assert!(!kinds.is_empty(), "{person} perceived something");
    kinds
        .iter()
        .filter(|fact| fact["event_type"] == "invited-to-stay")
        .count()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stranger_is_refused_a_guest_is_not_and_a_kill_changes_neither() {
    let ids = ids();
    let (ann, ben, cy) = (ids["ann"], ids["ben"], ids["cy"]);
    let save = SaveDir::new("sleep-home-server");
    let command = ["server", WORLD, "--save", save.path()];

    let mut server = Server::start(&command).await;
    let mut anns = Client::connect(server.address).await;
    let mut bens = Client::connect(server.address).await;
    let mut cys = Client::connect(server.address).await;
    for (client, seat, id) in [
        (&mut anns, "ann", ann),
        (&mut bens, "ben", ben),
        (&mut cys, "cy", cy),
    ] {
        assert_eq!(client.join(seat).await.0, id);
    }
    refused_a_bed(&mut bens, ben).await;
    let mut guests = vec![ben, cy];
    guests.sort_unstable();
    assert_eq!(may_ask(&anns.observation().await), guests);
    assert!(may_ask(&bens.observation().await).is_empty());

    anns.submit_accepted(request(ann, Some(ben), "invite-to-stay", json!({})))
        .await;
    assert_eq!(sleep_refusal(&bens.observation().await), None);
    bens.submit_accepted(sleep(ben)).await;
    refused_a_bed(&mut cys, cy).await;
    anns.submit_accepted(request(ann, Some(cy), "invite-to-stay", json!({})))
        .await;
    let asleep = record(&bens.observation().await, ben, "asleep").expect("Ben is asleep");
    let stays = record(&cys.observation().await, cy, "stay-invitations").expect("Cy is asked");
    assert_eq!(stays["stays"].as_array().map(Vec::len), Some(1), "{stays}");
    let sent = record(&anns.observation().await, ann, "sent-stays").expect("Ann asked two");
    assert_eq!(sent["sent"].as_array().map(Vec::len), Some(2), "{sent}");
    let died = server.kill();
    assert!(died.killed(), "the server died of SIGKILL: {died:?}");
    drop((anns, bens, cys));
    a_kill_mid_sleep_changes_no_fact(save.path(), ben).await;

    let mut server = Server::start(&command).await;
    let mut anns = Client::connect(server.address).await;
    let mut bens = Client::connect(server.address).await;
    let mut cys = Client::connect(server.address).await;
    anns.join("ann").await;
    bens.join("ben").await;
    cys.join("cy").await;
    assert_eq!(
        record(&bens.observation().await, ben, "asleep"),
        Some(asleep),
        "the same sleep, the same alarm"
    );
    let still = cys.observation().await;
    assert_eq!(record(&still, cy, "stay-invitations"), Some(stays));
    assert_eq!(sleep_refusal(&still), None, "still asked to stay");
    assert_eq!(
        record(&anns.observation().await, ann, "sent-stays"),
        Some(sent),
        "and Ann still sees whom she asked"
    );
    let _ = server.kill();
    drop((anns, bens, cys));

    // The next evening, twenty-four hours after genesis: the morning has ended both invitations.
    run_to(1, Path::new(save.path()), &[]);
    let mut server = Server::start(&command).await;
    let mut cys = Client::connect(server.address).await;
    cys.join("cy").await;
    // He spent his day where he liked; into Ann's.
    let here = |observation: &WireObservation| {
        observation
            .self_location()
            .map(|location| location.place().entity_id())
    };
    if here(&cys.observation().await) != Some(ids["ash-flat"]) {
        cys.walk_there(cy, ids["ash-flat"], None).await;
    }
    let evening = cys.observation().await;
    assert_eq!(here(&evening), Some(ids["ash-flat"]));
    assert_eq!(record(&evening, cy, "stay-invitations"), None);
    refused_a_bed(&mut cys, cy).await;
    let _ = server.kill();
    drop(cys);

    assert_eq!(
        ["ann", "ben", "cy"].map(|who| told(save.path(), who)),
        [2, 1, 1]
    );
    let (status, printed) = run_command(&["replay", WORLD, "--save", save.path()]);
    assert!(status.success(), "the save replays: {printed}");
}

/// `save`, in which `sleeper` is asleep, to the next evening twice: in one run, and after another server was
/// killed on it mid-sleep.
async fn a_kill_mid_sleep_changes_no_fact(save: &str, sleeper: EntityId) {
    let copies = fresh("sleep-home-kill");
    let [undisturbed, killed] = ["undisturbed", "killed"].map(|name| {
        let copy = copies.join(name);
        std::fs::create_dir_all(&copy).expect("writable");
        for file in std::fs::read_dir(save).expect("the save") {
            let file = file.expect("an entry");
            std::fs::copy(file.path(), copy.join(file.file_name())).expect("copied");
        }
        copy
    });
    let mut server = Server::start(&[
        "server",
        WORLD,
        "--save",
        killed.to_str().expect("a printable path"),
    ])
    .await;
    assert!(server.kill().killed(), "the second server died of SIGKILL");
    let stopped = Tables::read(&killed);
    let about = |tables: &Tables, kind: &str| -> Vec<EventEnvelope> {
        facts(tables)
            .into_iter()
            .filter(|fact| fact.event_type().as_str() == kind)
            .filter(|fact| {
                fact.participants().contains(&sleeper) || fact.subjects().contains(&sleeper)
            })
            .collect()
    };
    let alarm = payload(&about(&stopped, "alarm-set")[0])["alarm"]
        .as_i64()
        .expect("an instant");
    assert!(stopped.head_instant() < alarm, "killed while he slept");
    assert!(about(&stopped, "woke").is_empty(), "killed while he slept");

    run_to(1, &undisturbed, &[]);
    run_to(1, &killed, &[]);
    let (undisturbed, killed) = (Tables::read(&undisturbed), Tables::read(&killed));
    assert_eq!(killed.facts, undisturbed.facts, "the kill changed a fact");
    let woke = about(&killed, "woke").remove(0);
    assert_eq!(payload(&woke)["reason"], "alarm", "his alarm woke him");
    assert_eq!(woke.at().seconds(), alarm);
}

/// `mineworld run` to `days` days after genesis.
fn run_to(days: u64, save: &Path, more: &[&str]) {
    let days = days.to_string();
    let mut arguments = vec!["run", WORLD, "--headless", "--seed", "7", "--days", &days];
    arguments.extend(["--save", save.to_str().expect("a printable path")]);
    arguments.extend(more);
    let output = mineworld(&arguments);
    assert!(output.status.success(), "{}", stderr(&output));
}

fn facts(tables: &Tables) -> Vec<EventEnvelope> {
    tables
        .facts
        .iter()
        .map(|(_, bytes)| format::decode(bytes, "fact").expect("a fact"))
        .collect()
}

fn payload(fact: &EventEnvelope) -> Value {
    serde_json::from_slice(fact.payload().payload()).expect("JSON")
}

/// How often a seat was consulted while awake in its own home with somebody awake there who lives
/// elsewhere: the state in which `invite-to-stay` is offered, read from where the facts put everybody.
/// Both controllers are consulted every 900 seconds.
fn consults_with_a_guest_at_home(all: &[EventEnvelope], ids: &BTreeMap<String, EntityId>) -> usize {
    let homes =
        [("ann", "ash-flat"), ("ben", "birch-flat")].map(|(who, home)| (ids[who], ids[home]));
    let (mut at, mut asleep) = (BTreeMap::new(), BTreeSet::new());
    let mut consults = 0;
    let mut next = GENESIS + 900;
    for fact in all {
        while fact.at().seconds() > next {
            consults += homes
                .iter()
                .filter(|(host, home)| at.get(host) == Some(home) && !asleep.contains(host))
                .filter(|(host, home)| {
                    at.iter()
                        .any(|(who, place)| who != host && place == home && !asleep.contains(who))
                })
                .count();
            next += 900;
        }
        let person = || fact.participants()[0];
        match fact.event_type().as_str() {
            "arrived" => {
                at.insert(person(), fact.place().expect("a place").entity_id());
            }
            "fell-asleep" => {
                asleep.insert(person());
            }
            "woke" => {
                asleep.remove(&person());
            }
            _ => {}
        }
    }
    consults
}

/// Five days, twice, with every seat decided by one controller.
fn nobody_has_a_guest_by_chance(name: &str, more: &[&str]) {
    let ids = ids();
    let saves = fresh(name);
    std::fs::create_dir_all(&saves).expect("writable");
    let (first, second) = (saves.join("a"), saves.join("b"));
    run_to(5, &first, more);
    run_to(5, &second, more);
    let tables = Tables::read(&first);
    Tables::read(&second).assert_same_history(&tables, "a second run");

    let all = facts(&tables);
    let guests = consults_with_a_guest_at_home(&all, &ids);
    assert!(
        guests >= 5,
        "{guests} consults at which somebody could have asked a guest to stay"
    );

    let kinds = |kind: &'static str| {
        all.iter()
            .filter(move |fact| fact.event_type().as_str() == kind)
    };
    assert_eq!(kinds("invited-to-stay").count(), 0);
    let mut chosen = BTreeMap::new();
    let mut overcome = 0;
    for fell in kinds("fell-asleep").map(payload) {
        if fell["how"] == "overcome" {
            overcome += 1;
            continue;
        }
        let home = match &fell["person"]["entity"] {
            person if *person == json!(ids["ann"]) => "ash-flat",
            person if *person == json!(ids["ben"]) => "birch-flat",
            _ => panic!("Cy has no home, and chose to sleep: {fell}"),
        };
        assert_eq!(fell["place"]["entity"], json!(ids[home]), "{fell}");
        *chosen.entry(home).or_insert(0) += 1;
    }
    assert!(
        chosen.values().all(|nights| *nights >= 2) && chosen.len() == 2,
        "Ann and Ben go to bed every night: {chosen:?}"
    );
    assert!(overcome >= 1, "Cy, who has no bed, is overcome in the end");
}

#[test]
fn rule_seats_ask_nobody_to_stay_and_sleep_at_home() {
    nobody_has_a_guest_by_chance("sleep-home-rule", &[]);
}

#[test]
fn motivated_seats_ask_nobody_to_stay_and_sleep_at_home() {
    nobody_has_a_guest_by_chance("sleep-home-motivated", &["--decisions", ALL_MOTIVATED]);
}

/// `ARC-370`'s precedent: `sleep` is version 5, so a save it wrote as version 3 is refused before anything is
/// read from it, and not a row of it changes.
#[test]
fn a_save_from_before_own_home_only_is_refused_by_name() {
    const OLD: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/pre-own-home/world.sqlite"
    );
    const WORLD: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/pre-own-home/one-home"
    );
    let save = fresh("sleep-home-old-save");
    std::fs::create_dir_all(&save).expect("writable");
    std::fs::copy(OLD, save.join("world.sqlite")).expect("copied");
    let before = Tables::read(&save);
    let path = save.to_str().expect("a printable path");
    let output = mineworld(&[
        "run",
        WORLD,
        "--headless",
        "--seed",
        "7",
        "--days",
        "2",
        "--save",
        path,
    ]);
    let said = format!("{}{}", stderr(&output), headless::stdout(&output));
    assert!(!output.status.success(), "{said}");
    assert!(
        said.contains("system 'sleep' is v5 here, but the save was written by the older v3"),
        "{said}"
    );
    Tables::read(&save).assert_same_history(&before, "a refused save");
}
