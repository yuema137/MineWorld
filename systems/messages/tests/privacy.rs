//! Who sees what (`pr-messages-pack.md` §4 F1, r6 Q9).
//!
//! ```text
//! each_resident_sees_only_their_own_envelopes_and_no_body_anywhere
//!     two residents of the flats and a visitor present: each resident's observation lists only the
//!     envelopes addressed to them; the housemate and the visitor see none of the other's; the resident
//!     away sees none; and no frame of anyone's observation carries a body or the raw mailbox
//! known_people_are_disclosed_with_has_postal_address_only
//!     ana knows cy (housed) and vic (not): one boolean each, never which home
//! ```

mod support;

use mineworld_messages::{LettersWaiting, MessageSent, PostalAddresses};
use support::{DAY, HOUR, MINUTE, Recipe, Town, of, record, records_of};

const NINE: i64 = 9 * HOUR;

#[test]
fn each_resident_sees_only_their_own_envelopes_and_no_body_anywhere() {
    let mut town = Town::begin(&Recipe::default());
    let bodies = [
        "For Ana alone: the key is under the mat.",
        "For Ben alone: happy birthday.",
    ];
    let (_, to_ana) = town.send("cy", &["ana"], bodies[0], NINE);
    let (_, to_ben) = town.send("dee", &["ben"], bodies[1], NINE + MINUTE);
    let (ana_letter, ben_letter) = (
        of::<MessageSent>(&to_ana)[0].letter().id,
        of::<MessageSent>(&to_ben)[0].letter().id,
    );
    town.advance(2 * DAY);
    for person in ["ana", "ben", "vic"] {
        town.walk(person, "flats", 2 * DAY + HOUR);
    }
    let at = 2 * DAY + 2 * HOUR;
    let (ana, ben, vic) = (town.id("ana"), town.id("ben"), town.id("vic"));

    let seen = town.observe("ana", at);
    let mine = record::<LettersWaiting>(&seen, ana, "letters-waiting").expect("ana's envelope");
    assert_eq!(
        mine.envelopes.iter().map(|e| e.id).collect::<Vec<_>>(),
        [ana_letter]
    );
    assert_eq!(
        records_of(&seen, "letters-waiting"),
        1,
        "nothing about ben or vic"
    );

    let seen = town.observe("ben", at);
    let his = record::<LettersWaiting>(&seen, ben, "letters-waiting").expect("ben's envelope");
    assert_eq!(
        his.envelopes.iter().map(|e| e.id).collect::<Vec<_>>(),
        [ben_letter]
    );
    assert_eq!(records_of(&seen, "letters-waiting"), 1);

    let seen = town.observe("vic", at);
    assert_eq!(
        records_of(&seen, "letters-waiting"),
        0,
        "a visitor sees no envelope"
    );
    assert!(
        seen.affordances()
            .iter()
            .all(|o| o.action_type().as_str() != "read-message")
    );

    town.walk("ana", "street", at + MINUTE);
    let seen = town.observe("ana", at + MINUTE);
    assert_eq!(
        records_of(&seen, "letters-waiting"),
        0,
        "away from home, nothing"
    );
    assert!(
        seen.affordances()
            .iter()
            .all(|o| o.action_type().as_str() != "read-message")
    );

    // Ben reads his; then everyone looks once more, at home and away.
    let (_, _) = town.read("ben", ben_letter, at + 2 * MINUTE);
    for person in ["ana", "ben", "cy", "dee", "vic"] {
        town.observe(person, at + 3 * MINUTE);
    }
    let _ = vic;

    assert!(town.frames.len() >= 9);
    for frame in &town.frames {
        for body in bodies {
            assert!(
                !frame.contains(body),
                "an observation carried a body: {frame}"
            );
        }
        assert!(
            !frame.contains("\"mailbox\""),
            "the raw mailbox was disclosed: {frame}"
        );
    }
}

#[test]
fn known_people_are_disclosed_with_has_postal_address_only() {
    let mut town = Town::begin(&Recipe {
        with_social: true,
        ..Recipe::default()
    });
    town.talk("ana", "cy", "Hello, Cy.", NINE);
    town.talk("ana", "vic", "Hello, stranger.", NINE + MINUTE);
    let seen = town.observe("ana", NINE + 2 * MINUTE);
    let ana = town.id("ana");
    let known = record::<PostalAddresses>(&seen, ana, "postal-addresses").expect("the record");
    let lines: Vec<_> = known
        .known
        .iter()
        .map(|line| (line.person, line.has_postal_address))
        .collect();
    assert!(lines.contains(&(town.person("cy"), true)), "{lines:?}");
    assert!(lines.contains(&(town.person("vic"), false)), "{lines:?}");
    let json = serde_json::to_string(&known).expect("encodes");
    let cottage = serde_json::to_string(&town.place("cottage")).expect("encodes");
    assert!(!json.contains(&cottage), "never which home: {json}");
    assert!(json.contains("has-postal-address"), "{json}");
    // Nobody else's observation carries ana's record.
    let seen = town.observe("cy", NINE + 2 * MINUTE);
    assert!(record::<PostalAddresses>(&seen, ana, "postal-addresses").is_none());
}

/// Red team N4: messages reads relationships' `knows` edges by id; this pins the id to the owner's.
#[test]
fn the_knows_id_is_relationships_own() {
    assert_eq!(
        mineworld_messages::KNOWS_RELATION,
        mineworld_relationships::knows().as_str()
    );
}
