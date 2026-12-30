//! LT-s r4 (`pr-lt-s-sleep-home.md` §10a): host and guest both see that an invitation to stay stands, until when, and
//! nobody else does. In a town of this file's own, on a quay, with a morning for each class of person that is not the
//! pack's 07:00. Times by hand: a test world begins at 01:00.
//!
//! ```text
//! lantern-house   home of odile, piet and sana
//! mill-loft       home of ruo
//! quay            outside; tove has no home
//! the morning     09:00 for everyone, 07:10 for bakers: piet is one
//! ```

mod support;

use mineworld_contracts::{Action, EntityId, EventEnvelope, Rejection, WorldTime};
use mineworld_presence::{OccasionProvider, PerceptionProvider};
use mineworld_sleep::{InviteToStay, Sleep, SleepSystem};
use serde_json::{Value, json};
use support::homes::{Homes, not_my_home, offer_refusal};
use support::{Town, accepted, record};

const QUAY: Homes = Homes {
    places: &[
        ("quay", "open"),
        ("lantern-house", "residential"),
        ("mill-loft", "residential"),
    ],
    people: &[
        ("odile", Some("lantern-house"), None),
        ("piet", Some("lantern-house"), Some("baker")),
        ("sana", Some("lantern-house"), None),
        ("ruo", Some("mill-loft"), None),
        ("tove", None, None),
    ],
};
const EVERYONE: [&str; 5] = ["odile", "piet", "sana", "ruo", "tove"];
const SECTION: &str = r#"{ "parameters": [
    { "own_home_only": true, "morning_minute": 540 }, { "actor": "baker", "morning_minute": 430 } ] }"#;
const CLASSES: &str = r#"[ { "class": "baker", "of": "person", "tag": "baker" } ]"#;

const DAY: i64 = 86_400;
const NINE: i64 = 9 * 3_600;
const TEN_PAST_SEVEN: i64 = 7 * 3_600 + 10 * 60;

const HOSTS: &str = "sent-stays";
const GUESTS: &str = "stay-invitations";

fn instant(seconds: i64) -> WorldTime {
    WorldTime::from_seconds(seconds)
}

/// Everybody in the lantern house at 01:00.
fn together() -> Town {
    QUAY.town(
        Some((SECTION, CLASSES)),
        &EVERYONE.map(|who| (who, "lantern-house")),
    )
}

fn ask(town: &mut Town, host: &str, guest: &str) -> Vec<EventEnvelope> {
    let (host, guest) = (town.person(host), town.person(guest));
    let (result, facts) = town.submit_now(host, Some(guest), record(&InviteToStay {}));
    assert!(accepted(&result), "{result:?}");
    facts
}

/// Every record of `kind` that `who` is shown, with whom it is about.
fn shown(town: &Town, who: &str, kind: &str) -> Vec<(EntityId, Value)> {
    town.observation(who)
        .entities()
        .iter()
        .flat_map(|entity| entity.components())
        .filter(|record| record.component_type().as_str() == kind)
        .map(|record| (record.entity(), record.payload().clone()))
        .collect()
}

/// The entries of the one record of `kind` that `who` has, all about themself; none without it.
fn entries(town: &Town, who: &str, kind: &str) -> Vec<Value> {
    let found = shown(town, who, kind);
    assert!(found.len() <= 1, "{found:?}");
    let listed = if kind == HOSTS { "sent" } else { "stays" };
    found
        .into_iter()
        .flat_map(|(about, record)| {
            assert_eq!(about, town.person(who));
            let entries = record[listed].as_array().expect("a list").clone();
            assert!(!entries.is_empty(), "an empty record is not shown");
            entries
        })
        .collect()
}

/// Until when each entry of `kind` holds, as `who` is shown them.
fn ends(town: &Town, who: &str, kind: &str) -> Vec<i64> {
    entries(town, who, kind)
        .iter()
        .map(|entry| entry["until"].as_i64().expect("an instant"))
        .collect()
}

