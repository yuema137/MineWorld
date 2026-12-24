//! Postage, paid before sending (`pr-messages-pack.md` §3.3, ruling Q7), and message ids (N4, F2).
//!
//! ```text
//! postage_zero_consults_no_economy                  one message-sent; no postage or economy fact
//! postage_is_paid_before_the_letter_is_sent         postage-requested → money-transferred
//!                                                   (Entities{payer, payee}) → postage-paid →
//!                                                   message-sent, all in one dispatch
//! a_sender_who_cannot_pay_is_refused_by_name        cannot-pay, nothing recorded
//! a_refused_postage_spends_its_id                   F2: (ana, 1) refused, the next is (ana, 2)
//! ids_advance_at_message_sent_with_postage_zero     F2's other half, and ids across restart+replay
//! composition_refuses_postage_without_payee_or_economy
//! ```

mod support;

use mineworld_contracts::{ActionResult, Visibility};
use mineworld_economy::{PostagePaid, PostageRefused, Wallet};
use mineworld_messages::{
    MessageId, MessageNotSent, MessageSent, MessagesConfiguration, NotSent, PostageRequested,
};
use mineworld_persistence::verify;
use support::{
    DAY, HOUR, POSTAGE, Recipe, Scratch, Town, accepted, code, compose, decode_messages, kinds, of,
};

const NINE: i64 = 9 * HOUR;

fn ids(town: &Town) -> Vec<(String, u64)> {
    let mut ids: Vec<MessageId> = of::<MessageSent>(&town.log)
        .iter()
        .map(|sent| sent.letter().id)
        .chain(
            of::<MessageNotSent>(&town.log)
                .iter()
                .map(MessageNotSent::id),
        )
        .collect();
    ids.sort();
    ids.into_iter()
        .map(|id| {
            let name = town
                .keys
                .iter()
                .find(|(_, entity)| **entity == id.sender().entity_id())
                .map(|(key, _)| key.as_str().to_owned())
                .expect("a person of the town");
            (name, id.n())
        })
        .collect()
}

#[test]
fn postage_zero_consults_no_economy() {
    let mut town = Town::begin(&Recipe::default().with_wallets(&[("ana", 1_000)]));
    let (result, facts) = town.send("ana", &["cy"], "Free post.", NINE);
    accepted(&result, "a letter at postage 0");
    assert_eq!(kinds(&facts), ["message-sent"]);
    assert_eq!(of::<MessageSent>(&facts)[0].letter().postage, 0);
    let wallet: Wallet = town.component(town.id("ana")).expect("ana's wallet");
    assert_eq!(wallet.balance(), 1_000, "no money moved");
}

#[test]
fn postage_is_paid_before_the_letter_is_sent() {
    let mut town =
        Town::begin(&Recipe::messages(POSTAGE).with_wallets(&[("ana", 1_000), ("post-office", 0)]));
    let (result, facts) = town.send("ana", &["cy"], "Paid post.", NINE);
    accepted(&result, "a paid letter");
    assert_eq!(
        kinds(&facts),
        [
            "postage-requested",
            "money-transferred",
            "postage-paid",
            "message-sent"
        ]
    );
    let (ana, office) = (town.id("ana"), town.id("post-office"));
    let requested = &of::<PostageRequested>(&facts)[0];
    assert_eq!(requested.amount(), 82, "US$0.82 in cents");
    assert_eq!(requested.payee(), town.organization("post-office"));
    assert_eq!(
        facts[0].visibility(),
        &Visibility::Entities([ana, office].into())
    );
    assert_eq!(
        facts[1].visibility(),
        &Visibility::Entities([ana, office].into()),
        "the payment is never public: it would reveal that a letter was sent"
    );
    assert_eq!(facts[2].visibility(), &Visibility::Entities([ana].into()));
    assert_eq!(of::<PostagePaid>(&facts)[0].letter(), requested.letter());
    assert_eq!(of::<MessageSent>(&facts)[0].letter().postage, 82);
    let paid: Wallet = town.component(ana).expect("ana's wallet");
    let received: Wallet = town.component(office).expect("the office's wallet");
    assert_eq!((paid.balance(), received.balance()), (918, 82));
}

#[test]
fn a_sender_who_cannot_pay_is_refused_by_name() {
    let mut town =
        Town::begin(&Recipe::messages(POSTAGE).with_wallets(&[("ana", 50), ("post-office", 0)]));
    let state = town.state();
    let (result, facts) = town.send("ana", &["cy"], "I cannot afford this.", NINE);
    assert_eq!(result, ActionResult::Rejected(code("cannot-pay")));
    assert!(facts.is_empty(), "nothing is recorded");
    assert_eq!(town.state(), state);
}

