//! `drive` on `cognition/drive/tests/worlds/pair-town`, stopped and resumed anywhere, and watched
//! (`pr-mt2-drive-occasions.md` T-2, T-3, T-10, T-12, T-13 part 2; `ARC-398`).
//!
//! `tools/cli/tests/drive_cadence.rs` runs the same world through the binary, which stops only at a midnight. Here a
//! run ends at any second or dies at any consult, and each seat's model and the scheduling channel are wrapped, so
//! that a test sees every Observation, every request and every instant the channel named.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use mineworld_contracts::{ActionRequest, EntityId, EventEnvelope, SimDuration, WorldTime};
use mineworld_decision::{Consult, Lattice, ModelId, Occasions, PerHour, SeatModel, Takes};
use mineworld_kernel::WorldRead;
use mineworld_presence::occasion::OccasionProvider;
use mineworld_worldpack::{PackRoots, WorldPack};
use serde_json::Value;

use super::occasion_tests::{assert_same, count, facts, log, run_to, scratch};
use crate::decisions::{DecisionArgs, resolve};

const PAIR: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../cognition/drive/tests/worlds/pair-town"
);
const ENTITIES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../entities");

const HOUR: i64 = 3_600;

/// From 07:00 to 09:00 the next morning: a day of meals and gatherings, a night, and the next breakfast.
const SPAN: i64 = 26 * HOUR;

const OFF: (i64, Lattice) = (900, Lattice::Off);

/// One consult of a seat's model.
struct Asked {
    at: i64,
    who: EntityId,
    saw: Value,
    request: Option<ActionRequest>,
}

/// Somebody who puts down whatever they hold and does nothing else: the only way food comes to lie in a place.
struct Leaver(ModelId);

impl SeatModel for Leaver {
    fn id(&self) -> &ModelId {
        &self.0
    }

    fn decide(&self, consult: &Consult<'_>) -> Option<ActionRequest> {
        let seen = consult.observation;
        let mut offers = seen.affordances().iter();
        let offer =
            offers.find(|it| it.action_type().as_str() == "put-down" && it.is_available())?;
        offer.request(seen.observer(), |payload| {
            serde_json::to_vec(payload).expect("encodes")
        })
    }

    fn lines_counted(&self) -> usize {
        0
    }

    fn in_a_world(&self, _: SimDuration, _: &Takes<'_>) -> Option<Arc<dyn SeatModel>> {
        None
    }

    fn busiest_draw(&self) -> PerHour {
        PerHour::ZERO
    }

    fn addressed(&self, _: EntityId, _: &EventEnvelope) -> Option<WorldTime> {
        None
    }

    fn occasions(&self) -> Occasions {
        Occasions::Perceived
    }

    fn lattice(&self) -> Lattice {
        Lattice::Off
    }
}

/// What a run let its watcher see.
#[derive(Default)]
struct Watch {
    asked: Mutex<Vec<Asked>>,
    /// Every instant the channel named.
    named: Mutex<BTreeSet<i64>>,
    /// The process dies at this consult.
    dies_at: Option<usize>,
}

impl Watch {
    fn dying(at: usize) -> Arc<Self> {
        Arc::new(Self {
            dies_at: Some(at),
            ..Self::default()
        })
    }
}

/// A seat's own model, watched.
struct Watched(Arc<dyn SeatModel>, Arc<Watch>);

impl SeatModel for Watched {
    fn id(&self) -> &ModelId {
        self.0.id()
    }

    fn decide(&self, consult: &Consult<'_>) -> Option<ActionRequest> {
        let request = self.0.decide(consult);
        let seen = consult.observation;
        let mut asked = self.1.asked.lock().expect("no consult panicked before");
        asked.push(Asked {
            at: seen.at().seconds(),
            who: seen.observer(),
            saw: serde_json::to_value(seen).expect("an observation encodes"),
            request: request.clone(),
        });
        assert!(self.1.dies_at != Some(asked.len()), "the process dies here");
        request
    }

    fn lines_counted(&self) -> usize {
        self.0.lines_counted()
    }

    fn in_a_world(&self, _: SimDuration, _: &Takes<'_>) -> Option<Arc<dyn SeatModel>> {
        None
    }

    fn busiest_draw(&self) -> PerHour {
        self.0.busiest_draw()
    }

    fn addressed(&self, observer: EntityId, fact: &EventEnvelope) -> Option<WorldTime> {
        self.0.addressed(observer, fact)
    }

