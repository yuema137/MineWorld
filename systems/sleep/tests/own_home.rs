//! LT-s §3.1: `own_home_only`. Who may sleep in whose home, for `sleep` and `sleep-until`, as dispatch
//! answers and as the offers say, on the street of homes (`support/homes.rs`).
//!
//! ```text
//!              ash-flat  birch-flat  loft   cabin   street      cabin: a home, not tagged residential
//! off          all       all         all    nobody  nobody      today's rule
//! on           ann, bea  ben         nobody nobody  nobody      cy, who has no home, sleeps nowhere
//!                                                              (an invitation opens a home: stay.rs)
//! ```
//!
//! A rule of the list decides before it does; a region may set it alone; `sleep` reads `home` through its
//! published reads only and declares no dependency on it.

mod support;

use std::path::Path;

use mineworld_contracts::{Action, ActionRecord, ActionResult, Rejection, WorldTime};
use mineworld_conversation::{Spoke, Talk, Utterance};
use mineworld_home::HomeSystem;
use mineworld_kernel::{System, SystemIdentity};
use mineworld_presence::PresenceSystem;
use mineworld_sdk::SystemPack;
use mineworld_sdk::interactions::{InteractionSection, Section};
use mineworld_sleep::{Sleep, SleepSystem, SleepUntil};
use serde::Deserialize;
use support::homes::{self, OWN_HOME_ONLY, not_my_home, offer_refusal};
use support::{Town, accepted, facts_of, record};

const HOMES: [&str; 5] = ["ash-flat", "birch-flat", "loft", "cabin", "street"];
const PEOPLE: [&str; 5] = ["ann", "bea", "ben", "cy", "dee"];

/// 07:00 on day 0: the morning `sleep-until` is offered for at 01:00.
const MORNING: WorldTime = WorldTime::from_seconds(7 * 3_600);

/// Whether `who` may sleep at `place`: the one verdict that dispatch and offer give for `sleep` and for
/// `sleep-until`. Panics when any two of the four differ, or a refusal is not the place's.
fn may_sleep(section: Option<(&str, &str)>, who: &str, place: &'static str) -> bool {
    refusal(section, who, place).is_none()
}

/// Why `who` may not sleep at `place`, by the same four; [`None`] when they may.
fn refusal(section: Option<(&str, &str)>, who: &str, place: &'static str) -> Option<Rejection> {
    let requests: [ActionRecord; 2] = [record(&Sleep::new(60)), record(&SleepUntil::new(MORNING))];
    let mut verdicts = Vec::new();
    for request in requests {
        let mut town = homes::town(section, &[(who, place)]);
        for refusal in [
            offer_refusal::<Sleep>(&town, who),
            offer_refusal::<SleepUntil>(&town, who),
        ] {
            verdicts.push(refusal);
        }
        let actor = town.person(who);
        let (result, _) = town.submit(actor, None, request);
        match result {
            ActionResult::Accepted { .. } => verdicts.push(None),
            ActionResult::Rejected(refusal) => verdicts.push(Some(refusal)),
            ActionResult::Unavailable => panic!("sleep is enabled"),
        }
    }
    assert!(
        verdicts.iter().all(|verdict| *verdict == verdicts[0])
            && [None, Some(Rejection::PermissionDenied), Some(not_my_home())]
                .contains(&verdicts[0]),
        "{who} at {place}: offers and dispatch differ: {verdicts:?}"
    );
    verdicts.remove(0)
}

/// The people who may sleep at each of [`HOMES`].
fn table(section: Option<(&str, &str)>) -> [Vec<&'static str>; 5] {
    HOMES.map(|place| {
        PEOPLE
            .into_iter()
            .filter(|who| may_sleep(section, who, place))
            .collect()
    })
}

#[test]
fn unsaid_or_off_anybody_sleeps_in_any_residential_place() {
    let today = [
        PEOPLE.to_vec(),
        PEOPLE.to_vec(),
        PEOPLE.to_vec(),
        vec![],
        vec![],
    ];
    assert_eq!(table(None), today);
    let off = r#"{ "parameters": [ { "own_home_only": false } ] }"#;
    assert_eq!(table(Some((off, "[]"))), today);
}

