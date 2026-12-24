//! Wordings through the server's perception seam (`ARC-396`; PR FR-1 C1, I-FR-2, I-FR-3).
//!
//! The world is `support`'s two-system world. A stub [`Perception`] words every fact for each observer — "I
//! heard {0}" for a participant, "{0} spoke near me" otherwise, with the speaker as a typed reference — and every
//! refusal; who learns a fact is the fixed table of `facts.rs`. So the claims here are the server's own: a fact
//! learned live is worded **for each observer separately**, the same wording rides on the observation's `events`
//! and on the reliable `perceived` stream, a refusal's wording reaches the `result`, and a fact read back from
//! history carries none. Which packs word what is the installed set's gate test and the packs' own tests.

mod support;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use mineworld_contracts::{
    EntityId, EntityRole, EventEnvelope, EventId, Observation, Rejection, Visibility, Wording,
    WordingRef,
};
use mineworld_server::{
    EventPerception, HostConfig, JoinRequest, PerceivedJoin, Perception, PerceptionContext,
    RefusedRequest, SessionId, Streamed, WireObservation, WorldHost,
};

use support::{ALICE, BOB, CAROL, key, speak_request};

type Fact = mineworld_contracts::PerceivedEvent<serde_json::Value>;

/// `Public` reaches everybody, anything else exactly its participants (as in `facts.rs`).
struct TableAudience(Arc<Mutex<Vec<EventEnvelope>>>);

impl EventPerception for TableAudience {
    fn record(&mut self, fact: &EventEnvelope) {
        self.0.lock().expect("sound").push(fact.clone());
    }

    fn admits(&self, fact: &EventEnvelope, observer: EntityId) -> bool {
        match fact.visibility() {
            Visibility::Public => true,
            _ => fact.participants().contains(&observer),
        }
    }
}

/// Words every fact from the observer's own perspective, and every refusal.
struct WordsEverything;

fn speaker(fact: &EventEnvelope) -> WordingRef {
    WordingRef::Entity {
        id: fact
            .subjects()
            .first()
            .copied()
            .unwrap_or(EntityId::from_raw(0)),
        role: EntityRole::Person,
    }
}

impl Perception for WordsEverything {
    fn observe(&self, context: &PerceptionContext<'_>) -> WireObservation {
        Observation::new(context.observer(), context.at())
    }

    fn word_fact(&self, context: &PerceptionContext<'_>, fact: &EventEnvelope) -> Option<Wording> {
        let text = if fact.participants().contains(&context.observer()) {
            "I heard {0}"
        } else {
            "{0} spoke near me"
        };
        Wording::new(text, vec![speaker(fact)]).ok()
    }

    fn word_refusal(
        &self,
        _context: &PerceptionContext<'_>,
        _rejection: &Rejection,
        request: RefusedRequest<'_>,
    ) -> Option<Wording> {
        Wording::new(
            format!(
                "I could not {} with nobody to speak to",
                request.action_type
            ),
            vec![],
        )
        .ok()
    }
}

fn quiet() -> HostConfig {
    support::brisk()
}

async fn host() -> WorldHost {
    WorldHost::spawn(quiet(), || {
        Ok(support::build()?
            .perceiving(WordsEverything)
            .perceiving_events(TableAudience(Arc::default())))
    })
    .await
    .expect("the world starts")
}

fn request(value: serde_json::Value) -> mineworld_contracts::ActionRequest {
    let wire: mineworld_contracts::ActionRequest<mineworld_server::WirePayload> =
        serde_json::from_value(value).expect("a request");
    mineworld_server::protocol::into_kernel_request(&wire).expect("a kernel request")
}

/// What one stream carried, until it is quiet: the reliable facts and the observations' events.
async fn read(stream: &mut tokio::sync::mpsc::Receiver<Streamed>) -> (Vec<Fact>, Vec<Fact>) {
    let deadline = tokio::time::Instant::now() + Duration::from_millis(600);
    let (mut reliable, mut framed) = (Vec::new(), Vec::new());
    while let Ok(Some(item)) = tokio::time::timeout_at(deadline, stream.recv()).await {
        match item {
            Streamed::Facts { events, .. } => reliable.extend(events.iter().map(|e| (**e).clone())),
            Streamed::Observation(perceived) => {
                framed.extend(perceived.observation.events().iter().cloned());
            }
        }
    }
    (reliable, framed)
}

