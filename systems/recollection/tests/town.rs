//! The integration checkpoint (`person-memory.md` §5.1): three people, one shop, one ballot, forty days,
//! with the real owners' lessons and no model.
//!
//! ```text
//! perceived      who was there holds the price; who was not holds nothing, though the fact is in the log
//! overtaken      a price that changes while somebody is away stays as they saw it
//! holder only    nobody is shown another's rows
//! forgotten      after thirty days without meeting it again; a vote is still there
//! restarted      a save stopped and resumed holds the same rows
//! configured     a class that forgets faster, and a slot switched off, change nothing else
//! met again      after its time was over, a thing is new
//! no rule here   people asleep learn nothing around them and dormant people do, as presence has it; somebody destroyed,
//!                nothing
//! ```

mod support;

use mineworld_consumption::lesson::I_ATE;
use mineworld_contracts::{EntityKey, EntityType, Event, ItemId, WorldTime};
use mineworld_economy::Buy;
use mineworld_economy::lesson::{I_BOUGHT, I_WAS_PAID, PRICE_AT};
use mineworld_governance::Choice;
use mineworld_governance::lesson::{BALLOT_RESULT, MY_VOTE, PROVISION_IN_FORCE};
use mineworld_kernel::SystemIdentity;
use mineworld_persistence::{Creation, Durability, PersistentWorld, SqliteBackend};
use mineworld_presence::lesson::{LessonSource, LessonValue, Referent};
use mineworld_recollection::{RecollectionDropped, RecollectionSystem, rows_of};
use mineworld_sleep::{Asleep, Sleep};
use mineworld_worldpack::WorldPack;
use support::{BREAD, DAY, HOUR, MINUTE, Town, intent, pack};

fn price(amount: u64) -> LessonValue {
    LessonValue::of(&amount)
}