/// Another's home, a residential place nobody lives in, and one's own home when it is not residential
/// are all refused; and whoever has no home has no bed.
#[test]
fn on_a_person_sleeps_in_their_own_residential_home_alone() {
    assert_eq!(
        table(Some((OWN_HOME_ONLY, "[]"))),
        [vec!["ann", "bea"], vec!["ben"], vec![], vec![], vec![]]
    );
}

/// Only somebody else's home is refused by whose home it is, an empty one like a neighbour's. The street, a home that is
/// no bed, a rule that forbids and a world without the parameter answer as they always did.
#[test]
fn only_a_home_that_is_not_theirs_is_refused_by_its_own_name() {
    let on = Some((OWN_HOME_ONLY, "[]"));
    let denied = Some(Rejection::PermissionDenied);
    let expected = [
        ("ash-flat", Some(not_my_home())),
        ("birch-flat", None),
        ("loft", Some(not_my_home())),
        ("cabin", denied.clone()),
        ("street", denied.clone()),
    ];
    for (place, reason) in expected {
        assert_eq!(refusal(on, "ben", place), reason, "ben at {place}");
    }
    assert_eq!(refusal(None, "ben", "street"), denied);
    let forbidden = r#"{
      "rules": [ { "action": "sleep", "effect": "forbid" } ],
      "parameters": [ { "own_home_only": true } ]
    }"#;
    assert_eq!(refusal(Some((forbidden, "[]")), "ben", "ash-flat"), denied);
}

/// The refused offer of `sleep` and the refused request say why, once, and nothing else is worded.
#[test]
fn a_person_refused_a_strangers_bed_reads_why() {
    const WHY: &str = "I may not sleep here: this is not my home, and nobody who lives here has asked me to stay.";
    let town = homes::town(
        Some((OWN_HOME_ONLY, "[]")),
        &[("ben", "ash-flat"), ("dee", "cabin")],
    );
    let read = town.world.read();
    for (who, reason, why) in [
        ("ben", not_my_home(), Some(WHY)),
        ("ann", Rejection::PermissionDenied, None),
        ("dee", Rejection::PermissionDenied, None),
    ] {
        let person = town.person(who);
        let offers: Vec<Option<String>> = town
            .observation(who)
            .affordances()
            .iter()
            .filter(|offer| offer.target().is_none())
            .filter(|offer| offer.unavailable_reason() == Some(&reason))
            .map(|offer| {
                SleepSystem
                    .word_offer(offer, person, &read)
                    .map(|wording| wording.text().to_owned())
            })
            .collect();
        assert_eq!(
            offers.len(),
            2,
            "{who}: sleep and sleep-until, both refused"
        );
        let said: Vec<&str> = offers.iter().flatten().map(String::as_str).collect();
        assert_eq!(said, Vec::from_iter(why), "{who}");
        let request = mineworld_sdk::wording::RefusedRequest {
            action_type: &Sleep::ACTION_TYPE,
            target: None,
            payload: None,
        };
        let answered = SleepSystem.word_refusal(&reason, request, person, &read);
        assert_eq!(
            answered.as_ref().map(|wording| wording.text()),
            why,
            "{who}"
        );
    }
}

/// I-s-4: a rule makes the cabin a guesthouse, where everybody sleeps, and another forbids `ash-flat` even
/// to those who live there; the rest stays with the parameter.
#[test]
fn a_rule_of_the_list_outranks_own_home() {
    let section = r#"{
      "rules": [
        { "action": "sleep", "place": "guesthouse", "effect": "permit" }
      ],
      "parameters": [ { "own_home_only": true } ],
      "regions": { "ash-flat": { "rules": [ { "action": "sleep", "effect": "forbid" } ] } }
    }"#;
    let classes = r#"[ { "class": "guesthouse", "of": "place", "tag": "cabin" } ]"#;
    assert_eq!(
        table(Some((section, classes))),
        [vec![], vec!["ben"], vec![], PEOPLE.to_vec(), vec![]]
    );
}

