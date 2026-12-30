//! The installable system: what it declares, how it decides a sleep, the facts it reduces, and the
//! alarm.

use mineworld_bodies_facts::PersonShoved;
use mineworld_contracts::{
    Action, ActionIntent, Causation, ComponentRecord, EntityId, EntityType, Event, EventEnvelope,
    LifecycleState, PersonId, PlaceId, Rejection, RejectionCode, SystemId, Visibility, WorldTime,
};
use mineworld_conversation::Spoke;
use mineworld_kernel::{
    Declarations, Emission, KernelError, Process, ProcessStart, System, SystemDeclaration,
    SystemIdentity, SystemVersion, WorldRead, WorldView,
};
use mineworld_presence::{
    Arrived, Offer, OwnLine, PerceptionProvider, Presence, PresenceSystem, Use,
};
use mineworld_sdk::SystemPack;
use mineworld_sdk::interactions;
use serde_json::Value;

use crate::action::{InviteToStay, Sleep, SleepUntil, Wake};
use crate::codec;
use crate::component::{Asleep, SleepTerms, StayInvitations};
use crate::event::{AlarmSet, FellAsleep, How, InvitedToStay, Woke, WokeReason};
use crate::interactions::{audience, talk_wakes_here, terms};
use crate::offer::{disclosed, offered};
use crate::place::may_sleep_at;
use crate::process::{SleepProcess, SleepState};
use crate::stay;
use mineworld_needs_facts::{OvercomeBySleep, SleptEnough};

/// Sleeping, and getting up.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SleepSystem;

impl SystemIdentity for SleepSystem {
    const ID: SystemId = SystemId::from_static("sleep");
}

/// What the build needs to know about this pack beyond [`System`] (`DECISIONS.md` `ARC-33`): its
/// section of the World's Interaction List (`ARC-63`), which is its configuration. No fact is
/// biographical by default (step-35 Q-S35-13); a world's `consequences` may switch either on.
impl SystemPack for SleepSystem {
    const PACKAGE: mineworld_sdk::Package = mineworld_sdk::package!();
    mineworld_sdk::interactions!();

    /// Falling asleep, waking, and an invitation to stay the night, worded for each observer (`ARC-396`,
    /// `src/wording.rs`).
    fn word_fact(
        &self,
        fact: &EventEnvelope,
        observer: EntityId,
        _world: &WorldRead<'_>,
    ) -> Option<mineworld_contracts::Wording> {
        crate::wording::fact(fact, observer)
    }

    fn word_offer(
        &self,
        offer: &mineworld_contracts::Affordance<Value>,
        _observer: EntityId,
        _world: &WorldRead<'_>,
    ) -> Option<mineworld_contracts::Wording> {
        crate::wording::offer(offer)
    }

    fn wording_samples() -> Vec<mineworld_sdk::wording::WordingSample> {
        crate::wording::samples()
    }
}

/// The refusal of a `for` outside the bounds in force; its detail names them.
pub const OUT_OF_BOUND: RejectionCode = RejectionCode::from_static("sleep-for-out-of-bound");

impl System for SleepSystem {
    // 2 since `sleep-until` and `morning_minute` (pr-nightlife N2-C1): the resolved section it owns changed
    // encoding (`ARC-370`'s precedent).
    // 3 since needs' `overcome-by-sleep` and `how` (PS-1, Q-PS-12).
    // 4 since `own_home_only` and `invite-to-stay` (LT-s): the resolved section changed encoding again.
    // 5 since `woke` has the reason `shoved` (#957, ARC-283 note 2026-12-29) and `rested`
    // (ARC-428): the same log means other facts.
    const VERSION: SystemVersion = SystemVersion::new(5);

    /// Depends on presence, whose positions it reads. Hears presence's `arrived`, conversation's `spoke` and
    /// bodies' `person-shoved` through their published types, with no dependency on the last two (`ARC-28`).
    fn declaration(&self) -> SystemDeclaration {
        interactions::declare::<Self>(
            SystemDeclaration::of::<Self>()
                .depending_on([PresenceSystem::ID])
                .owning::<Asleep>()
                .owning::<SleepTerms>()
                .owning::<StayInvitations>()
                .providing::<Sleep>()
                .providing::<SleepUntil>()
                .providing::<Wake>()
                .providing::<InviteToStay>()
                .emitting::<FellAsleep>()
                .emitting::<AlarmSet>()
                .emitting::<Woke>()
                .emitting::<InvitedToStay>()
                .subscribing_to::<AlarmSet>()
                .subscribing_to::<Woke>()
                .subscribing_to::<InvitedToStay>()
                .subscribing_to::<Arrived>()
                .subscribing_to::<Spoke>()
                .subscribing_to::<PersonShoved>()
                .subscribing_to::<OvercomeBySleep>()
                .subscribing_to::<SleptEnough>(),
        )
    }