/// The `cannot-pay` boundary: a sender holding exactly the postage (82) posts and ends at 0; one cent
/// less (81) is refused `cannot-pay` with nothing recorded.
#[test]
fn exactly_the_postage_is_enough_and_one_cent_less_is_not() {
    let mut town =
        Town::begin(&Recipe::messages(POSTAGE).with_wallets(&[("ana", 82), ("post-office", 0)]));
    let (result, facts) = town.send("ana", &["cy"], "My last stamp.", NINE);
    accepted(&result, "exactly the postage");
    assert_eq!(
        kinds(&facts),
        [
            "postage-requested",
            "money-transferred",
            "postage-paid",
            "message-sent"
        ]
    );
    let wallet: Wallet = town.component(town.id("ana")).expect("ana's wallet");
    assert_eq!(wallet.balance(), 0);

    let mut town =
        Town::begin(&Recipe::messages(POSTAGE).with_wallets(&[("ana", 81), ("post-office", 0)]));
    let state = town.state();
    let (result, facts) = town.send("ana", &["cy"], "One cent short.", NINE);
    assert_eq!(result, ActionResult::Rejected(code("cannot-pay")));
    assert!(facts.is_empty(), "nothing is recorded");
    assert_eq!(town.state(), state);
}

/// F2: economy refuses letter 1's postage — forced by a payee that can no longer be paid — so its id
/// `(ana, 1)` is spent, and the next letter is `(ana, 2)`, never `(ana, 1)` again.
///
/// The only refusal economy can be driven to past the wallet precondition is a payee it cannot pay, and
/// that payee stays unpayable, so letter 2 is refused too: what the vector pins is its id. The
/// postage-paid path with consecutive ids is the next test.
#[test]
fn a_refused_postage_spends_its_id() {
    let mut town =
        Town::begin(&Recipe::messages(POSTAGE).with_wallets(&[("ana", 1_000), ("post-office", 0)]));
    let office = town.id("post-office");
    town.world_mut()
        .destroy_entity(office)
        .expect("the office closes");
    let (result, facts) = town.send("ana", &["cy"], "Letter one.", NINE);
    accepted(&result, "the request is admitted: ana can pay");
    assert_eq!(
        kinds(&facts),
        ["postage-requested", "postage-refused", "message-not-sent"]
    );
    assert_eq!(
        of::<PostageRefused>(&facts)[0].letter(),
        MessageId::new(town.person("ana"), 1)
    );
    let not_sent = &of::<MessageNotSent>(&facts)[0];
    assert_eq!(not_sent.reason(), NotSent::CannotPay);
    assert_eq!(
        facts[2].visibility(),
        &Visibility::Entities([town.id("ana")].into())
    );
    assert!(
        town.world()
            .read()
            .processes()
            .all(|p| p.process_type().as_str() != "delivery"),
        "nothing is in transit"
    );
    let (_, facts) = town.send("ana", &["cy"], "Letter two.", NINE + HOUR);
    let requested = &of::<PostageRequested>(&facts)[0];
    assert_eq!(
        requested.letter(),
        MessageId::new(town.person("ana"), 2),
        "never (ana, 1) again"
    );
    let wallet: Wallet = town.component(town.id("ana")).expect("ana's wallet");
    assert_eq!(wallet.balance(), 1_000, "no money moved");
}

#[test]
fn ids_advance_at_the_first_fact_and_survive_restart_and_replay() {
    for (name, recipe) in [
        ("ids-free", Recipe::default()),
        (
            "ids-paid",
            Recipe::messages(POSTAGE).with_wallets(&[
                ("ana", 1_000),
                ("ben", 1_000),
                ("post-office", 0),
            ]),
        ),
    ] {
        let scratch = Scratch::new(name);
        let mut town = Town::saved(&recipe, &scratch);
        town.send("ana", &["cy"], "One.", NINE);
        town.send("ben", &["cy"], "Ben's one.", NINE + 1);
        town.restart(&scratch);
        town.send("ana", &["cy"], "Two.", NINE + 2);
        assert_eq!(
            ids(&town),
            [
                ("ana".to_owned(), 1),
                ("ana".to_owned(), 2),
                ("ben".to_owned(), 1)
            ],
            "{name}"
        );
        drop(town);
        verify(scratch.open().as_ref(), compose(&recipe)).expect("replay reproduces the ids");
    }
}

#[test]
fn composition_refuses_postage_without_payee_or_economy() {
    let refused =
        decode_messages("letter: { postage: { amount: \"0.82\", currency: USD } }\n").unwrap_err();
    assert!(refused.contains("postage-payee-missing"), "{refused}");

    // The loader refuses a world that does not enable economy (`requires`); a world composed without
    // the loader is refused at genesis by name.
    let configuration: MessagesConfiguration = decode_messages(POSTAGE).expect("decodes");
    assert_eq!(
        <mineworld_messages::MessagesSystem as mineworld_authoring::PackConfiguration>::requires(
            &configuration
        ),
        [mineworld_contracts::SystemId::from_static("economy")]
    );
    let free: MessagesConfiguration = decode_messages("{}").expect("decodes");
    assert!(
        <mineworld_messages::MessagesSystem as mineworld_authoring::PackConfiguration>::requires(
            &free
        )
        .is_empty(),
        "postage 0 needs nothing"
    );
    let without_economy = Recipe {
        with_economy: false,
        ..Recipe::messages(POSTAGE)
    };
    let error = Town::try_begin(&without_economy).err().expect("refused");
    assert!(
        error.to_string().contains("postage-needs-economy"),
        "{error}"
    );

    // The currency must be economy's.
    let other =
        "letter: { postage: { amount: \"0.82\", currency: EUR } }\npostage_payee: post-office\n";
    let error = Town::try_begin(&Recipe::messages(other))
        .err()
        .expect("refused");
    assert!(
        error.to_string().contains("postage-currency-mismatch"),
        "{error}"
    );
    let _ = DAY;
}
