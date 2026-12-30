//! The installable system: what it declares, and the four things a world asks of it.

use mineworld_contracts::{
    Action, ActionIntent, ComponentRecord, Entity, EntityId, EntityType, Event, EventEnvelope,
    LifecycleState, Location, PersonId, PlaceId, Rejection, RejectionCode, SimDuration,
    SpatialRequirement, SystemId, WorldTime,
};
use mineworld_kernel::{
    Declarations, Emission, KernelError, Process, System, SystemDeclaration, SystemIdentity,
    SystemVersion, WorldRead, WorldView,
};
use mineworld_presence::{Offer, PerceptionProvider, PersonEnteredPlace, Presence, PresenceSystem};
use mineworld_sdk::SystemPack;
use mineworld_sdk::interactions::{self, Role, Roles};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::action::{EndConversation, Talk, range, talk_requirement, talk_requirement_within};
use crate::closing;
use crate::codec;
use crate::component::{ConversationHistory, Heard, REMEMBERED_AT_MOST, Speaking};
use crate::event::{ConversationEnded, ConversationStarted, Spoke};
use crate::floor;
use crate::interactions::{kept_for, owner_default};
use crate::provisions::{self, ProvisionApplied, ProvisionLifted};
use crate::utterance::{SpeakingRates, Utterance};
use mineworld_governance::{GovernanceConfigured, ProvisionEnacted, ProvisionRepealed};

/// How long a silence has to be before the next exchange starts a new conversation.
///
/// Five minutes of simulated time. Without a rule of this kind
/// [`ConversationStarted`] would either fire on every `talk` — saying nothing — or fire once and never
/// again, which is worse, because two people who spoke yesterday and meet again today have plainly
/// started talking. The rule lives in the system that owns the concept, and it is decided from the
/// world's clock rather than from a wall clock, so a replay makes the same decision.
///
/// This is the compiled default. Since S17's PR IL-b a world may choose another gap — for everyone, for
/// a class of speaker or listener, or in one place — through this pack's section of the World's
/// Interaction List (`gap`, [`crate::interactions`], `ARC-63`).
pub const CONVERSATION_GAP: SimDuration = SimDuration::from_seconds(300);

/// Speaking, and remembering having been spoken to.
///
/// A unit struct: a system holds no fields, because its mutable state is the components it owns and
/// those live in the world behind a gated view (`INV-7`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConversationSystem;

impl SystemIdentity for ConversationSystem {
    const ID: SystemId = SystemId::from_static("conversation");
}

/// What the build needs to know about this pack beyond [`System`] (`DECISIONS.md` `ARC-33`): its
/// section of the World's Interaction List (`ARC-63`), which is its configuration. It declares no
/// biographical fact (`ARC-29`) and owns no authored section.
impl SystemPack for ConversationSystem {
    const PACKAGE: mineworld_sdk::Package = mineworld_sdk::package!();
    mineworld_sdk::interactions!();

    /// Being ignored, and being left, worded for whom it happened to (`ARC-396`, `src/wording.rs`).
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

/// This pack's own reason for refusing a request it cannot read.
///
/// One of the kernel's five closed reasons would be a worse answer: a malformed payload is not a fact
/// about the world, and a client shown `PreconditionFailed` would look for a precondition. A client
/// that does not recognize this code shows the request as refused, which is correct, and a developer
/// building a client by hand gets the detail that says what was wrong with the frame.
const MALFORMED_PAYLOAD: RejectionCode = RejectionCode::from_static("malformed-payload");

impl System for ConversationSystem {
    /// 2 since S17's PR IL-b: the declaration gained the section's component and configured fact.
    /// 3 since PR IL-e: the section gained the `talk` rule, `range`, `remembered`, its two facts'
    /// consequences and the `remember` knob, so a configured fact's payload changed shape (`ARC-25`).
    /// 4 since S24's PR FG-a: the section gained `forget_after_days` (D-FGA-9).
    /// 5 since AD-a: the declaration gained `conversation-ended` and the section its consequence; a
    /// conversation is the `conversation` Process (action-duration D-AD-1).
    /// 6 since G20-A1 (`ARC-384`): it answers Provisions — governance's three facts heard, its own
    /// `conversation-provision-applied` and `-lifted`, the `conversation-provisions` Process, and a region's
    /// `talk` rule under `while:`.
    /// 7 since CC-a: the declaration gained `end-conversation`, the section `longest_minutes` and
    /// `part_after_length`, `conversation-ended` its `how`, and the Process state its closing and
    /// phase (`pr-conversation-closings.md` D-CC-8, `ARC-390`).
    /// 8 since CC-d (`ARC-393`): a line takes speaking time — `spoke` schema 2 and history entries
    /// carry `until`, the declaration gained `speaking`, the section the three speaking rates, and the
    /// Process state its floor and pending farewell. A save from before is refused by name.
    /// 9 since MC-1: `person-entered-place` is heard, `conversation-ended` is schema 3, and the Process
    /// state keeps who said the latest line, to whom, and whether both have spoken.
    const VERSION: SystemVersion = SystemVersion::new(9);

