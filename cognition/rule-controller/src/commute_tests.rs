//! The commute: its arithmetic on a literal table, the due test's boundary instants, and the rule's
//! precedence, decided from observations built by hand (`pr-le-leave-early.md` SD-LE-5, §0.4, C4).

use mineworld_contracts::{
    Action, ActionRequest, Affordance, ComponentRecord, EntityId, EntityType, Location,
    Millimetres, Observation, PerceivedEntity, PersonId, PlaceId, ProcessId, SimDuration,
    WorldTime,
};
use mineworld_conversation::{ConversationHistory, Heard, Talk, Utterance, talk_requirement};
use mineworld_decision::{Draw, chance_ppm};
use mineworld_movement::{
    Destination, WALKING_SPEED, WalkTo, Walking, WalkingSpeed, Way, Ways, move_offer_requirement,
};
use mineworld_schedule::{Agenda, AgendaLabel, DisclosedAgenda, NextPart};
use serde_json::{Value, json};

use crate::PacedRuleController;
use crate::agenda::FOLLOWS_AGENDA;
use crate::commute::{Commute, Mode, Precedence, estimate, holds, strides};
use crate::initiative::JOINT_DRAW;

#[test]
fn arrived_early_i_wait_but_hours_before_the_part_in_force_has_its_day() {
    let commute = Commute::default();
    let there = |at| View {
        here: CAFE,
        ..View::at_home(at)
    };
    assert!(held(&there(FROM - 600), &commute));
    assert!(
        held(&there(FROM - 7_200 - PACE + 1), &commute),
        "no way home disclosed: within the cap and a pace"
    );
    assert!(
        !held(&there(FROM - 7_200 - PACE), &commute),
        "earlier, the part in force calls me home"
    );
    let at_boundary = Commute {
        mode: Mode::AtBoundary,
        ..commute
    };
    assert!(!held(&there(FROM - 600), &at_boundary));
    // Waiting at the café, nobody walks home to the agenda in force.
    for seed in 0..SEEDS {
        let decided = controller(seed, commute).decide(&there(FROM - 600).build());
        assert!(
            decided
                .as_ref()
                .and_then(walks_into)
                .is_none_or(|to| to == place(CAFE)),
            "seed {seed}: {decided:?}"
        );
    }
}

/// F-Nh-5: arrived early for another reason (a shop's food sold out at my workplace), I am held only while
/// a round trip to the part in force would not fit before the commute calls me back, not for the whole cap.
#[test]
fn arrived_early_by_chance_i_wait_only_when_going_back_would_not_fit() {
    let commute = Commute::default();
    let there = |at| View {
        here: CAFE,
        way_home: true,
        ..View::at_home(at)
    };
    // The way home is the way here: estimate 12 s, lead 318 s, so the window is 330 s.
    let window = 12 + LEAD;
    assert!(
        held(&there(FROM - window - PACE + 1), &commute),
        "a round trip would not fit: wait"
    );
    assert!(
        !held(&there(FROM - window - PACE), &commute),
        "a round trip fits: the part in force calls me home"
    );
    assert!(
        !held(&there(FROM - 5_400), &commute),
        "90 minutes early, inside the cap: no longer held"
    );
    // A commute's own arrival (it set out `LEAD` before `from` and walked 12 s) is always held.
    assert!(held(&there(FROM - LEAD + 12), &commute));
    // Not held, the agenda sends me home on most seeds.
    let home = (0..SEEDS)
        .filter(|seed| {
            controller(*seed, commute)
                .decide(&there(FROM - 5_400).build())
                .as_ref()
                .and_then(walks_into)
                == Some(place(HOME))
        })
        .count();
    assert!(home > 0, "somebody heads home");
}

fn held(view: &View, commute: &Commute) -> bool {
    holds(&view.build(), commute, seconds(PACE))
}

