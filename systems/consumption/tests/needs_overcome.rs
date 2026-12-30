//! Overcome by sleep (`pr-ps1-sleep-pressure.md` D-PS1-4, D-PS1-5; T-5, T-6), in the overcome test world
//! (flat-and-cafe, `three-process`, `overcome_from_kss_tenths: 95`), begun at 07:00. ana stands in the cafe,
//! where nobody may sleep by choice, at tiredness 40 (a steady sleeper's waking) and never asks to sleep;
//! ben, at home in the flat, sleeps 23:00–07:00 every night.
//!
//! ```text
//! ana_is_overcome_once_at_the_predicted_minute_of_night_two   T-5, T-6, M-5, M-7, M-8
//! a_voice_wakes_her_and_the_watch_waits_out_the_refractory   T-5, M-6, M-12, AC-AA-15 (`ARC-414`)
//! whoever_is_carried_off_wakes_though_they_could_do_nothing   AC-AA-15 (`ARC-414`)
//! a_normal_sleeper_is_never_overcome_in_seven_days            T-5
//! a_linear_world_starts_no_watch                              I-PS1-1
//! ```

#[path = "needs_world/mod.rs"]
mod support;

use mineworld_contracts::{
    Action, ActionIntent, ActionResult, ActionTypeId, EntityType, Location, PersonId, PlaceId,
    Rejection, SystemId, WorldTime,
};
use mineworld_conversation::{ConversationSystem, Talk, Utterance};
use mineworld_kernel::{
    Emission, KernelError, System, SystemDeclaration, SystemIdentity, SystemVersion, WorldView,
};
use mineworld_movement::{Destination, WalkTo};
use mineworld_needs::watch::{OvercomeWatch, predict, watching};
use mineworld_needs::{Needs, interactions};
use mineworld_needs_facts::OvercomeBySleep;
use mineworld_presence::{Arrived, PresenceSystem, StoppedShort, arrivals};
use mineworld_sleep::{AlarmSet, Asleep, FellAsleep, How, Woke, WokeReason};
use serde::{Deserialize, Serialize};
use support::{HOUR, Kind, Town, accepted, facts_of};

/// 07:00 on day 0.
const WAKING: i64 = 7 * HOUR;

/// FIPS's minute (after 07:00) at which 10·KSS first reaches 95 for this sleeper
/// (`crossings-after-day-8-wake.csv`): 02:18 on the second night.
fn fips_overcome_minute() -> i64 {
    include_str!("../../needs/tests/fixtures/tpm-fips/crossings-after-day-8-wake.csv")
        .lines()
        .find_map(|line| line.strip_prefix("95,"))
        .expect("the 95 row")
        .parse()
        .expect("a minute")
}

/// The facts of type `E` about ana (ben, who never sleeps by choice in these tests either, is overcome
/// too; his facts are left out).
fn anas<E: mineworld_contracts::Event + serde::de::DeserializeOwned>(
    town: &Town,
) -> Vec<(WorldTime, E)> {
    let ana = town.id("ana");
    let about: Vec<_> = town
        .log
        .iter()
        .filter(|fact| fact.subjects().contains(&ana))
        .cloned()
        .collect();
    facts_of::<E>(&about)
}

fn town() -> Town {
    Town::begun_at(Kind::Overcome, WorldTime::from_seconds(WAKING))
}

fn at_minute(minute: i64) -> WorldTime {
    WorldTime::from_seconds(WAKING + minute * 60)
}

fn watches(town: &Town) -> usize {
    town.world
        .read()
        .processes()
        .filter(|process| {
            process.process_type().as_str()
                == <OvercomeWatch as mineworld_kernel::ProcessKind>::PROCESS_TYPE.as_str()
        })
        .count()
}

/// What somebody overcome by sleep is refused everything with.
fn overcome_now() -> Rejection {
    Rejection::System {
        code: mineworld_sleep::OVERCOME,
        detail: None,
    }
}

/// The wake offer ana's own Observation carries, and whether it is refused and why.
fn wake_offer(town: &Town) -> Option<Option<Rejection>> {
    town.observation("ana")
        .affordances()
        .iter()
        .find(|offer| offer.action_type().as_str() == "wake")
        .map(|offer| offer.unavailable_reason().cloned())
}