    fn declaration(&self) -> SystemDeclaration {
        interactions::declare::<Self>(
            SystemDeclaration::of::<Self>()
                .depending_on([PresenceSystem::ID])
                .owning::<ConversationHistory>()
                .owning::<Speaking>()
                .providing::<Talk>()
                .providing::<EndConversation>()
                .emitting::<ConversationStarted>()
                .emitting::<Spoke>()
                .emitting::<ConversationEnded>()
                .emitting_internal::<ProvisionApplied>()
                .emitting_internal::<ProvisionLifted>()
                .subscribing_to::<Spoke>()
                .subscribing_to::<PersonEnteredPlace>()
                .subscribing_to::<GovernanceConfigured>()
                .subscribing_to::<ProvisionEnacted>()
                .subscribing_to::<ProvisionRepealed>()
                .subscribing_to::<ProvisionApplied>()
                .subscribing_to::<ProvisionLifted>(),
        )
    }

    fn install(&self, tables: &mut Declarations<'_, Self>) -> Result<(), KernelError> {
        interactions::install::<Self>(tables)?;
        tables.component::<ConversationHistory>()?;
        tables.component::<Speaking>()
    }

    /// Decides whether this person can speak to that one, or take leave of them, reading state and
    /// writing nothing.
    ///
    /// The order is deliberate, and it is the order a player experiences: first whether the request
    /// makes sense at all, then whether it is possible here and now. Everything spatial is answered by
    /// one call to [`SpatialRequirement::evaluate`](mineworld_contracts::SpatialRequirement::evaluate)
    /// against the requirement this pack declared — there is no distance arithmetic in this crate, and
    /// that is what makes the answer a client is shown in an affordance and the answer a dispatch
    /// gives the same answer.
    ///
    /// The positions come from [`Presence`], which this pack reads and cannot write. The
    /// `actor_location` a client may report on the request is deliberately **ignored**: it is a claim
    /// by an unprivileged process about where it thinks it is, and `ENGINEERING_RULES.md` §8 puts the
    /// decision on the server. A world that later wants to honour an unapplied client position gains
    /// it by having a movement system apply it, not by this system trusting it.
    ///
    /// For `talk`, the world's Interaction List is asked once the request names two people and the
    /// speaker has a place to ask it at, and before space is judged (`ARC-63` item 8): a forbidden
    /// pair is refused `PermissionDenied` however near or far they stand, as its offer is. Then a
    /// parted pair is refused `conversation-closed` (`closing.rs` `parted`). The range space is judged
    /// with is the one the list gives this pair here.
    ///
    /// For `end-conversation`, the two must be talking now — a running conversation, not parted —
    /// or it is refused `PreconditionFailed`; then a farewell must be heard, so space is judged as for
    /// `talk`. Taking leave is never forbidden, but a last line is speech: a farewell with words is
    /// refused for the reason `talk` would be (the Interaction List, Provisions included), and an
    /// unreadable in-force record refuses any farewell as it refuses `talk` (`pr-conversation-closings.md`
    /// §13.7 D-10). A wordless farewell is never refused by the list.
    ///
    /// Then the floor (`floor.rs`, `ARC-393`): a line by or to somebody whose own line is still
    /// being said is refused `Busy` — `talk`, and a farewell with words. Before space, as its offer
    /// reports it.
    fn validate(&self, world: &WorldRead<'_>, intent: &ActionIntent) -> Result<(), Rejection> {
        // `Some(with_words)` for a farewell, `None` for a line.
        let farewell = if *intent.action_type() == EndConversation::ACTION_TYPE {
            Some(readable::<EndConversation>(intent)?.utterance().is_some())
        } else {
            readable::<Talk>(intent)?;
            None
        };
        let (speaker, listener, listener_record) = parties(world, intent)?;
        let here = located(world, speaker).ok_or(Rejection::PreconditionFailed)?;
        let (permitted, requirement) = talk_terms(world, here.place(), speaker, listener);
        match farewell {
            // Taking leave is never forbidden, but a last line is speech: with words, it is refused
            // for the reason `talk` would be (D-10). Unreadable Provisions refuse it as they refuse `talk`.
            Some(with_words) => {
                closing::talking(world, speaker, listener).ok_or(Rejection::PreconditionFailed)?;
                provisions::in_force(world).map_err(|_| Rejection::PreconditionFailed)?;
                if with_words {
                    permitted?;
                    // A last line is a line: the floor governs it (R5). A wordless farewell is
                    // never refused, and waits for the leaver's own line instead (R6).
                    floor::may_say(world, speaker, listener)?;
                }
            }
            None => {
                permitted?;
                floor::may_say(world, speaker, listener)?;
            }
        }
        let there = located(world, listener);
        requirement.evaluate(
            &here,
            there.as_ref(),
            listener_record.lifecycle() == LifecycleState::Active,
        )
    }