const CAFE: u64 = 1;
const HOME: u64 = 20;
const ME: u64 = 3;
const BOB: u64 = 4;
const PACE: i64 = 900;
/// When the punctual part begins: 05:30 on day 2.
const FROM: i64 = 86_400 + 5 * 3_600 + 1_800;
/// 13.4 m and one doorway: 10 + 1 + 1 = 12 strides at the default 1 340 mm/s, 12 s (a stride is one
/// world second, `ARC-391`); lead 12 × 1.5 + 300 = 318 s.
const LENGTH: i32 = 13_400;
const LEAD: i64 = 318;
const SEEDS: u64 = 64;

fn id(raw: u64) -> EntityId {
    EntityId::from_raw(raw)
}

fn place(raw: u64) -> PlaceId {
    PlaceId::new(id(raw), EntityType::Place).expect("a place")
}

fn seconds(value: i64) -> SimDuration {
    SimDuration::from_seconds(value)
}

/// My view: where I am, the next part of my day, my ways, my walk and any line heard.
#[derive(Clone)]
struct View {
    at: i64,
    here: u64,
    punctual: bool,
    ways: bool,
    /// Whether `ways` also lists the way home (from the café).
    way_home: bool,
    walking_to: Option<u64>,
    heard: Vec<Heard>,
    /// Whether `needs` is disclosed to me (fed: hunger 0).
    needs: bool,
    /// My disclosed job: workplace, from, until.
    job: Option<(u64, &'static str, &'static str)>,
}

impl View {
    fn at_home(at: i64) -> Self {
        Self {
            at,
            here: HOME,
            punctual: true,
            ways: true,
            way_home: false,
            walking_to: None,
            heard: Vec::new(),
            needs: false,
            job: None,
        }
    }

    fn build(&self) -> Observation<Value> {
        let here = Location::in_place(place(self.here));
        let agenda = Agenda::new(
            place(HOME),
            AgendaLabel::new("home").expect("a label"),
            WorldTime::from_seconds(FROM - 12 * 3_600),
            WorldTime::from_seconds(FROM),
            ProcessId::from_raw(1),
        );
        let disclosed = DisclosedAgenda {
            agenda,
            next: Some(NextPart {
                place: place(CAFE),
                label: AgendaLabel::new("work").expect("a label"),
                from: WorldTime::from_seconds(FROM),
                punctual: self.punctual,
            }),
        };
        let mut history = ConversationHistory::default();
        for entry in &self.heard {
            history.remember(entry.clone());
        }
        let mut mine = vec![
            ComponentRecord::new::<ConversationHistory>(
                id(ME),
                serde_json::to_value(&history).expect("serializes"),
            ),
            ComponentRecord::new::<Agenda>(
                id(ME),
                serde_json::to_value(&disclosed).expect("serializes"),
            ),
        ];
        if self.ways {
            let mut ways = vec![Way {
                place: place(CAFE),
                doors: 1,
                length: Millimetres::new(LENGTH),
                tags: Vec::new(),
            }];
            if self.way_home {
                ways.push(Way {
                    place: place(HOME),
                    doors: 1,
                    length: Millimetres::new(LENGTH),
                    tags: Vec::new(),
                });
            }
            let ways = Ways(ways);
            mine.push(ComponentRecord::new::<Ways>(
                id(ME),
                serde_json::to_value(&ways).expect("serializes"),
            ));
        }
        if let Some((workplace, from, until)) = self.job {
            mine.push(
                serde_json::from_value(json!({
                    "entity": ME.to_string(), "component_type": "employment", "schema_version": 1,
                    "payload": { "job": {
                        "employer": { "entity": "40", "entity_type": "organization" },
                        "workplace": serde_json::to_value(place(workplace)).expect("serializes"),
                        "from": from, "until": until, "wage": 100, "produces": [],
                    }},
                }))
                .expect("a record"),
            );
        }
        if self.needs {
            mine.push(
                serde_json::from_value(json!({
                    "entity": ME.to_string(), "component_type": "needs", "schema_version": 1,
                    "payload": { "hunger": 0, "tiredness": 0, "nourishment": [] },
                }))
                .expect("a record"),
            );
        }
        if let Some(to) = self.walking_to {
            let destination = Destination::Place(Location::in_place(place(to)));
            mine.push(ComponentRecord::new::<Walking>(
                id(ME),
                json!({ "destination": destination, "next": [] }),
            ));
        }
        let me = PerceivedEntity::new(id(ME), EntityType::Person)
            .at(here)
            .with_components(mine);
        let bob = PerceivedEntity::new(id(BOB), EntityType::Person).at(here);
        let affordances = vec![
            Affordance::available(Talk::ACTION_TYPE, Some(id(BOB)), talk_requirement()),
            Affordance::available(WalkTo::ACTION_TYPE, None, move_offer_requirement()),
        ];
        Observation::new(id(ME), WorldTime::from_seconds(self.at))
            .at_location(here)
            .perceiving(vec![me, bob])
            .offering(affordances)
    }
}