/// The entry of one invitation as its host or guest is shown it: `role` is what the other one is to them.
fn entry(town: &Town, role: &str, other: &str, text: &str, until: i64) -> Value {
    let (other, place) = (town.person(other), town.place("lantern-house").entity_id());
    json!({
        role: { "entity": other, "entity_type": "person" },
        "place": { "entity": place, "entity_type": "place" },
        "until": until,
        "wording": {
            "text": text,
            "refs": [
                { "entity": { "id": other, "as": "person" } },
                { "entity": { "id": place, "as": "place" } },
                { "instant": until },
            ],
        },
    })
}

fn next_occasion(town: &Town, who: &str, after: i64) -> Option<i64> {
    SleepSystem
        .next_occasion(&town.world.read(), town.person(who), instant(after))
        .map(WorldTime::seconds)
}

/// The host alone is shown theirs and the guest alone theirs, each about themself and in their own words; a housemate
/// and a stranger in the same room are shown neither.
#[test]
fn each_of_the_two_is_shown_their_own_side_and_nobody_else_either() {
    let mut town = together();
    ask(&mut town, "odile", "ruo");
    assert_eq!(
        entries(&town, "odile", HOSTS),
        [entry(
            &town,
            "guest",
            "ruo",
            "I invited {0} to stay the night at {1}, until {2}.",
            NINE
        )]
    );
    assert_eq!(
        entries(&town, "ruo", GUESTS),
        [entry(
            &town,
            "host",
            "odile",
            "{0} invited me to stay the night at {1}, until {2}.",
            NINE
        )]
    );
    for (who, kind) in EVERYONE
        .into_iter()
        .flat_map(|who| [(who, HOSTS), (who, GUESTS)])
        .filter(|side| ![("odile", HOSTS), ("ruo", GUESTS)].contains(side))
    {
        assert!(shown(&town, who, kind).is_empty(), "{who} is shown {kind}");
    }
}

/// Q-LTs-8: a host who sees that it stands may ask again. It is still offered, accepted, and one entry on each side.
#[test]
fn asking_again_is_accepted_and_leaves_one_entry_on_each_side() {
    let mut town = together();
    let offered = |town: &Town| {
        let ruo = town.person("ruo");
        town.observation("odile").affordances().iter().any(|offer| {
            *offer.action_type() == InviteToStay::ACTION_TYPE
                && offer.target() == Some(ruo)
                && offer.is_available()
        })
    };
    for (at, until) in [
        (town.now().seconds(), NINE),
        (NINE - 16 * 60, NINE),
        // The end of the first still ahead, and already the next day's asked for: the new end, once.
        (NINE - 60, DAY + NINE),
        (DAY + NINE + 60, 2 * DAY + NINE),
    ] {
        town.pass_to(instant(at));
        assert!(offered(&town), "at {at}");
        assert_eq!(ask(&mut town, "odile", "ruo").len(), 1);
        assert_eq!(ends(&town, "odile", HOSTS), [until], "the host, at {at}");
        assert_eq!(ends(&town, "ruo", GUESTS), [until], "the guest, at {at}");
    }
}

/// The end is the world's own morning, and at it neither side is shown anything.
#[test]
fn both_sides_go_at_the_same_instant() {
    let mut town = together();
    ask(&mut town, "piet", "ruo");
    for (at, sides) in [
        (TEN_PAST_SEVEN - 1, vec![TEN_PAST_SEVEN]),
        (TEN_PAST_SEVEN, vec![]),
    ] {
        town.pass_to(instant(at));
        assert_eq!(ends(&town, "piet", HOSTS), sides, "the host, at {at}");
        assert_eq!(ends(&town, "ruo", GUESTS), sides, "the guest, at {at}");
    }
}

/// Two hosts of one home with different mornings, whoever asked last: an entry for each, and the bed is open until the
/// later of them.
#[test]
fn with_two_hosts_the_bed_is_open_until_the_later_morning() {
    for hosts in [["odile", "piet"], ["piet", "odile"]] {
        for (at, open) in [
            (TEN_PAST_SEVEN - 1, true),
            (TEN_PAST_SEVEN, true),
            (NINE - 1, true),
            (NINE, false),
        ] {
            let mut town = together();
            for host in hosts {
                ask(&mut town, host, "ruo");
            }
            assert_eq!(ends(&town, "odile", HOSTS), [NINE]);
            assert_eq!(ends(&town, "piet", HOSTS), [TEN_PAST_SEVEN]);
            let mut both = ends(&town, "ruo", GUESTS);
            both.sort_unstable();
            assert_eq!(both, [TEN_PAST_SEVEN, NINE]);

            town.pass_to(instant(at));
            let refusal = offer_refusal::<Sleep>(&town, "ruo");
            assert_eq!(refusal, (!open).then(not_my_home), "{hosts:?} at {at}");
            let ruo = town.person("ruo");
            let (result, _) = town.submit_now(ruo, None, record(&Sleep::new(60)));
            assert_eq!(accepted(&result), open, "{hosts:?} at {at}");
        }
    }
}