/// T-5, T-6: exactly one `overcome-by-sleep`, at the minute the watch predicted at genesis (± 0) and at
/// FIPS's minute ± 3, to ana alone; `sleep` puts her to sleep in the cafe (no place rule, M-7), `how:
/// overcome`, the alarm at `rested_at`; `wake` refused `overcome-by-sleep` at dispatch and in her offers alike
/// (M-8); the alarm wakes her `alarm`.
#[test]
fn ana_is_overcome_once_at_the_predicted_minute_of_night_two() {
    let mut town = town();
    assert_eq!(watches(&town), 2, "one watch per person with needs");
    let predicted = {
        let read = town.world.read();
        let ana = town.id("ana");
        let needs = *read.component::<Needs>(ana).expect("needs");
        let found = interactions::parameters(&read, ana);
        let limit = watching(&found).expect("overcome is on");
        predict(&needs, read.at(), read.at(), limit, &found)
    };
    let fips = at_minute(fips_overcome_minute());
    assert!(
        (predicted.seconds() - fips.seconds()).abs() <= 3 * 60,
        "predicted {}, FIPS {}",
        predicted.seconds(),
        fips.seconds()
    );
    // Before the instant, nothing; at it, the fact and her sleep.
    town.pass_to(WorldTime::from_seconds(predicted.seconds() - 60));
    assert!(anas::<OvercomeBySleep>(&town).is_empty());
    town.pass_to(predicted);
    let overcome = anas::<OvercomeBySleep>(&town);
    assert_eq!(overcome.len(), 1, "{overcome:?}");
    let (when, fact) = &overcome[0];
    assert_eq!(*when, predicted);
    assert!(fact.kss_tenths() >= 95);
    assert_eq!(fact.awake_since(), WorldTime::from_seconds(WAKING));
    let envelope = town
        .log
        .iter()
        .find(|fact| {
            fact.event_type().as_str() == "overcome-by-sleep"
                && fact.subjects().contains(&town.id("ana"))
        })
        .expect("logged");
    assert!(
        matches!(envelope.visibility(), mineworld_contracts::Visibility::Entities(who) if who.len() == 1 && who.contains(&town.id("ana"))),
        "holder only: {:?}",
        envelope.visibility()
    );
    let fell = anas::<FellAsleep>(&town);
    assert_eq!(fell.len(), 1);
    assert_eq!(fell[0].1.how(), How::Overcome);
    assert_eq!(
        fell[0].1.place().entity_id(),
        town.id("cafe"),
        "where she stood"
    );
    let alarm = anas::<AlarmSet>(&town)[0].1.alarm();
    assert_eq!(alarm, fact.rested_at(), "rested_at lies within the bounds");
    // A recovery from about 795 to 150 takes about ten hours (FIPS: 586 minutes from 804).
    let hours = (alarm.seconds() - predicted.seconds()) / HOUR;
    assert!((8..=11).contains(&hours), "{hours}");

    town.pass_to(WorldTime::from_seconds(predicted.seconds() + HOUR));
    assert_eq!(wake_offer(&town), Some(Some(overcome_now())));
    assert_eq!(town.wake("ana"), ActionResult::Rejected(overcome_now()));

    town.pass_to(alarm);
    let woke = anas::<Woke>(&town);
    assert_eq!(woke.len(), 1);
    assert_eq!(woke[0].1.reason(), WokeReason::Alarm);
    // Rested to 150 by the alarm, she is not overcome again before the run ends at minute 2 700 + 600.
    town.pass_to(at_minute(fips_overcome_minute() + 900));
    assert_eq!(anas::<OvercomeBySleep>(&town).len(), 1);
}