fn controller(seed: u64, commute: Commute) -> PacedRuleController {
    PacedRuleController::new(seed, seconds(PACE)).commuting(commute)
}

fn due(view: &View, commute: Commute) -> Option<PlaceId> {
    commute.due(&view.build(), seconds(PACE))
}

fn walks_into(request: &ActionRequest) -> Option<PlaceId> {
    let to: WalkTo =
        serde_json::from_slice(request.payload().payload_for::<WalkTo>().ok()?).ok()?;
    match to.to() {
        Destination::Place(location) => Some(location.place()),
        _ => None,
    }
}

fn line(at: i64) -> Heard {
    Heard::new(
        PersonId::new(id(BOB), EntityType::Person).expect("a person"),
        WorldTime::from_seconds(at),
        WorldTime::from_seconds(at + 1),
        Utterance::new("off to work?").expect("an utterance"),
    )
}

/// The literal table the Python estimate (`mineworld_sdk.ways`) is checked against too (LE-c,
/// AC-LE2-6): (length mm, doors, speed mm/s) → (strides, estimate s, lead s at the default policy).
const TABLE: &str = include_str!("../tests/estimate-table.json");

#[test]
fn strides_estimate_and_lead_follow_the_literal_table() {
    let commute = Commute::default();
    let table: Value = serde_json::from_str(TABLE).expect("the shared table is JSON");
    let rows = table["rows"].as_array().expect("rows");
    assert!(rows.len() >= 6, "the table is not empty");
    let int = |row: &Value, key: &str| row[key].as_i64().expect(key);
    for row in rows {
        let (length, doors, speed) = (
            int(row, "length_mm"),
            int(row, "doors"),
            int(row, "speed_mm_s"),
        );
        let speed = WalkingSpeed::new(u32::try_from(speed).expect("speed")).expect("in range");
        let way = Way {
            place: place(CAFE),
            doors: u8::try_from(doors).expect("doors"),
            length: Millimetres::new(i32::try_from(length).expect("length")),
            tags: Vec::new(),
        };
        assert_eq!(
            strides(&way, speed),
            int(row, "strides"),
            "{length} mm, {doors} doors"
        );
        assert_eq!(estimate(&way, speed), int(row, "estimate_s"));
        assert_eq!(commute.lead(Some(&way), speed), int(row, "lead_s"));
    }
    assert_eq!(
        commute.lead(None, WALKING_SPEED),
        7_200,
        "the cap when the way is unknown"
    );
}

#[test]
fn due_from_the_first_consult_at_which_waiting_a_pace_could_make_me_late() {
    let commute = Commute::default();
    let boundary = FROM - LEAD - PACE;
    assert_eq!(
        due(&View::at_home(boundary), commute),
        None,
        "t + pace = from − lead"
    );
    assert_eq!(
        due(&View::at_home(boundary + 1), commute),
        Some(place(CAFE)),
        "one second later"
    );
    assert_eq!(due(&View::at_home(FROM - 1), commute), Some(place(CAFE)));
    assert_eq!(
        due(&View::at_home(FROM), commute),
        None,
        "once it begins, it is the agenda"
    );
}