    /// States what happened.
    ///
    /// For `talk`, one or two facts: the exchange always, and the beginning of a conversation when the
    /// two have been silent for longer than [`CONVERSATION_GAP`]. The only state written here is the
    /// `conversation` Process (begun, or kept going by this line, [`crate::process`]); the component
    /// this pack owns is written while *reducing* the exchange, which is what makes the history a
    /// projection of the log.
    ///
    /// For `end-conversation`, the last line if one is given, exactly as `talk` states it, then
    /// `conversation-ended { how: farewell { by } }`; the pair is parted (`closing.rs` `take_leave`).
    ///
    /// The two audiences differ, and both are judgements this pack is the only one able to make: an
    /// exchange can be overheard by anyone in the place, while two people beginning to talk is
    /// something only they are party to.
    fn resolve(
        &self,
        world: &mut WorldView<'_, Self>,
        intent: &ActionIntent,
    ) -> Result<Vec<Emission>, KernelError> {
        let exchange = Exchange::of(&world.read(), intent)?;
        let roles = pair(exchange.speaker.entity_id(), exchange.listener.entity_id());
        let held = provisions::in_force(&world.read())?;
        let parameters =
            interactions::parameters_while::<Self>(&world.read(), exchange.place, &roles, &held);

        let rates = SpeakingRates::of(&parameters);

        if *intent.action_type() == EndConversation::ACTION_TYPE {
            let farewell: EndConversation = codec::action_payload(intent.payload())?;
            let Some(last) = farewell.into_utterance() else {
                return Ok(closing::take_leave(world, &exchange, parameters.gap, None)?
                    .into_iter()
                    .collect());
            };
            let until = ends(world.at(), rates.duration(&last));
            let mut emissions = vec![line(world, &exchange, &roles, last, until)?];
            emissions.extend(closing::take_leave(
                world,
                &exchange,
                parameters.gap,
                Some(until),
            )?);
            return Ok(emissions);
        }

        let talk: Talk = codec::action_payload(intent.payload())?;
        let utterance = talk.into_utterance();
        let until = ends(world.at(), rates.duration(&utterance));
        let (ended, starts) = closing::keep_or_begin(world, &exchange, &parameters, until)?;
        let mut emissions: Vec<Emission> = ended.into_iter().collect();
        if starts {
            // Each fact's audience is its owner default unless the world's list narrows it here, for
            // this pair (`ARC-65`); the default is written once, in the fact's declaration.
            let started_audience = interactions::consequence::<Self>(
                &world.read(),
                Some(exchange.place),
                &ConversationStarted::EVENT_TYPE,
                &roles,
                owner_default(&ConversationStarted::EVENT_TYPE, exchange.place),
            )
            .visibility;
            emissions.push(
                Emission::new::<ConversationStarted>(
                    codec::encode(&ConversationStarted::new(
                        exchange.speaker,
                        exchange.listener,
                    )),
                    started_audience,
                )
                .about(exchange.both())
                .with_participants(exchange.both())
                .at_place(exchange.place),
            );
        }
        emissions.push(line(world, &exchange, &roles, utterance, until)?);
        Ok(emissions)
    }