/// `ARC-398`: the end is an occasion of host and guest, each at a place of their own. Ten minutes before it the next
/// change of `sleep-until`, with no invitation, is at 19:00.
#[test]
fn its_end_is_an_occasion_of_host_and_guest_wherever_they_are() {
    let mut town = together();
    ask(&mut town, "odile", "ruo");
    town.walk("odile", "quay");
    town.walk("ruo", "quay");
    town.walk("ruo", "mill-loft");
    let ten_to = NINE - 10 * 60;
    town.pass_to(instant(ten_to));
    let nineteen = 19 * 3_600;
    for (who, next) in [
        ("odile", NINE),
        ("ruo", NINE),
        ("sana", nineteen),
        ("tove", nineteen),
    ] {
        assert_eq!(next_occasion(&town, who, ten_to), Some(next), "{who}");
        assert_eq!(next_occasion(&town, who, NINE), Some(nineteen), "{who}");
    }
}

/// Asleep past it, host and guest still have it as their next occasion; a sleeper with no invitation has none.
#[test]
fn its_end_is_an_occasion_of_a_sleeper_too() {
    let mut town = together();
    ask(&mut town, "odile", "ruo");
    for who in ["odile", "ruo", "sana"] {
        assert!(accepted(&town.sleep(who, 600).0), "{who}");
        assert!(town.now().seconds() + 9 * 3_600 > NINE, "past nine");
    }
    let now = town.now().seconds();
    for (who, next) in [("odile", Some(NINE)), ("ruo", Some(NINE)), ("sana", None)] {
        assert_eq!(next_occasion(&town, who, now), next, "{who}");
    }
}

/// §10a.10: a guest who is out reads that they can sleep at the host's, while the invitation stands; a stranger never.
#[test]
fn a_guest_who_is_out_reads_where_they_can_sleep() {
    let mut town = together();
    let told = |town: &Town, who: &str| -> Vec<Value> {
        shown(town, who, "place-uses")
            .into_iter()
            .flat_map(|(_, record)| record.as_array().expect("places").clone())
            .collect()
    };
    ask(&mut town, "odile", "tove");
    for who in ["tove", "ruo"] {
        town.walk(who, "quay");
    }
    let place =
        json!({ "entity": town.place("lantern-house").entity_id(), "entity_type": "place" });
    let bed =
        json!({ "place": place, "uses": [ { "action": "sleep", "words": "I can sleep there" } ] });
    // The place itself, not only its uses: another pack may give an own place a use of its own.
    let own = |town: &Town| {
        let read = town.world.read();
        SleepSystem.own_places(&read, town.person("tove")).len()
    };
    town.pass_to(instant(NINE - 1));
    assert_eq!(told(&town, "tove"), [bed]);
    assert_eq!(own(&town), 1);
    assert!(
        told(&town, "ruo").iter().all(|each| each["place"] != place),
        "nobody asked ruo"
    );
    town.pass_to(instant(NINE));
    assert!(told(&town, "tove").is_empty());
    assert_eq!(own(&town), 0, "her place for the night no longer");
}

/// Refusals are what they were: r4 refuses nothing because an invitation stands.
#[test]
fn a_housemate_is_still_not_asked() {
    let mut town = together();
    ask(&mut town, "odile", "ruo");
    let (odile, sana) = (town.person("odile"), town.person("sana"));
    let (result, _) = town.submit_now(odile, Some(sana), record(&InviteToStay {}));
    assert_eq!(
        result,
        mineworld_contracts::ActionResult::Rejected(Rejection::NoSupportedInteraction)
    );
    assert!(shown(&town, "sana", GUESTS).is_empty());
}