    fn occasions(&self) -> Occasions {
        self.0.occasions()
    }

    fn lattice(&self) -> Lattice {
        self.0.lattice()
    }
}

/// A pack's part of the channel, watched.
struct Named(Box<dyn OccasionProvider>, Arc<Watch>);

impl OccasionProvider for Named {
    fn next_occasion(
        &self,
        world: &WorldRead<'_>,
        person: EntityId,
        after: WorldTime,
    ) -> Option<WorldTime> {
        let next = self.0.next_occasion(world, person, after)?;
        let mut named = self.1.named.lock().unwrap_or_else(PoisonError::into_inner);
        named.insert(next.seconds());
        Some(next)
    }
}

fn pack_at(town: &Path) -> Result<WorldPack, String> {
    let roots = PackRoots::new(vec![ENTITIES.into()], None).map_err(|error| error.to_string())?;
    WorldPack::read_with(town, &roots).map_err(|error| error.to_string())
}

/// Each seat's own model, watched: all of them `drive`.
fn watched(
    pack: &WorldPack,
    watch: &Arc<Watch>,
) -> Result<Vec<Option<Arc<dyn SeatModel>>>, String> {
    let resolved = resolve(pack, &DecisionArgs::default())?;
    let seats = 0..pack.seats().iter().count();
    let model = |k| {
        let model = Arc::clone(resolved.drives(k).expect("a drive seat").model());
        assert_eq!(model.id().as_str(), "drive");
        Some(Arc::new(Watched(model, Arc::clone(watch))) as Arc<dyn SeatModel>)
    };
    Ok(seats.map(model).collect())
}

/// Drives pair-town in `save` to `until` seconds after its genesis; the occasion lines.
fn driven(
    save: &Path,
    watch: &Arc<Watch>,
    cadence: (i64, Lattice),
    until: i64,
) -> Result<Vec<String>, String> {
    driven_in(Path::new(PAIR), save, watch, cadence, until)
}

/// [`driven`], in the town at `town`.
fn driven_in(
    town: &Path,
    save: &Path,
    watch: &Arc<Watch>,
    cadence: (i64, Lattice),
    until: i64,
) -> Result<Vec<String>, String> {
    let pack = pack_at(town)?;
    let models = watched(&pack, watch)?;
    let providers = pack
        .occasion_providers()
        .into_iter()
        .map(|it| Box::new(Named(it, Arc::clone(watch))) as Box<dyn OccasionProvider>)
        .collect();
    run_to(save, &pack, &models, providers, cadence, until)
}

fn seconds_of(facts: &[EventEnvelope], kind: &str) -> i64 {
    facts
        .iter()
        .find(|fact| fact.event_type().as_str() == kind)
        .unwrap_or_else(|| panic!("no {kind}"))
        .at()
        .seconds()
}

/// T-2, I-MT2-6: stopped in the middle of a gathering, of a walk and of a night, around a band crossing and other
/// instants only the channel names, or killed at a consult, `drive`'s world is the one never interrupted.
#[test]
fn a_drive_run_stopped_anywhere_is_the_uninterrupted_one() {
    let save = scratch("drive-whole");
    let watch = Arc::new(Watch::default());
    driven(&save, &watch, OFF, SPAN).expect("runs");
    let whole = log(&save);
    let history = facts(&whole);
    let genesis = history[0].at().seconds();
    let gathered = seconds_of(&history, "group-activity-started");
    let parted = seconds_of(&history, "group-activity-ended");
    let slept = seconds_of(&history, "fell-asleep");
    assert!(parted > gathered + 2, "a gathering lasts");

    let mut stops = vec![
        gathered,
        gathered + 1,
        gathered.midpoint(parted),
        parted,
        parted + 1,
        seconds_of(&history, "walk-started") + 5,
        slept,
        slept + 4 * HOUR,
        // A Process's wake and what it changes at one instant (F-MT2-34).
        seconds_of(&history, "woke"),
    ];
    // Consults no fact explains are the channel's: a word or a band crossing, a shop opening, an offer lapsing.
    // Those at which somebody then did something: losing one of them changes the world.
    let told: BTreeSet<i64> = history.iter().map(|fact| fact.at().seconds() + 1).collect();
    let asked = watch.asked.lock().expect("lives");
    let untold: BTreeSet<i64> = asked
        .iter()
        .filter(|it| it.request.is_some())
        .map(|it| it.at)
        .filter(|at| !told.contains(at) && *at > genesis + 3)
        .collect();
    assert!(untold.len() >= 4, "the channel is used: {untold:?}");
    for at in untold.iter().step_by(untold.len().div_ceil(4)) {
        stops.extend([at - 1, *at, at + 1]);
    }
    let consults = asked.len();
    drop(asked);
    for stop in stops {
        let save = scratch(&format!("drive-stopped-{stop}"));
        let quiet = Arc::new(Watch::default());
        driven(&save, &quiet, OFF, stop - genesis).expect("runs");
        driven(&save, &quiet, OFF, SPAN).expect("resumes");
        assert_same(&log(&save), &whole, &format!("stopped at {stop}"));
    }
    for at in [
        1,
        3,
        4,
        consults / 5,
        consults / 3,
        consults / 2,
        consults - 1,
    ] {
        let save = scratch(&format!("drive-killed-{at}"));
        let dying = Watch::dying(at);
        let died = std::panic::catch_unwind(|| driven(&save, &dying, OFF, SPAN));
        assert!(died.is_err(), "it lived past consult {at}");
        driven(&save, &Arc::new(Watch::default()), OFF, SPAN).expect("resumes");
        assert_same(&log(&save), &whole, &format!("killed at consult {at}"));
    }
}

