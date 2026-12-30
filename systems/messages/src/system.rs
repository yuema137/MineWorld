//! The installable system: what it declares, how it judges and resolves its two acts, the facts it
//! reduces, the wake of a letter in transit, and what it offers and discloses.

use std::collections::BTreeSet;

use mineworld_contracts::{
    ActionIntent, ComponentRecord, EntityId, EntityType, Event, EventEnvelope, EventTypeId,
    PersonId, Rejection, RelationTypeId, SystemId, Visibility,
};
use mineworld_economy::{CurrencyDeclared, PostagePaid, PostageRefused};
use mineworld_home::home_of;
use mineworld_kernel::{
    Declarations, Emission, KernelError, Process, ProcessStart, System, SystemDeclaration,
    SystemIdentity, SystemVersion, WorldRead, WorldView,
};
use mineworld_presence::{Offer, PerceptionProvider, PresenceSystem};
use mineworld_sdk::SystemPack;
use serde_json::Value;

use crate::PostageRequested;
use crate::action::{ReadMessage, SEND_REQUIREMENT, SendMessage};
use crate::codec;
use crate::component::{
    Correspondence, Envelope, LettersWaiting, Mailbox, PostalAddress, PostalAddresses,
};
use crate::delivery;
use crate::event::{
    Channel, Letter, LetterDelivered, MessageNotSent, MessageRead, MessageSent,
    MessageUndeliverable, MessagesConfigured, NotSent,
};
use crate::judge::{
    code, judge_actor, judge_read, judge_send, living_person, location, read_requirement,
    waiting_for,
};
use crate::post::{CurrencySeen, DeliveryProcess, delivery_of, post_state};
use crate::reduce;

/// Which of this pack's facts belong in a person's objective biography (`ARC-29`): none in r1.
pub const BIOGRAPHICAL: &[EventTypeId] = &[];

/// Letters, delivered to a home mailbox.
#[derive(Default)]
pub struct MessagesSystem;

impl SystemIdentity for MessagesSystem {
    const ID: SystemId = mineworld_messages_postage::MESSAGES;
}

/// What the build needs to know beyond [`System`] (`ARC-33`): it takes `configure/messages.yaml`
/// (`ARC-61`), owns no section, and none of its facts is biographical.
impl SystemPack for MessagesSystem {
    const PACKAGE: mineworld_sdk::Package = mineworld_sdk::package!();
    const BIOGRAPHICAL: &'static [EventTypeId] = BIOGRAPHICAL;
    mineworld_sdk::configures!();

    /// A letter that did not get there, for its sender (`ARC-396`, `src/wording.rs`).
    fn word_fact(
        &self,
        fact: &EventEnvelope,
        observer: EntityId,
        _world: &WorldRead<'_>,
    ) -> Option<mineworld_contracts::Wording> {
        crate::wording::fact(fact, observer)
    }

    fn wording_samples() -> Vec<mineworld_sdk::wording::WordingSample> {
        crate::wording::samples()
    }
}

/// A fact this pack may not take: a defect in whoever stated it past the rule (`ARC-26`).
pub(crate) fn refused(event_type: EventTypeId, reason: Rejection) -> KernelError {
    KernelError::FactRefusedByOwner {
        system: MessagesSystem::ID,
        event_type,
        reason,
    }
}

/// A refusal by code, with what is wrong.
pub(crate) fn refused_with(
    event_type: EventTypeId,
    name: &'static str,
    detail: String,
) -> KernelError {
    refused(
        event_type,
        Rejection::System {
            code: mineworld_contracts::RejectionCode::from_static(name),
            detail: Some(detail),
        },
    )
}

impl System for MessagesSystem {
    const VERSION: SystemVersion = SystemVersion::new(1);

