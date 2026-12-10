//! Every `send-message` refusal by name, in §3's order, each recording nothing; and the rolling daily
//! limit (`pr-messages-pack.md` §3, §12).

mod support;

use mineworld_contracts::{ActionResult, Rejection};
use mineworld_messages::{ChannelName, LetterBody, MessageId, SendMessage};
use support::{DAY, HOUR, MINUTE, Recipe, Town, accepted, code, text};

const NINE: i64 = 9 * HOUR;

/// Sends the request `build` makes from ana at `at`; asserts the refusal and that nothing was
/// recorded.
fn refused(
    town: &mut Town,
    build: impl FnOnce(&Town) -> SendMessage,
    at: i64,
    expected: Rejection,
) {
    let request = build(town);
    let state = town.state();
    let (result, facts) = town.act("ana", &request, at);
    assert_eq!(
        result,
        ActionResult::Rejected(expected.clone()),
        "{expected:?}"
    );
    assert!(facts.is_empty(), "{expected:?} records nothing");
    assert_eq!(town.state(), state, "{expected:?} changes nothing");
}

#[test]
fn every_refusal_by_name_in_order() {
    let mut town = Town::begin(&Recipe::messages("max_recipients: 2\nmax_body_bytes: 12\n"));
    fn to(town: &Town, names: &[&str]) -> Vec<mineworld_contracts::PersonId> {
        names.iter().map(|name| town.person(name)).collect()
    }
    fn letter(town: &Town, names: &[&str], words: &str) -> SendMessage {
        SendMessage::letter(to(town, names), text(words))
    }

    refused(
        &mut town,
        |town| letter(town, &[], "Hi").on(ChannelName::new("text")),
        NINE,
        code("unknown-channel"),
    );
    refused(
        &mut town,
        |town| letter(town, &[], "Hi"),
        NINE,
        code("no-recipient"),
    );
    refused(
        &mut town,
        |town| letter(town, &["ben", "cy", "dee"], "Hi"),
        NINE,
        code("too-many-recipients"),
    );
    // A Place relabelled as a person, an id nobody has, and a person named twice are unknown.
    let street = town.id("street");
    for forged in [street, mineworld_contracts::EntityId::from_raw(9_999)] {
        refused(
            &mut town,
            |_| {
                let id = mineworld_contracts::PersonId::new(
                    forged,
                    mineworld_contracts::EntityType::Person,
                )
                .expect("the label is taken at its word");
                SendMessage::letter(vec![id], text("Hi"))
            },
            NINE,
            code("recipient-unknown"),
        );
    }
    refused(
        &mut town,
        |town| letter(town, &["cy", "cy"], "Hi"),
        NINE,
        code("recipient-unknown"),
    );
    refused(
        &mut town,
        |town| letter(town, &["vic"], "Hi"),
        NINE,
        code("recipient-unreachable"),
    );
    refused(
        &mut town,
        |town| letter(town, &["cy"], "Thirteen byte"),
        NINE,
        code("body-too-large"),
    );
    let blank = SendMessage::letter(to(&town, &["cy"]), LetterBody::new("   \n "));
    let invalid = town.act("ana", &blank, NINE).0;
    assert!(
        matches!(&invalid, ActionResult::Rejected(Rejection::System { code, .. }) if code.as_str() == "body-invalid"),
        "{invalid:?}"
    );
    refused(
        &mut town,
        |town| letter(town, &["cy"], "Re: hi").replying_to(MessageId::new(town.person("cy"), 9)),
        NINE,
        code("unknown-reply"),
    );

    // Two reasons at once report the first: an unknown channel to nobody is `unknown-channel`.
    refused(
        &mut town,
        |town| letter(town, &["vic"], "This body is far too long").on(ChannelName::new("call")),
        NINE,
        code("unknown-channel"),
    );

    // A dead recipient is unknown at the post office.
    let dee = town.id("dee");
    town.world_mut()
        .destroy_entity(dee)
        .expect("dee is destroyed");
    refused(
        &mut town,
        |town| letter(town, &["dee"], "Hi"),
        NINE,
        code("recipient-unknown"),
    );
}

#[test]
fn an_unconfigured_world_offers_nothing_and_refuses_with_no_supported_interaction() {
    let mut town = Town::begin(&Recipe {
        messages: None,
        ..Recipe::default()
    });
    let request = SendMessage::letter(vec![town.person("cy")], text("Hi"));
    let (result, facts) = town.act("ana", &request, NINE);
    assert_eq!(
        result,
        ActionResult::Rejected(Rejection::NoSupportedInteraction)
    );
    assert!(facts.is_empty());
    let seen = town.observe("ana", NINE);
    assert!(
        seen.affordances()
            .iter()
            .all(|offer| offer.action_type().as_str() != "send-message")
    );
}

#[test]
fn the_twenty_first_letter_in_a_day_is_over_the_daily_limit() {
    let mut town = Town::begin(&Recipe::default());
    let first = NINE;
    for index in 0..20 {
        let (result, _) = town.send("ana", &["cy"], "Again.", first + index * MINUTE);
        accepted(&result, "within the limit");
    }
    let (result, facts) = town.send("ana", &["cy"], "Once more.", first + 20 * MINUTE);
    assert_eq!(result, ActionResult::Rejected(code("over-daily-limit")));
    assert!(facts.is_empty());
    // Others are not limited by ana's count; ana herself is again 24 h after her first letter.
    let (result, _) = town.send("ben", &["cy"], "Mine.", first + 21 * MINUTE);
    accepted(&result, "another sender");
    let (result, _) = town.send("ana", &["cy"], "A new day.", first + DAY + 1);
    accepted(&result, "the window rolled");
}