/// T-5 (M-6, M-12) and AC-AA-15: she cannot get up by herself, whatever she tries; somebody who speaks to her wakes her
/// (`addressed`), and she is overcome again exactly `overcome_refractory_minutes` (15) later while still over the limit,
/// not sooner; the facts stay within I-PS1-6 over a night in which ben, who slept the night before, speaks to her as
/// often as every 5 minutes.
#[test]
fn a_voice_wakes_her_and_the_watch_waits_out_the_refractory() {
    let mut assembled = support::assemble(Kind::Overcome, true);
    assembled
        .world
        .install(ConversationSystem)
        .expect("conversation");
    let mut town =
        Town::from_assembled_at(Kind::Overcome, assembled, WorldTime::from_seconds(WAKING));
    let (ana, ben) = (town.id("ana"), town.id("ben"));
    let person = |id| PersonId::new(id, EntityType::Person).expect("a person");
    town.pass_to(WorldTime::from_seconds(23 * HOUR));
    assert!(accepted(&town.sleep("ben", 480)));
    town.pass_to(WorldTime::from_seconds(33 * HOUR));
    assert!(accepted(&town.walk("ben", "cafe").0));
    let beside = WalkTo::new(Destination::Person(person(ana)));
    assert!(accepted(&town.submit(ben, support::record(&beside)).0));
    town.pass_to(at_minute(fips_overcome_minute() + 3));
    assert_eq!(anas::<OvercomeBySleep>(&town).len(), 1);
    let start = town.now().seconds();
    let mut spoken = 0;
    for step in 1..=72 {
        town.pass_to(WorldTime::from_seconds(start + step * 300));
        if town.world.read().component::<Asleep>(ana).is_none() {
            continue;
        }
        let away = WalkTo::new(Destination::Person(person(ben)));
        for result in [town.wake("ana"), town.submit(ana, support::record(&away)).0] {
            assert_eq!(result, ActionResult::Rejected(overcome_now()));
        }
        let line = Talk::new(Utterance::new("Ana?").expect("a line"));
        let (result, _) = town.submit_at(ben, Some(ana), support::record(&line));
        assert!(accepted(&result), "{result:?}");
        spoken += 1;
    }
    assert!(spoken > 1);
    let overcome = anas::<OvercomeBySleep>(&town);
    let woke = anas::<Woke>(&town);
    assert!(
        woke.iter()
            .any(|(_, fact)| fact.reason() == WokeReason::Addressed)
    );
    // Each overcome after such a waking is exactly 15 minutes after that waking (M-6).
    for (when, _) in overcome.iter().skip(1) {
        let before = woke
            .iter()
            .rev()
            .find(|(at, _)| at < when)
            .expect("woken before");
        assert_eq!(when.seconds() - before.0.seconds(), 15 * 60, "{when:?}");
    }
    // I-PS1-6: per refractory at most one of each.
    let nights_minutes = 72 * 5;
    let bound = usize::try_from(nights_minutes / 15 + 1).expect("small");
    for count in [
        overcome.len(),
        anas::<FellAsleep>(&town).len(),
        anas::<AlarmSet>(&town).len(),
        woke.len(),
    ] {
        assert!(count <= bound, "{count} > {bound}");
    }
}

/// A pack of this test's own: one person carries another somewhere else, as a shove moves them half a metre.
struct Stretcher;

impl SystemIdentity for Stretcher {
    const ID: SystemId = SystemId::from_static("stretcher");
}

#[derive(Serialize, Deserialize)]
struct Carry {
    whom: PersonId,
    to: PlaceId,
}

impl Action for Carry {
    const ACTION_TYPE: ActionTypeId = ActionTypeId::from_static("carry");
    const OWNER: SystemId = Stretcher::ID;
}

impl System for Stretcher {
    const VERSION: SystemVersion = SystemVersion::new(1);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .depending_on([PresenceSystem::ID])
            .providing::<Carry>()
            .emitting::<Arrived>()
            .emitting::<StoppedShort>()
    }

    fn resolve(
        &self,
        world: &mut WorldView<'_, Self>,
        intent: &ActionIntent,
    ) -> Result<Vec<Emission>, KernelError> {
        let payload = intent.payload().payload_for::<Carry>().expect("a carry");
        let carry: Carry = serde_json::from_slice(payload).expect("it decodes");
        Ok(arrivals(&world.read(), carry.whom, Location::in_place(carry.to)).expect("admitted"))
    }
}

/// AC-AA-15: what somebody overcome by sleep is refused is their own acts. Another person's reaches them, and wakes them.
#[test]
fn whoever_is_carried_off_wakes_though_they_could_do_nothing() {
    let mut assembled = support::assemble(Kind::Overcome, true);
    assembled.world.install(Stretcher).expect("installs");
    let mut town =
        Town::from_assembled_at(Kind::Overcome, assembled, WorldTime::from_seconds(WAKING));
    let (ana, ben) = (town.id("ana"), town.id("ben"));
    // Ben slept the night before, so he is awake when ana is overcome.
    town.pass_to(WorldTime::from_seconds(23 * HOUR));
    assert!(accepted(&town.sleep("ben", 480)));
    town.pass_to(at_minute(fips_overcome_minute() + 3));
    assert!(town.world.read().component::<Asleep>(ana).is_some());
    let place = |town: &Town, key| PlaceId::new(town.id(key), EntityType::Place).expect("a place");
    let carry = Carry {
        whom: PersonId::new(ana, EntityType::Person).expect("a person"),
        to: place(&town, "flat"),
    };
    let (own, _) = town.submit(ana, support::record(&carry));
    assert_eq!(own, ActionResult::Rejected(overcome_now()));
    let (carried, _) = town.submit(ben, support::record(&carry));
    assert!(accepted(&carried), "{carried:?}");
    let woke = anas::<Woke>(&town);
    assert_eq!(woke.len(), 1);
    assert_eq!(woke[0].1.reason(), WokeReason::Acted);
    assert!(town.world.read().component::<Asleep>(ana).is_none());
}

