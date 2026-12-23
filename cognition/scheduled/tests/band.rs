//! The shared vectors (`tests/vectors.json`, `pr-scheduled-acts.md` §4.3) run against the Rust band: each
//! case's acts decoded by the real `publish-notice` adapter, each observation built as the notices pack
//! discloses it, and the band asked as `run` asks it (lattice consults through `decide`, strides through
//! `step`). A fired act counts as submitted at once, as `run`'s synchronous, journaled dispatch makes it.
//! The Python LM seat reads the same file (`cognition/lm-controller/tests/test_scheduled_band.py`).

use mineworld_contracts::{
    Action, ActionRequest, Affordance, ComponentRecord, EntityId, EntityType, Observation,
    PerceivedEntity, Rejection, RejectionCode, SimDuration, SpatialRequirement, WorldTime,
};
use mineworld_decision::{
    ActAdapter, Consult, DecisionModel, Position, ScheduledEntry, SeatModel, Seed,
};
use mineworld_notices::{NoticeBoardRecord, PublishNotice};
use mineworld_scheduled::{PublishNoticeAct, Scheduled, Submitted};
use serde::Deserialize;
use serde_json::{Map, Value, json};

/// A seat model that never acts, so whatever is requested is the band's.
#[derive(Default)]
struct Idle;

impl DecisionModel for Idle {
    const ID: &'static str = "idle";
    const PACKAGE: mineworld_decision::Package = mineworld_scheduled::PACKAGE;
    type Parameters = ();

    fn decide(&self, (): &(), _: &Consult<'_>) -> Option<ActionRequest> {
        None
    }

    fn step(&self, (): &(), _: &Consult<'_>) -> Option<ActionRequest> {
        None
    }

    fn busiest_draw(&self, (): &()) -> mineworld_decision::PerHour {
        mineworld_decision::PerHour::ZERO
    }

    fn addressed(
        &self,
        (): &(),
        _: mineworld_contracts::EntityId,
        _: &mineworld_contracts::EventEnvelope,
    ) -> Option<mineworld_contracts::WorldTime> {
        None
    }
}

#[derive(Deserialize)]
struct Vectors {
    seat: String,
    other: String,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    hosts: Vec<String>,
    acts: Vec<ActJson>,
    submitted: Vec<usize>,
    events: Vec<Value>,
}

#[derive(Deserialize)]
struct ActJson {
    act: String,
    day: u32,
    at: String,
    instant: i64,
    window_minutes: u32,
    fields: Map<String, Value>,
}

#[derive(Deserialize)]
struct Observe {
    t: i64,
    offered: bool,
    board: Option<Vec<BoardNotice>>,
    #[serde(default)]
    stride: bool,
}

#[derive(Deserialize)]
struct BoardNotice {
    topic: String,
    by: String,
    text: String,
    issued_at: i64,
}

fn vectors() -> Vectors {
    let text = include_str!("vectors.json");
    serde_json::from_str(text).expect("the shared vectors read")
}

fn id(text: &str) -> EntityId {
    EntityId::from_raw(text.parse().expect("an entity number"))
}

/// The act as `decisions --json` wrote it, back into a resolved entry through the real adapter.
fn entry(act: &ActJson) -> ScheduledEntry {
    assert_eq!(act.act, PublishNoticeAct::ID);
    let (hours, minutes) = act.at.split_once(':').expect("HH:MM");
    let minute: u16 =
        hours.parse::<u16>().expect("hours") * 60 + minutes.parse::<u16>().expect("minutes");
    let entry = ScheduledEntry {
        day: act.day,
        minute,
        window_minutes: act.window_minutes,
        act: PublishNoticeAct::decode(&act.fields).expect("the act decodes"),
        at: Position { line: 1, column: 1 },
    };
    assert_eq!(
        entry.instant().seconds(),
        act.instant,
        "the JSON's instant is the reader's P"
    );
    entry
}