    fn install(&self, tables: &mut Declarations<'_, Self>) -> Result<(), KernelError> {
        interactions::install::<Self>(tables)?;
        tables.component::<Asleep>()?;
        tables.component::<SleepTerms>()?;
        tables.component::<StayInvitations>()
    }

    /// Whether this request may happen, in order (step-35 §4.2; SD-Na-2).
    ///
    /// `sleep`: 1. the payload decodes — `PreconditionFailed` otherwise; 2. the actor is a living
    /// Person and there is no target — `NoSupportedInteraction`; 3. not already asleep — `Busy`;
    /// 4. located — `PreconditionFailed`; 5. `for` within the bounds in force for the actor there —
    /// [`OUT_OF_BOUND`], naming them; 6. sleep is allowed there (`src/place.rs`) — `PermissionDenied`;
    /// 7. not saying a line (conversation's `is_speaking`, CC-d) — `Busy`. 6 before 7 is LT-s's order
    /// (`pr-lt-s-sleep-home.md` §7.1).
    ///
    /// `sleep-until`: the same checks in the same order (one admission, [`may_sleep`]); at 5. `at − now`
    /// within the same bounds, in seconds — [`OUT_OF_BOUND`] for an `at` that is past, now, too near, too
    /// far or overflows.
    ///
    /// `wake`: the payload decodes, a living Person with no target, and asleep —
    /// `NoSupportedInteraction` otherwise; not overcome by sleep — `Unavailable` ([`may_wake`]).
    ///
    /// `invite-to-stay`: in `src/stay.rs`.
    fn validate(&self, world: &WorldRead<'_>, intent: &ActionIntent) -> Result<(), Rejection> {
        let kind = intent.payload().action_type();
        if *kind == Sleep::ACTION_TYPE {
            let sleep: Sleep = codec::action_payload(intent.payload())
                .map_err(|_| Rejection::PreconditionFailed)?;
            may_sleep(
                world,
                intent.actor(),
                intent.target(),
                Asked::For(sleep.minutes()),
            )
            .map(|_| ())
        } else if *kind == SleepUntil::ACTION_TYPE {
            let until: SleepUntil = codec::action_payload(intent.payload())
                .map_err(|_| Rejection::PreconditionFailed)?;
            may_sleep(
                world,
                intent.actor(),
                intent.target(),
                Asked::Until(until.at()),
            )
            .map(|_| ())
        } else if *kind == Wake::ACTION_TYPE {
            let _: Wake = codec::action_payload(intent.payload())
                .map_err(|_| Rejection::PreconditionFailed)?;
            may_wake(world, intent.actor(), intent.target()).map(|_| ())
        } else if *kind == InviteToStay::ACTION_TYPE {
            stay::asked(world, intent).map(|_| ())
        } else {
            Err(Rejection::PreconditionFailed)
        }
    }

