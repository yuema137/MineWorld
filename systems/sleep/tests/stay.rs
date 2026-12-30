//! LT-s §3.2: being asked to stay the night, on the street of homes (`support/homes.rs`) with
//! `own_home_only` on. Times by hand: a test world begins at 01:00 and its morning is 07:00.
//!
//! ```text
//! who may ask        somebody at their own home, a person who is there, does not live there and could have a
//!                    bed; both awake; the offer
//!                    is listed exactly when dispatch accepts, over every two people and every two places
//! until              the next 07:00 more than 15 minutes ahead; a sleep is admitted before it, not at it
//! what it opens      that home, to that guest, and nothing else
//! who learns of it   host and guest; each holds a record of their own (`both_sides.rs`)
//! ```

mod support;

use mineworld_contracts::{
    Action, ActionRecord, ActionResult, EntityId, EventEnvelope, Rejection, Visibility, WorldTime,
};
use mineworld_kernel::World;
use mineworld_persistence::{Creation, Durability, PersistentWorld, SqliteBackend};
use mineworld_presence::{OccasionProvider, PerceptionProvider};
use mineworld_sleep::{
    InviteToStay, InvitedToStay, SentStays, Sleep, SleepSystem, SleepUntil, StayInvitations,
};
use mineworld_test_support::occasions::check;
use serde_json::{Value, json};
use support::homes::{self, OWN_HOME_ONLY, not_my_home, offer_refusal};
use support::{Assembled, GENESIS, Town, accepted, facts_of, kinds, record};

const ON: Option<(&str, &str)> = Some((OWN_HOME_ONLY, "[]"));
const PEOPLE: [&str; 5] = ["ann", "bea", "ben", "cy", "dee"];
const PLACES: [&str; 5] = ["street", "ash-flat", "birch-flat", "loft", "cabin"];

const DAY: i64 = 86_400;
const MORNING: i64 = 7 * 3_600;

fn instant(seconds: i64) -> WorldTime {
    WorldTime::from_seconds(seconds)
}

/// `host` asks `guest` now, letting no time pass.
fn ask(town: &mut Town, host: &str, guest: &str) -> (ActionResult, Vec<EventEnvelope>) {
    let (host, guest) = (town.person(host), town.person(guest));
    town.submit_now(host, Some(guest), record(&InviteToStay {}))
}

/// The one invitation an accepted request states.
fn invited(town: &mut Town, host: &str, guest: &str) -> InvitedToStay {
    let (result, facts) = ask(town, host, guest);
    assert!(accepted(&result), "{host} asks {guest}: {result:?}");
    assert_eq!(kinds(&facts), ["invited-to-stay"]);
    facts_of::<InvitedToStay>(&facts).remove(0).1
}

/// Whether `host` is offered to ask `guest`; an offer listed is available, complete and empty.
fn offered(town: &Town, host: &str, guest: &str) -> bool {
    let observation = town.observation(host);
    let mut offers = observation
        .affordances()
        .iter()
        .filter(|offer| *offer.action_type() == InviteToStay::ACTION_TYPE);
    let to_guest = offers.find(|offer| offer.target() == Some(town.person(guest)));
    if let Some(offer) = to_guest {
        assert!(offer.is_available(), "{host} to {guest}: listed refused");
        assert_eq!(offer.payload(), Some(&json!({})));
    }
    to_guest.is_some()
}

/// The `stay-invitations` records `who` is shown, with whom each is about.
fn stays(town: &Town, who: &str) -> Vec<(EntityId, Value)> {
    town.observation(who)
        .entities()
        .iter()
        .flat_map(|entity| entity.components())
        .filter(|record| record.component_type().as_str() == "stay-invitations")
        .map(|record| (record.entity(), record.payload().clone()))
        .collect()
}

/// Whether `who` may go to bed where they are: the offer, what they are told of the place (`uses`, `ARC-417`)
/// and dispatch say the same.
fn may_sleep_now(town: &mut Town, who: &str) -> bool {
    let offered = offer_refusal::<Sleep>(town, who).is_none();
    let actor = town.person(who);
    let here = town.place_of(who).expect("somewhere");
    let told = SleepSystem.uses(&town.world.read(), actor, here);
    assert_eq!(!told.is_empty(), offered, "{who}: told and offered");
    let (result, _) = town.submit_now(actor, None, record(&Sleep::new(60)));
    assert_eq!(accepted(&result), offered, "{who}: offer and dispatch");
    if !offered {
        // Somebody else's home says so; the street is no home, and says only that nobody may sleep there.
        let refused = if here == town.place("street") {
            Rejection::PermissionDenied
        } else {
            not_my_home()
        };
        assert_eq!(result, ActionResult::Rejected(refused));
    }
    offered
}