/// T-1, T-2, T-3.
#[test]
fn what_people_perceived_stays_with_them_as_they_perceived_it() {
    let mut town = Town::begun("recollection-town", Some(""));
    let (bread, mart) = (town.about("bread"), town.about("mart"));
    assert!(town.rows("ann").is_empty(), "genesis teaches nothing here");

    // Ann votes, then buys bread; Ben stands there; Carl is at home.
    town.votes("ann", 1, Choice::Yes, HOUR + MINUTE);
    town.votes("ben", 1, Choice::No, HOUR + 2 * MINUTE);
    town.votes("carl", 1, Choice::Yes, HOUR + 3 * MINUTE);
    town.buys("ann", "bread", BREAD, 9 * HOUR);

    let seen = town.row("ann", &bread, &PRICE_AT).expect("the price");
    assert_eq!(seen.key(), Some(&mart));
    assert_eq!(seen.value(), &price(BREAD));
    let bought = town.row("ann", &bread, &I_BOUGHT).expect("the purchase");
    assert_eq!(bought.source(), LessonSource::Mine);
    assert_eq!(bought.cites(), seen.cites(), "one fact taught both");
    let beside = town.row("ben", &bread, &PRICE_AT).expect("Ben saw it");
    assert_eq!(beside.source(), LessonSource::Witnessed);
    assert_eq!(town.row("ben", &bread, &I_BOUGHT), None);
    assert_eq!(town.row("carl", &bread, &PRICE_AT), None, "he was at home");
    assert_eq!(
        town.row("dee", &bread, &I_WAS_PAID),
        None,
        "the shop was paid"
    );

    // What a town decides reaches everybody; how somebody voted reaches nobody else.
    let ballot = Referent::named("ballot", "1");
    for (who, choice) in [("ann", Choice::Yes), ("ben", Choice::No)] {
        let vote = town.row(who, &ballot, &MY_VOTE).expect("their vote");
        assert_eq!(vote.value(), &LessonValue::of(&choice));
        assert_eq!(vote.key(), Some(&Referent::named("provision", "fines")));
    }
    assert_eq!(town.row("dee", &ballot, &MY_VOTE), None, "she did not vote");
    for who in ["ann", "ben", "carl", "dee"] {
        assert!(town.row(who, &ballot, &BALLOT_RESULT).is_some(), "{who}");
        let fines = Referent::named("provision", "fines");
        let force = town
            .row(who, &fines, &PROVISION_IN_FORCE)
            .expect("in force");
        assert_eq!(force.value(), &LessonValue::of(&true));
    }

    // A meal: the eater alone, and only for food.
    town.buys("ann", "coffee", 150, 9 * HOUR + MINUTE);
    town.eats("ann", "bread", 10 * HOUR);
    town.drinks("ann", "coffee", 10 * HOUR + MINUTE);
    town.advance(11 * HOUR);
    assert!(town.row("ann", &bread, &I_ATE).is_some());
    assert_eq!(town.row("ann", &town.about("coffee"), &I_ATE), None);
    assert_eq!(town.row("ben", &bread, &I_ATE), None);

    // The price changes while Ann is away: her row says what she saw, Ben's what he saw.
    town.goes("ann", "home", 12 * HOUR);
    town.reprices("bread", 300, 2 * DAY);
    let hers = town.row("ann", &bread, &PRICE_AT).expect("still held");
    assert_eq!(hers.value(), &price(BREAD));
    let his = town.row("ben", &bread, &PRICE_AT).expect("the new price");
    assert_eq!(his.value(), &price(300));
    assert_eq!(his.before().expect("the old one").value(), &price(BREAD));

    // She comes back and buys again.
    town.goes("ann", "mart", 4 * DAY);
    town.buys("ann", "bread", 300, 4 * DAY + MINUTE);
    let again = town.row("ann", &bread, &PRICE_AT).expect("held");
    assert_eq!((again.value(), again.days()), (&price(300), 1));
    assert_eq!(again.before().expect("the old one").value(), &price(BREAD));

    // Only the holder is shown them, each in its owner's words.
    assert_eq!(town.shown("ann", "ann").len(), 1);
    assert!(town.shown("ben", "ann").is_empty());
    let sentences = town.sentences("ann");
    for expected in [
        "I bought {0} for {1} at {2}.",
        "I saw {0} for {1} at {2}.",
        "I ate {0}.",
        "I voted yes on ballot 1, on the provision \"Fines for lateness\".",
        "Ballot 1 to enact the provision \"Fines for lateness\" passed, 2 for, 1 against.",
        "The provision \"Fines for lateness\" came into force.",
    ] {
        assert!(
            sentences.iter().any(|said| said == expected),
            "{sentences:?}"
        );
    }

    // Day 40: the second ballot closes, everybody hears it, and what is over leaves. The purchase is
    // still in the log.
    let before = town.rows("ann");
    town.advance(40 * DAY + HOUR + 30 * MINUTE);
    assert_eq!(town.rows("ann"), before, "nothing leaves between two facts");
    town.advance(41 * DAY);
    assert_eq!(town.row("ann", &bread, &PRICE_AT), None);
    assert_eq!(town.row("ann", &bread, &I_BOUGHT), None);
    assert!(
        town.row("ann", &ballot, &MY_VOTE).is_some(),
        "a vote is lasting"
    );
    assert_eq!(town.row("ann", &ballot, &BALLOT_RESULT), None);
    assert!(
        town.facts.iter().any(|fact| fact.id() == again.cites()[1]),
        "forgetting deletes no fact"
    );
    assert!(
        !town
            .facts
            .iter()
            .any(|fact| *fact.event_type() == RecollectionDropped::EVENT_TYPE),
        "time states nothing"
    );
}

