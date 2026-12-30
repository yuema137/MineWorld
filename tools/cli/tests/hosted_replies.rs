//! Reply consults in a hosted town (`DECISIONS.md` `ARC-392`; `pr-research-parity.md` §5.2, INV-RP-7), through the
//! real server: `server worlds/social-cafe --town --solo --time-scale S --cadence C --save DIR`, every seat the
//! default `rule`, run until the clock passes two world hours, then interrupted and the save read back.
//!
//! ```text
//! line's end   every reply that quotes a line ("I remember you. You said …") comes exactly at the line's end,
//!              max(h + 1, until) (CC-d), or one second after the replier's own line (ARC-429), although
//!              the lattice is C × S world seconds (600 at 60×, 300 at 300×):
//!              the seat's reply consult, held by the server's slot and run inside the tick (D-b-7). The host
//!              never scales the line's duration (M-6 (b): h + d × S would put it minutes late)
//! some         at least one such reply happened (a run that measures nothing fails)
//! not used up  a client says lines to Bob that a lattice consult of his is certain to fall into: two-second lines
//!              at a lattice of 1 s, 6 s at 5 s, 75 s at 60 s. He still answers, at their end, whether `rule` or
//!              `motivated` drives him (issue #873: such a line was never answered)
//! once         the server stops after Bob has answered a line and starts again on the same save: his first lattice consult
//!              of the second life says nothing about that line again (issue #889), and a line said then is answered
//! ```
//!
//! The first two run at scales 60 and 300 (`--solo` fast-forwards), in about a wall minute each; the rule never
//! reads the scale (INV-RP-2), so 12× is the same rule at a slower clock.

mod headless;
mod social;
mod support;

use std::path::Path;
use std::time::{Duration, Instant};

use headless::Tables;
use mineworld_contracts::{ComponentRecord, EntityId, Event, EventEnvelope};
use mineworld_conversation::Spoke;
use mineworld_server::WireObservation;
use serde_json::{Value, json};
use support::{Client, SaveDir, Server, may_talk_to};

const CAFE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/social-cafe");

/// How long the recorder waits for the clock, in wall seconds.
const WAIT: Duration = Duration::from_secs(900);

fn spoke(fact: &EventEnvelope) -> Option<Spoke> {
    (*fact.event_type() == Spoke::EVENT_TYPE).then(|| {
        let bytes = fact
            .payload()
            .payload_for::<Spoke>()
            .expect("conversation's fact");
        serde_json::from_slice(bytes).expect("it decodes")
    })
}

/// How the rule quotes a line: at most 80 characters, then an ellipsis (`act.rs` `reply_to`).
fn quoted(said: &str) -> String {
    match said.char_indices().nth(80) {
        None => said.to_owned(),
        Some((boundary, _)) => format!("{}…", &said[..boundary]),
    }
}

/// Every reply that quotes a line, as `(line's instant, line's end, reply's instant)`.
fn replies(facts: &[EventEnvelope]) -> Vec<(i64, i64, i64)> {
    let lines: Vec<(i64, Spoke)> = facts
        .iter()
        .filter_map(|fact| spoke(fact).map(|line| (fact.at().seconds(), line)))
        .collect();
    let mut found = Vec::new();
    for (r, (reply_at, reply)) in lines.iter().enumerate() {
        let Some((line_at, line)) = lines[..r].iter().rev().find(|(at, line)| {
            at < reply_at
                && line.speaker() == reply.listener()
                && line.listener() == reply.speaker()
        }) else {
            continue;
        };
        let opening = format!(
            "I remember you. You said \"{}\"",
            quoted(line.utterance().as_str())
        );
        if reply.utterance().as_str().starts_with(&opening) {
            found.push((*line_at, line.until().seconds(), *reply_at));
        }
    }
    found
}

/// Whether the reply at `reply_at` came one second after a line of the replier's own that ended with the line answered
/// or later: they were speaking at its end, so it waited for them (ARC-429).
fn waited(facts: &[EventEnvelope], ends: i64, reply_at: i64) -> bool {
    let lines: Vec<(i64, Spoke)> = facts
        .iter()
        .filter_map(|fact| spoke(fact).map(|line| (fact.at().seconds(), line)))
        .collect();
    lines
        .iter()
        .filter(|(at, _)| *at == reply_at)
        .any(|(_, reply)| {
            lines.iter().any(|(_, own)| {
                let over = own.until().seconds();
                own.speaker() == reply.speaker() && over == reply_at - 1 && over >= ends
            })
        })
}

