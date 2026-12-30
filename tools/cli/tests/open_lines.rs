//! A line said while I am talking to somebody else can still be answered (`docs/decisions/ARC-429.md`, issue #888),
//! for `rule` and for `motivated`, in a small world of its own: a quay, four people, no town.
//!
//! The kernel, `presence` and `conversation` are the real ones, and so are the two models. The host is played here: it
//! consults a seat on a lattice and at [`occasion_instant`] of every fact, in the order of a roster. So what a person
//! is told about their own conversations, and what a model makes of it, are judged together.
//!
//! The oracle of "would this line be answered at all" is the same line said to somebody who is free, under the same
//! seed: the yes or no belongs to the line, so it must be the same however long the listener was busy.
//!
//! ```text
//! ivan ──THREE──▶ wes        t 0 … 3      ivan speaks to wes, who only listens, and listening holds no floor
//! wes ──SEVEN──▶ dora        t 1 … 8      so wes begins a line of his own; ivan's ends while he speaks
//!                            t 8          dora is asked, and has the first turn
//!                            t 9          wes is asked, and may answer ivan
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use mineworld_contracts::{
    Action, ActionId, ActionIntent, ActionRecord, ActionResult, EntityId, EntityKey, EntityType,
    Event, EventEnvelope, Location, PersonId, PlaceId, Rejection, SimDuration, Tag, Tags,
    Visibility, WorldTime,
};
use mineworld_conversation::{
    ConversationSystem, EndConversation, Spoke, Talk, Utterance, max_line_duration,
};
use mineworld_decision::{Catalog, Consult, SeatModel, Seed, occasion_instant, occasion_lookback};
use mineworld_installed_models::AVAILABLE;
use mineworld_kernel::{Emission, World};
use mineworld_presence::{PerceptionProvider, PresenceSystem, arrival, observe};
use mineworld_sdk::interactions::{self, InteractionSection, Section, SectionConfigured};
use serde::Deserialize;

const GENESIS: i64 = 36_000;
const SEEDS: u64 = 64;
/// A lattice that never falls into a test.
const NEVER: i64 = 900;
/// One word: the 1 s minimum.
const ONE: &str = "ahoy";
/// Nine words, 2.8 s: 3 s.
const THREE: &str = "the ferry will not come before the evening tide";
/// Twenty-two words, 6.8 s: 7 s.
const SEVEN: &str = "we hauled the nets in before dawn and there was not one herring in them so \
                     we went out again after breakfast";
/// This world's own silence gap, not the default 300 s.
const GAP: i64 = 40;
const SECTION: &str = r#"{ "parameters": [ { "gap": 40 } ] }"#;
/// The same, and nobody keeps what somebody hoarse says.
const HOARSE: &str = r#"{ "parameters": [ { "gap": 40 } ],
    "consequences": [ { "fact": "spoke", "actor": "hoarse", "remember": false } ] }"#;

/// What the script makes somebody do, at an instant after genesis.
#[derive(Clone, Copy)]
enum Do {
    Say(&'static str, &'static str, &'static str),
    /// Takes leave without words.
    Leave(&'static str, &'static str),
}

struct Play {
    model: Arc<dyn SeatModel>,
    /// The people, in the order of the roster: who is asked first at one instant.
    roster: [&'static str; 4],
    /// Whose seat the model decides; the others only do what the script says.
    deciding: &'static [&'static str],
    section: &'static str,
    script: Vec<(i64, Do)>,
    pace: i64,
    until: i64,
}

/// One line said: when, by whom, to whom, the words, and when it ended.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Line {
    at: i64,
    by: &'static str,
    to: &'static str,
    said: String,
    until: i64,
}

impl Play {
    fn new(model: &Arc<dyn SeatModel>, script: &[(i64, Do)]) -> Self {
        Self {
            model: Arc::clone(model),
            roster: ["wes", "dora", "ivan", "alice"],
            deciding: &["wes"],
            section: SECTION,
            script: script.to_vec(),
            pace: NEVER,
            until: 60,
        }
    }