/// Bread on eight days, at two shops in turn and for one price. The last purchase is one row, whose value
/// names the shop: each day's is another value, so it is held as one day's is, thirty days and not 240.
/// Each shop's price was seen on four days, and is held for 120.
#[test]
fn another_shop_starts_the_days_of_a_purchase_again_and_not_of_a_price() {
    let mut town = Town::begun("recollection-two-shops", Some(""));
    for who in ["ann", "ben", "carl"] {
        town.votes(who, 1, Choice::Yes, HOUR + MINUTE);
    }
    for day in 0..8 {
        if day > 0 {
            let shop = if day % 2 == 0 { "mart" } else { "home" };
            town.goes("ann", shop, day * DAY + 8 * HOUR);
        }
        town.buys("ann", "bread", BREAD, day * DAY + 9 * HOUR);
        // Eaten, or she could not carry the seventh.
        town.eats("ann", "bread", day * DAY + 10 * HOUR);
    }
    let bread = town.about("bread");
    let days_of_prices = |town: &Town| {
        ["mart", "home"].map(|shop| {
            let shop = town.about(shop);
            town.rows("ann")
                .iter()
                .find(|row| *row.slot() == PRICE_AT && row.key() == Some(&shop))
                .map(mineworld_recollection::Row::days)
        })
    };
    let last = town.row("ann", &bread, &I_BOUGHT).expect("the purchase");
    assert_eq!(last.days(), 1);
    assert_eq!(days_of_prices(&town), [Some(4), Some(4)]);

    // Day 40, 33 days after the last purchase: the second ballot closes and what is over leaves.
    town.advance(41 * DAY);
    assert_eq!(town.row("ann", &bread, &I_BOUGHT), None);
    assert_eq!(days_of_prices(&town), [Some(4), Some(4)]);
}

/// Ann buys a loaf in the shop, offers it for 260, asks 250 instead, and Ben buys it of her while Dee looks on.
fn a_loaf_sold_on(name: &str) -> Town {
    let mut town = Town::begun(name, Some(""));
    town.buys("ann", "bread", BREAD, 9 * HOUR);
    town.offers("ann", "bread", 260, 9 * HOUR + MINUTE);
    town.asks("ann", "bread", 250, 9 * HOUR + 2 * MINUTE);
    town.buys_from("ben", "ann", "bread", 250, 9 * HOUR + 3 * MINUTE);
    town
}

/// Being paid is the receiver's alone: whoever paid, and whoever looked on, was not paid.
#[test]
fn only_whoever_was_paid_remembers_being_paid() {
    let town = a_loaf_sold_on("recollection-paid");
    let [paid] = &town.in_slot("ann", &I_WAS_PAID)[..] else {
        panic!("{:?}", town.in_slot("ann", &I_WAS_PAID));
    };
    assert_eq!(paid.subject(), &town.about("ben"), "the payer");
    assert_eq!(paid.value(), &price(250));
    assert_eq!(paid.source(), LessonSource::HappenedToMe);
    for who in ["ben", "dee", "carl"] {
        assert_eq!(town.in_slot(who, &I_WAS_PAID), [], "{who}");
    }
}

/// A purchase is the buyer's alone, also where the seller is a person: she keeps her own, of the shop.
#[test]
fn only_the_buyer_remembers_buying() {
    let town = a_loaf_sold_on("recollection-bought");
    for (who, bought) in [
        ("ann", (BREAD, town.id("mart"))),
        ("ben", (250, town.id("ann"))),
    ] {
        let [row] = &town.in_slot(who, &I_BOUGHT)[..] else {
            panic!("{who}: {:?}", town.in_slot(who, &I_BOUGHT));
        };
        assert_eq!(row.value(), &LessonValue::of(&bought), "{who}");
        assert_eq!(row.source(), LessonSource::Mine);
    }
    assert_eq!(town.in_slot("dee", &I_BOUGHT), []);
}

/// The price somebody asks is their own act to them and something seen to everybody else, for a shop as for
/// one's own goods; and selling at it tells the seller no price.
#[test]
fn only_whoever_set_a_price_holds_it_as_their_own() {
    let mut town = a_loaf_sold_on("recollection-asked");
    town.reprices("coffee", 170, 10 * HOUR);
    let asked = |who: &str, item: &str, seller: &str| {
        let row = town
            .in_slot(who, &PRICE_AT)
            .into_iter()
            .find(|row| {
                *row.subject() == town.about(item) && row.key() == Some(&town.about(seller))
            })
            .unwrap_or_else(|| panic!("{who} knows what {seller} asks for {item}"));
        (
            row.source(),
            row.value().clone(),
            row.cites()[0] == row.cites()[1],
        )
    };
    assert_eq!(
        asked("ann", "bread", "ann"),
        (LessonSource::Mine, price(250), true)
    );
    assert_eq!(
        asked("ben", "bread", "ann"),
        (LessonSource::Witnessed, price(250), false)
    );
    assert_eq!(
        asked("dee", "coffee", "mart"),
        (LessonSource::Mine, price(170), true)
    );
    assert_eq!(
        asked("ann", "coffee", "mart"),
        (LessonSource::Witnessed, price(170), true)
    );
}