fn observation(vectors: &Vectors, observe: &Observe) -> Observation<Value> {
    let me = id(&vectors.seat);
    let mut records = Vec::new();
    if let Some(board) = &observe.board {
        let notices: Vec<Value> = board
            .iter()
            .enumerate()
            .map(|(number, notice)| {
                let by = if notice.by == "self" {
                    &vectors.seat
                } else {
                    &vectors.other
                };
                json!({
                    "id": number + 1,
                    "topic": notice.topic,
                    "publisher": { "entity": by, "entity_type": "person" },
                    "body": { "text": notice.text },
                    "issued_at": notice.issued_at,
                    "valid_until": notice.issued_at + 240 * 60,
                })
            })
            .collect();
        records.push(ComponentRecord::new::<NoticeBoardRecord>(
            me,
            json!({ "notices": notices }),
        ));
    }
    let offer = if observe.offered {
        Affordance::available(PublishNotice::ACTION_TYPE, None, SpatialRequirement::NONE)
    } else {
        Affordance::unavailable(
            PublishNotice::ACTION_TYPE,
            None,
            SpatialRequirement::NONE,
            Rejection::System {
                code: RejectionCode::from_static("asleep"),
                detail: None,
            },
        )
    };
    Observation::new(me, WorldTime::from_seconds(observe.t))
        .perceiving(vec![
            PerceivedEntity::new(me, EntityType::Person).with_components(records),
        ])
        .offering(vec![offer])
}

/// The index of the act whose request `request` is.
fn which(band: &Scheduled, request: &ActionRequest, seat: EntityId) -> usize {
    band.acts()
        .iter()
        .position(|entry| entry.act.act().request(seat) == *request)
        .expect("the band requested one of the seat's acts")
}

#[test]
fn the_shared_vectors_hold_for_the_rust_band() {
    let vectors = vectors();
    let model = mineworld_decision::Configured::<Idle>::default();
    let mut ran = 0;
    for case in vectors
        .cases
        .iter()
        .filter(|case| case.hosts.iter().any(|host| host == "rust"))
    {
        let band = Scheduled::new(case.acts.iter().map(entry).collect()).expect("acts");
        let mut submitted = Submitted::new();
        for &index in &case.submitted {
            submitted.insert(index);
        }
        for (number, event) in case.events.iter().enumerate() {
            let Some(observe) = event.get("observe") else {
                continue; // answer, lost and wait are the hosted seat's
            };
            let observe: Observe =
                serde_json::from_value(observe.clone()).expect("an observe event");
            let seen = observation(&vectors, &observe);
            let consult = Consult {
                seed: Seed::new(7),
                elapsed: SimDuration::from_seconds(900),
                period: SimDuration::from_seconds(900),
                stride: SimDuration::from_seconds(30),
                observation: &seen,
            };
            // `run`'s own entry: the band on the lattice, the model's stride between lattice instants.
            let (request, fired) = band.consult(
                &model as &dyn SeatModel,
                &consult,
                !observe.stride,
                &submitted,
            );
            let got = request
                .as_ref()
                .map(|request| which(&band, request, seen.observer()));
            assert_eq!(
                got, fired,
                "{}: event {number}: the band names what it fired",
                case.name
            );
            let expected = event
                .get("expect")
                .and_then(Value::as_u64)
                .map(|index| index as usize);
            assert_eq!(got, expected, "{}: event {number}", case.name);
            if let Some(index) = fired {
                // run dispatches at once; the request realises its own act, as the journal will say.
                let record = request.expect("fired").payload().clone();
                assert_eq!(
                    band.realised(&record, seen.at(), &submitted),
                    Some(index),
                    "{}: the dispatched request realises the act it was made for",
                    case.name
                );
                submitted.insert(index);
            }
        }
        ran += 1;
    }
    assert_eq!(ran, 15, "every Rust case ran");
}