    /// `sleep` and `sleep-until` state `fell-asleep` (to the place, or as the list routes it) and `alarm-set` (to the
    /// sleeper alone); `wake` states `woke` with `reason: asked`; `invite-to-stay` states
    /// `invited-to-stay` to host and guest. Writes nothing: the reducer does.
    fn resolve(
        &self,
        world: &mut WorldView<'_, Self>,
        intent: &ActionIntent,
    ) -> Result<Vec<Emission>, KernelError> {
        let read = world.read();
        let actor = intent.actor();
        let unresolvable = || KernelError::ActionNotResolvedBySystem {
            system: Self::ID,
            action_type: intent.action_type().clone(),
        };
        let kind = intent.payload().action_type();
        if *kind == InviteToStay::ACTION_TYPE {
            let invited = stay::asked(&read, intent).map_err(|_| unresolvable())?;
            return Ok(vec![stay::emission(&read, &invited)]);
        }
        let asked = if *kind == Sleep::ACTION_TYPE {
            Some(Asked::For(
                codec::action_payload::<Sleep>(intent.payload())?.minutes(),
            ))
        } else if *kind == SleepUntil::ACTION_TYPE {
            Some(Asked::Until(
                codec::action_payload::<SleepUntil>(intent.payload())?.at(),
            ))
        } else {
            None
        };
        if let Some(asked) = asked {
            let (here, alarm) =
                may_sleep(&read, actor, intent.target(), asked).map_err(|_| unresolvable())?;
            let person = PersonId::new(actor, EntityType::Person)?;
            return Ok(vec![
                Emission::new::<FellAsleep>(
                    codec::encode(&FellAsleep::new(person, here, How::Chosen)),
                    audience(&read, &FellAsleep::EVENT_TYPE, actor, here),
                )
                .about(vec![actor])
                .with_participants(vec![actor])
                .at_place(here),
                Emission::new::<AlarmSet>(
                    codec::encode(&AlarmSet::new(person, alarm, How::Chosen)),
                    Visibility::Entities([actor].into_iter().collect()),
                )
                .about(vec![actor])
                .with_participants(vec![actor])
                .at_place(here),
            ]);
        }
        let asleep = may_wake(&read, actor, intent.target()).map_err(|_| unresolvable())?;
        let person = PersonId::new(actor, EntityType::Person)?;
        Ok(vec![woke(&read, person, &asleep, WokeReason::Asked)])
    }

    /// The only writes of [`Asleep`]: `alarm-set` starts the sleep's Process and inserts it; `woke`
    /// removes it and ends the Process when it is still running (an early wake), and so does a shove. `invited-to-stay` is the
    /// only write of [`StayInvitations`]. The world's section is reduced first.
    ///
    /// Four other packs' facts end a sleep, each by stating `woke`. Needs' `slept-enough` wakes the sleeper
    /// (`rested`). Bodies' `person-shoved` wakes the person
    /// shoved (`shoved`), moved or not, and removes `Asleep` at once: the shoved person's own `arrived` follows
    /// in the same generation (`BD-7`) and must find nobody asleep, or it would state a second `woke`, `acted`.
    /// Conversation's `spoke` wakes an asleep speaker (`acted`) and, when the listener's
    /// `woken_by_talk` holds where they are, an asleep listener (`addressed`), speaker first;
    /// presence's `arrived` — after genesis — wakes an asleep walker (`acted`) when the arrival is their
    /// own; a sleeper moved aside by another person's arrival keeps
    /// sleeping (`ARC-330` R4).
    fn react(
        &self,
        world: &mut WorldView<'_, Self>,
        event: &EventEnvelope,
    ) -> Result<Vec<Emission>, KernelError> {
        if interactions::reduce(world, event)? {
            return Ok(Vec::new());
        }
        let kind = event.event_type();
        if *kind == AlarmSet::EVENT_TYPE {
            let set: AlarmSet = codec::event_payload(event.payload())?;
            let person = set.person().entity_id();
            let mut start =
                ProcessStart::<SleepProcess>::new(codec::encode(&SleepState::new(set.person())))
                    .with_participants(vec![person])
                    .ending_at(set.alarm())
                    .uninterruptible();
            if let Some(place) = event.place() {
                start = start.at_place(place);
            }
            let process = world.start_process(start)?;
            world.insert(
                person,
                Asleep::new(event.at(), set.alarm(), process, set.how()),
            )?;
        } else if *kind == Woke::EVENT_TYPE {
            let woke: Woke = codec::event_payload(event.payload())?;
            let person = woke.person().entity_id();
            end_sleep(world, person)?;
        } else if *kind == InvitedToStay::EVENT_TYPE {
            let invited: InvitedToStay = codec::event_payload(event.payload())?;
            let guest = invited.guest().entity_id();
            let held = stay::received(
                world.read().component::<StayInvitations>(guest),
                &invited,
                event.at(),
            );
            world.insert(guest, held)?;
        } else if *kind == OvercomeBySleep::EVENT_TYPE {
            let overcome: OvercomeBySleep = codec::event_payload(event.payload())?;
            return Ok(overcome_where_they_are(&world.read(), &overcome)
                .into_iter()
                .flatten()
                .collect());
        } else if *kind == SleptEnough::EVENT_TYPE {
            let slept: SleptEnough = codec::event_payload(event.payload())?;
            let mut wakes = Wakes::default();
            wakes.add(&world.read(), slept.person(), WokeReason::Rested);
            return Ok(wakes.0);
        } else if *kind == PersonShoved::EVENT_TYPE {
            let shoved: PersonShoved = codec::event_payload(event.payload())?;
            let mut wakes = Wakes::default();
            wakes.add(&world.read(), shoved.person(), WokeReason::Shoved);
            end_sleep(world, shoved.person().entity_id())?;
            return Ok(wakes.0);
        } else if *kind == Spoke::EVENT_TYPE {
            let spoke: Spoke = codec::event_payload(event.payload())?;
            let read = world.read();
            let listener = spoke.listener();
            let woken_by_talk = located(&read, listener.entity_id())
                .is_none_or(|place| terms(&read, listener.entity_id(), place).woken_by_talk);
            let mut wakes = Wakes::default();
            wakes.add(&read, spoke.speaker(), WokeReason::Acted);
            if woken_by_talk {
                wakes.add(&read, listener, WokeReason::Addressed);
            }
            return Ok(wakes.0);
        } else if *kind == Arrived::EVENT_TYPE && *event.caused_by() != Causation::WorldGenesis {
            let arrived: Arrived = codec::event_payload(event.payload())?;
            // `ARC-330` R4: only the sleeper's own arrival. One moved aside by somebody else's —
            // presence names the mover as a participant too — keeps sleeping.
            let sleeper = arrived.person().entity_id();
            if event.participants().iter().any(|other| *other != sleeper) {
                return Ok(Vec::new());
            }
            let mut wakes = Wakes::default();
            wakes.add(&world.read(), arrived.person(), WokeReason::Acted);
            return Ok(wakes.0);
        }
        Ok(Vec::new())
    }

