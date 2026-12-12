//! A letter's life through the real kernel path (`pr-messages-pack.md` §12 item 1): posted, carried by
//! its `delivery` Process across a restart, put in the home mailbox inside post hours, unseen from
//! away, seen at home, read, and the same after another restart; far letters' seeded delays; group
//! letters; returns.
//!
//! ```text
//! a_letter_from_posting_to_reading_survives_two_restarts   the whole life, in a real save
//! reading_away_from_home_is_too_far_away                   TooFarAway, nothing recorded
//! far_letters_take_two_to_five_days_inside_post_hours      bounds, seed, restart and replay
//! a_group_letter_puts_one_entry_in_each_home               housemates share one entry; to[] seen
//! a_recipient_who_dies_in_transit_returns_it               died, decided at the wake
//! a_full_mailbox_returns_the_letter                        mailbox-full
//! ```

mod support;

use mineworld_contracts::{ActionResult, EventEnvelope, Rejection, Visibility};
use mineworld_messages::{
    Correspondence, LetterDelivered, LettersWaiting, Mailbox, MessageRead, MessageSent,
    MessageUndeliverable, PostHours, ReadMessage, Undeliverable,
};
use mineworld_persistence::verify;
use support::{
    DAY, HOUR, MINUTE, Recipe, Scratch, TWO_AREAS, Town, accepted, compose, kinds, of, record,
};

/// Day 0, 09:00: when the tests post.
const NINE: i64 = 9 * HOUR;
/// The default post hours.
fn hours() -> PostHours {
    PostHours::new(10 * 3_600, 16 * 3_600)
}

fn sent(facts: &[EventEnvelope]) -> mineworld_messages::Letter {
    of::<MessageSent>(facts)
        .into_iter()
        .next()
        .expect("a message-sent")
        .letter()
        .clone()
}

/// The mailbox and correspondence state, as bytes, for "identical after a restart".
fn letters_state(town: &Town) -> Vec<u8> {
    let read = town.world().read();
    let mailboxes: Vec<_> = read.components::<Mailbox>().collect();
    let correspondence: Vec<_> = read.components::<Correspondence>().collect();
    serde_json::to_vec(&(mailboxes, correspondence)).expect("encodes")
}