    /// Reduces an exchange into the listener's history, and ends the conversations of somebody who is now in
    /// another place (`closing.rs` `departed`).
    ///
    /// The whole of Alice remembering. It is one insert into one component this pack owns, from one
    /// fact this pack emitted — which is why `docs/MVP.md` §9.2 can call it a projection rather than a
    /// memory system, and why a replay of the log reproduces it.
    ///
    /// The world's list may say this listener keeps nothing of this line (`remember: off`), or keeps
    /// fewer or more lines (`remembered`), both looked up with the fact's speaker, listener and place.
    /// Neither touches the fact itself: it is recorded, perceived and reduced by other packs as before.
    fn react(
        &self,
        world: &mut WorldView<'_, Self>,
        event: &EventEnvelope,
    ) -> Result<Vec<Emission>, KernelError> {
        let section = interactions::reduce(world, event)?;
        // Provisions (`src/provisions.rs`, `ARC-384`): the section's `while:` ids checked once
        // governance's are known, and governance's facts answered.
        if let Some(answered) = provisions::react(world, event, section) {
            return answered;
        }
        if *event.event_type() == PersonEnteredPlace::EVENT_TYPE {
            let entered: PersonEnteredPlace = codec::event_payload(event.payload())?;
            return closing::departed(world, entered.person(), entered.place());
        }
        if section || *event.event_type() != Spoke::EVENT_TYPE {
            return Ok(Vec::new());
        }
        let spoke: Spoke = codec::event_payload(event.payload())?;
        let listener = spoke.listener().entity_id();
        closing::stated(world, spoke.speaker().entity_id(), listener, event.id())?;
        let roles = pair(spoke.speaker().entity_id(), listener);
        let read = world.read();
        let knobs = interactions::consequence::<Self>(
            &read,
            event.place(),
            &Spoke::EVENT_TYPE,
            &roles,
            event.visibility().clone(),
        )
        .knobs;
        if knobs.remember == Some(false) {
            return Ok(Vec::new());
        }
        let held = provisions::in_force(&read)?;
        let at_most = event.place().map_or(REMEMBERED_AT_MOST, |place| {
            usize::from(
                interactions::parameters_while::<Self>(&read, place, &roles, &held).remembered,
            )
        });
        let heard = Heard::new(
            spoke.speaker(),
            event.at(),
            spoke.until(),
            spoke.into_utterance(),
        );

        // Read, change, write back, because a history that does not exist yet has to be created and a
        // history that does must not be replaced by a fresh one. Cloning 32 small entries is not the
        // cost worth optimizing in a world of hundreds of people.
        let mut history = world
            .read()
            .component::<ConversationHistory>(listener)
            .cloned()
            .unwrap_or_default();
        history.remember_within(heard, at_most);
        if let Some(kept) = kept_for(&world.read(), listener)? {
            history.forget_older_than(before(event.at(), kept));
        }
        world.insert(listener, history)?;
        Ok(Vec::new())
    }