#[test]
fn not_due_when_there_not_punctual_unknown_or_at_the_boundary_mode() {
    let commute = Commute::default();
    let t = FROM - 600;
    let there = View {
        here: CAFE,
        ..View::at_home(t)
    };
    assert_eq!(due(&there, commute), None, "already there");
    let loose = View {
        punctual: false,
        ..View::at_home(t)
    };
    assert_eq!(due(&loose, commute), None, "not punctual");
    let at_boundary = Commute {
        mode: Mode::AtBoundary,
        ..commute
    };
    assert_eq!(
        due(&View::at_home(t), at_boundary),
        None,
        "at-boundary plans nothing"
    );

    // With no `ways`, the cap: due from FROM − 7 200 − 900.
    let unknown = |at| View {
        ways: false,
        ..View::at_home(at)
    };
    assert_eq!(due(&unknown(FROM - 8_100), commute), None);
    assert_eq!(due(&unknown(FROM - 8_099), commute), Some(place(CAFE)));
}

#[test]
fn a_due_commute_asks_every_seed_to_walk_there_before_answering_a_line() {
    let t = FROM - 600;
    let addressed = View {
        heard: vec![line(t - 10)],
        ..View::at_home(t)
    };
    for seed in 0..SEEDS {
        let decided = controller(seed, Commute::default())
            .decide(&addressed.build())
            .expect("a request");
        assert_eq!(
            walks_into(&decided),
            Some(place(CAFE)),
            "seed {seed}: no draw decides it"
        );
    }
    // After replies: some seed answers the line first.
    let after = Commute {
        precedence: Precedence::AfterReplies,
        ..Commute::default()
    };
    let replied = (0..SEEDS)
        .filter_map(|seed| controller(seed, after).decide(&addressed.build()))
        .filter(|request| *request.action_type() == Talk::ACTION_TYPE)
        .count();
    assert!(replied > 0, "after-replies answers first: {replied}");
}

#[test]
fn on_the_way_nothing_redirects_the_walk() {
    // On the street, walking to the café: only a line may be answered between strides.
    let on_the_way = View {
        here: 2,
        walking_to: Some(CAFE),
        heard: vec![line(FROM - 610)],
        ..View::at_home(FROM - 600)
    };
    for seed in 0..SEEDS {
        let decided = controller(seed, Commute::default()).decide(&on_the_way.build());
        assert!(
            decided
                .as_ref()
                .is_none_or(|request| *request.action_type() == Talk::ACTION_TYPE),
            "seed {seed}: {decided:?}"
        );
    }
}

#[test]
fn with_no_punctual_part_every_decision_is_what_it_was() {
    // I-LE-4: the policy is inert where nothing is punctual.
    for at in (FROM - 4 * 3_600..FROM + 3_600).step_by(300) {
        let view = View {
            punctual: false,
            heard: vec![line(at - 10)],
            ..View::at_home(at)
        };
        let observation = view.build();
        for seed in 0..SEEDS {
            assert_eq!(
                controller(seed, Commute::default()).decide(&observation),
                PacedRuleController::new(seed, seconds(PACE)).decide(&observation),
                "seed {seed} at {at}"
            );
        }
    }
}

#[test]
fn the_policy_decodes_with_defaults_and_refuses_out_of_bounds_by_name() {
    let decoded: Commute = serde_json::from_value(json!({})).expect("defaults");
    assert_eq!(decoded, Commute::default());
    let decoded: Commute = serde_json::from_value(
        json!({ "mode": "at-boundary", "slack": 0, "precedence": "after-replies" }),
    )
    .expect("decodes");
    assert_eq!(
        (decoded.mode, decoded.slack, decoded.precedence),
        (Mode::AtBoundary, 0, Precedence::AfterReplies)
    );
    for (wrong, says) in [
        (json!({ "slack": 2_001 }), "'slack' is 0 … 2000, not 2001"),
        (
            json!({ "cap_minutes": 0 }),
            "'cap_minutes' is 15 … 480, not 0",
        ),
        (
            json!({ "margin_minutes": 61 }),
            "'margin_minutes' is 0 … 60",
        ),
        (json!({ "mode": "early" }), "unknown variant `early`"),
        (json!({ "lead": 3 }), "unknown field `lead`"),
    ] {
        let error = serde_json::from_value::<Commute>(wrong.clone()).expect_err("refused");
        assert!(error.to_string().contains(says), "{wrong}: {error}");
    }
}