/// The parameter is resolved where the sleeper is: on in one home only.
#[test]
fn a_region_may_hold_the_rule_alone() {
    let section = r#"{
      "regions": { "birch-flat": { "parameters": [ { "own_home_only": true } ] } }
    }"#;
    assert_eq!(
        table(Some((section, "[]"))),
        [
            PEOPLE.to_vec(),
            vec!["ben"],
            PEOPLE.to_vec(),
            vec![],
            vec![]
        ]
    );
}

/// Every check in order (I-s-7): in a stranger's home the place is the reason, mid-line too; at home,
/// mid-line, the line is.
#[test]
fn mid_line_a_strangers_home_is_refused_for_the_place_and_ones_own_for_the_line() {
    for (speaker, listener, refusal) in [
        ("ben", "ann", not_my_home()),
        ("ann", "ben", Rejection::Busy),
    ] {
        let mut town = homes::town(
            Some((OWN_HOME_ONLY, "[]")),
            &[("ann", "ash-flat"), ("ben", "ash-flat")],
        );
        long_line(&mut town, speaker, listener);
        assert_eq!(
            offer_refusal::<Sleep>(&town, speaker),
            Some(refusal.clone())
        );
        assert_eq!(
            offer_refusal::<SleepUntil>(&town, speaker),
            Some(refusal.clone())
        );
        let (result, _) = town.sleep(speaker, 480);
        assert_eq!(result, ActionResult::Rejected(refusal), "{speaker}");
    }
}

/// Seven seconds of speech.
fn long_line(town: &mut Town, from: &str, to: &str) {
    let said = Utterance::new(
        "I was going to tell you about the garden and the bees and the long summer we had when we \
         were young",
    )
    .expect("an utterance");
    let (from, to) = (town.person(from), town.person(to));
    let (result, facts) = town.submit(from, Some(to), record(&Talk::new(said)));
    assert!(accepted(&result), "{result:?}");
    assert_eq!(facts_of::<Spoke>(&facts).len(), 1);
}

/// §3.1 rule 4: written anywhere, true asks for `home`; false, or unsaid, asks for nothing.
#[test]
fn the_rule_on_anywhere_requires_the_home_pack() {
    let requires = |section: &str| {
        let section: Section<SleepSystem> =
            Section::deserialize(&mut serde_json::Deserializer::from_str(section))
                .expect("decodes");
        <SleepSystem as InteractionSection>::requires(&section)
    };
    assert_eq!(requires(OWN_HOME_ONLY), [HomeSystem::ID]);
    assert_eq!(
        requires(
            r#"{ "parameters": [ { "own_home_only": false } ],
                 "regions": { "loft": { "parameters": [ { "own_home_only": true } ] } } }"#
        ),
        [HomeSystem::ID],
        "a region alone"
    );
    assert_eq!(
        requires(r#"{ "parameters": [ { "own_home_only": false } ] }"#),
        []
    );
    assert_eq!(requires("{}"), []);
}

/// I-s-1: `home` is read through its two published reads, its id and nothing else, and the pack's one
/// system dependency is still presence: a world may enable `sleep` without `home`.
#[test]
fn home_is_read_through_its_published_reads_and_never_depended_on() {
    const ALLOWED: [&str; 3] = ["home_of", "residents_of", "HomeSystem"];
    assert_eq!(SleepSystem.declaration().depends_on(), [PresenceSystem::ID]);
    let mut used = Vec::new();
    for entry in std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("src")).expect("src")
    {
        let path = entry.expect("an entry").path();
        let text = std::fs::read_to_string(&path).expect("reads");
        for tail in text.split("mineworld_home::").skip(1) {
            let name: String = tail
                .chars()
                .take_while(|letter| letter.is_alphanumeric() || *letter == '_')
                .collect();
            assert!(
                ALLOWED.contains(&name.as_str()),
                "{}: mineworld_home::{name}",
                path.display()
            );
            used.push(name);
        }
    }
    assert!(used.iter().any(|name| name == "home_of"), "{used:?}");
}