/// D-SA-1's reading of the journal: a dispatched request realises an act only inside its window, only with
/// its topic and text (whatever the validity), and only once.
#[test]
fn a_dispatched_request_realises_its_act_only_inside_the_window_and_once() {
    let vectors = vectors();
    let case = &vectors.cases[0];
    let band = Scheduled::new(case.acts.iter().map(entry).collect()).expect("acts");
    let p = case.acts[0].instant;
    let record = |topic: &str, text: &str, valid_for: u32| {
        let notice: PublishNotice = serde_json::from_value(json!({
            "topic": topic, "body": { "text": text }, "valid_for": valid_for
        }))
        .expect("a publish-notice");
        mineworld_contracts::ActionRecord::new::<PublishNotice>(
            serde_json::to_vec(&notice).expect("encodes"),
        )
    };
    let text = "The 08:10 to the coast is cancelled.";
    let none = Submitted::new();
    let at = WorldTime::from_seconds;
    assert_eq!(
        band.realised(&record("rail", text, 60), at(p), &none),
        Some(0)
    );
    assert_eq!(
        band.realised(&record("rail", text, 14_400), at(p + 3_600), &none),
        Some(0)
    );
    assert_eq!(
        band.realised(&record("rail", text, 14_400), at(p - 1), &none),
        None
    );
    assert_eq!(
        band.realised(&record("rail", text, 14_400), at(p + 3_601), &none),
        None
    );
    assert_eq!(
        band.realised(&record("bus", text, 14_400), at(p), &none),
        None
    );
    assert_eq!(
        band.realised(&record("rail", "Other.", 14_400), at(p), &none),
        None
    );
    let mut once = Submitted::new();
    once.insert(0);
    assert_eq!(
        band.realised(&record("rail", text, 14_400), at(p), &once),
        None
    );
}

/// An act whose offer is its own (as `send-message`'s will be, #798): offered only when `offered` says so.
#[derive(Debug)]
struct OwnOffer {
    offered: bool,
}

impl mineworld_decision::ScheduledAct for OwnOffer {
    fn request(&self, actor: EntityId) -> ActionRequest {
        ActionRequest::new(
            actor,
            mineworld_contracts::ActionRecord::new::<PublishNotice>(b"{}".to_vec()),
        )
    }

    fn offered(&self, _: &Observation<Value>) -> bool {
        self.offered
    }

    fn done(&self, _: &Observation<Value>, _: WorldTime) -> bool {
        false
    }

    fn realised_by(&self, _: &mineworld_contracts::ActionRecord) -> bool {
        false
    }

    fn window_below(&self) -> Option<u32> {
        None
    }

    fn exclusive_key(&self) -> Option<String> {
        None
    }
}

/// §4.2 step 4 (red team 807 N3): when the earliest due act is not offered, the band returns nothing — the
/// seat's model decides — even though a later due act is offered; once the earliest is offered, it fires.
#[test]
fn an_earliest_act_not_offered_leaves_the_consult_to_the_model() {
    let entry = |minute: u16, offered: bool| ScheduledEntry {
        day: 1,
        minute,
        window_minutes: 60,
        act: mineworld_decision::Act::new(
            "own-offer",
            std::sync::Arc::new(OwnOffer { offered }),
            Map::new(),
        ),
        at: Position { line: 1, column: 1 },
    };
    let seen = Observation::new(
        EntityId::from_raw(7),
        WorldTime::from_seconds(86_400 + 455 * 60),
    );
    let none = Submitted::new();
    let blocked = Scheduled::new(vec![entry(450, false), entry(452, true)]).expect("acts");
    assert_eq!(blocked.due(&seen, &none).map(|(index, _)| index), None);
    let open = Scheduled::new(vec![entry(450, true), entry(452, true)]).expect("acts");
    assert_eq!(open.due(&seen, &none).map(|(index, _)| index), Some(0));
    let mut first_done = Submitted::new();
    first_done.insert(0);
    assert_eq!(
        blocked.due(&seen, &first_done).map(|(index, _)| index),
        Some(1),
        "a submitted earliest act is skipped, and the next is tried"
    );
}