/// A spoken line is worded for each observer from that observer's perspective; the same wording rides on the
/// observation's `events` and on the `perceived` stream; and the envelope — the fact — is the same for both
/// observers, byte for byte (I-FR-2: the wording is beside the fact, never in it).
#[tokio::test]
async fn a_fact_is_worded_for_each_observer_and_the_same_on_both_streams() {
    let host = host().await;
    let head = Some(EventId::from_raw(4));
    let mut bob = host
        .join_perceiving(
            JoinRequest::plain(key(BOB), SessionId::new(0)),
            Some(PerceivedJoin { since: head }),
        )
        .await
        .expect("bob is seated");
    let mut carol = host
        .join_perceiving(
            JoinRequest::plain(key(ALICE), SessionId::new(1)),
            Some(PerceivedJoin { since: head }),
        )
        .await
        .expect("alice is seated");
    // `support` creates alice, bob, carol and dave in that order, so the unseated Carol is Bob's id + 1.
    let speaker = EntityId::from_raw(bob.observer().raw() + 1);
    let _ = CAROL;

    // Carol speaks to Bob, in public: Bob takes part; Alice (here `carol`'s stream, the bystander) only hears.
    host.submit(
        speaker,
        request(speak_request(speaker, bob.observer(), "hello")),
    )
    .await
    .expect("dispatched");

    let (bob_reliable, bob_framed) = read(bob.streams().observations).await;
    let (carol_reliable, carol_framed) = read(carol.streams().observations).await;
    let spoken = |facts: &[Fact]| {
        facts
            .iter()
            .find(|fact| fact.envelope().event_type().as_str() == "spoke")
            .cloned()
            .expect("the line was perceived")
    };
    let (bob_fact, carol_fact) = (spoken(&bob_reliable), spoken(&carol_reliable));
    let speaker_ref = WordingRef::Entity {
        id: speaker,
        role: EntityRole::Person,
    };
    assert_eq!(bob_fact.wording().map(Wording::text), Some("I heard {0}"));
    assert_eq!(
        bob_fact.wording().map(Wording::refs),
        Some(&[speaker_ref.clone()][..])
    );
    assert_eq!(
        carol_fact.wording().map(Wording::text),
        Some("{0} spoke near me")
    );
    assert_eq!(
        bob_fact.envelope(),
        carol_fact.envelope(),
        "one fact, two wordings"
    );
    // The observation's events carry exactly what the reliable stream carried.
    assert_eq!(spoken(&bob_framed), bob_fact);
    assert_eq!(spoken(&carol_framed), carol_fact);
    // On the wire the wording is a sibling of the envelope's fields, absent from the payload.
    let written = serde_json::to_value(&bob_fact).expect("serializes");
    assert_eq!(written["wording"]["text"], "I heard {0}");
    assert!(written["payload"]["payload"].get("wording").is_none());
}

/// A refused request's `result` carries the resolving perception's wording; an accepted one carries none.
#[tokio::test]
async fn a_refusal_is_worded_and_an_acceptance_is_not() {
    let host = host().await;
    let alice = host.join(key(ALICE)).await.expect("alice is a seat");
    let me = alice.observer();
    let mut untargeted = speak_request(me, me, "to nobody");
    untargeted["target"] = serde_json::Value::Null;
    let refused = host
        .submit(me, request(untargeted))
        .await
        .expect("dispatched");
    assert!(matches!(
        refused.result(),
        mineworld_contracts::ActionResult::Rejected(_)
    ));
    assert_eq!(
        refused.wording().map(Wording::text),
        Some("I could not speak with nobody to speak to")
    );
    let bob = host.join(key(BOB)).await.expect("bob is a seat");
    let accepted = host
        .submit(me, request(speak_request(me, bob.observer(), "hi")))
        .await
        .expect("dispatched");
    assert!(accepted.wording().is_none());
}