/// While a shop's prices are adjusted, the price its keeper writes is one nobody pays: it teaches nothing. A
/// sale teaches what was paid.
#[test]
fn a_price_nobody_pays_teaches_nothing() {
    let mut town = Town::begun_with_market_days("recollection-market-day");
    let bread = town.about("bread");
    town.reprices("bread", 300, 2 * DAY + 9 * HOUR);
    assert_eq!(town.row("ben", &bread, &PRICE_AT), None);
    town.buys("ann", "bread", 270, 2 * DAY + 10 * HOUR);
    let paid = town.row("ben", &bread, &PRICE_AT).expect("he saw the sale");
    assert_eq!(paid.value(), &price(270));
    town.reprices("bread", 310, 2 * DAY + 15 * HOUR);
    let after = town
        .row("ben", &bread, &PRICE_AT)
        .expect("the market is over");
    assert_eq!(after.value(), &price(310));
}

/// A vote is held 180 days and not one longer; a purchase of the same day is long gone. Ann meets a taught
/// fact, her own purchase, on day 180 and on day 181.
#[test]
fn a_vote_is_held_for_180_days_and_not_one_longer() {
    let mut town = Town::begun("recollection-lasting", Some(""));
    town.votes("ann", 1, Choice::Yes, HOUR + MINUTE);
    town.buys("ann", "coffee", 150, 9 * HOUR);
    let ballot = Referent::named("ballot", "1");
    town.buys("ann", "bread", BREAD, 180 * DAY + 9 * HOUR);
    assert!(town.row("ann", &ballot, &MY_VOTE).is_some());
    assert_eq!(town.row("ann", &town.about("coffee"), &I_BOUGHT), None);
    town.buys("ann", "bread", BREAD, 181 * DAY + 9 * HOUR);
    assert_eq!(town.row("ann", &ballot, &MY_VOTE), None);
}

/// What a passed ballot put in force is held as long as the vote that put it there; how the ballot closed is not. The
/// town's second ballot, to repeal it, gets no votes, so the rule stands.
#[test]
fn a_rule_in_force_is_held_for_180_days_and_not_one_longer() {
    let mut town = Town::begun("recollection-rule", Some(""));
    for (minutes, who) in (1..).zip(["ann", "ben", "carl"]) {
        town.votes(who, 1, Choice::Yes, HOUR + minutes * MINUTE);
    }
    let fines = Referent::named("provision", "fines");
    town.buys("ann", "bread", BREAD, 180 * DAY + HOUR);
    let force = town
        .row("ann", &fines, &PROVISION_IN_FORCE)
        .expect("still in force");
    assert_eq!(force.value(), &LessonValue::of(&true));
    let ballot = Referent::named("ballot", "1");
    assert_eq!(town.row("ann", &ballot, &BALLOT_RESULT), None);
    town.buys("ann", "bread", BREAD, 181 * DAY + 9 * HOUR);
    assert_eq!(town.row("ann", &fines, &PROVISION_IN_FORCE), None);
}

/// The days are the world's to state and the rule is any rule: the same in a town with another provision and other days.
/// Mutants: the default days written into the code; this provision's name.
#[test]
fn another_town_states_other_days_for_another_rule() {
    let mut town = Town::begun_with_a_rule_for("recollection-other-rule", "lamps-out", 12);
    for (minutes, who) in (1..).zip(["ann", "ben"]) {
        town.votes(who, 1, Choice::Yes, HOUR + minutes * MINUTE);
    }
    let lamps = Referent::named("provision", "lamps-out");
    town.buys("ann", "bread", BREAD, 12 * DAY + HOUR);
    assert!(town.row("ann", &lamps, &PROVISION_IN_FORCE).is_some());
    town.buys("ann", "bread", BREAD, 13 * DAY + 9 * HOUR);
    assert_eq!(town.row("ann", &lamps, &PROVISION_IN_FORCE), None);
}