#[test]
fn a_guest_asked_to_stay_sleeps_there_and_the_host_need_not_be_there() {
    let mut town = homes::town(ON, &[("ann", "ash-flat"), ("ben", "ash-flat")]);
    assert_eq!(offer_refusal::<Sleep>(&town, "ben"), Some(not_my_home()));
    assert!(offered(&town, "ann", "ben"));
    let stay = invited(&mut town, "ann", "ben");
    assert_eq!(stay.host().entity_id(), town.person("ann"));
    assert_eq!(stay.guest().entity_id(), town.person("ben"));
    assert_eq!(stay.place(), town.place("ash-flat"));
    assert_eq!(stay.until(), instant(MORNING));

    // Out and back, and the host gone: still asked.
    town.walk("ann", "street");
    town.walk("ben", "street");
    assert!(!may_sleep_now(&mut town, "ben"), "not in the street");
    town.walk("ben", "ash-flat");
    assert_eq!(offer_refusal::<SleepUntil>(&town, "ben"), None);
    assert!(may_sleep_now(&mut town, "ben"));
}

/// §3.2's checks in their order: where two fail, the earlier one is the reason. A refusal records nothing.
#[test]
fn each_check_refuses_in_its_order() {
    let refused = |section, at: &[(&str, &'static str)], host: &str, guest: &str| {
        let mut town = homes::town(section, at);
        let (result, facts) = ask(&mut town, host, guest);
        assert!(facts.is_empty(), "{facts:?}");
        assert!(stays(&town, guest).is_empty());
        match result {
            ActionResult::Rejected(reason) => reason,
            other => panic!("{host} to {guest} at {at:?}: {other:?}"),
        }
    };
    use Rejection::{NoSupportedInteraction, PermissionDenied, TooFarAway};
    // 2: oneself.
    let at_home = [("ann", "ash-flat"), ("ben", "ash-flat")];
    assert_eq!(refused(ON, &at_home, "ann", "ann"), NoSupportedInteraction);
    // 3: the rule is off; also for somebody who does not live there (4).
    assert_eq!(
        refused(None, &at_home, "ann", "ben"),
        NoSupportedInteraction
    );
    assert_eq!(
        refused(None, &at_home, "ben", "ann"),
        NoSupportedInteraction
    );
    // 4: another's home; also when the guest is elsewhere (5), and when it is the guest's own (6).
    assert_eq!(refused(ON, &at_home, "ben", "cy"), PermissionDenied);
    assert_eq!(refused(ON, &at_home, "ben", "ann"), PermissionDenied);
    // 5: the guest is elsewhere; also when they live here (6).
    assert_eq!(refused(ON, &at_home, "ann", "cy"), TooFarAway);
    assert_eq!(refused(ON, &at_home, "ann", "bea"), TooFarAway);
    // 6: a housemate, at home.
    let housemates = [("ann", "ash-flat"), ("bea", "ash-flat")];
    assert_eq!(
        refused(ON, &housemates, "ann", "bea"),
        NoSupportedInteraction
    );
}

/// Check 2 for what is not a person, and 1 for what is not this action's payload.
#[test]
fn only_a_person_is_asked_and_by_a_person() {
    let mut town = homes::town(ON, &[("ann", "ash-flat"), ("ben", "ash-flat")]);
    let (ann, ben) = (town.person("ann"), town.person("ben"));
    let flat = town.place("ash-flat").entity_id();
    for (actor, target) in [(ann, None), (ann, Some(flat)), (flat, Some(ben))] {
        let (result, _) = town.submit_now(actor, target, record(&InviteToStay {}));
        assert_eq!(
            result,
            ActionResult::Rejected(Rejection::NoSupportedInteraction),
            "{actor:?} {target:?}"
        );
    }
    let garbled = ActionRecord::new::<InviteToStay>(b"[7".to_vec());
    let (result, _) = town.submit_now(ann, Some(ben), garbled);
    assert_eq!(
        result,
        ActionResult::Rejected(Rejection::PreconditionFailed)
    );
}

/// Every two people, wherever each of them is: offered exactly when dispatch accepts, which is by hand the
/// host at their own home with somebody who does not live there; not at the cabin, which has no bed.
#[test]
fn the_offer_is_listed_exactly_when_it_would_be_accepted() {
    let home = |who: &str| match who {
        "ann" | "bea" => Some("ash-flat"),
        "ben" => Some("birch-flat"),
        "dee" => Some("cabin"),
        _ => None,
    };
    let mut listed = 0;
    for host in PEOPLE {
        for guest in PEOPLE.into_iter().filter(|guest| *guest != host) {
            for of_host in PLACES {
                for of_guest in PLACES {
                    let mut town = homes::town(ON, &[(host, of_host), (guest, of_guest)]);
                    let expected = home(host) == Some(of_host)
                        && of_host != "cabin"
                        && of_guest == of_host
                        && home(guest) != home(host);
                    let label = format!("{host} at {of_host}, {guest} at {of_guest}");
                    assert_eq!(offered(&town, host, guest), expected, "{label}");
                    let (result, _) = ask(&mut town, host, guest);
                    assert_eq!(accepted(&result), expected, "{label}: {result:?}");
                    listed += usize::from(expected);
                }
            }
        }
    }
    // ann and bea ask three each; ben four.
    assert_eq!(listed, 10);
}

/// Asleep, nobody asks and nobody is asked (coordinator, 2026-12-24): `Busy`, and no offer.
#[test]
fn nobody_asks_or_is_asked_asleep() {
    for sleeper in ["ann", "ben"] {
        let mut town = homes::town(ON, &[("ann", "ash-flat"), ("ben", "ash-flat")]);
        invited(&mut town, "ann", "ben");
        assert!(may_sleep_now(&mut town, sleeper));
        assert!(!offered(&town, "ann", "ben"), "{sleeper} asleep");
        assert_eq!(
            ask(&mut town, "ann", "ben").0,
            ActionResult::Rejected(Rejection::Busy)
        );
        town.wake(sleeper);
        assert!(offered(&town, "ann", "ben"), "{sleeper} up again");
    }
}

/// Who sleeps elsewhere is nobody's business: naming them gets the answer it gets while they are awake, where
/// the rule holds and where it does not (coordinator, 2026-12-26).
#[test]
fn the_answer_does_not_tell_who_sleeps_elsewhere() {
    for (section, answer) in [
        (ON, Rejection::TooFarAway),
        (None, Rejection::NoSupportedInteraction),
    ] {
        let mut town = homes::town(section, &[("ann", "ash-flat"), ("ben", "birch-flat")]);
        let awake = ask(&mut town, "ann", "ben").0;
        assert!(may_sleep_now(&mut town, "ben"));
        assert_eq!(ask(&mut town, "ann", "ben").0, awake);
        assert_eq!(awake, ActionResult::Rejected(answer));
    }
}

/// No invitation to a place where the guest would be refused a bed all the same (coordinator, 2026-12-24):
/// a home that is not `residential`, and one a rule closes to them. A rule that permits it opens both.
#[test]
fn nobody_is_asked_where_there_is_no_bed_for_them() {
    let classes = r#"[ { "class": "boarder", "of": "person", "tag": "boarder" },
                       { "class": "cabin", "of": "place", "tag": "cabin" } ]"#;
    let no_boarders = r#"{ "parameters": [ { "own_home_only": true } ],
        "rules": [ { "action": "sleep", "actor": "boarder", "effect": "forbid" },
                   { "action": "sleep", "place": "cabin", "effect": "permit" } ] }"#;
    for (section, host, guest, at, asked) in [
        (ON, "dee", "cy", "cabin", false),
        (Some((no_boarders, classes)), "dee", "cy", "cabin", true),
        (Some((no_boarders, classes)), "ann", "cy", "ash-flat", true),
        (
            Some((no_boarders, classes)),
            "ann",
            "ben",
            "ash-flat",
            false,
        ),
    ] {
        let mut town = homes::town(section, &[(host, at), (guest, at)]);
        assert_eq!(offered(&town, host, guest), asked, "{host} to {guest}");
        let (result, _) = ask(&mut town, host, guest);
        if asked {
            assert!(accepted(&result), "{host} to {guest}: {result:?}");
            assert!(may_sleep_now(&mut town, guest));
        } else {
            assert_eq!(
                result,
                ActionResult::Rejected(Rejection::NoSupportedInteraction)
            );
        }
    }
}