#[test]
fn a_letter_from_posting_to_reading_survives_two_restarts() {
    let scratch = Scratch::new("letter-life");
    let mut town = Town::saved(&Recipe::default(), &scratch);
    let (result, facts) = town.send("ana", &["cy"], "Dear Cy, come for tea on Sunday.", NINE);
    accepted(&result, "ana posts a letter");
    assert_eq!(
        kinds(&facts),
        ["message-sent"],
        "postage 0: the letter is sent at once"
    );
    let letter = sent(&facts);
    assert_eq!((letter.id.sender(), letter.id.n()), (town.person("ana"), 1));
    // Local (one postal area): the first post-hours instant at or after sent_at + 1d, day 1 10:00.
    assert_eq!(letter.deliver_at.seconds(), DAY + 10 * HOUR);
    assert_eq!(
        facts[0].visibility(),
        &Visibility::Entities([town.id("ana")].into()),
        "message-sent is the sender's alone"
    );

    // Stopped while the letter is in transit; the delivery Process resumes from the snapshot.
    town.restart(&scratch);
    let before = town.advance(DAY + 10 * HOUR - 1);
    assert!(
        before.is_empty(),
        "nothing arrives before deliver_at: {:?}",
        kinds(&before)
    );
    let arrived = town.advance(DAY + 12 * HOUR);
    assert_eq!(kinds(&arrived), ["letter-delivered"]);
    assert_eq!(arrived[0].at().seconds(), DAY + 10 * HOUR);
    assert_eq!(arrived[0].visibility(), &Visibility::SystemInternal);
    let delivered = &of::<LetterDelivered>(&arrived)[0];
    assert_eq!(delivered.home(), town.place("cottage"));

    // Cy is in the street: no envelope, no offer, nothing perceived of the arrival.
    let away = town.observe("cy", DAY + 12 * HOUR);
    let cy = town.id("cy");
    assert!(record::<LettersWaiting>(&away, cy, "letters-waiting").is_none());
    assert!(
        away.affordances()
            .iter()
            .all(|offer| offer.action_type().as_str() != "read-message")
    );
    assert!(
        town.perceived("cy")
            .iter()
            .all(|fact| fact.event_type().as_str() != "letter-delivered"
                && fact.event_type().as_str() != "message-sent"),
        "cy perceives neither the posting nor the arrival"
    );

    // Home: the envelope and one complete read offer.
    town.walk("cy", "cottage", DAY + 13 * HOUR);
    let home = town.observe("cy", DAY + 13 * HOUR);
    let waiting = record::<LettersWaiting>(&home, cy, "letters-waiting").expect("an envelope");
    assert_eq!(waiting.envelopes.len(), 1);
    assert_eq!(waiting.envelopes[0].id, letter.id);
    assert_eq!(waiting.envelopes[0].from, town.person("ana"));
    let offers: Vec<_> = home
        .affordances()
        .iter()
        .filter(|offer| offer.action_type().as_str() == "read-message")
        .collect();
    assert_eq!(offers.len(), 1, "one complete offer per envelope");
    let payload: ReadMessage =
        serde_json::from_value(offers[0].payload().cloned().expect("complete")).expect("decodes");
    assert_eq!(payload.id(), letter.id);

    let (result, facts) = town.read("cy", letter.id, DAY + 13 * HOUR + MINUTE);
    accepted(&result, "cy reads at home");
    assert_eq!(kinds(&facts), ["message-read"]);
    let read = &of::<MessageRead>(&facts)[0];
    assert_eq!(read.body.text(), "Dear Cy, come for tea on Sunday.");
    assert_eq!(read.reader, town.person("cy"));
    assert_eq!(read.to, vec![town.person("cy")]);
    assert_eq!(facts[0].visibility(), &Visibility::Entities([cy].into()));
    assert!(
        town.perceived("cy")
            .iter()
            .any(|fact| fact.event_type().as_str() == "message-read")
    );
    let after = town.observe("cy", DAY + 13 * HOUR + MINUTE);
    assert!(
        record::<LettersWaiting>(&after, cy, "letters-waiting").is_none(),
        "read and gone"
    );
    let cy_held: Correspondence = town.component(cy).expect("cy's correspondence");
    assert_eq!(cy_held.unanswered, vec![letter.id]);

    // Persisted, restarted: Mailbox and Correspondence identical; the save verifies from genesis.
    let saved = letters_state(&town);
    town.restart(&scratch);
    assert_eq!(letters_state(&town), saved);
    let recipe = town.recipe.clone();
    drop(town);
    verify(scratch.open().as_ref(), compose(&recipe)).expect("the history verifies");
}

#[test]
fn reading_away_from_home_is_too_far_away() {
    let mut town = Town::begin(&Recipe::default());
    let (_, facts) = town.send("ana", &["cy"], "Hello from the flats.", NINE);
    let letter = sent(&facts);
    town.advance(2 * DAY);
    let state = town.state();
    let (result, facts) = town.read("cy", letter.id, 2 * DAY);
    assert_eq!(result, ActionResult::Rejected(Rejection::TooFarAway));
    assert!(facts.is_empty());
    assert_eq!(town.state(), state, "a refused read records nothing");
}