    fn roster(self, roster: [&'static str; 4]) -> Self {
        Self { roster, ..self }
    }

    fn deciding(self, deciding: &'static [&'static str]) -> Self {
        Self { deciding, ..self }
    }

    fn section(self, section: &'static str) -> Self {
        Self { section, ..self }
    }

    fn pace(self, pace: i64) -> Self {
        Self { pace, ..self }
    }

    /// Plays it under `seed`: every line said, or `None` when somebody said a word of their own accord (a greeting is a
    /// chance per hour, so nearly always nobody does).
    fn run(&self, seed: u64) -> Option<Vec<Line>> {
        let (mut world, ids) = quay(&self.roster, self.section);
        let names: BTreeMap<EntityId, &'static str> =
            self.roster.iter().map(|name| (ids[name], *name)).collect();
        // Everybody was asked as the play began.
        let mut last = [0; 4];
        let mut owed: BTreeSet<(i64, usize)> = BTreeSet::new();
        let mut next = 1;
        let mut lines = Vec::new();
        for now in 0..=self.until {
            let at = WorldTime::from_seconds(GENESIS + now);
            let _due = world.advance_to(at).expect("advances");
            let mut facts: Vec<EventEnvelope> = Vec::new();
            let mut ask = |world: &mut World, actor, target, record| {
                let intent = ActionIntent::new(ActionId::from_raw(next), actor, record, at)
                    .with_target(target);
                next += 1;
                let dispatched = world.dispatch(&intent, at).expect("answers");
                let accepted = matches!(dispatched.result(), ActionResult::Accepted { .. });
                (accepted, dispatched.events().to_vec())
            };
            for (_, act) in self.script.iter().filter(|(when, _)| *when == now) {
                let (by, to, record) = match act {
                    Do::Say(by, to, words) => (by, to, line_of(words)),
                    Do::Leave(by, to) => (by, to, encoded(&EndConversation::new(None))),
                };
                let (accepted, stated) = ask(&mut world, ids[by], ids[to], record);
                assert!(accepted, "the script's act at {now} is allowed");
                facts.extend(stated);
            }
            if now % self.pace == 0 && now > 0 {
                owed.extend((0..4).map(|seat| (now, seat)));
            }
            loop {
                for fact in facts.drain(..) {
                    for (seat, name) in self.roster.iter().enumerate() {
                        if let Some(due) = occasion_instant(&*self.model, ids[name], &fact) {
                            owed.insert((due.seconds() - GENESIS, seat));
                        }
                    }
                    if let Some(spoke) = spoken(&fact) {
                        lines.push(Line {
                            at: now,
                            by: names[&spoke.speaker().entity_id()],
                            to: names[&spoke.listener().entity_id()],
                            said: spoke.utterance().as_str().to_owned(),
                            until: spoke.until().seconds() - GENESIS,
                        });
                    }
                }
                let Some(&(due, seat)) = owed.first() else {
                    break;
                };
                assert!(due >= now, "nothing is asked late");
                if due > now {
                    break;
                }
                owed.remove(&(due, seat));
                if !self.deciding.contains(&self.roster[seat]) {
                    continue;
                }
                let me = ids[self.roster[seat]];
                let providers: [&dyn PerceptionProvider; 2] =
                    [&PresenceSystem, &ConversationSystem];
                let seen = observe(&world, me, at, &providers);
                let request = self.model.decide(&Consult {
                    seed: Seed::new(seed),
                    elapsed: SimDuration::from_seconds(now - last[seat]),
                    period: SimDuration::from_seconds(self.pace),
                    observation: &seen,
                });
                last[seat] = now;
                // Nobody can walk here, so an act that is at nobody has no effect.
                if let Some((request, target)) =
                    request.and_then(|request| request.target().map(|target| (request, target)))
                {
                    let (_, stated) = ask(&mut world, me, target, request.payload().clone());
                    if stated
                        .iter()
                        .filter_map(spoken)
                        .any(|line| !line.utterance().as_str().starts_with("I remember you"))
                    {
                        return None;
                    }
                    facts.extend(stated);
                }
            }
        }
        Some(lines)
    }
}