async fn hosted(scale: &str, cadence: &str, name: &str) {
    let save = SaveDir::new(name);
    let arguments = [
        "server",
        CAFE,
        "--town",
        "--solo",
        "--time-scale",
        scale,
        "--cadence",
        cadence,
        "--save",
        save.path(),
    ];
    let mut server = Server::start(&arguments).await;
    let begun = server.status().await["at"].as_i64().unwrap_or(0);
    let until = begun + 2 * 3_600;
    let deadline = Instant::now() + WAIT;
    while server.status().await["at"].as_i64().unwrap_or(0) < until {
        assert!(Instant::now() < deadline, "the world did not reach {until}");
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    server.interrupt();
    drop(server);
    let facts = social::facts_of(&Tables::read(Path::new(save.path())));
    let answered = replies(&facts);
    let late: Vec<&(i64, i64, i64)> = answered
        .iter()
        .filter(|(line, ends, reply)| *reply != (*ends).max(line + 1))
        .filter(|(_, ends, reply)| !waited(&facts, *ends, *reply))
        .collect();
    println!(
        "scale {scale}, cadence {cadence}: {} quoted replies, {} not at their line's end",
        answered.len(),
        late.len()
    );
    assert!(
        !answered.is_empty(),
        "scale {scale}: some line was answered"
    );
    assert!(
        late.is_empty(),
        "scale {scale}: replies not at their line's end: {late:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_hosted_seat_answers_a_line_at_its_end_at_60x() {
    hosted("60", "10", "hosted-replies-60").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_hosted_seat_answers_a_line_at_its_end_at_300x() {
    hosted("300", "1", "hosted-replies-300").await;
}

/// Of so many lines, some must be answered: `rule` answers three in four, `motivated` (below) every one.
const LINES: usize = 12;

/// `motivated` drives everybody and answers every line it may, so its case rests on no draw.
const MOTIVATED: &str =
    "models: { motivated: { parameters: { reply_floor: 1000 } } }\ndefault: motivated\n";

/// Bob, who is in the cafe with Alice.
fn bob(seen: &WireObservation) -> EntityId {
    let named = |record: &ComponentRecord<Value>| {
        record.component_type().as_str() == "display-name"
            && record.payload()["name"] == "Bob Achterberg"
    };
    seen.entities()
        .iter()
        .find(|entity| entity.components().iter().any(named))
        .expect("Bob is in the cafe with Alice")
        .id()
}

/// Alice, a client, says up to [`LINES`] lines to Bob, each made by `line` and begun when he may be spoken to, until
/// he has answered three. Every reply comes at its line's end.
async fn spoken_to(scale: &str, cadence: &str, model: Option<&str>, lasts: i64, words: &str) {
    let name = format!(
        "hosted-spoken-{scale}-{cadence}-{}",
        model.map_or("rule", |_| "motivated")
    );
    let save = SaveDir::new(&name);
    let list = save.path().to_owned() + ".decisions.yaml";
    let mut arguments = vec![
        "server",
        CAFE,
        "--town",
        "--solo",
        "--time-scale",
        scale,
        "--cadence",
        cadence,
        "--save",
        save.path(),
    ];
    if let Some(model) = model {
        std::fs::write(&list, model).expect("the decision list is written");
        arguments.extend(["--decisions", &list]);
    }
    let mut server = Server::start(&arguments).await;
    let mut alice = Client::connect(server.address).await;
    let (me, _) = alice.join("alice").await;
    let bob = bob(&alice.observation().await);
    let mut answers = 0;
    let mut said = 0;
    while answers < 3 && said < LINES {
        said += 1;
        let line = json!({
            "actor": me, "action_type": "talk", "target": bob, "actor_location": null,
            "payload": { "action_type": "talk", "payload": { "utterance": words } },
        });
        alice.talk_accepted(line, bob).await;
        // His line, if he answers, keeps the floor from me; either way he may be spoken to again after it.
        let view = alice
            .observation_where("my line over", |view| may_talk_to(view, bob))
            .await;
        let heard = view
            .entity(me)
            .and_then(|mine| {
                mine.components()
                    .iter()
                    .find(|record| record.component_type().as_str() == "conversation-history")
            })
            .map(|record| record.payload().to_string());
        answers = heard.map_or(0, |heard| heard.matches("You said").count());
    }
    server.interrupt();
    drop(server);
    if model.is_some() {
        std::fs::remove_file(&list).expect("the decision list is removed");
    }
    // Only what Alice and Bob said to each other: others in the town answer lines of this length too.
    let mut facts = social::facts_of(&Tables::read(Path::new(save.path())));
    facts.retain(|fact| {
        spoke(fact).is_some_and(|line| {
            let pair = (line.speaker().entity_id(), line.listener().entity_id());
            pair == (me, bob) || pair == (bob, me)
        })
    });
    let answered: Vec<(i64, i64, i64)> = replies(&facts)
        .into_iter()
        .filter(|(begun, ends, _)| ends - begun == lasts)
        .collect();
    println!(
        "{name}: {} of {said} lines of {lasts} s answered",
        answered.len()
    );
    assert!(answered.len() >= 3, "{name}: {answered:?} of {said} lines");
    assert!(
        answered.iter().all(|(_, ends, reply)| reply == ends),
        "{name}: a reply comes at its line's end: {answered:?}"
    );
}

/// 240 one-letter words: 480 bytes with the spaces, 75 s of speech at 193 words a minute.
fn long_line() -> String {
    vec!["a"; 240].join(" ")
}

#[tokio::test(flavor = "multi_thread")]
async fn a_line_said_across_a_one_second_lattice_is_answered_by_rule() {
    spoken_to("1", "1", None, 2, "How is it going?").await;
}

/// Scale 1 on the default cadence, a consult every five seconds: a town as a person plays it. One falls inside every
/// line of six seconds, so by the old window not one such line was ever answered.
#[tokio::test(flavor = "multi_thread")]
async fn a_six_second_line_at_scale_one_is_answered_by_rule() {
    let words =
        "Hello Bob, I have just come in from the market and I wonder how your day has been.";
    spoken_to("1", "5", None, 6, words).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_line_said_across_a_sixty_second_lattice_is_answered_by_rule() {
    spoken_to("60", "1", None, 75, &long_line()).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_line_said_across_a_one_second_lattice_is_answered_by_motivated() {
    spoken_to("1", "1", Some(MOTIVATED), 2, "How is it going?").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_line_said_across_a_sixty_second_lattice_is_answered_by_motivated() {
    spoken_to("60", "1", Some(MOTIVATED), 75, &long_line()).await;
}

/// The world instant `server` stands at.
async fn stands_at(server: &Server) -> i64 {
    server.status().await["at"].as_i64().expect("an instant")
}

/// Waits until `server`'s world has passed `instant`.
async fn passes(server: &Server, instant: i64) {
    let deadline = Instant::now() + WAIT;
    while stands_at(server).await <= instant {
        assert!(
            Instant::now() < deadline,
            "the world did not pass {instant}"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Alice says `words` to Bob, and waits until he has answered them and is done speaking.
async fn answered_by(alice: &mut Client, me: EntityId, bob: EntityId, words: &str) {
    alice
        .observation_where("Bob may be spoken to", |view| may_talk_to(view, bob))
        .await;
    alice
        .talk_accepted(support::talk(me, bob, words), bob)
        .await;
    let quoted = format!("You said \\\"{words}\\\"");
    alice
        .observation_where("Bob's answer, said to its end", |view| {
            let mine = view.entity(me).expect("I see myself");
            let heard = mine
                .components()
                .iter()
                .any(|record| record.payload().to_string().contains(&quoted));
            heard && may_talk_to(view, bob)
        })
        .await;
}

/// Issue #889. The first consult after a binding looked back one whole period, also over what was answered before the
/// server stopped, so Bob gave the same answer again at his first lattice consult of the second life.
#[tokio::test(flavor = "multi_thread")]
async fn a_line_answered_before_a_restart_is_not_answered_again_after_it() {
    const SCALE: i64 = 60;
    const PERIOD: i64 = 10 * SCALE;
    const BEFORE: &str = "How is it going?";
    const AFTER: &str = "Is there any soup left?";
    let save = SaveDir::new("hosted-replies-restart");
    let list = save.path().to_owned() + ".decisions.yaml";
    std::fs::write(&list, MOTIVATED).expect("the decision list is written");
    let scale = SCALE.to_string();
    let arguments = [
        "server",
        CAFE,
        "--town",
        "--solo",
        "--time-scale",
        &scale,
        "--cadence",
        "10",
        "--save",
        save.path(),
        "--decisions",
        &list,
    ];

    let mut server = Server::start(&arguments).await;
    // Bob is the second seat: his lattice begins one wall second after the world, and goes on every period.
    let first = stands_at(&server).await + SCALE;
    let mut alice = Client::connect(server.address).await;
    let (me, _) = alice.join("alice").await;
    let bob = bob(&alice.observation().await);
    passes(&server, first).await;
    answered_by(&mut alice, me, bob, BEFORE).await;
    let stopped = stands_at(&server).await;
    server.interrupt();
    drop(server);
    let facts = social::facts_of(&Tables::read(Path::new(save.path())));
    let lattice = facts[0].at().seconds() + SCALE;
    let next = lattice + ((stopped - lattice) / PERIOD + 1) * PERIOD;

    let mut server = Server::start(&arguments).await;
    assert!(
        stands_at(&server).await < next,
        "Bob's next lattice consult is of the second life"
    );
    let mut alice = Client::connect(server.address).await;
    alice.join("alice").await;
    passes(&server, next).await;
    answered_by(&mut alice, me, bob, AFTER).await;
    server.interrupt();
    drop(server);
    std::fs::remove_file(&list).expect("the decision list is removed");

    let facts = social::facts_of(&Tables::read(Path::new(save.path())));
    let answers = |words: &str| -> Vec<i64> {
        let opening = format!("I remember you. You said \"{words}\"");
        facts
            .iter()
            .filter_map(|fact| Some((fact.at().seconds(), spoke(fact)?)))
            .filter(|(_, line)| {
                line.speaker().entity_id() == bob && line.listener().entity_id() == me
            })
            .filter(|(_, line)| line.utterance().as_str().starts_with(&opening))
            .map(|(at, _)| at)
            .collect()
    };
    println!("answered at {:?} and {:?}", answers(BEFORE), answers(AFTER));
    assert_eq!(answers(BEFORE).len(), 1, "once: {:?}", answers(BEFORE));
    assert_eq!(
        answers(AFTER).len(),
        1,
        "he still answers: {:?}",
        answers(AFTER)
    );
}