    /// Depends on presence, whose positions it reads (the reader at home, a homeless sender's posting
    /// Place). Reads `home` and `economy` with **no** system dependency (`ARC-28`): a world without
    /// `home` has nobody to write to, and a world with postage 0 needs no economy.
    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .depending_on([PresenceSystem::ID])
            .owning::<Mailbox>()
            .owning::<Correspondence>()
            .owning::<LettersWaiting>()
            .owning::<PostalAddresses>()
            .providing::<SendMessage>()
            .providing::<ReadMessage>()
            .emitting_internal::<MessagesConfigured>()
            .emitting::<PostageRequested>()
            .emitting::<MessageSent>()
            .emitting::<MessageNotSent>()
            .emitting_internal::<LetterDelivered>()
            .emitting::<MessageUndeliverable>()
            .emitting::<MessageRead>()
            .subscribing_to::<MessagesConfigured>()
            .subscribing_to::<PostageRequested>()
            .subscribing_to::<MessageSent>()
            .subscribing_to::<MessageRead>()
            // economy's, with no dependency on economy (ARC-28): a world without it states none.
            .subscribing_to::<CurrencyDeclared>()
            .subscribing_to::<PostagePaid>()
            .subscribing_to::<PostageRefused>()
    }

    fn install(&self, tables: &mut Declarations<'_, Self>) -> Result<(), KernelError> {
        tables.component::<Mailbox>()?;
        tables.component::<Correspondence>()?;
        tables.component::<LettersWaiting>()?;
        tables.component::<PostalAddresses>()
    }

    /// The payload decodes (`PreconditionFailed` otherwise), there is no target
    /// (`NoSupportedInteraction`), then the act's one judge (`src/judge.rs`).
    fn validate(&self, world: &WorldRead<'_>, intent: &ActionIntent) -> Result<(), Rejection> {
        if *intent.action_type() == <SendMessage as mineworld_contracts::Action>::ACTION_TYPE {
            let request: SendMessage = codec::read_action(intent)?;
            no_target(intent)?;
            judge_send(world, intent.actor(), &request).map(|_| ())
        } else {
            let request: ReadMessage = codec::read_action(intent)?;
            no_target(intent)?;
            judge_read(world, intent.actor(), &request).map(|_| ())
        }
    }

    /// `send-message`: the letter's `delivery` Process starts now, holding the letter, its expected end
    /// `deliver_at`; then `message-sent` (postage 0), or `postage-requested` and nothing else yet
    /// (postage > 0: the letter enters delivery only on economy's `postage-paid`, in this cascade).
    /// `read-message`: `message-read`, to the reader alone.
    fn resolve(
        &self,
        world: &mut WorldView<'_, Self>,
        intent: &ActionIntent,
    ) -> Result<Vec<Emission>, KernelError> {
        if *intent.action_type() == <ReadMessage as mineworld_contracts::Action>::ACTION_TYPE {
            let kind = MessageRead::EVENT_TYPE;
            let request: ReadMessage =
                codec::read_action(intent).map_err(|reason| refused(kind.clone(), reason))?;
            let (reader, _, letter) = judge_read(&world.read(), intent.actor(), &request)
                .map_err(|reason| refused(kind, reason))?;
            let read = MessageRead {
                id: letter.id,
                reader,
                from: letter.from,
                to: letter.to,
                body: letter.body,
                reply_to: letter.reply_to,
                sent_at: letter.sent_at,
                read_at: world.at(),
            };
            return Ok(vec![read.emission()]);
        }
        let kind = MessageSent::EVENT_TYPE;
        let request: SendMessage =
            codec::read_action(intent).map_err(|reason| refused(kind.clone(), reason))?;
        let read = world.read();
        let admitted =
            judge_send(&read, intent.actor(), &request).map_err(|reason| refused(kind, reason))?;
        let sent_at = world.at();
        let deliver_at =
            delivery::deliver_at(&read, &admitted.rules, admitted.id, request.to(), sent_at);
        let letter = Letter {
            id: admitted.id,
            channel: Channel::Letter,
            from: admitted.sender,
            to: request.to().to_vec(),
            body: admitted.body,
            reply_to: request.reply_to(),
            sent_at,
            deliver_at,
            postage: admitted.postage,
        };
        let payee = admitted.rules.payee;
        world.start_process(
            ProcessStart::<DeliveryProcess>::new(codec::encode(&letter))
                .ending_at(deliver_at)
                .uninterruptible(),
        )?;
        if admitted.postage == 0 {
            return Ok(vec![MessageSent::new(letter).emission()]);
        }
        let payee = payee
            .ok_or_else(|| refused(PostageRequested::EVENT_TYPE, code("postage-payee-missing")))?;
        let request = PostageRequested::new(letter.id, payee, admitted.postage);
        let (payer, payee) = (request.payer().entity_id(), payee.entity_id());
        Ok(vec![
            Emission::new::<PostageRequested>(
                codec::encode(&request),
                Visibility::Entities(BTreeSet::from([payer, payee])),
            )
            .about(vec![payer])
            .with_participants(vec![payer]),
        ])
    }

    /// The only writes of [`Correspondence`], of the post, and (with the wake) of [`Mailbox`]:
    ///
    /// - `messages-configured` starts or completes the post, once; with postage above 0 it requires
    ///   economy (`postage-needs-economy`) and a payee Organization (`postage-payee-missing`);
    /// - economy's `currency-declared` gives the post the currency, so postage becomes minor units;
    /// - `postage-requested` (postage > 0) and `message-sent` (postage 0) advance the sender's
    ///   `issued` to the id they name, the first fact naming it (F2);
    /// - `message-sent` counts the send and clears the answered letter from `unanswered`;
    /// - economy's `postage-paid` states `message-sent` from the letter in transit; `postage-refused`
    ///   ends its Process and states `message-not-sent`;
    /// - `message-read` takes the letter out of the reader's sight in the mailbox and lists it as
    ///   unanswered.
    fn react(
        &self,
        world: &mut WorldView<'_, Self>,
        event: &EventEnvelope,
    ) -> Result<Vec<Emission>, KernelError> {
        let kind = event.event_type().clone();
        if kind == MessagesConfigured::EVENT_TYPE {
            let configured: MessagesConfigured = codec::event_payload(event.payload())?;
            reduce::configure(world, configured.rules().clone())?;
        } else if kind == CurrencyDeclared::EVENT_TYPE {
            let declared: CurrencyDeclared = codec::event_payload(event.payload())?;
            let currency = declared.currency();
            let seen = CurrencySeen {
                name: currency.name().to_owned(),
                symbol: currency.symbol().to_owned(),
                exponent: currency.exponent(),
            };
            reduce::update_post(world, &kind, |state| state.currency = Some(seen))?;
        } else if kind == PostageRequested::EVENT_TYPE {
            let requested: PostageRequested = codec::event_payload(event.payload())?;
            reduce::issue(world, &kind, requested.letter())?;
        } else if kind == MessageSent::EVENT_TYPE {
            let sent: MessageSent = codec::event_payload(event.payload())?;
            let letter = sent.letter();
            if letter.postage == 0 {
                reduce::issue(world, &kind, letter.id)?;
            }
            reduce::sent(world, &kind, letter)?;
        } else if kind == PostagePaid::EVENT_TYPE {
            let paid: PostagePaid = codec::event_payload(event.payload())?;
            let Some((_, letter)) = delivery_of(&world.read(), paid.letter()) else {
                return Err(refused(kind, code("no-letter-in-transit")));
            };
            return Ok(vec![MessageSent::new(letter).emission()]);
        } else if kind == PostageRefused::EVENT_TYPE {
            let refusal: PostageRefused = codec::event_payload(event.payload())?;
            let Some(process) =
                delivery_of(&world.read(), refusal.letter()).map(|(process, _)| process.id())
            else {
                return Err(refused(kind, code("no-letter-in-transit")));
            };
            world.end_process::<DeliveryProcess>(process)?;
            return Ok(vec![
                MessageNotSent::new(refusal.letter(), NotSent::CannotPay).emission(),
            ]);
        } else if kind == MessageRead::EVENT_TYPE {
            let read: MessageRead = codec::event_payload(event.payload())?;
            reduce::read(world, &kind, &read)?;
        }
        Ok(Vec::new())
    }

    /// A letter in transit has reached `deliver_at`: decide each recipient now (`src/delivery.rs`).
    fn wake(
        &self,
        world: &mut WorldView<'_, Self>,
        process: &Process,
    ) -> Result<Vec<Emission>, KernelError> {
        let rules = post_state(&world.read())
            .and_then(|state| state.rules)
            .ok_or(KernelError::ProcessNotRunning {
                process: process.id(),
            })?;
        delivery::wake(world, process, &rules)
    }
}