/// The morning's two sides: 07:00 while it is more than 15 minutes ahead, else the next day's.
#[test]
fn an_invitation_lasts_until_the_next_morning() {
    for (asked, until) in [
        (6 * 3_600 + 40 * 60, MORNING),
        (6 * 3_600 + 45 * 60 - 1, MORNING),
        (6 * 3_600 + 45 * 60, DAY + MORNING),
        (MORNING + 60, DAY + MORNING),
        (22 * 3_600, DAY + MORNING),
    ] {
        let mut town = homes::town(ON, &[("ann", "ash-flat"), ("ben", "ash-flat")]);
        town.pass_to(instant(asked));
        assert_eq!(
            invited(&mut town, "ann", "ben").until(),
            instant(until),
            "asked at {asked}"
        );
    }
}

/// A second before the end the guest may still go to bed, and that sleep runs to its own alarm; at the end
/// nobody may, and the record is gone.
#[test]
fn it_admits_before_its_end_and_not_at_it() {
    let begun = || {
        let mut town = homes::town(ON, &[("ann", "ash-flat"), ("ben", "ash-flat")]);
        invited(&mut town, "ann", "ben");
        town
    };
    let mut town = begun();
    town.pass_to(instant(MORNING - 1));
    assert_eq!(stays(&town, "ben").len(), 1);
    assert!(may_sleep_now(&mut town, "ben"));
    town.pass(59 * 60);
    assert!(town.asleep("ben").is_some(), "the end wakes nobody");
    town.pass(60);
    assert!(town.asleep("ben").is_none(), "their alarm does");

    let mut town = begun();
    town.pass_to(instant(MORNING));
    assert!(stays(&town, "ben").is_empty());
    assert!(!may_sleep_now(&mut town, "ben"));
}