/// T-10, P6: every 4 s, the closest three seats may be asked, lattice instants fall on facts of a Process's wake and
/// of an earlier seat's request at the same instant. Those consults are put off, and the facts are the same.
#[test]
fn a_consult_on_a_facts_own_instant_is_put_off() {
    let off = scratch("drive-latency-off");
    driven(&off, &Arc::new(Watch::default()), OFF, SPAN).expect("runs");
    let on = scratch("drive-latency-on");
    let watch = Arc::new(Watch::default());
    let lines = driven(&on, &watch, (4, Lattice::On), SPAN).expect("runs");
    assert_same(&log(&on), &log(&off), "every 4 s");
    assert!(count(&lines, "deferred") > 10, "{lines:?}");
}

/// #936: Bo leaves six sandwiches at Ivy's and Ed's. The café is shut from 07:30, nobody has any money, and no place is
/// one to look for company in, so they stay at home. Each takes a sandwich once hungry, and eats it. Ivy, whose hands
/// are full of candles, first puts one down.
#[test]
fn food_left_beside_a_hungry_person_is_picked_up_and_eaten() {
    let (history, _) = beside_food("drive-left", 6, true);
    for name in ["Ivy", "Ed"] {
        let who = person(&history, name);
        let moved = stated(&history, "items-transferred");
        let took = moved.iter().filter(|it| it["to"] == who).count();
        let put = moved.iter().filter(|it| it["from"] == who).count();
        let ate = stated(&history, "items-consumed")
            .iter()
            .filter(|it| it["holder"] == who)
            .count();
        assert_eq!((took, ate), (1, 1), "{name} took and ate");
        assert_eq!(put, usize::from(name == "Ivy"), "{name} put down");
    }
}

/// #936: two hungry people and one sandwich. Both grow hungry at the same second. The first takes it and eats it; the
/// second no longer sees it, asks for nothing, and is refused nothing.
#[test]
fn one_sandwich_beside_two_hungry_people_feeds_one_of_them() {
    let (history, watch) = beside_food("drive-one-left", 1, false);
    let people = ["Ivy", "Ed"].map(|name| person(&history, name));
    let asked = watch.asked.lock().expect("lives");
    let at_food = |it: &&Asked| {
        let act = it.request.as_ref().map(|it| it.action_type().as_str());
        matches!(act, Some("pick-up" | "put-down"))
    };
    let reached: Vec<&Asked> = asked.iter().filter(at_food).collect();
    assert_eq!(reached.len(), 1, "one of them reaches for it, once");
    let (taken_at, taker) = (reached[0].at, reached[0].who);
    // The other's thought falls on the same second, where the world has just changed, so it is put off by one.
    let mut others = asked.iter().filter(|it| it.who != taker);
    let too_late = others.find(|it| it.at >= taken_at).expect("is asked too");
    assert!(too_late.at <= taken_at + 1, "asked at once");
    assert!(
        food_band(reached[0]) >= 2 && food_band(too_late) >= 2,
        "both are hungry"
    );
    let sees = |it: &Asked| it.saw.to_string().contains("\"action_type\":\"pick-up\"");
    assert!(sees(reached[0]) && !sees(too_late), "it is gone by then");
    let taker = serde_json::to_value(taker).expect("an id encodes");
    let moved = stated(&history, "items-transferred");
    let took: Vec<&Value> = moved
        .iter()
        .map(|it| &it["to"])
        .filter(|to| people.contains(to))
        .collect();
    assert_eq!(took, [&taker]);
    let ate: Vec<Value> = stated(&history, "items-consumed")
        .iter()
        .map(|it| it["holder"].clone())
        .collect();
    assert_eq!(ate, [taker]);
}