/// None of this pack's acts has a target.
fn no_target(intent: &ActionIntent) -> Result<(), Rejection> {
    if intent.target().is_some() {
        Err(Rejection::NoSupportedInteraction)
    } else {
        Ok(())
    }
}

/// The id of the relation type whose edges say whom a person knows. **Owned by `relationships`**
/// (`systems/relationships/src/system.rs`, `knows()`, `ARC-28`); restated here by id because
/// relationships will hear `message-read` (MSG-c), so this crate cannot depend on it.
/// `tests/privacy.rs` `the_knows_id_is_relationships_own` fails if relationships renames it.
pub const KNOWS_RELATION: &str = "knows";

/// [`KNOWS_RELATION`] as a relation type id.
fn knows() -> RelationTypeId {
    RelationTypeId::new(KNOWS_RELATION).expect("a legal relation type name")
}

impl PerceptionProvider for MessagesSystem {
    /// With no target, to a living Person in a configured world: `send-message`, **incomplete**, so a
    /// generic controller never writes at random; and, only while the person is at home, one
    /// **complete** `read-message` per envelope addressed to them, with the home requirement.
    fn offers(
        &self,
        world: &WorldRead<'_>,
        observer: EntityId,
        target: Option<EntityId>,
    ) -> Vec<Offer> {
        if target.is_some() {
            return Vec::new();
        }
        let Ok((person, _, _)) = judge_actor(world, observer) else {
            return Vec::new();
        };
        let mut offers = vec![Offer::new::<SendMessage>(SEND_REQUIREMENT)];
        if let Some(home) = at_home(world, person) {
            offers.extend(waiting_for(world, home, person).filter_map(|letter| {
                Offer::complete(&ReadMessage::new(letter.id), read_requirement(home)).ok()
            }));
        }
        offers
    }