/// Two homes, each opened by its own host; the loft, a third, is not.
#[test]
fn it_opens_that_home_and_no_other() {
    let mut town = homes::town(
        ON,
        &[
            ("ann", "ash-flat"),
            ("cy", "ash-flat"),
            ("ben", "birch-flat"),
        ],
    );
    invited(&mut town, "ann", "cy");
    town.walk("cy", "street");
    town.walk("cy", "birch-flat");
    assert!(!may_sleep_now(&mut town, "cy"), "asked to ash-flat alone");
    invited(&mut town, "ben", "cy");
    assert!(may_sleep_now(&mut town, "cy"));
    town.wake("cy");
    town.walk("cy", "street");
    town.walk("cy", "loft");
    assert!(!may_sleep_now(&mut town, "cy"), "nobody asked them here");
    town.walk("cy", "street");
    town.walk("cy", "ash-flat");
    assert!(may_sleep_now(&mut town, "cy"), "the first still holds");
}

/// One invitation for each host and home, the newest; those that ended are dropped when another arrives.
#[test]
fn the_guest_holds_one_for_each_host_and_home_and_none_that_ended() {
    let held = |town: &Town| -> Vec<(EntityId, i64)> {
        town.world
            .read()
            .component::<StayInvitations>(town.person("cy"))
            .expect("held")
            .held()
            .iter()
            .map(|stay| (stay.host().entity_id(), stay.until().seconds()))
            .collect()
    };
    let mut town = homes::town(
        ON,
        &[
            ("ann", "ash-flat"),
            ("bea", "ash-flat"),
            ("cy", "ash-flat"),
            ("ben", "birch-flat"),
        ],
    );
    let (ann, bea, ben) = (town.person("ann"), town.person("bea"), town.person("ben"));
    invited(&mut town, "ann", "cy");
    invited(&mut town, "bea", "cy");
    assert_eq!(
        held(&town),
        [(ann, MORNING), (bea, MORNING)],
        "the same home, another host"
    );
    invited(&mut town, "ann", "cy");
    assert_eq!(held(&town).len(), 2, "the same host and home: replaced");
    town.pass_to(instant(MORNING + 60));
    invited(&mut town, "ann", "cy");
    assert_eq!(held(&town), [(ann, DAY + MORNING)], "refreshed");
    town.pass_to(instant(DAY + MORNING + 60));
    town.walk("cy", "street");
    town.walk("cy", "birch-flat");
    invited(&mut town, "ben", "cy");
    assert_eq!(held(&town), [(ben, 2 * DAY + MORNING)], "ann's ended");
}