/// How hungry the person asked feels, in what they see: `drive` acts from band 2, hungry.
fn food_band(it: &Asked) -> u64 {
    let find = |list: &Value, key: &str, wanted: &Value| -> Value {
        let mut list = list.as_array().expect("a list").iter();
        list.find(|found| &found[key] == wanted)
            .expect("is there")
            .clone()
    };
    let me = find(&it.saw["entities"], "id", &it.saw["observer"]);
    let felt = find(&me["components"], "component_type", &"motives".into());
    let food = find(&felt["payload"]["motives"], "id", &"food".into());
    food["band"].as_u64().expect("a band")
}

/// Twelve hours at Ivy's, where Bo has put down `sandwiches`: what happened, and what Ivy and Ed saw and asked for.
fn beside_food(label: &str, sandwiches: u32, hands_full: bool) -> (Vec<EventEnvelope>, Arc<Watch>) {
    let town = scratch(&format!("{label}-town")).within("pair-town");
    food_left_at_home(town.path(), sandwiches, hands_full);
    let pack = pack_at(town.path()).expect("loads");
    let watch = Arc::new(Watch::default());
    let mut models = watched(&pack, &watch).expect("resolves");
    let mut seats = pack.seats().iter();
    let bo = seats
        .position(|seat| seat.to_string() == "bo")
        .expect("a seat");
    models[bo] = Some(Arc::new(Leaver(ModelId::new("leaver").expect("an id"))));
    let save = scratch(label);
    let providers = pack.occasion_providers();
    let lines = run_to(&save, &pack, &models, providers, OFF, 12 * HOUR).expect("runs");
    assert_eq!(count(&lines, "refused"), 0, "{lines:?}");
    (facts(&log(&save)), watch)
}

/// The payload of every fact of `kind`.
fn stated(history: &[EventEnvelope], kind: &str) -> Vec<Value> {
    let kind = history.iter().filter(|it| it.event_type().as_str() == kind);
    kind.map(|it| serde_json::from_slice(it.payload().payload()).expect("a payload"))
        .collect()
}

/// The id of whoever is named `name`.
fn person(history: &[EventEnvelope], name: &str) -> Value {
    let mut named = stated(history, "named").into_iter();
    let found = named.find(|it| it["name"] == name).expect("is named");
    found["person"]["entity"].clone()
}

/// Pair-town where all three are at Ivy's, which is Ed's home too, and Ivy's hands are full of candles or free.
fn food_left_at_home(at: &Path, sandwiches: u32, hands_full: bool) {
    copy(Path::new(PAIR), at);
    let edit = |file: &str, edits: &[(&str, &str)]| {
        let mut text = std::fs::read_to_string(at.join(file)).expect("reads");
        for (from, to) in edits {
            assert_eq!(text.matches(from).count(), 1, "{file}: {from}");
            text = text.replace(from, to);
        }
        std::fs::write(at.join(file), text).expect("writes");
    };
    edit(
        "world.yaml",
        &[
            ("  - consumption\n", "  - consumption\n  - item-transfer\n"),
            ("  - sandwich\n", "  - sandwich\n  - candle\n"),
        ],
    );
    let shut = ("until: \"20:00\"", "until: \"07:30\"");
    edit("organizations/cafe-company.yaml", &[shut]);
    edit("places/park.yaml", &[("tags: [park", "tags: [meadow")]);
    let penniless = ("wallet: 2500000", "wallet: 1");
    let candles = ("\nhome:", "\nholdings: { candle: 6 }\n\nhome:");
    let ivys = [penniless, candles];
    edit("people/ivy.yaml", &ivys[..if hands_full { 2 } else { 1 }]);
    edit(
        "people/ed.yaml",
        &[
            penniless,
            ("home: { place: home-ed }", "home: { place: home-ivy }"),
            ("  place: home-ed", "  place: home-ivy"),
            ("{ x: 3000, y: 3000 }", "{ x: 3000, y: 5000 }"),
        ],
    );
    let holdings = format!("\nholdings: {{ sandwich: {sandwiches} }}\n\nhome:");
    edit(
        "people/bo.yaml",
        &[
            penniless,
            ("\nhome:", holdings.as_str()),
            ("  place: park", "  place: home-ivy"),
            ("{ x: 9000, y: 6000 }", "{ x: 5000, y: 3000 }"),
        ],
    );
    let candle = "tags: [gift]\nitem: { category: goods, name: Candle }\n";
    std::fs::write(at.join("items/candle.yaml"), candle).expect("writes");
}