    /// The alarm: the sleep's Process ends, and the sleeper wakes with `reason: alarm`. A sleeper who
    /// is no longer a living Person, or whose sleep this no longer is, wakes to nothing.
    fn wake(
        &self,
        world: &mut WorldView<'_, Self>,
        process: &Process,
    ) -> Result<Vec<Emission>, KernelError> {
        let state: SleepState = codec::state(process.state_for::<SleepProcess>()?).ok_or(
            KernelError::ProcessNotRunning {
                process: process.id(),
            },
        )?;
        world.end_process::<SleepProcess>(process.id())?;
        let read = world.read();
        let sleeper = state.sleeper();
        let asleep = read
            .component::<Asleep>(sleeper.entity_id())
            .filter(|asleep| asleep.process() == process.id());
        match asleep {
            Some(asleep) if living_person(&read, sleeper.entity_id()) => {
                Ok(vec![woke(&read, sleeper, asleep, WokeReason::Alarm)])
            }
            _ => Ok(Vec::new()),
        }
    }
}

/// `person` is no longer asleep: `Asleep` goes, and the sleep's Process when it still runs. Nothing for
/// somebody awake.
fn end_sleep(world: &mut WorldView<'_, SleepSystem>, person: EntityId) -> Result<(), KernelError> {
    if let Some(asleep) = world.remove::<Asleep>(person)?
        && world.read().process(asleep.process()).is_some()
    {
        world.end_process::<SleepProcess>(asleep.process())?;
    }
    Ok(())
}

impl PerceptionProvider for SleepSystem {
    /// With no target, for a living Person: awake, `sleep` (parametric) and `sleep-until` (complete, the
    /// next morning), refused as dispatch would refuse them here; asleep, a complete `wake`, and both
    /// refused `Busy` (`src/offer.rs`). With a target: to ask a guest to stay (`src/stay.rs`).
    fn offers(
        &self,
        world: &WorldRead<'_>,
        observer: EntityId,
        target: Option<EntityId>,
    ) -> Vec<Offer> {
        offered(world, observer, target)
    }

    /// `asleep { asleep, since }` to whoever perceives the sleeper, with `alarm` only to the sleeper;
    /// `sleep-terms` and `stay-invitations` to oneself (`src/offer.rs`).
    fn discloses(
        &self,
        world: &WorldRead<'_>,
        observer: EntityId,
        subject: EntityId,
    ) -> Vec<ComponentRecord<Value>> {
        disclosed(world, observer, subject)
    }

    /// Where a living Person may sleep, by the rule that judges their request there (`src/place.rs`).
    fn uses(&self, world: &WorldRead<'_>, person: EntityId, place: PlaceId) -> Vec<Use> {
        (living_person(world, person) && may_sleep_at(world, person, place).is_ok())
            .then(|| Use::act::<Sleep>("I can sleep there"))
            .into_iter()
            .collect()
    }