/// The four people within a voice's reach of each other, dora hoarse, and conversation configured by `section`.
fn quay(roster: &[&'static str; 4], section: &str) -> (World, BTreeMap<&'static str, EntityId>) {
    let mut world = World::new();
    world.install(PresenceSystem).expect("presence installs");
    world
        .install(ConversationSystem)
        .expect("conversation installs");
    let quay = world
        .create_entity(EntityKey::new("quay").expect("a key"), EntityType::Place)
        .expect("created");
    let quay = Location::in_place(PlaceId::new(quay, EntityType::Place).expect("a place"));
    let classes =
        serde_json::from_str(r#"[ { "class": "hoarse", "of": "person", "tag": "hoarse" } ]"#)
            .expect("classes");
    let section: Section<ConversationSystem> =
        Section::deserialize(&mut serde_json::Deserializer::from_str(section)).expect("decodes");
    let resolved = interactions::resolve(&section, &classes).expect("resolves");
    let mut facts = vec![Emission::new::<SectionConfigured<ConversationSystem>>(
        <ConversationSystem as InteractionSection>::encode(&resolved),
        Visibility::SystemInternal,
    )];
    let mut ids = BTreeMap::new();
    for name in roster {
        let tag = if *name == "dora" { "hoarse" } else { "sailor" };
        let id = world
            .create_authored_entity(
                EntityKey::new(*name).expect("a key"),
                EntityType::Person,
                Tags::new([Tag::new(tag).expect("a tag")]),
                None,
            )
            .expect("created");
        let person = PersonId::new(id, EntityType::Person).expect("a person");
        facts.push(arrival(&world.read(), person, quay).expect("admitted"));
        ids.insert(*name, id);
    }
    world
        .genesis(WorldTime::from_seconds(GENESIS), facts)
        .expect("begins");
    (world, ids)
}

fn encoded<A: Action + serde::Serialize>(action: &A) -> ActionRecord {
    ActionRecord::new::<A>(serde_json::to_vec(action).expect("encodes"))
}

fn line_of(words: &str) -> ActionRecord {
    encoded(&Talk::new(Utterance::new(words).expect("an utterance")))
}

fn spoken(fact: &EventEnvelope) -> Option<Spoke> {
    let bytes = fact.payload().payload_for::<Spoke>().ok()?;
    Some(serde_json::from_slice(bytes).expect("it decodes"))
}

/// `rule`, and `motivated` with a threshold that is the same whatever it feels: a no stays a no.
fn models() -> Vec<(&'static str, Arc<dyn SeatModel>)> {
    let found = |id: &str| {
        *AVAILABLE
            .iter()
            .find(|model| model.id() == id)
            .expect("installed")
    };
    let decoded = |id: &str, parameters: &str| {
        let decoded = found(id)
            .decode(&mut serde_json::Deserializer::from_str(parameters))
            .expect("decodes");
        Arc::clone(decoded.model())
    };
    vec![
        ("rule", decoded("rule", "{}")),
        (
            "motivated",
            decoded("motivated", r#"{ "reply_floor": 700 }"#),
        ),
    ]
}

/// When `by` answered `to` quoting `words`.
fn answers(lines: &[Line], by: &str, to: &str, words: &str) -> Vec<i64> {
    let opening = format!("I remember you. You said \"{}", first_words(words));
    lines
        .iter()
        .filter(|line| line.by == by && line.to == to && line.said.starts_with(&opening))
        .map(|line| line.at)
        .collect()
}

/// A quotation is cut at 80 characters.
fn first_words(words: &str) -> String {
    words.chars().take(80).collect()
}

/// Seed by seed: what `busy` and `free` played, where neither was disturbed by a word of somebody's own accord.
fn beside(busy: &Play, free: &Play) -> Vec<(Vec<Line>, Vec<Line>)> {
    let pairs: Vec<_> = (0..SEEDS)
        .filter_map(|seed| Some((busy.run(seed)?, free.run(seed)?)))
        .collect();
    assert!(pairs.len() > 32, "undisturbed: {}", pairs.len());
    pairs
}

/// How often each verdict occurred, so that no equality below holds of nothing.
fn both_occur(verdicts: &[bool]) {
    assert!(verdicts.contains(&true), "some seed answers");
    assert!(verdicts.contains(&false), "some seed lets it pass");
}

const WES_BUSY: [(i64, Do); 2] = [
    (0, Do::Say("ivan", "wes", THREE)),
    (1, Do::Say("wes", "dora", SEVEN)),
];

/// Ivan's line and mine end in the same second.
const BOTH_END: [(i64, Do); 2] = [
    (0, Do::Say("ivan", "wes", THREE)),
    (0, Do::Say("wes", "dora", THREE)),
];

/// The first case of #888, turned round. Whoever stands first in the roster, whom I spoke to and who waited for me both
/// get what a free listener would have given them, and mine comes one second after my own line. When ivan's line ends in
/// the very second mine does, dora has the first turn: I wait that second out, unless she was asked before me and has
/// begun to answer. Mutants: today's one instant per line; the consult at the end of my own line itself; ivan taken up
/// in that second; the instant in the draw.
#[test]
fn a_line_that_ended_while_i_spoke_is_answered_as_if_i_had_been_free() {
    for (id, model) in models() {
        for (script, mine, turn) in [(WES_BUSY, SEVEN, 9), (BOTH_END, THREE, 4)] {
            for roster in [
                ["wes", "dora", "ivan", "alice"],
                ["dora", "ivan", "alice", "wes"],
            ] {
                let play = |script: &[(i64, Do)]| {
                    Play::new(&model, script)
                        .roster(roster)
                        .deciding(&["wes", "dora"])
                };
                let (busy, free, spoken_to) =
                    (play(&script), play(&script[..1]), play(&script[1..]));
                let mut verdicts = Vec::new();
                for (busy, free) in beside(&busy, &free) {
                    let would = answers(&free, "wes", "ivan", THREE);
                    let did = answers(&busy, "wes", "ivan", THREE);
                    verdicts.push(!would.is_empty());
                    if !would.is_empty() {
                        assert_eq!(would, [3], "{id}: free, at the end of the line");
                    }
                    // Asked before me, she has had her turn when she began as my line ended.
                    let had_her_turn = busy
                        .iter()
                        .any(|line| line.by == "dora" && line.at == 3 && turn == 4);
                    let turn = if roster[0] == "dora" && had_her_turn {
                        3
                    } else {
                        turn
                    };
                    assert_eq!(
                        did,
                        if would.is_empty() { vec![] } else { vec![turn] },
                        "{id}, {roster:?}: {busy:?}"
                    );
                }
                both_occur(&verdicts);
                // Dora has the first turn: what she would have said with nobody else about, she says.
                let mut verdicts = Vec::new();
                for (busy, alone) in beside(&busy, &spoken_to) {
                    let would = answers(&alone, "dora", "wes", mine);
                    verdicts.push(!would.is_empty());
                    assert_eq!(
                        answers(&busy, "dora", "wes", mine),
                        would,
                        "{id}, {roster:?}: {busy:?}"
                    );
                }
                both_occur(&verdicts);
            }
        }
    }
}

/// When my own line ended is read from my conversation with the person I spoke to: its latest line is mine, or, once they
/// have answered, theirs, which began at that end or later, for two lines of one pair never overlap. Whoever speaks to me
/// next, and when, ivan is answered at the same instant. An answer 12 s later marks a later instant than the true end;
/// by then he has been considered at the true end, and the same draw follows. Mutant: her answer hides the end of mine.
#[test]
fn whoever_speaks_to_me_next_the_end_of_my_own_line_is_seen() {
    for (id, model) in models() {
        let undisturbed = Play::new(&model, &WES_BUSY);
        for (at, by, words) in [
            (8, "dora", ONE),
            (8, "dora", THREE),
            (20, "dora", ONE),
            (8, "alice", ONE),
            (8, "alice", THREE),
        ] {
            let mut script = WES_BUSY.to_vec();
            script.push((at, Do::Say(by, "wes", words)));
            let spoken_to = Play::new(&model, &script);
            let mut verdicts = Vec::new();
            for (next, alone) in beside(&spoken_to, &undisturbed) {
                let expected = answers(&alone, "wes", "ivan", THREE);
                verdicts.push(expected == [9]);
                assert_eq!(
                    answers(&next, "wes", "ivan", THREE),
                    expected,
                    "{id}, {by} at {at}: {next:?}"
                );
            }
            both_occur(&verdicts);
        }
    }
}

/// Nobody can begin to speak to me in the middle of my line, whoever they are: the world refuses it. So a line that waits
/// for me began before mine, and a third person's line is never taken for the end of mine.
#[test]
fn nobody_begins_to_speak_to_me_while_i_speak() {
    let (mut world, ids) = quay(&["wes", "dora", "ivan", "alice"], SECTION);
    let mut say = |action, by: &str, to: &str, words: &str, after: i64| {
        let at = WorldTime::from_seconds(GENESIS + after);
        let _due = world.advance_to(at).expect("advances");
        let intent = ActionIntent::new(ActionId::from_raw(action), ids[by], line_of(words), at)
            .with_target(ids[to]);
        world
            .dispatch(&intent, at)
            .expect("answers")
            .result()
            .clone()
    };
    let accepted = |result| matches!(result, ActionResult::Accepted { .. });
    assert!(accepted(say(1, "wes", "dora", SEVEN, 1)));
    for (action, by) in [(2, "ivan"), (3, "dora")] {
        assert_eq!(
            say(action, by, "wes", ONE, 4),
            ActionResult::Rejected(Rejection::Busy),
            "{by}, in the middle of wes's line"
        );
    }
    assert!(accepted(say(4, "ivan", "wes", ONE, 8)), "once it is over");
}

/// What I answered, and what I let pass, does not come up again, though I speak to somebody else while ivan's line could
/// still be answered. Mutants: an answered line taken for open; a new draw at each look.
#[test]
fn a_line_i_answered_or_let_pass_is_not_taken_up_again() {
    for (id, model) in models() {
        let mut script = WES_BUSY.to_vec();
        script.push((25, Do::Say("wes", "alice", ONE)));
        script.push((30, Do::Say("wes", "alice", ONE)));
        let speaks_again = Play::new(&model, &script);
        let free = Play::new(&model, &WES_BUSY[..1]);
        let mut verdicts = Vec::new();
        for (again, free) in beside(&speaks_again, &free) {
            let would = answers(&free, "wes", "ivan", THREE);
            verdicts.push(!would.is_empty());
            assert_eq!(
                answers(&again, "wes", "ivan", THREE),
                if would.is_empty() { vec![] } else { vec![9] },
                "{id}: {again:?}"
            );
        }
        both_occur(&verdicts);
    }
}

/// The second case of #888, turned round, and the order: of the lines that wait, the one that ended first is answered
/// first, then the lower id; and a "no" to one does not use up the next. Mutant: the lowest id first; stopping at the
/// first line.
#[test]
fn those_who_wait_are_answered_in_the_order_in_which_their_lines_ended() {
    let two_at_once = [
        (0, Do::Say("ivan", "wes", ONE)),
        (0, Do::Say("alice", "wes", ONE)),
    ];
    // Ivan has the lower id; alice's line ends first, though he began first.
    let three = [
        (0, Do::Say("ivan", "wes", THREE)),
        (1, Do::Say("alice", "wes", ONE)),
        (1, Do::Say("wes", "dora", SEVEN)),
    ];
    for (id, model) in models() {
        for (script, words, first, then) in [
            (&two_at_once[..], ONE, "ivan", "alice"),
            (&three[..], THREE, "alice", "ivan"),
        ] {
            let play = Play::new(&model, script);
            let one_at_a_time = |who: &str| {
                let alone: Vec<(i64, Do)> = script
                    .iter()
                    .filter(|(_, act)| matches!(act, Do::Say(by, ..) if *by == who))
                    .copied()
                    .collect();
                Play::new(&model, &alone)
            };
            let (first_alone, then_alone) = (one_at_a_time(first), one_at_a_time(then));
            let (firsts, thens) = if words == ONE {
                (ONE, ONE)
            } else {
                (ONE, THREE)
            };
            let mut seen = [0; 4];
            for seed in 0..SEEDS {
                let (Some(all), Some(a), Some(b)) =
                    (play.run(seed), first_alone.run(seed), then_alone.run(seed))
                else {
                    continue;
                };
                let (a, b) = (
                    !answers(&a, "wes", first, firsts).is_empty(),
                    !answers(&b, "wes", then, thens).is_empty(),
                );
                seen[usize::from(a) * 2 + usize::from(b)] += 1;
                let (to_first, to_then) = (
                    answers(&all, "wes", first, firsts),
                    answers(&all, "wes", then, thens),
                );
                assert_eq!(
                    (to_first.len(), to_then.len()),
                    (usize::from(a), usize::from(b)),
                    "{id}: {all:?}"
                );
                if a && b {
                    assert!(to_first < to_then, "{id}: {all:?}");
                }
            }
            assert!(
                seen[1] > 0 && seen[2] > 0 && seen[3] > 0,
                "{id}: one, the other and both occur: {seen:?}"
            );
        }
    }
}

/// How long a line stays open is this world's own gap of silence. My line ends 39 s or 41 s after ivan's; what I let the
/// world close, or he left, I do not take up. Mutants: the default gap, or five minutes, in the code; a line open for ever.
#[test]
fn a_line_is_open_as_long_as_the_conversation_runs_and_no_longer() {
    // 193 words a minute: n words last ceil(n * 60 / 193) seconds.
    let words = |seconds: i64| -> &'static str {
        let n = usize::try_from(seconds * 193 / 60).expect("positive");
        Box::leak(vec!["ho"; n].join(" ").into_boxed_str())
    };
    // Ivan's line ends at 1, so his conversation with wes ends at 1 + GAP + 1.
    for (id, model) in models() {
        for (ends, open) in [(GAP, true), (GAP + 2, false)] {
            let busy = Play::new(
                &model,
                &[
                    (0, Do::Say("ivan", "wes", ONE)),
                    (0, Do::Say("wes", "dora", words(ends))),
                ],
            );
            let answered = (0..SEEDS)
                .filter_map(|seed| busy.run(seed))
                .map(|lines| {
                    assert_eq!(lines[1].until, ends, "the line lasts as long as meant");
                    answers(&lines, "wes", "ivan", ONE)
                })
                .filter(|answered| !answered.is_empty())
                .collect::<Vec<_>>();
            assert_eq!(!answered.is_empty(), open, "{id}, my line ends at {ends}");
            assert!(
                answered.iter().all(|at| *at == [ends + 1]),
                "{id}: {answered:?}"
            );
        }
        let mut left = WES_BUSY.to_vec();
        left.push((5, Do::Leave("ivan", "wes")));
        let left = Play::new(&model, &left);
        for lines in (0..SEEDS).filter_map(|seed| left.run(seed)) {
            assert!(
                answers(&lines, "wes", "ivan", THREE).is_empty(),
                "{id}: he has left: {lines:?}"
            );
        }
    }
}

/// How often I am asked besides makes no difference: once, and at the same instant. A consult every second falls into
/// ivan's line, into mine, at its end and after it. Mutant: the window counted from the end of ivan's line alone.
#[test]
fn whatever_the_pace_the_line_is_answered_at_the_same_instant() {
    for (id, model) in models() {
        let seldom = Play::new(&model, &WES_BUSY);
        for pace in [1, 3, 60] {
            let often = Play::new(&model, &WES_BUSY).pace(pace);
            let mut verdicts = Vec::new();
            for (often, seldom) in beside(&often, &seldom) {
                let expected = answers(&seldom, "wes", "ivan", THREE);
                verdicts.push(!expected.is_empty());
                assert_eq!(
                    answers(&often, "wes", "ivan", THREE),
                    expected,
                    "{id}, every {pace} s: {often:?}"
                );
            }
            both_occur(&verdicts);
        }
    }
}

/// A line I heard and do not keep looks like one of mine. Then nobody's line is lost by it, and none is answered twice:
/// dora, whose words nobody keeps, speaks to me before the end of ivan's line, or across it. Mutant: a line that is
/// still being said taken for the end of mine.
#[test]
fn a_line_i_do_not_keep_costs_nobody_an_answer() {
    for (id, model) in models() {
        let free = Play::new(&model, &WES_BUSY[..1]).section(HOARSE);
        for (when, words) in [(1, SEVEN), (0, ONE), (2, THREE)] {
            let mut script = vec![(when, Do::Say("dora", "wes", words)), WES_BUSY[0]];
            script.sort_by_key(|(at, _)| *at);
            let beside_her = Play::new(&model, &script).section(HOARSE);
            let mut verdicts = Vec::new();
            for (both, free) in beside(&beside_her, &free) {
                let expected = answers(&free, "wes", "ivan", THREE);
                verdicts.push(!expected.is_empty());
                assert_eq!(
                    answers(&both, "wes", "ivan", THREE),
                    expected,
                    "{id}, dora at {when}: {both:?}"
                );
            }
            both_occur(&verdicts);
        }
    }
}

/// A resumed run looks back far enough for both who are asked because of a line: whoever heard it, and whoever said
/// it, a second later. Mutant: the look-back not grown.
#[test]
fn a_resume_finds_the_longest_line_that_still_owes_a_consult() {
    let (mut world, ids) = quay(&["wes", "dora", "ivan", "alice"], SECTION);
    let longest = max_line_duration(&world.read());
    let at = WorldTime::from_seconds(GENESIS + 1);
    let words = vec!["ho"; usize::try_from(longest.seconds() * 193 / 60).expect("positive")];
    let mut said = words.join(" ");
    said.truncate(mineworld_conversation::UTTERANCE_MAX_BYTES);
    let intent = ActionIntent::new(
        ActionId::from_raw(1),
        ids["wes"],
        line_of(said.trim_end()),
        at,
    )
    .with_target(ids["dora"]);
    let _due = world.advance_to(at).expect("advances");
    let dispatched = world.dispatch(&intent, at).expect("answers");
    let fact = dispatched
        .events()
        .iter()
        .find(|fact| *fact.event_type() == Spoke::EVENT_TYPE)
        .expect("said");
    let lasts = spoken(fact).expect("a line").until().seconds() - at.seconds();
    for (id, model) in models() {
        let asked = |who: &str| {
            occasion_instant(&*model, ids[who], fact).map(|due| due.seconds() - at.seconds())
        };
        assert_eq!(asked("dora"), Some(lasts), "{id}");
        assert_eq!(asked("wes"), Some(lasts + 1), "{id}");
        assert_eq!(
            asked("ivan"),
            None,
            "{id}: a line overheard concerns nobody"
        );
        let back = occasion_lookback(SimDuration::from_seconds(lasts)).seconds();
        assert!(back > lasts, "{id}: {back} s back for a line of {lasts} s");
    }
}