/// T-4: rows are state. No read of them, at any instant between two facts, sees anything else, and
/// forgetting asks for no wake-up: the next due instant is the one of the same town without the pack.
#[test]
fn forgetting_wakes_nobody_and_no_read_moves_it() {
    let mut with = Town::begun("recollection-wakes", Some(""));
    let mut without = Town::begun("recollection-wakes-not", None);
    for town in [&mut with, &mut without] {
        town.buys("ann", "bread", BREAD, 9 * HOUR);
        town.advance(10 * HOUR);
    }
    assert_eq!(with.world.next_instant(), without.world.next_instant());

    let rows = with.rows("ann");
    for hour in 1..(39 * 24) {
        with.advance(10 * HOUR + hour * HOUR);
        assert_eq!(with.rows("ann"), rows, "hour {hour}");
    }
    assert!(!rows.is_empty());
}

/// The section scopes by the person, and a slot switched off changes no other row (T-8).
#[test]
fn a_world_says_how_long_and_what() {
    let plain = {
        // A section of its own too, saying nothing new: a section is one fact at genesis, and rows cite ids.
        let mut town = Town::begun(
            "recollection-plain",
            Some("parameters:\n  - { held_days: 30 }\n"),
        );
        town.buys("ann", "bread", BREAD, 9 * HOUR);
        town.rows("ann")
    };
    let mut off = Town::begun(
        "recollection-off",
        Some("parameters:\n  - { slots_off: [economy.price-at] }\n"),
    );
    off.buys("ann", "bread", BREAD, 9 * HOUR);
    assert_eq!(
        off.rows("ann"),
        plain
            .into_iter()
            .filter(|row| *row.slot() != PRICE_AT)
            .collect::<Vec<_>>()
    );

    // Two days a day perceived, and Ben half of that.
    let mut short = Town::begun(
        "recollection-short",
        Some("parameters:\n  - { held_days: 2 }\n  - { actor: forgetful, held_percent: 50 }\n"),
    );
    let (bread, coffee) = (short.about("bread"), short.about("coffee"));
    short.buys("ann", "bread", BREAD, 9 * HOUR);
    short.buys("ann", "coffee", 150, 2 * DAY + 9 * HOUR);
    assert!(short.row("ann", &bread, &PRICE_AT).is_some());
    assert_eq!(short.row("ben", &bread, &PRICE_AT), None);
    assert!(short.row("ben", &coffee, &PRICE_AT).is_some());
}

/// Meeting a thing again counts up to eight days: seen on nine, at two days each, it is held for sixteen.
/// Mutant: every day counts.
#[test]
fn days_count_up_to_eight() {
    let mut town = Town::begun(
        "recollection-eight",
        Some("parameters:\n  - { held_days: 2 }\n"),
    );
    let bread = town.about("bread");
    for day in 0..9 {
        town.buys("ann", "bread", BREAD, day * DAY + 9 * HOUR);
        town.eats("ann", "bread", day * DAY + 10 * HOUR);
    }
    // Any taught fact: the row is asked about on the sixteenth day after the last sight, and on the next.
    town.buys("ann", "coffee", 150, (8 + 16) * DAY + 9 * HOUR);
    let held = town.row("ann", &bread, &PRICE_AT).expect("sixteen days");
    assert_eq!(held.days(), 9);
    town.buys("ann", "coffee", 150, (8 + 17) * DAY + 9 * HOUR);
    assert_eq!(town.row("ann", &bread, &PRICE_AT), None);
}