    /// To the person themself only, nothing to anyone else and the raw `mailbox` to nobody (F1):
    /// `correspondence`; `letters-waiting` — the envelopes addressed to them in their home's mailbox,
    /// never a body — only while they are at home; and `postal-addresses`, for each person they know,
    /// whether that person has a home (r6 Q9).
    fn discloses(
        &self,
        world: &WorldRead<'_>,
        observer: EntityId,
        subject: EntityId,
    ) -> Vec<ComponentRecord<Value>> {
        if observer != subject || !living_person(world, subject) {
            return Vec::new();
        }
        let mut disclosed = Vec::new();
        if let Some(held) = world.component::<Correspondence>(subject) {
            disclosed.push(ComponentRecord::new::<Correspondence>(
                subject,
                codec::to_value(held),
            ));
        }
        let Ok(person) = PersonId::new(subject, EntityType::Person) else {
            return disclosed;
        };
        if let Some(home) = at_home(world, person) {
            let envelopes: Vec<Envelope> = waiting_for(world, home, person)
                .map(|letter| Envelope {
                    id: letter.id,
                    from: letter.from,
                    sent_at: letter.sent_at,
                })
                .collect();
            if !envelopes.is_empty() {
                disclosed.push(ComponentRecord::new::<LettersWaiting>(
                    subject,
                    codec::to_value(&LettersWaiting { envelopes }),
                ));
            }
        }
        let relation = knows();
        let known: BTreeSet<PersonId> = world
            .relations_touching(subject)
            .filter(|edge| *edge.relation_type() == relation && edge.from() == subject)
            .filter_map(|edge| PersonId::new(edge.to(), EntityType::Person).ok())
            .collect();
        if !known.is_empty() && judge_actor(world, subject).is_ok() {
            let known = known
                .into_iter()
                .map(|other| PostalAddress {
                    person: other,
                    has_postal_address: home_of(world, other).is_some(),
                })
                .collect();
            disclosed.push(ComponentRecord::new::<PostalAddresses>(
                subject,
                codec::to_value(&PostalAddresses { known }),
            ));
        }
        disclosed
    }
}

/// `person`'s home, when they are in it now.
fn at_home(world: &WorldRead<'_>, person: PersonId) -> Option<mineworld_contracts::PlaceId> {
    let home = home_of(world, person)?;
    (location(world, person)?.place() == home).then_some(home)
}