    /// The conversation's Process has reached its expected end: the silence passed the gap, it reached
    /// the length the world allows, or a parted pair's gap has passed (`closing.rs` `wake`).
    fn wake(
        &self,
        world: &mut WorldView<'_, Self>,
        process: &Process,
    ) -> Result<Vec<Emission>, KernelError> {
        closing::wake(world, process)
    }
}

impl PerceptionProvider for ConversationSystem {
    /// Offers `talk` against every person the observer is not, and `end-conversation` against the
    /// partner of a conversation the observer is talking in now.
    ///
    /// This is the answer perception cannot produce: which of this pack's actions apply to this pair,
    /// what `talk` requires of space, and whether the listener is available — a domain question, which
    /// is why the flag is set here and not in the pack that measures distances.
    ///
    /// It deliberately does not check distance, place or whether the action is provided in this world.
    /// Those are perception's two jobs, and duplicating either here would create a second answer that
    /// could disagree with dispatch.
    ///
    /// What it does answer is the world's Interaction List and parting, through the same call
    /// `validate` makes: a forbidden pair's `talk` is offered refused `PermissionDenied`, a parted
    /// pair's refused `conversation-closed`, with its requirement still shown, and the requirement
    /// carries the range the list gives this pair at the observer's place. An observer with no place is
    /// answered with the compiled default, as its dispatch is refused `PreconditionFailed` before the
    /// list is asked.
    ///
    /// `end-conversation` is offered **complete**, `{ "utterance": null }`, so a controller, an agent
    /// or a client that was never compiled against this pack can take leave (D-CC-2).
    fn offers(
        &self,
        world: &WorldRead<'_>,
        observer: EntityId,
        target: Option<EntityId>,
    ) -> Vec<Offer> {
        let Some(target) = target else {
            // Speaking is directed at somebody; there is nothing to offer against nobody.
            return Vec::new();
        };
        if target == observer || !is_person(world, observer) {
            return Vec::new();
        }
        let Some(listener) = world.entity(target) else {
            return Vec::new();
        };
        if listener.entity_type() != EntityType::Person {
            return Vec::new();
        }
        let available = listener.lifecycle() == LifecycleState::Active;
        let Some(here) = located(world, observer) else {
            return vec![Offer::new::<Talk>(talk_requirement()).with_target_available(available)];
        };
        let (permitted, requirement) = talk_terms(world, here.place(), observer, target);
        let offer = Offer::new::<Talk>(requirement).with_target_available(available);
        // The floor after the list and parting, as `validate` asks them: `Busy` while either is
        // speaking, so a client greys `talk` from the offer alone (C1).
        let mut offers = vec![
            match permitted.and_then(|()| floor::may_say(world, observer, target)) {
                Ok(()) => offer,
                Err(reason) => offer.refused(reason),
            },
        ];
        if closing::talking(world, observer, target).is_some() {
            offers.push(
                Offer::complete(&EndConversation::new(None), requirement)
                    .expect("a farewell is JSON-representable")
                    .with_target_available(available),
            );
        }
        offers
    }

