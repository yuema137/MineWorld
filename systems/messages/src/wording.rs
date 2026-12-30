//! How this pack words a letter that did not get there, for its sender (`docs/DECISIONS.md` `ARC-396`). Sending and
//! reading a letter are worded in FR-5.
//!
//! ```text
//! message-not-sent        My letter was not sent: I could not pay the postage.
//! message-undeliverable   My letter to {0} could not be delivered: they have no home here.  /  … their mailbox was
//!                         full.  /  … they had died.  /  … they had left.
//! ```

use mineworld_contracts::{EntityId, EntityRole, Event, EventEnvelope, Wording, WordingRef};
use mineworld_sdk::wording::{WordingSample, words};

use crate::MessageId;
use crate::codec;
use crate::event::{MessageNotSent, MessageUndeliverable, NotSent, Undeliverable};

const fn person(id: EntityId) -> WordingRef {
    WordingRef::Entity {
        id,
        role: EntityRole::Person,
    }
}

/// This pack's wording of `fact` for `observer`, or [`None`] for a kind it does not word yet. Only the sender ever
/// perceives either; the other form is what anybody else would read.
pub(crate) fn fact(fact: &EventEnvelope, observer: EntityId) -> Option<Wording> {
    let kind = fact.event_type();
    if *kind == MessageNotSent::EVENT_TYPE {
        let unsent: MessageNotSent = codec::event_payload(fact.payload()).ok()?;
        let NotSent::CannotPay = unsent.reason();
        let sender = unsent.id().sender().entity_id();
        return if sender == observer {
            words(
                "My letter was not sent: I could not pay the postage.",
                Vec::new(),
            )
        } else {
            words(
                "{0}'s letter was not sent: they could not pay the postage.",
                vec![person(sender)],
            )
        };
    }
    if *kind != MessageUndeliverable::EVENT_TYPE {
        return None;
    }
    let lost: MessageUndeliverable = codec::event_payload(fact.payload()).ok()?;
    let why = match lost.reason() {
        Undeliverable::Died => "they had died",
        Undeliverable::NoHome => "they have no home here",
        Undeliverable::MailboxFull => "their mailbox was full",
        Undeliverable::Left => "they had left",
    };
    let recipient = person(lost.recipient().entity_id());
    let sender = lost.id().sender().entity_id();
    if sender == observer {
        words(
            format!("My letter to {{0}} could not be delivered: {why}."),
            vec![recipient],
        )
    } else {
        words(
            format!("{{0}}'s letter to {{1}} could not be delivered: {why}."),
            vec![person(sender), recipient],
        )
    }
}

/// Ada's letter to Ben, unsent and undeliverable for each reason, for the installed set's wording gate (I-FR-6).
pub(crate) fn samples() -> Vec<WordingSample> {
    use mineworld_contracts::{EntityKey, EntityType, PersonId, Visibility, WorldTime};

    fn told<E: Event + serde::Serialize>(
        of: impl FnOnce(PersonId, PersonId) -> E,
    ) -> WordingSample {
        let mut world = mineworld_kernel::World::new();
        let [ada, ben, cid] = ["ada", "ben", "cid"].map(|key| {
            let id = world
                .create_entity(EntityKey::new(key).expect("a key"), EntityType::Person)
                .expect("an entity");
            PersonId::new(id, EntityType::Person).expect("a person")
        });
        WordingSample {
            world,
            fact: mineworld_sdk::wording::sample_fact::<E>(
                codec::encode(&of(ada, ben)),
                WorldTime::from_seconds(9 * 3_600),
                Visibility::Participants,
                vec![ada.entity_id()],
                vec![ada.entity_id()],
            ),
            actor: ada.entity_id(),
            other: cid.entity_id(),
            perspectives_differ: true,
        }
    }
    let mut samples = vec![told(|ada, _| {
        MessageNotSent::new(MessageId::new(ada, 1), NotSent::CannotPay)
    })];
    for reason in [
        Undeliverable::Died,
        Undeliverable::NoHome,
        Undeliverable::MailboxFull,
        Undeliverable::Left,
    ] {
        samples.push(told(move |ada, ben| {
            MessageUndeliverable::new(MessageId::new(ada, 1), ben, reason)
        }));
    }
    samples
}