/// Nothing is held longer than the world's most, however often it was met and whatever its slot says.
/// Mutant: the most is not applied.
#[test]
fn nothing_is_held_longer_than_the_most() {
    let mut town = Town::begun(
        "recollection-most",
        Some(
            "parameters:\n  - { held_days: 2, lasting_held_days: 3, held_at_most_days: 3, slot_days: { \
             economy.price-at: 3 } }\n",
        ),
    );
    let bread = town.about("bread");
    // Perceived on two days: six days for the price and four for the purchase, were there no most.
    town.buys("ann", "bread", BREAD, 9 * HOUR);
    town.buys("ann", "bread", BREAD, DAY + 9 * HOUR);
    town.buys("ann", "coffee", 150, 4 * DAY + 9 * HOUR);
    for slot in [&PRICE_AT, &I_BOUGHT] {
        assert_eq!(town.row("ann", &bread, slot).expect("held").days(), 2);
    }
    town.buys("ann", "coffee", 150, 5 * DAY + 9 * HOUR);
    for slot in [&PRICE_AT, &I_BOUGHT] {
        assert_eq!(town.row("ann", &bread, slot), None, "{slot}");
    }
}

#[test]
fn a_slot_nobody_declares_is_refused_when_the_world_is_read() {
    let scratch = pack(
        "recollection-unknown-slot",
        Some("parameters:\n  - { slots_off: [economy.no-such-slot] }\n"),
    );
    let refusal = WorldPack::read(scratch.path())
        .and_then(|pack| pack.load(WorldTime::EPOCH).map(|_| ()))
        .expect_err("refused")
        .to_string();
    assert!(
        refusal.contains("economy.no-such-slot") && refusal.contains("economy.price-at"),
        "names the slot and the ones there are: {refusal}"
    );
}

/// What is over leaves before the fact that takes it away teaches: bread bought again after 31 days is a
/// first purchase, not a second. Mutant: the rows are cleared after the lessons are learned.
#[test]
fn a_thing_met_again_after_its_time_is_new() {
    let mut town = Town::begun("recollection-again", Some(""));
    let bread = town.about("bread");
    town.buys("ann", "bread", BREAD, 9 * HOUR);
    let first = town.row("ann", &bread, &I_BOUGHT).expect("bought").cites();
    town.buys("ann", "bread", BREAD, 31 * DAY + 9 * HOUR);
    for slot in [&I_BOUGHT, &PRICE_AT] {
        let again = town.row("ann", &bread, slot).expect("bought again");
        assert_eq!(again.days(), 1, "{slot}");
        assert!(again.before().is_none(), "{slot}");
        assert_eq!(again.cites()[0], again.cites()[1], "{slot}");
        assert!(again.cites()[0] > first[1], "{slot}");
    }
}

/// `recollection` has no rule of its own about sleep: presence tells a sleeper nothing of what goes on around them
/// (`ARC-408`), so they remember neither the sale beside them nor the ballot that closed in the night, and somebody awake
/// in the same shop remembers both. From their waking on they learn again.
#[test]
fn somebody_asleep_remembers_nothing_of_what_went_on_around_them() {
    let mut town = Town::begun_with_sleep("recollection-asleep");
    town.act("ben", &Sleep::new(480), HOUR / 2);
    town.act("carl", &Sleep::new(480), HOUR / 2);
    town.buys("ann", "bread", BREAD, 2 * HOUR + MINUTE);
    let (bread, ballot) = (town.about("bread"), Referent::named("ballot", "1"));
    for who in ["ben", "carl"] {
        assert!(town.world.read().has_component::<Asleep>(town.id(who)));
        assert!(town.rows(who).is_empty(), "{who}: {:?}", town.rows(who));
    }
    assert!(
        town.row("dee", &bread, &PRICE_AT).is_some(),
        "awake beside ben"
    );
    assert!(town.row("dee", &ballot, &BALLOT_RESULT).is_some());

    town.buys("ann", "bread", BREAD, 10 * HOUR);
    assert!(!town.world.read().has_component::<Asleep>(town.id("ben")));
    let seen = town.row("ben", &bread, &PRICE_AT).expect("awake again");
    assert_eq!(seen.cites()[0], seen.cites()[1], "the one sale he saw");
    assert_eq!(town.row("ben", &ballot, &BALLOT_RESULT), None);
}