    /// Discloses a person's [`ConversationHistory`] **in that person's own observation, and nowhere
    /// else**.
    ///
    /// This is how `docs/MVP.md` §9.2's third arrow is drawn — *history → her controller's context*.
    /// The first two arrows already existed: the log is the log, and `react` reduces `spoke` into the
    /// component. What was missing was a way for whoever decides Alice's actions to read it, because
    /// a controller is handed an [`Observation`](mineworld_contracts::Observation) and never the world
    /// (`INV-13`), and an observation carried no component records at all.
    ///
    /// One rule, and the narrowest one that answers the question:
    ///
    /// ```text
    /// subject == observer    disclosed: what I have been told is mine to know
    /// otherwise              nothing: what somebody else was told is not mine to read
    /// ```
    ///
    /// And one more, about speaking rather than memory (CC-d, C1): `speaking { until }` about any
    /// subject the observer perceives, exactly while that subject's line is being said — you can see
    /// somebody is still talking. It names no listener.
    ///
    /// The asymmetry is the point. Alice's controller learns that a player spoke to her three minutes
    /// ago; a player learns what Alice said *to them*, from their own history, through the same
    /// mechanism rather than a second one — because `react` writes the entry on the **listener**. And
    /// a client cannot read a stranger's memory by asking, because there is no asking: an observation
    /// is a list of what was exposed.
    ///
    /// Two different things hold `INV-13` up here, and it is worth being exact about which is which.
    /// *What* may be known is this pack's judgement, made by construction: one component is named,
    /// and one observer. *Whom a record may be about* is not left to this pack's good behaviour —
    /// perception drops any record that is not about the subject it asked about
    /// ([`PerceptionProvider::discloses`]), so a pack that answered about a third party would
    /// disclose nothing. The rule above is therefore honest about its own scope, and a client cannot
    /// read a stranger's memory whichever half fails.
    ///
    /// A person who has been told nothing has no component, and nothing is disclosed — absence of
    /// knowledge rather than an empty record, which is the same answer the component store gives.
    fn discloses(
        &self,
        world: &WorldRead<'_>,
        observer: EntityId,
        subject: EntityId,
    ) -> Vec<ComponentRecord<Value>> {
        // Whoever perceives a speaker sees that they are speaking, exactly while the floor is held
        // (C1): `{ "until": T }`, and not whom to, which the world's list may keep to the two.
        let speaking = floor::speaking(world, subject).map(|line| {
            ComponentRecord::new::<Speaking>(subject, serde_json::json!({ "until": line.until() }))
        });
        let mut records: Vec<_> = speaking.into_iter().collect();
        if subject == observer {
            records.extend(history_of(world, observer));
        }
        records
    }
}

/// The first instant a line heard at `heard` is no longer shown to a listener who keeps lines for `kept`
/// ([`history_of`]): a line exactly `kept` old still is.
pub(crate) const fn forgotten_at(heard: WorldTime, kept: SimDuration) -> WorldTime {
    WorldTime::from_seconds(heard.seconds() + kept.seconds() + 1)
}

/// `observer`'s own history as their observation shows it: every line the world lets them keep.
fn history_of(world: &WorldRead<'_>, observer: EntityId) -> Option<ComponentRecord<Value>> {
    let history = world.component::<ConversationHistory>(observer)?;
    // A line older than the world lets this listener keep is never shown, even before the next
    // line heard drops it from the state (`forget_after_days`, `ARC-86`).
    // A perception cannot fail: an unreadable in-force record keeps every line in view.
    let Some(kept) = kept_for(world, observer).ok().flatten() else {
        return Some(ComponentRecord::new::<ConversationHistory>(
            observer,
            codec::to_value(history),
        ));
    };
    let mut now = history.clone();
    now.forget_older_than(before(world.at(), kept));
    (!now.is_empty())
        .then(|| ComponentRecord::new::<ConversationHistory>(observer, codec::to_value(&now)))
}

/// The instant `span` before `at`.
const fn before(at: WorldTime, span: SimDuration) -> WorldTime {
    WorldTime::from_seconds(at.seconds() - span.seconds())
}

/// Refuses a request whose payload is not a readable `A`, with this pack's own code.
fn readable<A: Action + DeserializeOwned>(intent: &ActionIntent) -> Result<A, Rejection> {
    codec::action_payload(intent.payload()).map_err(|error| Rejection::System {
        code: MALFORMED_PAYLOAD,
        detail: Some(error.to_string()),
    })
}

/// The two people a request is between, and the target's record: refused when either is not a
/// person, the target is the actor, or the target is missing.
fn parties<'w>(
    world: &WorldRead<'w>,
    intent: &ActionIntent,
) -> Result<(EntityId, EntityId, &'w Entity), Rejection> {
    let speaker = intent.actor();
    let listener = intent.target().ok_or(Rejection::PreconditionFailed)?;
    if listener == speaker || !is_person(world, speaker) {
        return Err(Rejection::NoSupportedInteraction);
    }
    let listener_record = world.entity(listener).ok_or(Rejection::TargetUnavailable)?;
    if listener_record.entity_type() != EntityType::Person {
        return Err(Rejection::NoSupportedInteraction);
    }
    Ok((speaker, listener, listener_record))
}

/// What `resolve` needs, established once from state `validate` has already checked: who speaks (or
/// takes leave), to whom, and where.
pub(crate) struct Exchange {
    pub(crate) speaker: PersonId,
    pub(crate) listener: PersonId,
    pub(crate) place: PlaceId,
}

impl Exchange {
    /// Reads the request and the world into the three things an exchange is.
    ///
    /// Every failure here is a case [`ConversationSystem::validate`] already refuses, and dispatch
    /// always validates before it resolves. They are still errors rather than assumptions, because the
    /// honest report for "my own validation and my own resolution disagree" is that this system failed
    /// to resolve an action it provides — which is what
    /// [`KernelError::ActionNotResolvedBySystem`] says, and what the kernel documents an `Err` out of
    /// `resolve` to mean: a bug in a system, not a refused request. The alternative, a panic, would
    /// take down a running world.
    fn of(world: &WorldRead<'_>, intent: &ActionIntent) -> Result<Self, KernelError> {
        let listener = intent.target().ok_or_else(|| unresolvable(intent))?;
        let speaker_record = world.require_entity(intent.actor())?;
        let listener_record = world.require_entity(listener)?;
        let place = located(world, intent.actor())
            .ok_or_else(|| unresolvable(intent))?
            .place();

        Ok(Self {
            speaker: PersonId::new(speaker_record.id(), speaker_record.entity_type())?,
            listener: PersonId::new(listener_record.id(), listener_record.entity_type())?,
            place,
        })
    }