    /// To a person who is awake: that talk wakes the people who sleep here, where the world has that rule. It is told
    /// about them, so nobody hears it in a room without a sleeper (`src/interactions.rs`, `talk_wakes_here`).
    fn own_state(&self, world: &WorldRead<'_>, person: EntityId) -> Vec<OwnLine> {
        let awake = living_person(world, person) && !world.has_component::<Asleep>(person);
        let Some(here) = located(world, person).filter(|_| awake) else {
            return Vec::new();
        };
        let sleepers: Vec<EntityId> = world
            .components::<Asleep>()
            .map(|(sleeper, _)| sleeper)
            .filter(|sleeper| located(world, *sleeper) == Some(here))
            .collect();
        if sleepers.is_empty() || !talk_wakes_here(world, here) {
            return Vec::new();
        }
        crate::wording::talk_wakes()
            .map(|words| OwnLine::state::<Asleep>(words).about(sleepers))
            .into_iter()
            .collect()
    }
}

/// Whether `entity` is a living Person: the only one who sleeps.
pub(crate) fn living_person(world: &WorldRead<'_>, entity: EntityId) -> bool {
    world.entity(entity).is_some_and(|record| {
        record.entity_type() == EntityType::Person
            && record.lifecycle() != LifecycleState::Destroyed
    })
}

/// Where `entity` is, as presence has been told; [`None`] is unknown.
pub(crate) fn located(world: &WorldRead<'_>, entity: EntityId) -> Option<PlaceId> {
    world
        .component::<Presence>(entity)
        .map(|presence| presence.location().place())
}

/// How long a sleep was asked for: the only difference between `sleep` and `sleep-until`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Asked {
    /// `sleep { for }`: this many minutes from now.
    For(u16),
    /// `sleep-until { at }`: until this instant.
    Until(WorldTime),
}

/// SD-Na-2's checks after decoding, in order, for `sleep` and `sleep-until` alike (N2-I1): one ordered
/// list, the alarm the only difference. The place to sleep at and the alarm, when they all pass.
pub(crate) fn may_sleep(
    world: &WorldRead<'_>,
    actor: EntityId,
    target: Option<EntityId>,
    asked: Asked,
) -> Result<(PlaceId, WorldTime), Rejection> {
    if !living_person(world, actor) || target.is_some() {
        return Err(Rejection::NoSupportedInteraction);
    }
    if world.has_component::<Asleep>(actor) {
        return Err(Rejection::Busy);
    }
    let here = located(world, actor).ok_or(Rejection::PreconditionFailed)?;
    let bounds = terms(world, actor, here);
    let alarm = alarm_within(world.at(), asked, &bounds)?;
    may_sleep_at(world, actor, here)?;
    // Nobody falls asleep mid-sentence (CC-d Q-CCd-8 (A), `ARC-393`): refused `Busy` while the
    // sleeper's own line is being said. Read through conversation's published function only, so no
    // system dependency (ARC-28): without conversation it answers "not speaking". After the place
    // permission, which LT-s (`pr-lt-s-sleep-home.md` §7.1) orders first.
    if mineworld_conversation::is_speaking(world, actor) {
        return Err(Rejection::Busy);
    }
    Ok((here, alarm))
}

/// The alarm `asked` sets at `now`, when it lies within the bounds in force — [`OUT_OF_BOUND`], naming
/// them, otherwise. For `sleep-until` the bounds are in seconds, so an `at` the server offered at
/// 23:00:12 for 07:00 is exact; one that is past, now, or overflows is out of bound as well.
pub(crate) fn alarm_within(
    now: WorldTime,
    asked: Asked,
    bounds: &crate::interactions::SleepParameters,
) -> Result<WorldTime, Rejection> {
    let (shortest, longest) = (bounds.shortest_minutes, bounds.longest_minutes);
    let out = |what: String| Rejection::System {
        code: OUT_OF_BOUND,
        detail: Some(what),
    };
    match asked {
        Asked::For(minutes) => {
            if minutes < shortest || minutes > longest {
                return Err(out(format!(
                    "for must be {shortest} … {longest} minutes, not {minutes}"
                )));
            }
            Ok(WorldTime::from_seconds(
                now.seconds() + i64::from(minutes) * 60,
            ))
        }
        Asked::Until(at) => {
            let ahead = at.seconds().checked_sub(now.seconds());
            let within = ahead.is_some_and(|ahead| {
                (i64::from(shortest) * 60..=i64::from(longest) * 60).contains(&ahead)
            });
            if !within {
                return Err(out(format!(
                    "at must be {shortest} … {longest} minutes after now ({}), not {}",
                    now.seconds(),
                    at.seconds()
                )));
            }
            Ok(at)
        }
    }
}