/// A third person in the room, a housemate even, learns nothing. The guest's record names who asked, and no other
/// resident; the host's own is in `both_sides.rs`.
#[test]
fn only_host_and_guest_learn_of_it() {
    let mut town = homes::town(
        ON,
        &[
            ("ann", "ash-flat"),
            ("bea", "ash-flat"),
            ("ben", "ash-flat"),
            ("cy", "ash-flat"),
        ],
    );
    let (result, facts) = ask(&mut town, "ann", "ben");
    assert!(accepted(&result));
    assert_eq!(*facts[0].visibility(), Visibility::Participants);
    let told = |who: &str| {
        town.perceived(who)
            .iter()
            .filter(|kind| *kind == "invited-to-stay")
            .count()
    };
    assert_eq!(PEOPLE.map(told), [1, 0, 1, 0, 0], "ann and ben");
    for who in ["ann", "bea", "cy", "dee"] {
        assert!(stays(&town, who).is_empty(), "{who}");
    }
    let place = serde_json::to_value(town.place("ash-flat")).expect("encodes");
    let until = serde_json::to_value(instant(MORNING)).expect("encodes");
    let [(about, mut record)] = stays(&town, "ben").try_into().expect("one record");
    assert_eq!(about, town.person("ben"));
    let entry = record["stays"][0].as_object_mut().expect("an entry");
    assert!(entry.remove("wording").is_some(), "worded");
    let host = json!({ "entity": town.person("ann"), "entity_type": "person" });
    assert_eq!(
        record,
        json!({ "stays": [ { "host": host, "place": place, "until": until } ] })
    );
}

/// The host's terms decide whether an invitation is needed at all, the sleeper's whether they may sleep:
/// `ben`, a boarder, is under no rule. (Review #836 N4.)
#[test]
fn the_hosts_terms_govern_the_asking_and_the_sleepers_the_sleeping() {
    let section = r#"{ "parameters": [
        { "own_home_only": true }, { "actor": "boarder", "own_home_only": false } ] }"#;
    let classes = r#"[ { "class": "boarder", "of": "person", "tag": "boarder" } ]"#;
    let split = Some((section, classes));
    let mut town = homes::town(split, &[("ben", "birch-flat"), ("cy", "birch-flat")]);
    assert!(!offered(&town, "ben", "cy"));
    assert_eq!(
        ask(&mut town, "ben", "cy").0,
        ActionResult::Rejected(Rejection::NoSupportedInteraction)
    );
    assert!(!may_sleep_now(&mut town, "cy"));

    let mut town = homes::town(split, &[("ann", "ash-flat"), ("ben", "ash-flat")]);
    assert!(
        offered(&town, "ann", "ben"),
        "asked, though they need not be"
    );
    assert!(may_sleep_now(&mut town, "ben"));
}

/// The provider's answers for ben until `until`, held against what he is offered and shown of sleep.
fn bens_occasions(town: &mut Town, until: i64) -> Vec<i64> {
    let ben = town.person("ben");
    check(town.now().seconds(), until, 120, true, |at| {
        town.pass_to(instant(at));
        let next = SleepSystem.next_occasion(&town.world.read(), ben, town.now());
        let reasons = [
            offer_refusal::<Sleep>(town, "ben"),
            offer_refusal::<SleepUntil>(town, "ben"),
        ]
        .map(|refusal| match refusal {
            Some(Rejection::System { code, .. }) => Some(code.to_string()),
            other => other.map(|refusal| format!("{refusal:?}")),
        });
        (
            (reasons, stays(town, "ben")),
            next.map(|next| next.seconds()),
        )
    })
}