    /// Both parties, speaker first: the order is part of the fact, so it is stated once here rather
    /// than at each emission.
    pub(crate) fn both(&self) -> Vec<EntityId> {
        vec![self.speaker.entity_id(), self.listener.entity_id()]
    }
}

/// A line `utterance` said in `exchange` from now until `until`: the speaker takes the floor (their
/// [`Speaking`], cleared by the pair's Process at `until`), and `spoke` is stated now, for the
/// audience the world's list gives the pair here (the place unless it says otherwise) — a line of
/// `talk`, or a farewell's last line. A line is heard as it begins (Q-CCd-1).
fn line(
    world: &mut WorldView<'_, ConversationSystem>,
    exchange: &Exchange,
    roles: &Roles,
    utterance: Utterance,
    until: WorldTime,
) -> Result<Emission, KernelError> {
    world.insert(
        exchange.speaker.entity_id(),
        Speaking::new(until, exchange.listener),
    )?;
    let audience = interactions::consequence::<ConversationSystem>(
        &world.read(),
        Some(exchange.place),
        &Spoke::EVENT_TYPE,
        roles,
        owner_default(&Spoke::EVENT_TYPE, exchange.place),
    )
    .visibility;
    Ok(Emission::new::<Spoke>(
        codec::encode(&Spoke::new(
            exchange.speaker,
            exchange.listener,
            utterance,
            until,
        )),
        audience,
    )
    .about(vec![exchange.listener.entity_id()])
    .with_participants(exchange.both())
    .at_place(exchange.place))
}

/// The instant `span` after `at`: when a line begun at `at` ends.
const fn ends(at: WorldTime, span: SimDuration) -> WorldTime {
    WorldTime::from_seconds(at.seconds() + span.seconds())
}

/// The refusal for a case `validate` has already excluded — see [`Exchange::of`].
fn unresolvable(intent: &ActionIntent) -> KernelError {
    KernelError::ActionNotResolvedBySystem {
        system: ConversationSystem::ID,
        action_type: intent.action_type().clone(),
    }
}

/// The roles of an exchange: the speaker acts, the listener is its target.
pub(crate) fn pair(speaker: EntityId, listener: EntityId) -> Roles {
    Roles::new()
        .with(Role::Actor, speaker)
        .with(Role::Target, listener)
}

/// What the world says about `speaker` talking to `listener` at `place`: whether it is permitted, and
/// what it requires of space there. One function for `validate` and `offers`, so a dispatch and an
/// affordance cannot ask different questions (`ARC-63` item 8).
///
/// Permitted means the Interaction List does not forbid it (`PermissionDenied`) and, after that, the
/// pair is not parted (`conversation-closed`, [`closing::parted`]). With nothing configured and no
/// closing: permitted, and [`talk_requirement`].
fn talk_terms(
    world: &WorldRead<'_>,
    place: PlaceId,
    speaker: EntityId,
    listener: EntityId,
) -> (Result<(), Rejection>, SpatialRequirement) {
    let roles = pair(speaker, listener);
    // The in-force set after every earlier fact, at this instant included (A1-N1); an unreadable record
    // refuses rather than reading as "nothing in force".
    let Ok(held) = provisions::in_force(world) else {
        return (Err(Rejection::PreconditionFailed), talk_requirement());
    };
    let permitted = interactions::permits_while::<ConversationSystem>(
        world,
        place,
        &Talk::ACTION_TYPE,
        &roles,
        &held,
    )
    .and_then(|()| closing::parted(world, speaker, listener));
    let reach =
        interactions::parameters_while::<ConversationSystem>(world, place, &roles, &held).range;
    (permitted, talk_requirement_within(range(reach)))
}

/// Whether this world holds a person by that identity.
fn is_person(world: &WorldRead<'_>, entity: EntityId) -> bool {
    world
        .entity(entity)
        .is_some_and(|record| record.entity_type() == EntityType::Person)
}

/// Where this world says that entity is, as far as [`PresenceSystem`] has been told.
///
/// [`None`] is *unknown*, not *nowhere*: a component whose owning system is not installed reads as
/// absent, which is what lets this pack tolerate a world where presence has been disabled without
/// pretending to know positions.
fn located(world: &WorldRead<'_>, entity: EntityId) -> Option<Location> {
    world.component::<Presence>(entity).map(Presence::location)
}