#[test]
fn far_letters_take_two_to_five_days_inside_post_hours() {
    let scratch = Scratch::new("far-letters");
    let recipe = Recipe::messages(TWO_AREAS);
    let mut town = Town::saved(&recipe, &scratch);
    let mut far = Vec::new();
    // Twelve far letters, from three senders at different instants: each draws its own delay.
    for (index, sender) in ["ana", "ben", "cy"].iter().cycle().take(12).enumerate() {
        let at = NINE + i64::try_from(index).expect("small") * 37 * MINUTE;
        let (result, facts) = town.send(sender, &["dee"], "News from town.", at);
        accepted(&result, "a far letter");
        far.push(sent(&facts));
    }
    for letter in &far {
        let delay = letter.deliver_at.seconds() - letter.sent_at.seconds();
        assert!(
            (2 * DAY..=5 * DAY).contains(&delay),
            "{letter:?}: {delay} s"
        );
        assert!(
            hours().contains(letter.deliver_at),
            "{letter:?} outside post hours"
        );
    }
    let distinct: std::collections::BTreeSet<i64> = far
        .iter()
        .map(|letter| letter.deliver_at.seconds() - letter.sent_at.seconds())
        .collect();
    assert!(
        distinct.len() > 6,
        "the delays are drawn, not fixed: {distinct:?}"
    );
    // A local letter in the same world is still a day.
    let (_, facts) = town.send("ana", &["cy"], "Local news.", NINE + 9 * HOUR);
    let local = sent(&facts);
    // Posted day 0 18:00: day 1 18:00 is after closing, so day 2 10:00.
    assert_eq!(local.deliver_at.seconds(), 2 * DAY + 10 * HOUR);

    // Across a restart the letters in transit keep their deliver_at; all arrive at it.
    town.restart(&scratch);
    let arrived = town.advance(7 * DAY);
    let mut arrivals: Vec<(mineworld_messages::MessageId, i64)> = arrived
        .iter()
        .filter(|fact| fact.event_type().as_str() == "letter-delivered")
        .map(|fact| {
            (
                of::<LetterDelivered>(std::slice::from_ref(fact))[0].id(),
                fact.at().seconds(),
            )
        })
        .collect();
    arrivals.sort();
    let mut expected: Vec<_> = far
        .iter()
        .chain([&local])
        .map(|letter| (letter.id, letter.deliver_at.seconds()))
        .collect();
    expected.sort();
    assert_eq!(arrivals, expected);
    drop(town);
    verify(scratch.open().as_ref(), compose(&recipe)).expect("replay reproduces every draw");

    // The same seed gives the same delays; another seed, others.
    let replayed = deliveries(&recipe);
    assert_eq!(
        replayed,
        far.iter()
            .map(|l| l.deliver_at.seconds())
            .collect::<Vec<_>>()
    );
    let reseeded = deliveries(&Recipe::messages(&format!("{TWO_AREAS}seed: 7\n")));
    assert_ne!(
        reseeded, replayed,
        "a different seed draws different delays"
    );
}

/// The deliver_at of the same twelve far letters in a fresh in-memory town.
fn deliveries(recipe: &Recipe) -> Vec<i64> {
    let mut town = Town::begin(recipe);
    ["ana", "ben", "cy"]
        .iter()
        .cycle()
        .take(12)
        .enumerate()
        .map(|(index, sender)| {
            let at = NINE + i64::try_from(index).expect("small") * 37 * MINUTE;
            let (_, facts) = town.send(sender, &["dee"], "News from town.", at);
            sent(&facts).deliver_at.seconds()
        })
        .collect()
}

#[test]
fn a_group_letter_puts_one_entry_in_each_home() {
    let mut town = Town::begin(&Recipe::default());
    let (result, facts) = town.send("cy", &["ana", "ben", "dee"], "To all my friends.", NINE);
    accepted(&result, "a group letter");
    let letter = sent(&facts);
    let arrived = town.advance(2 * DAY);
    let delivered = of::<LetterDelivered>(&arrived);
    assert_eq!(delivered.len(), 2, "one per home: {:?}", kinds(&arrived));
    let flats: Mailbox = town
        .component(town.id("flats"))
        .expect("the flats' mailbox");
    assert_eq!(flats.letters.len(), 1, "housemates share one entry");
    assert_eq!(
        flats.letters[0].unread_by,
        vec![town.person("ana"), town.person("ben")]
    );
    let farm: Mailbox = town.component(town.id("farm")).expect("the farm's mailbox");
    assert_eq!(farm.letters.len(), 1);

    let everyone = vec![town.person("ana"), town.person("ben"), town.person("dee")];
    for (index, (reader, home)) in [("ana", "flats"), ("ben", "flats"), ("dee", "farm")]
        .into_iter()
        .enumerate()
    {
        let at = 2 * DAY + i64::try_from(index).expect("small") * HOUR;
        town.walk(reader, home, at);
        let (result, facts) = town.read(reader, letter.id, at + MINUTE);
        accepted(&result, reader);
        assert_eq!(
            of::<MessageRead>(&facts)[0].to,
            everyone,
            "{reader} sees the whole list"
        );
    }
    let flats: Mailbox = town
        .component(town.id("flats"))
        .expect("the flats' mailbox");
    assert!(flats.letters.is_empty(), "it leaves with the last reader");
}