/// `ARC-398`: the end of the invitation is an instant at which what the guest is offered and shown changes
/// with no fact; in the street, where it is no bed, his record of it still goes.
#[test]
fn its_end_is_one_of_the_guests_occasions() {
    for walks_out in [false, true] {
        let mut town = homes::town(ON, &[("ann", "ash-flat"), ("ben", "ash-flat")]);
        invited(&mut town, "ann", "ben");
        if walks_out {
            assert!(accepted(&town.walk("ben", "street").0));
        }
        assert_eq!(
            bens_occasions(&mut town, DAY),
            [MORNING - 15 * 60, MORNING, 17 * 3_600],
            "sleep-until moves to the next morning, the invitation ends, that morning comes within reach \
             (in the street: {walks_out})"
        );
    }
}

/// The same for a guest who sleeps past it, whose offers do not change: from 01:00 to 09:00, asked until 07:00.
#[test]
fn its_end_is_an_occasion_of_a_guest_asleep() {
    let mut town = homes::town(ON, &[("ann", "ash-flat"), ("ben", "ash-flat")]);
    invited(&mut town, "ann", "ben");
    let eight_hours = 480;
    assert!(accepted(&town.sleep("ben", eight_hours).0));
    let before_the_alarm = town.now().seconds() + i64::from(eight_hours) * 60 - 1;
    assert!(before_the_alarm > MORNING);
    assert_eq!(bens_occasions(&mut town, before_the_alarm), [MORNING]);
    assert!(town.asleep("ben").is_some(), "he slept through it");
}

const INSTANCE: u128 = 0x5eed_0000_0000_0000_0000_0000_0835_0001;

/// A saved street of homes in which ann has asked ben to stay, a minute after it began.
fn asked_and_saved(
    scratch: &mineworld_test_support::Scratch,
) -> (PersistentWorld, EntityId, EntityId) {
    let Assembled {
        world,
        people,
        facts,
        ..
    } = homes::assemble(ON, &[("ann", "ash-flat"), ("ben", "ash-flat")]);
    let backend = SqliteBackend::create(scratch, Durability::ProcessCrash).expect("creates");
    let creation = Creation {
        instance: INSTANCE,
        pack: "stay-test".to_owned(),
        at: GENESIS,
        facts,
    };
    let (mut saved, _) =
        PersistentWorld::create(Box::new(backend), world, creation).expect("a save is created");
    let now = instant(GENESIS.seconds() + 60);
    let _ = saved.advance_to(now).expect("advances");
    let ask = mineworld_contracts::ActionIntent::new(
        mineworld_contracts::ActionId::from_raw(1),
        people["ann"],
        record(&InviteToStay {}),
        now,
    )
    .with_target(people["ben"]);
    let done = saved.dispatch(&ask, now).expect("answers");
    assert!(accepted(done.result()), "{:?}", done.result());
    (saved, people["ann"], people["ben"])
}

/// What `host` and `guest` hold of invitations to stay; each has one.
fn both_sides(world: &World, host: EntityId, guest: EntityId) -> (SentStays, StayInvitations) {
    let read = world.read();
    let sent = read.component::<SentStays>(host).expect("the host's");
    let held = read
        .component::<StayInvitations>(guest)
        .expect("the guest's");
    assert_eq!((sent.held().len(), held.held().len()), (1, 1));
    (sent.clone(), held.clone())
}

/// Stopped after the invitation and opened again: the same invitation on both sides, admitting a second before its end
/// and refusing at it.
#[test]
fn a_restart_keeps_it_and_its_end() {
    for (at, admitted) in [(MORNING - 1, true), (MORNING, false)] {
        let scratch = mineworld_test_support::scratch!(empty "stay-restart");
        let (saved, ann, ben) = asked_and_saved(&scratch);
        let before = both_sides(saved.world(), ann, ben);
        drop(saved);

        let backend = SqliteBackend::open(&scratch, Durability::ProcessCrash).expect("opens");
        let (mut resumed, _) =
            PersistentWorld::resume(Box::new(backend), homes::composed().0).expect("resumes");
        assert_eq!(both_sides(resumed.world(), ann, ben), before);
        let now = instant(at);
        let _ = resumed.advance_to(now).expect("advances");
        let sleep = mineworld_contracts::ActionIntent::new(
            mineworld_contracts::ActionId::from_raw(2),
            ben,
            record(&Sleep::new(60)),
            now,
        );
        let done = resumed.dispatch(&sleep, now).expect("answers");
        assert_eq!(accepted(done.result()), admitted, "at {at}");
    }
}