/// S35 N-i §2.1 rule 1, the agenda walk in `rule`: away from home (the part in force) with the café shift
/// ahead, but not yet due, the walk home would not fit before the shift (no way home disclosed: the cap each
/// way). With `needs` disclosed, every seed that follows its agenda heads for the café instead; without
/// `needs`, it heads home as before (I-Nc-1).
#[test]
fn the_agenda_walk_yields_to_a_shift_it_would_make_late_only_where_needs_are_disclosed() {
    let commute = Commute::default();
    let lead = commute.lead(
        Some(&Way {
            place: place(CAFE),
            doors: 1,
            length: Millimetres::new(LENGTH),
            tags: Vec::new(),
        }),
        WALKING_SPEED,
    );
    let at = FROM - lead - 2 * PACE;
    let view = |needs: bool| View {
        here: 30,
        needs,
        ..View::at_home(at)
    };
    assert_eq!(
        due(&view(true), commute),
        None,
        "the commute is not yet due"
    );
    let heads = |needs: bool| -> Vec<PlaceId> {
        let observation = view(needs).build();
        (0..SEEDS)
            .filter_map(|seed| controller(seed, commute).decide(&observation))
            .filter_map(|request| walks_into(&request))
            .collect()
    };
    let with = heads(true);
    assert!(
        !with.is_empty() && with.iter().all(|to| *to == place(CAFE)),
        "{with:?}"
    );
    let without = heads(false);
    assert!(
        !without.is_empty() && without.iter().all(|to| *to == place(HOME)),
        "{without:?}"
    );
}

/// S35 N-i §2.1 rule 1 (red team S1), `rule`: late for a shift in force (03:00 – 12:00 at place 41) that I have
/// not reached, with the café's punctual part pending but not yet due, every seed that follows its agenda heads
/// for the shift — an unreached obligation in force outranks a later part (and the agenda's home).
#[test]
fn an_unreached_obligation_in_force_outranks_a_later_part() {
    let commute = Commute::default();
    let lead = commute.lead(
        Some(&Way {
            place: place(CAFE),
            doors: 1,
            length: Millimetres::new(LENGTH),
            tags: Vec::new(),
        }),
        WALKING_SPEED,
    );
    let view = View {
        here: 30,
        needs: true,
        job: Some((41, "03:00", "12:00")),
        ..View::at_home(FROM - lead - 2 * PACE)
    };
    let observation = view.build();
    let heads: Vec<PlaceId> = (0..SEEDS)
        .filter_map(|seed| controller(seed, commute).decide(&observation))
        .filter_map(|request| walks_into(&request))
        .collect();
    assert!(
        !heads.is_empty() && heads.iter().all(|to| *to == place(41)),
        "{heads:?}"
    );
}

/// §2.1 rule 1 at a door: heading for a door on the way to my agenda's place goes to the shift I have not
/// reached, as the agenda band does. Only the seeds past the agenda band are read, because that band
/// would hide a door that leads home (it goes to the shift on nine consults in ten).
#[test]
fn a_door_leads_to_an_unreached_obligation_and_not_to_the_agenda() {
    let view = View {
        here: 30,
        needs: true,
        job: Some((41, "03:00", "12:00")),
        ..View::at_home(FROM - 2 * 3_600)
    };
    let observation = view.build();
    let agenda_band = chance_ppm(FOLLOWS_AGENDA, seconds(PACE));
    let doors: Vec<PlaceId> = (0..4_096)
        .filter(|seed| Draw::new(*seed, &observation).ppm(JOINT_DRAW) >= agenda_band)
        .filter_map(|seed| controller(seed, Commute::default()).decide(&observation))
        .filter_map(|request| walks_into(&request))
        .filter(|to| *to != place(30))
        .collect();
    assert!(
        !doors.is_empty() && doors.iter().all(|to| *to == place(41)),
        "{doors:?}"
    );
}