#[test]
fn a_recipient_who_dies_in_transit_returns_it() {
    let mut town = Town::begin(&Recipe::default());
    let (_, facts) = town.send("ana", &["cy", "dee"], "Are you well?", NINE);
    let letter = sent(&facts);
    // Cy dies after the letter is posted: delivery is decided at the wake, not at dispatch.
    let cy = town.id("cy");
    town.world_mut()
        .destroy_entity(cy)
        .expect("cy is destroyed");
    let arrived = town.advance(2 * DAY);
    let returned = of::<MessageUndeliverable>(&arrived);
    assert_eq!(returned.len(), 1);
    assert_eq!(returned[0].id(), letter.id);
    assert_eq!(returned[0].recipient(), town.person("cy"));
    assert_eq!(returned[0].reason(), Undeliverable::Died);
    assert_eq!(
        of::<LetterDelivered>(&arrived).len(),
        1,
        "dee still receives it"
    );
    assert!(
        town.perceived("ana")
            .iter()
            .any(|fact| fact.event_type().as_str() == "message-undeliverable"),
        "the sender learns of the return"
    );
}

#[test]
fn a_full_mailbox_returns_the_letter() {
    let mut town = Town::begin(&Recipe::messages("mailbox_max: 1\n"));
    town.send("ana", &["cy"], "The first.", NINE);
    town.send("ben", &["cy"], "The second.", NINE + MINUTE);
    let arrived = town.advance(2 * DAY);
    assert_eq!(of::<LetterDelivered>(&arrived).len(), 1);
    let returned = of::<MessageUndeliverable>(&arrived);
    assert_eq!(returned.len(), 1);
    assert_eq!(returned[0].id().sender(), town.person("ben"));
    assert_eq!(returned[0].reason(), Undeliverable::MailboxFull);
}

/// r6 Q10: a sender with no home posts from where they are, like a postmark. Vic, homeless, posts from
/// the street (the town's area) and later from the farm (the country's): each letter is local to the
/// recipient in the same area — a day, to the next opening — and far to the other.
#[test]
fn a_homeless_sender_posts_from_where_they_are() {
    let mut town = Town::begin(&Recipe::messages(TWO_AREAS));
    let delay = |letter: &mineworld_messages::Letter| {
        letter.deliver_at.seconds() - letter.sent_at.seconds()
    };
    let far = 2 * DAY..=5 * DAY;

    // From the street, in the town's area.
    let (result, facts) = town.send("vic", &["cy"], "From the street, to the cottage.", NINE);
    accepted(&result, "vic posts in town");
    let to_town = sent(&facts);
    assert_eq!(
        to_town.deliver_at.seconds(),
        DAY + 10 * HOUR,
        "local: a day, to the next opening"
    );
    let (_, facts) = town.send(
        "vic",
        &["dee"],
        "From the street, to the farm.",
        NINE + MINUTE,
    );
    let to_country = sent(&facts);
    assert!(
        far.contains(&delay(&to_country)),
        "far: {}",
        delay(&to_country)
    );

    // From the farm, in the country's area: the same recipients, the other way round.
    town.walk("vic", "farm", NINE + HOUR);
    let (_, facts) = town.send(
        "vic",
        &["dee"],
        "From the farm, to the farm.",
        NINE + 2 * HOUR,
    );
    let local = sent(&facts);
    assert_eq!(
        local.deliver_at.seconds(),
        DAY + 11 * HOUR,
        "local from the farm"
    );
    let (_, facts) = town.send(
        "vic",
        &["cy"],
        "From the farm, to the cottage.",
        NINE + 3 * HOUR,
    );
    let back = sent(&facts);
    assert!(far.contains(&delay(&back)), "far: {}", delay(&back));
    assert!(hours().contains(back.deliver_at) && hours().contains(to_country.deliver_at));
}