/// T-5: ben, asleep 23:00–07:00 every night at home, is never overcome in seven days.
#[test]
fn a_normal_sleeper_is_never_overcome_in_seven_days() {
    let mut town = town();
    for day in 0..7 {
        town.pass_to(WorldTime::from_seconds(day * 24 * HOUR + 23 * HOUR));
        assert!(accepted(&town.sleep("ben", 480)), "day {day}");
    }
    town.pass_to(WorldTime::from_seconds(7 * 24 * HOUR + 8 * HOUR));
    let ben = town.id("ben");
    assert!(
        facts_of::<OvercomeBySleep>(&town.log)
            .iter()
            .all(|(_, fact)| fact.person().entity_id() != ben)
    );
}

/// T-5 (M-5): ben stays up into the second night and goes to bed at 01:00, before his predicted overcome
/// minute (02:18): asleep, the watch waits, and he is never overcome — the watch consults his state and
/// is parked by `fell-asleep`, rather than firing at the instant it once predicted.
#[test]
fn going_to_bed_before_the_limit_is_never_overcome() {
    let mut town = town();
    let ben = town.id("ben");
    town.pass_to(at_minute(42 * 60));
    assert!(accepted(&town.sleep("ben", 480)));
    town.pass_to(at_minute(42 * 60 + 470));
    assert!(
        facts_of::<OvercomeBySleep>(&town.log)
            .iter()
            .all(|(_, fact)| fact.person().entity_id() != ben),
        "ben slept through his predicted minute"
    );
    // ana, who stayed up, was overcome at hers: the watch did run.
    assert_eq!(anas::<OvercomeBySleep>(&town).len(), 1);
}

/// The ruling on F-PS1-4: the limit reads `S + C + U`, not sleep inertia. ben stays up into the second
/// night, naps an hour from 01:00 and is woken by the alarm at 02:00: groggy (his felt word is at the
/// top of the scale), yet not overcome in the next ten minutes, because without inertia he is under
/// the limit (S + C + U ≈ KSS 8.8). Before the ruling he was overcome a minute after waking.
#[test]
fn a_person_woken_at_night_is_not_overcome_for_grogginess() {
    let mut town = town();
    let ben = town.id("ben");
    town.pass_to(at_minute(42 * 60));
    assert!(accepted(&town.sleep("ben", 60)));
    let woke_at = at_minute(43 * 60);
    town.pass_to(woke_at);
    let felt = town.disclosed("ben", "ben").expect("his own record");
    assert_eq!(felt["asleep"], false, "{felt}");
    assert_eq!(
        felt["sleepiness"]["word"], "fighting-sleep",
        "groggy: {felt}"
    );
    town.pass_to(WorldTime::from_seconds(woke_at.seconds() + 10 * 60));
    let overcome_after: Vec<_> = facts_of::<OvercomeBySleep>(&town.log)
        .into_iter()
        .filter(|(at, fact)| fact.person().entity_id() == ben && *at >= woke_at)
        .collect();
    assert!(overcome_after.is_empty(), "{overcome_after:?}");
}

/// The ruling on F-PS1-4: a person authored with high tiredness is not overcome at genesis for the
/// inertia of a waking that genesis is not — only when S and C say so. ana starts at 700 at 07:00
/// (S + C + U ≈ KSS 8.3: under the limit, though her felt word is `fighting-sleep`); ben at 990
/// (≈ KSS 10.4) is overcome at the first minute.
#[test]
fn high_tiredness_at_genesis_overcomes_only_when_s_and_c_say_so() {
    let mut town = Town::begun_at(Kind::GenesisTired, WorldTime::from_seconds(WAKING));
    town.pass_to(at_minute(60));
    let ana = town.id("ana");
    let ben = town.id("ben");
    let overcome = facts_of::<OvercomeBySleep>(&town.log);
    assert!(
        overcome
            .iter()
            .all(|(_, fact)| fact.person().entity_id() != ana),
        "{overcome:?}"
    );
    let bens: Vec<_> = overcome
        .iter()
        .filter(|(_, fact)| fact.person().entity_id() == ben)
        .collect();
    assert_eq!(bens.len(), 1, "{overcome:?}");
    assert_eq!(bens[0].0, at_minute(1), "at the first minute after genesis");
}

/// I-PS1-1: a world without `overcome_from_kss_tenths` starts no watch and keeps no watch state.
#[test]
fn a_linear_world_starts_no_watch() {
    for kind in [Kind::FlatAndCafe, Kind::ThreeProcess] {
        let town = Town::new(kind);
        assert_eq!(watches(&town), 0, "{kind:?}");
    }
}