/// T-12, P5: whoever asks for something and is asked again asks for something else, for what they did changed what
/// they see (mutant M-16 hides an act's effect from who did it).
#[test]
fn nobody_asks_the_same_thing_twice_running() {
    let save = scratch("drive-twice");
    let watch = Arc::new(Watch::default());
    let lines = driven(&save, &watch, OFF, SPAN).expect("runs");
    assert_eq!(count(&lines, "refused"), 0, "{lines:?}");
    let asked = watch.asked.lock().expect("lives");
    let people: BTreeSet<EntityId> = asked.iter().map(|it| it.who).collect();
    assert_eq!(people.len(), 3);
    let mut requests = 0;
    for who in people {
        let mine: Vec<&Asked> = asked.iter().filter(|it| it.who == who).collect();
        requests += mine.iter().filter(|it| it.request.is_some()).count();
        for pair in mine.windows(2) {
            assert!(
                pair[0].request.is_none() || pair[0].request != pair[1].request,
                "{who:?} at {} and {}: {:?}",
                pair[0].at,
                pair[1].at,
                pair[0].request
            );
        }
    }
    assert!(requests > 20, "{requests} requests");
}

/// T-13 part 2, I-MT2-2: no Observation and no recorded fact states an instant the channel named that is still to
/// come. Three disclosures are their owners' and exempt: `speaking.until`, the end of a line being said (F-MT2-18), and
/// the morning a `sleep-until` offer names and a sleeper's own `alarm` then holds, which is also when the café opens;
/// sleep's part of the channel names only when that offer changes, never the morning (F-MT2-38); and the end stated on
/// an invitation, to who sent and who holds it. The channel names the second after it, which is the end of another one
/// sent a second later (F-MT2-47).
#[test]
fn nothing_a_person_sees_and_no_fact_carries_an_instant_the_channel_named() {
    let save = scratch("drive-host-only");
    let watch = Arc::new(Watch::default());
    driven(&save, &watch, OFF, SPAN).expect("runs");
    let named = watch.named.lock().expect("lives");
    assert!(named.len() > 20, "{} instants", named.len());
    for it in watch.asked.lock().expect("lives").iter() {
        let found = told_ahead(&it.saw, it.at, &named, "");
        assert_eq!(found, Vec::<String>::new(), "{:?} at {}", it.who, it.at);
    }
    for fact in facts(&log(&save)) {
        let stated: Value = serde_json::from_slice(fact.payload().payload()).unwrap_or(Value::Null);
        let found = told_ahead(&stated, fact.at().seconds(), &named, "");
        assert_eq!(found, Vec::<String>::new(), "{}", fact.event_type());
    }
}

/// What an owner discloses on purpose, though the channel may name the same instant.
const OWNERS: [&str; 4] = ["speaking.until", ".alarm", "pending.until", "sent.until"];

/// Where in `value` a number after `at` is one of `named`.
fn told_ahead(value: &Value, at: i64, named: &BTreeSet<i64>, path: &str) -> Vec<String> {
    match value {
        Value::Number(number) => {
            let told = number.as_i64().filter(|it| *it > at && named.contains(it));
            told.filter(|_| !OWNERS.iter().any(|own| path.ends_with(own)))
                .map(|it| format!("{path} = {it}"))
                .into_iter()
                .collect()
        }
        Value::Array(items) => items
            .iter()
            .flat_map(|item| told_ahead(item, at, named, path))
            .collect(),
        Value::Object(fields) => fields
            .iter()
            .filter(|(name, _)| {
                *name != "payload" || fields.get("action_type") != Some(&"sleep-until".into())
            })
            .flat_map(|(name, field)| told_ahead(field, at, named, &format!("{path}.{name}")))
            .collect(),
        _ => Vec::new(),
    }
}

