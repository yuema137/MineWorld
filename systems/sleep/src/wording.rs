//! How this pack words falling asleep and waking, for one observer (`docs/DECISIONS.md` `ARC-396`).
//!
//! ```text
//! fell-asleep   I fell asleep at {0}.  /  {0} fell asleep at {1}.
//!               overcome: I could not stay awake and fell asleep at {0}.  /  {0} could not stay awake and …
//! alarm-set     I set an alarm for {0}.   (overcome by sleep, nobody set one: nothing to tell)
//! woke          I woke after {0} of sleep.  /  {0} woke up.
//!               asked: I got up after {0} of sleep.  addressed: Somebody spoke to me and I woke after {0} of sleep.
//! ```
//!
//! `woke` with the reason `alarm` also ends the sleep of a person who was overcome and set none, and it does not say
//! which it was. So no sentence says that an alarm rang.

use mineworld_contracts::{EntityId, EntityRole, Event, EventEnvelope, Wording, WordingRef};
use mineworld_sdk::wording::{WordingSample, words};

use crate::codec;
use crate::event::{AlarmSet, FellAsleep, How, Woke, WokeReason};

const fn named(id: EntityId, role: EntityRole) -> WordingRef {
    WordingRef::Entity { id, role }
}

/// This pack's wording of `fact` for `observer`.
pub(crate) fn fact(fact: &EventEnvelope, observer: EntityId) -> Option<Wording> {
    let kind = fact.event_type();
    if *kind == FellAsleep::EVENT_TYPE {
        let fell: FellAsleep = codec::event_payload(fact.payload()).ok()?;
        fell_asleep(&fell, observer)
    } else if *kind == AlarmSet::EVENT_TYPE {
        let set: AlarmSet = codec::event_payload(fact.payload()).ok()?;
        alarm_set(&set, observer)
    } else if *kind == Woke::EVENT_TYPE {
        let woke: Woke = codec::event_payload(fact.payload()).ok()?;
        woke_up(&woke, observer)
    } else {
        None
    }
}

fn fell_asleep(fell: &FellAsleep, observer: EntityId) -> Option<Wording> {
    let who = fell.person().entity_id();
    let place = named(fell.place().entity_id(), EntityRole::Place);
    let how = match fell.how() {
        How::Chosen => "",
        How::Overcome => "could not stay awake and ",
    };
    if who == observer {
        words(format!("I {how}fell asleep at {{0}}."), vec![place])
    } else {
        words(
            format!("{{0}} {how}fell asleep at {{1}}."),
            vec![named(who, EntityRole::Person), place],
        )
    }
}

fn alarm_set(set: &AlarmSet, observer: EntityId) -> Option<Wording> {
    if set.how() == How::Overcome {
        return None;
    }
    let who = set.person().entity_id();
    let at = WordingRef::Instant(set.alarm());
    if who == observer {
        words("I set an alarm for {0}.", vec![at])
    } else {
        words(
            "{0} set an alarm for {1}.",
            vec![named(who, EntityRole::Person), at],
        )
    }
}

fn woke_up(woke: &Woke, observer: EntityId) -> Option<Wording> {
    let who = woke.person().entity_id();
    if who != observer {
        return words("{0} woke up.", vec![named(who, EntityRole::Person)]);
    }
    let text = match woke.reason() {
        WokeReason::Alarm | WokeReason::Acted => "I woke after {0} of sleep.",
        WokeReason::Asked => "I got up after {0} of sleep.",
        WokeReason::Addressed => "Somebody spoke to me and I woke after {0} of sleep.",
    };
    words(text, vec![WordingRef::Duration(woke.slept())])
}

/// Ada sleeps at home, chosen and overcome, and wakes for each reason, for the installed set's wording gate (I-FR-6).
pub(crate) fn samples() -> Vec<WordingSample> {
    let mut samples = Vec::new();
    for how in [How::Chosen, How::Overcome] {
        samples.push(sample(|ada, flat| {
            told::<FellAsleep>(&FellAsleep::new(ada, flat, how))
        }));
    }
    samples.push(sample(|ada, _| {
        told::<AlarmSet>(&AlarmSet::new(
            ada,
            seconds(86_400 + 7 * 3_600),
            How::Chosen,
        ))
    }));
    for reason in [
        WokeReason::Alarm,
        WokeReason::Asked,
        WokeReason::Addressed,
        WokeReason::Acted,
    ] {
        samples.push(sample(|ada, _| {
            told::<Woke>(&Woke::new(ada, 8 * 3_600, reason))
        }));
    }
    samples
}

const fn seconds(at: i64) -> mineworld_contracts::WorldTime {
    mineworld_contracts::WorldTime::from_seconds(at)
}

fn told<E: Event + serde::Serialize>(fact: &E) -> EventEnvelope {
    mineworld_sdk::wording::sample_fact::<E>(
        codec::encode(fact),
        seconds(23 * 3_600),
        mineworld_contracts::Visibility::Participants,
        Vec::new(),
        Vec::new(),
    )
}

fn sample(
    fact: impl FnOnce(mineworld_contracts::PersonId, mineworld_contracts::PlaceId) -> EventEnvelope,
) -> WordingSample {
    use mineworld_contracts::{EntityKey, EntityType, PersonId, PlaceId};

    let mut world = mineworld_kernel::World::new();
    let [ada, ben, flat] = [
        ("ada", EntityType::Person),
        ("ben", EntityType::Person),
        ("flat", EntityType::Place),
    ]
    .map(|(key, kind)| {
        world
            .create_entity(EntityKey::new(key).expect("a key"), kind)
            .expect("an entity")
    });
    WordingSample {
        world,
        fact: fact(
            PersonId::new(ada, EntityType::Person).expect("a person"),
            PlaceId::new(flat, EntityType::Place).expect("a place"),
        ),
        actor: ada,
        other: ben,
        perspectives_differ: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nobody who was overcome is told of an alarm, neither set nor ringing.
    #[test]
    fn a_person_overcome_by_sleep_set_no_alarm() {
        let WordingSample {
            fact: set, actor, ..
        } = sample(|ada, _| told::<AlarmSet>(&AlarmSet::new(ada, seconds(86_400), How::Overcome)));
        assert_eq!(fact(&set, actor), None);
        for sample in samples() {
            let wording = fact(&sample.fact, sample.actor).expect("worded");
            let woke = *sample.fact.event_type() == Woke::EVENT_TYPE;
            assert!(!woke || !wording.text().contains("alarm"), "{wording}");
        }
    }
}