/// SD-Na-2's `wake` checks after decoding; the sleep it ends. A sleeper overcome by sleep cannot ask to
/// get up before the alarm: `Unavailable` (PS-1 Q-PS-5). Dispatch and the offer both ask this one
/// function (I-PS1-7). Being spoken to and acting still wake them (D-PS1-5).
pub(crate) fn may_wake(
    world: &WorldRead<'_>,
    actor: EntityId,
    target: Option<EntityId>,
) -> Result<Asleep, Rejection> {
    if !living_person(world, actor) || target.is_some() {
        return Err(Rejection::NoSupportedInteraction);
    }
    let asleep = world
        .component::<Asleep>(actor)
        .copied()
        .ok_or(Rejection::NoSupportedInteraction)?;
    if asleep.how() == How::Overcome {
        return Err(Rejection::Unavailable);
    }
    Ok(asleep)
}

/// needs' `overcome-by-sleep` (D-PS1-5): a living, located person who is awake falls asleep where they
/// are — no place rule is consulted (Q-PS-6) — until `rested_at`, held within the bounds in force there.
/// Anybody else: nothing.
fn overcome_where_they_are(
    read: &WorldRead<'_>,
    overcome: &OvercomeBySleep,
) -> Option<[Emission; 2]> {
    let person = overcome.person();
    let actor = person.entity_id();
    if !living_person(read, actor) || read.has_component::<Asleep>(actor) {
        return None;
    }
    let here = located(read, actor)?;
    let bounds = terms(read, actor, here);
    let now = read.at().seconds();
    let alarm = WorldTime::from_seconds(overcome.rested_at().seconds().clamp(
        now + i64::from(bounds.shortest_minutes) * 60,
        now + i64::from(bounds.longest_minutes) * 60,
    ));
    Some([
        Emission::new::<FellAsleep>(
            codec::encode(&FellAsleep::new(person, here, How::Overcome)),
            audience(read, &FellAsleep::EVENT_TYPE, actor, here),
        )
        .about(vec![actor])
        .with_participants(vec![actor])
        .at_place(here),
        Emission::new::<AlarmSet>(
            codec::encode(&AlarmSet::new(person, alarm, How::Overcome)),
            Visibility::Entities([actor].into_iter().collect()),
        )
        .about(vec![actor])
        .with_participants(vec![actor])
        .at_place(here),
    ])
}

/// The `woke` facts one reaction states: at most one per person, and only for a person asleep, so two
/// triggers in one reaction never wake one sleeper twice (SD-Na-4).
#[derive(Default)]
struct Wakes(Vec<Emission>, Vec<PersonId>);

impl Wakes {
    fn add(&mut self, read: &WorldRead<'_>, person: PersonId, reason: WokeReason) {
        if self.1.contains(&person) {
            return;
        }
        if let Some(asleep) = read.component::<Asleep>(person.entity_id()) {
            self.0.push(woke(read, person, asleep, reason));
            self.1.push(person);
        }
    }
}

/// `woke` for `person`, ending `asleep` now, stated to the place they are in at this instant (as the
/// list routes it), or to them alone when they are nowhere known.
pub(crate) fn woke(
    read: &WorldRead<'_>,
    person: PersonId,
    asleep: &Asleep,
    reason: WokeReason,
) -> Emission {
    let who = person.entity_id();
    let slept = u64::try_from(read.at().seconds() - asleep.since().seconds()).unwrap_or(0);
    let payload = codec::encode(&Woke::new(person, slept, reason));
    let emission = |visibility| {
        Emission::new::<Woke>(payload.clone(), visibility)
            .about(vec![who])
            .with_participants(vec![who])
    };
    match located(read, who) {
        Some(place) => emission(audience(read, &Woke::EVENT_TYPE, who, place)).at_place(place),
        None => emission(Visibility::Entities([who].into_iter().collect())),
    }
}