/// When two people meet and part, by `cognition/drive/tests/reference/interval.py`, which knows nothing of this code.
const INTERVALS: &str = include_str!("../../../../cognition/drive/tests/reference/interval.csv");

/// Company and quiet, and nothing else: the two may go to the café at any hour, and stay.
const ONLY_COMPANY: &str = r"
models:
  drive:
    parameters:
      choice:
        serves:
          company: [accept-invitation, join-group-activity, { invite: { kind: coffee } }, { walk-to: { tags: [cafe], stay: true } }]
          food: []
          sleep: []
default: drive
";

/// Pair-town without Bo, where Ivy and Ed have these `ei` and only [`ONLY_COMPANY`] moves them.
fn two_alone(at: &Path, ivy: &str, ed: &str) {
    copy(Path::new(PAIR), at);
    let edit = |file: &str, from: &str, to: &str| {
        let text = std::fs::read_to_string(at.join(file)).expect("reads");
        assert_eq!(text.matches(from).count(), 1, "{file}: {from}");
        std::fs::write(at.join(file), text.replace(from, to)).expect("writes");
    };
    edit(
        "world.yaml",
        "population: [ivy, ed, bo]",
        "population: [ivy, ed]",
    );
    edit("world.yaml", "seats: [ivy, ed, bo]", "seats: [ivy, ed]");
    edit("people/ivy.yaml", "ei: -0.8", &format!("ei: {ivy}"));
    edit("people/ed.yaml", "ei: 0.8", &format!("ei: {ed}"));
    std::fs::remove_file(at.join("people/bo.yaml")).expect("removed");
    std::fs::write(at.join("decisions.yaml"), ONLY_COMPANY).expect("writes");
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("a directory");
    for entry in std::fs::read_dir(from).expect("reads") {
        let entry = entry.expect("an entry");
        if entry.path().is_dir() {
            copy(&entry.path(), &to.join(entry.file_name()));
        } else {
            std::fs::copy(entry.path(), to.join(entry.file_name())).expect("copied");
        }
    }
}

/// T-3, AC-MT2-3: no parameter of `drive` says how often people meet. It follows from how fast being alone and being
/// together change them, and that from `traits-mbti.ei`: every invitation, refusal, gathering and parting of four days is at
/// the second the reference table says, for two reserved people, two outgoing ones, two in between, and one of each.
/// **How long** they stay is theirs only while it is under group-activity's `activity_length` (an hour): the reserved
/// leave before it, and the others are parted by it.
#[test]
fn how_often_two_people_meet_follows_from_how_they_are() {
    let mut met = Vec::new();
    for (case, ivy, ed) in [
        ("reserved", "-0.8", "-0.8"),
        ("between", "0", "0"),
        ("outgoing", "0.8", "0.8"),
        ("mixed", "-0.8", "0.8"),
    ] {
        let town = scratch(&format!("drive-interval-{case}")).within("pair-town");
        two_alone(town.path(), ivy, ed);
        let save = scratch(&format!("drive-interval-{case}-save"));
        driven_in(
            town.path(),
            &save,
            &Arc::new(Watch::default()),
            OFF,
            96 * HOUR,
        )
        .expect("runs");
        let found: Vec<String> = facts(&log(&save))
            .iter()
            .filter(|fact| {
                let kind = fact.event_type().as_str();
                matches!(
                    kind,
                    "invited"
                        | "invitation-declined"
                        | "group-activity-started"
                        | "group-activity-ended"
                )
            })
            .map(|fact| format!("{case},{},{}", fact.at().seconds(), fact.event_type()))
            .collect();
        let expected: Vec<String> = INTERVALS
            .lines()
            .filter(|line| line.starts_with(&format!("{case},")))
            .map(|line| line.rsplit_once(',').expect("a row").0.to_owned())
            .collect();
        for (row, (found, expected)) in found.iter().zip(&expected).enumerate() {
            assert_eq!(found, expected, "row {row}");
        }
        assert_eq!(found.len(), expected.len(), "{case}: how many");
        let started = |line: &&String| line.ends_with("group-activity-started");
        met.push(found.iter().filter(started).count());
    }
    assert!(
        met[0] < met[1] && met[1] < met[2],
        "the more outgoing, the more often: {met:?}"
    );
}