/// A dormant person is still told, as presence has it; somebody destroyed learns nothing more, and what they
/// held is left as it was.
#[test]
fn a_dormant_person_still_learns_and_a_destroyed_one_does_not() {
    let mut town = Town::begun("recollection-lifecycle", Some(""));
    let (bread, ballot) = (town.about("bread"), Referent::named("ballot", "1"));
    town.buys("ann", "bread", BREAD, MINUTE);
    let held = town.rows("dee");
    assert!(!held.is_empty(), "she saw the first sale");
    town.turns_dormant("ben");
    let dee = town.id("dee");
    let _ = town.world.destroy_entity(dee).expect("destroyed");
    town.buys("ann", "bread", BREAD, 2 * HOUR + MINUTE);

    let seen = town.row("ben", &bread, &PRICE_AT).expect("held");
    assert!(seen.cites()[1] > seen.cites()[0], "he was told of both");
    assert!(town.row("ben", &ballot, &BALLOT_RESULT).is_some());
    assert_eq!(town.rows("dee"), held);
}

/// A save stopped between two of a person's days and resumed holds the rows of the run that never stopped.
#[test]
fn rows_survive_a_restart() {
    let pack_files = pack("recollection-restart", Some(""));
    let world_pack = WorldPack::read(pack_files.path()).expect("reads");
    let ids = world_pack.assemble().expect("assembles").ids;
    let id = |name: &str| ids[&EntityKey::new(name).expect("a key")];
    let bread = ItemId::new(id("bread"), EntityType::Item).expect("an item");
    let buy = |world: &mut PersistentWorld, number: u64, at: i64| {
        let at_instant = WorldTime::from_seconds(at);
        let _ = world.advance_to(at_instant).expect("advances");
        let action = Buy::new(bread, BREAD);
        let _ = world
            .dispatch(&intent(number, id("ann"), &action, at), at_instant)
            .expect("dispatch answers");
    };
    let create = |save: &mineworld_test_support::Scratch| {
        let assembled = world_pack.assemble().expect("assembles");
        PersistentWorld::create(
            Box::new(SqliteBackend::create(save, Durability::ProcessCrash).expect("creates")),
            assembled.world,
            Creation {
                instance: 0x5eed,
                pack: "recollection-restart".to_owned(),
                at: WorldTime::EPOCH,
                facts: assembled.facts,
            },
        )
        .expect("a save is created")
        .0
    };
    let end = WorldTime::from_seconds(5 * DAY);
    let held = |world: &PersistentWorld| rows_of(&world.world().read(), id("ann")).to_vec();

    let straight_save = mineworld_test_support::scratch!(empty "recollection-straight");
    let mut straight = create(&straight_save);
    buy(&mut straight, 1, 9 * HOUR);
    buy(&mut straight, 2, 3 * DAY);
    let _ = straight.advance_to(end).expect("advances");

    let stopped_save = mineworld_test_support::scratch!(empty "recollection-stopped");
    let mut first = create(&stopped_save);
    buy(&mut first, 1, 9 * HOUR);
    drop(first);
    let (mut second, _) = PersistentWorld::resume(
        Box::new(SqliteBackend::open(&stopped_save, Durability::ProcessCrash).expect("opens")),
        world_pack.compose().expect("composes").world,
    )
    .expect("resumes");
    buy(&mut second, 2, 3 * DAY);
    let _ = second.advance_to(end).expect("advances");

    let rows = held(&second);
    assert_eq!(rows, held(&straight));
    let bought = rows
        .iter()
        .find(|row| *row.slot() == I_BOUGHT)
        .expect("bought");
    assert_eq!(bought.days(), 2, "once before the restart and once after");
}

/// T-9: no System depends on this pack, so none can read what people remember. The installed set lists it
/// and nothing more.
#[test]
fn no_system_depends_on_what_people_remember() {
    let systems = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
    let mut read = 0;
    for entry in std::fs::read_dir(systems).expect("listed") {
        let directory = entry.expect("an entry").path();
        let manifest = directory.join("Cargo.toml");
        let Ok(text) = std::fs::read_to_string(&manifest) else {
            continue;
        };
        read += 1;
        let name = directory.file_name().expect("a name").to_string_lossy();
        if name == "installed" || name == RecollectionSystem::ID.as_str() {
            continue;
        }
        assert!(
            !text.contains("mineworld-recollection"),
            "{name} depends on what people remember: CORE_CONCEPTS §4.6 rule 2"
        );
    }
    assert!(read > 20, "the systems were read: {read}");
}
