//! The installable system: what it declares, and the four things a world asks of it.

use mineworld_contracts::{
    Action, ActionIntent, ComponentRecord, EntityId, EntityType, Event, EventEnvelope,
    LifecycleState, LocalPosition, Location, PersonId, PlaceId, Rejection, RejectionCode, SystemId,
    Tag,
};
use mineworld_kernel::{
    Declarations, Emission, KernelError, Process, ProcessStart, System, SystemDeclaration,
    SystemIdentity, SystemVersion, WorldRead, WorldView,
};
use mineworld_sdk::SystemPack;
use serde::Serialize;
use serde_json::Value;

use mineworld_presence::{
    Arrived, Offer, PerceptionProvider, PersonEnteredPlace, PresenceSystem, StoppedShort,
    admission, admit, arrivals,
};

use crate::action::{Destination, Move, WalkTo, move_offer_requirement, stride_requirement};
use crate::barred::{self, Barred, DisclosedBarred, WayCleared};
use crate::clock::{self, StrideClock};
use crate::codec;
use crate::component::{Passage, Passages, Walking, Ways};
use crate::event::{Ended, PassageOpened, WalkEnded, WalkStarted, walk_ended, walk_started};
use crate::gait::{DisclosedGait, Gait, GaitDeclared, walking_speed};
use crate::reach::{self, Reach};
use crate::settings::{self, MovementConfigured, SettingsProcess};
use crate::walk;

/// Whether a person may walk where they ask — decided here, on the server, against where the world
/// says they are — and the walks people are on.
///
/// It decides and does not record positions: a person's position is presence's state, and this
/// system states presence's own `arrived` fact, built by presence's `arrivals`, for presence to
/// reduce (`DECISIONS.md` `ARC-26`). That is why it depends on presence and presence knows nothing
/// of it, and why disabling it takes away `move` and walking and nothing else (`AC-2`).
#[derive(Default)]
pub struct MovementSystem;

impl SystemIdentity for MovementSystem {
    const ID: SystemId = SystemId::from_static("movement");
}

/// What the build needs to know about this pack beyond [`System`] (`DECISIONS.md` `ARC-33`): the
/// `gait:` section of a person file and `configure/movement.yaml` (`ARC-61`), in `gait.rs` and `settings.rs`
/// (`ARC-391`). It declares no biographical fact; a place's `passages` are a field of the World Pack
/// format, bound to this pack by the loader (`ARC-31`, point 5).
impl SystemPack for MovementSystem {
    const PACKAGE: mineworld_sdk::Package = mineworld_sdk::package!();
    mineworld_sdk::owns_section!();
    mineworld_sdk::configures!();
}

/// This pack's own reason for refusing a request it cannot read — the same code, for the same
/// reason, as the other packs' (a malformed payload is a fact about the request, not the world).
const MALFORMED_PAYLOAD: RejectionCode = RejectionCode::from_static("malformed-payload");

impl System for MovementSystem {
    /// Version 2: `walk-to`, `walk-step`, the `walking` component and the two walk facts
    /// (`DECISIONS.md` `ARC-75`), so a save written by version 1 is refused by name (`ARC-25`).
    /// Version 3: walks rank, wait and are moved aside by rank (`ARC-333`; `walking` schema 2).
    /// Version 4, on two branches: walks take world time — the stride clock, `gait`, the configured
    /// speed — and `walk-step` is gone (`ARC-391`; `walking` schema 3); and `move` asks presence's
    /// admission, a walk whose next stride enters a place that does not admit the walker ending
    /// `turned-away` (`ARC-394`; `walk-ended` schema 2).
    /// Version 5: both at once — the stride clock asks the admission at a door crossing (`ARC-391`,
    /// `ARC-394`; `pr-lt-a-occupancy.md` §10, DEV-a-6).
    /// Version 6: a stride that waits for somebody is neither a stall nor a re-plan, and how long a walk may
    /// wait is a setting (`ARC-427`; `walking` schema 4, `movement-configured` schema 2). And how far a person's own
    /// steps may carry them is kept and limited (`ARC-431`; `reach`). And a walker keeps what they came up
    /// against (`ARC-432`; `barred`).
    const VERSION: SystemVersion = SystemVersion::new(6);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .depending_on([PresenceSystem::ID])
            .owning::<Passages>()
            .owning::<Walking>()
            .owning::<Ways>()
            .owning::<Gait>()
            .owning::<Reach>()
            .owning::<Barred>()
            .providing::<Move>()
            .providing::<WalkTo>()
            .emitting::<Arrived>()
            .emitting::<StoppedShort>()
            .emitting::<PassageOpened>()
            .emitting_internal::<MovementConfigured>()
            .emitting_internal::<GaitDeclared>()
            .emitting::<WalkStarted>()
            .emitting::<WalkEnded>()
            .emitting::<WayCleared>()
            .subscribing_to::<PassageOpened>()
            .subscribing_to::<MovementConfigured>()
            .subscribing_to::<GaitDeclared>()
            .subscribing_to::<Arrived>()
            .subscribing_to::<StoppedShort>()
            .subscribing_to::<PersonEnteredPlace>()
            .subscribing_to::<WalkEnded>()
    }

    fn install(&self, tables: &mut Declarations<'_, Self>) -> Result<(), KernelError> {
        tables.component::<Passages>()?;
        tables.component::<Walking>()?;
        tables.component::<Gait>()?;
        tables.component::<Reach>()?;
        tables.component::<Barred>()?;
        // Declared only so that perception keeps the record (`owned_by_an_enabled_system`, the
        // item catalogue's precedent): no row is ever written; `ways` is computed at disclosure.
        tables.component::<Ways>()
    }

    /// Decides whether this person may make this request, reading state and writing nothing.
    ///
    /// ```text
    /// every request  payload readable                    else malformed-payload
    ///                actor exists, is a person           else PreconditionFailed /
    ///                                                         NoSupportedInteraction
    ///                the actor has a Presence            else PreconditionFailed (placement is genesis)
    /// move           presence's admission of the         else PreconditionFailed, or the
    ///                destination                              refusing pack's own code (ARC-394)
    ///                reachable in one move               else TooFarAway or no-point (see `reachable`)
    ///                within the actor's reach now        else too-fast (`reach.rs`)
    /// walk-to        presence admits a place destination else PreconditionFailed
    ///                walk::begin                         TooFarAway, PreconditionFailed, no-route
    /// ```
    ///
    /// The position moved *from* is presence's record. The `actor_location` a client may put on
    /// the request is ignored, as every pack ignores it: it is a report, and the server decides
    /// (`ENGINEERING_RULES.md` §8).
    fn validate(&self, world: &WorldRead<'_>, intent: &ActionIntent) -> Result<(), Rejection> {
        let action = intent.action_type();
        if *action == WalkTo::ACTION_TYPE {
            let requested: WalkTo = readable(intent)?;
            let (person, here) = walker(world, intent)?;
            if let Destination::Place(to) = requested.to() {
                admit(world, person, to)?;
            }
            return walk::begin(world, person, &here, requested.to()).map(|_| ());
        }
        let requested: Move = readable(intent)?;
        let actor = world
            .entity(intent.actor())
            .ok_or(Rejection::PreconditionFailed)?;
        let person = PersonId::new(actor.id(), actor.entity_type())
            .map_err(|_| Rejection::NoSupportedInteraction)?;
        let to = requested.to();
        admission(world, person, to)?;
        let from =
            walk::presence(world, person.entity_id()).ok_or(Rejection::PreconditionFailed)?;
        reachable(world, &from, &to)?;
        reach::within(world, person.entity_id(), &from, &to)
    }

    /// Resolves an admitted request into the facts it causes.
    ///
    /// ```text
    /// move       walk-ended { stopped } when the actor was walking (one stride-clock tick fewer),
    ///            then presence's facts for the arrival (arrivals)
    /// walk-to    walk-ended { replaced } when the actor was walking; the new Walking; walk-started;
    ///            one more stride-clock tick when the actor was not walking
    /// ```
    ///
    /// Positions are never written here: presence records what `arrivals` states.
    fn resolve(
        &self,
        world: &mut WorldView<'_, Self>,
        intent: &ActionIntent,
    ) -> Result<Vec<Emission>, KernelError> {
        let action = intent.action_type();
        let read = world.read();
        let actor = read.require_entity(intent.actor())?;
        let person = PersonId::new(actor.id(), actor.entity_type())?;
        let here = walk::presence(&read, person.entity_id());
        let walking = read.component::<Walking>(person.entity_id()).cloned();
        let mut facts = Vec::new();

        if *action == WalkTo::ACTION_TYPE {
            let requested: WalkTo = codec::action_payload(intent.payload())?;
            let here = here.ok_or_else(|| refused(WalkStarted::EVENT_TYPE))?;
            let planned = walk::begin(&read, person, &here, requested.to()).map_err(|reason| {
                KernelError::FactRefusedByOwner {
                    system: Self::ID,
                    event_type: WalkStarted::EVENT_TYPE,
                    reason,
                }
            })?;
            if let Some(previous) = walking {
                facts.push(walk_ended(
                    person,
                    previous.destination(),
                    Ended::Replaced,
                    here.place(),
                ));
            }
            facts.push(walk_started(person, requested.to(), here.place()));
            if facts.len() == 1 {
                clock::wind(world)?;
            }
            world.insert(person.entity_id(), planned)?;
            return Ok(facts);
        }

        let requested: Move = codec::action_payload(intent.payload())?;
        let arrival = arrived(&read, person, requested.to())?;
        if let Some(here) = &here {
            reach::charge(world, person, here, &arrival)?;
        }
        if let (Some(walking), Some(here)) = (walking, here) {
            facts.push(walk_ended(
                person,
                walking.destination(),
                Ended::Stopped,
                here.place(),
            ));
            world.remove::<Walking>(person.entity_id())?;
            clock::unwind(world)?;
        }
        facts.extend(arrival);
        Ok(facts)
    }

    /// Reduces this pack's facts and follows the walkers' own arrivals.
    ///
    /// ```text
    /// passage-opened   → Passages of both places; a passage from a place to itself, or to something
    ///                    that is not a place of this world, is refused and nothing is written
    /// arrived          (presence's) a walker recorded where their walk ends → Walking removed,
    ///                  walk-ended { arrived }, caused by the same request
    /// stopped-short    (presence's) a walker stopped by a person → remembered, to plan round them; by
    ///                  anybody or anything → remembered, in case the walk fails
    /// arrived, walk-ended, person-entered-place   what bars somebody's way is followed (`barred.rs`)
    /// ```
    fn react(
        &self,
        world: &mut WorldView<'_, Self>,
        event: &EventEnvelope,
    ) -> Result<Vec<Emission>, KernelError> {
        let kind = event.event_type();
        if *kind == Arrived::EVENT_TYPE {
            let arrived: Arrived = codec::event_payload(event.payload())?;
            let person = arrived.person();
            let mut facts = barred::follow(world, event, person, arrived.location())?;
            let read = world.read();
            let Some(mut walking) = read.component::<Walking>(person.entity_id()).cloned() else {
                return Ok(facts);
            };
            if !walk::arrived(&read, person, &walking, &arrived.location()) {
                // ARC-333: a walker moved aside by another person's arrival — presence names the mover
                // as a second participant — re-plans from where they stand, and that re-plan is not
                // one of their own (REPLANS_MAX).
                let mover = event
                    .participants()
                    .iter()
                    .copied()
                    .find(|other| *other != person.entity_id());
                if mover.is_some() {
                    walking.moved_by = mover;
                } else {
                    walking.strode_to(&arrived.location());
                }
                world.insert(person.entity_id(), walking)?;
                return Ok(facts);
            }
            world.remove::<Walking>(person.entity_id())?;
            clock::unwind(world)?;
            facts.push(walk_ended(
                person,
                walking.destination(),
                Ended::Arrived,
                arrived.location().place(),
            ));
            return Ok(facts);
        }
        if *kind == WalkEnded::EVENT_TYPE {
            let ended: WalkEnded = codec::event_payload(event.payload())?;
            return barred::walk_over(world, ended.person(), ended.outcome());
        }
        if *kind == PersonEnteredPlace::EVENT_TYPE {
            let entered: PersonEnteredPlace = codec::event_payload(event.payload())?;
            return barred::came_out(world, entered.person(), entered.from(), entered.place());
        }
        if *kind == StoppedShort::EVENT_TYPE {
            let stopped: StoppedShort = codec::event_payload(event.payload())?;
            let person = stopped.person().entity_id();
            let read = world.read();
            let by_person = stopped.by().filter(|by| {
                read.entity(*by)
                    .is_some_and(|entity| entity.entity_type() == EntityType::Person)
            });
            if let Some(mut walking) = read.component::<Walking>(person).cloned() {
                walking.stopped_by = by_person;
                if let Some(by) = stopped.by() {
                    walking.came_up_against(by);
                }
                walking.held = stopped.waits_until().is_some();
                world.insert(person, walking)?;
            }
            return Ok(Vec::new());
        }
        if *kind == MovementConfigured::EVENT_TYPE {
            let configured: MovementConfigured = codec::event_payload(event.payload())?;
            if settings::process(&world.read()).is_some() {
                return Err(refused(MovementConfigured::EVENT_TYPE));
            }
            world.start_process(
                ProcessStart::<SettingsProcess>::new(codec::encode(&configured.settings()))
                    .uninterruptible(),
            )?;
            return Ok(Vec::new());
        }
        if *kind == GaitDeclared::EVENT_TYPE {
            let declared: GaitDeclared = codec::event_payload(event.payload())?;
            world.insert(declared.person().entity_id(), declared.gait())?;
            return Ok(Vec::new());
        }
        if *kind != PassageOpened::EVENT_TYPE {
            return Ok(Vec::new());
        }
        let opened: PassageOpened = codec::event_payload(event.payload())?;
        let (a, a_at) = opened.a();
        let (b, b_at) = opened.b();
        {
            let read = world.read();
            if a == b || !is_place(&read, a) || !is_place(&read, b) {
                return Err(KernelError::FactRefusedByOwner {
                    system: Self::ID,
                    event_type: PassageOpened::EVENT_TYPE,
                    reason: Rejection::PreconditionFailed,
                });
            }
        }

        for (from, passage) in [
            (a, Passage::new(b, a_at, b_at)),
            (b, Passage::new(a, b_at, a_at)),
        ] {
            let mut passages = world
                .read()
                .component::<Passages>(from.entity_id())
                .cloned()
                .unwrap_or_default();
            passages.open(passage);
            world.insert(from.entity_id(), passages)?;
        }
        Ok(Vec::new())
    }

    /// A stride-clock tick falling due: the next walker in rank order strides (`clock.rs`,
    /// `ARC-391`). No other Process of this pack has an expected end.
    fn wake(
        &self,
        world: &mut WorldView<'_, Self>,
        process: &Process,
    ) -> Result<Vec<Emission>, KernelError> {
        if *process.process_type() != <StrideClock as mineworld_kernel::ProcessKind>::PROCESS_TYPE {
            return Err(KernelError::ProcessNotWokenBySystem {
                system: Self::ID,
                process: process.id(),
            });
        }
        clock::wake(world, process)
    }
}

/// The payload as this action type, or `malformed-payload`.
fn readable<A: Action + serde::de::DeserializeOwned>(
    intent: &ActionIntent,
) -> Result<A, Rejection> {
    codec::action_payload(intent.payload()).map_err(|error| Rejection::System {
        code: MALFORMED_PAYLOAD,
        detail: Some(error.to_string()),
    })
}

/// The actor as a person who has a presence: who, and where they are.
fn walker(world: &WorldRead<'_>, intent: &ActionIntent) -> Result<(PersonId, Location), Rejection> {
    let actor = world
        .entity(intent.actor())
        .ok_or(Rejection::PreconditionFailed)?;
    let person = PersonId::new(actor.id(), actor.entity_type())
        .map_err(|_| Rejection::NoSupportedInteraction)?;
    let here = walk::presence(world, person.entity_id()).ok_or(Rejection::PreconditionFailed)?;
    Ok((person, here))
}

/// Presence's facts for `person` arriving at `to`, through presence's constructor — whatever facts
/// presence says the arrival becomes.
pub(crate) fn arrived(
    world: &WorldRead<'_>,
    person: PersonId,
    to: Location,
) -> Result<Vec<Emission>, KernelError> {
    arrivals(world, person, to).map_err(|reason| KernelError::FactRefusedByOwner {
        system: PresenceSystem::ID,
        event_type: Arrived::EVENT_TYPE,
        reason,
    })
}

/// The walk's end when its next stride enters a place that does not admit the walker (`ARC-394`):
/// `walk-ended { turned-away }` at the place the walker stands in, and nobody moves. [`None`] for a
/// stride within the place, for an entry presence's [`admission`] admits, and for one presence's own
/// [`admit`] refuses (a place gone from the world), which stays the owner's refusal it always was.
///
/// Asked before the arrival is built, so a refused entry never surfaces as the owner refusing a fact,
/// and the walk ends rather than staying recorded for a host to step again.
pub(crate) fn turned_away(
    world: &WorldRead<'_>,
    person: PersonId,
    here: &Location,
    walking: &Walking,
    to: Location,
) -> Option<Emission> {
    if to.place() == here.place()
        || admit(world, person, to).is_err()
        || admission(world, person, to).is_ok()
    {
        return None;
    }
    Some(walk_ended(
        person,
        walking.destination(),
        Ended::TurnedAway,
        here.place(),
    ))
}

/// A request that `validate` admitted and the world no longer supports at resolution.
fn refused(event_type: mineworld_contracts::EventTypeId) -> KernelError {
    KernelError::FactRefusedByOwner {
        system: MovementSystem::ID,
        event_type,
        reason: Rejection::PreconditionFailed,
    }
}

/// Whether `person` is on a walk.
pub fn is_walking(world: &WorldRead<'_>, person: PersonId) -> bool {
    world.component::<Walking>(person.entity_id()).is_some()
}

/// What a walking person discloses: the destination, the next four waypoints at most, and the speed
/// the world walks them at, so that a client draws the walk at the world's pace (`ARC-391`).
#[derive(Serialize)]
struct Disclosed<'a> {
    destination: Destination,
    next: &'a [mineworld_contracts::LocalPosition],
    speed_mm_s: u32,
}

/// The most waypoints a walking person discloses.
const DISCLOSED_WAYPOINTS: usize = 4;

/// One doorway as a place discloses it: the stored [`Passage`] plus the destination's tags, the door
/// sign a person may read from the room it stands in (`DECISIONS.md` `ARC-82`).
///
/// Built from the stored passage at `discloses` time and never stored, so the persisted `Passages`
/// keeps its shape. The tags are the destination's tag set and nothing else: never who or what is
/// inside it.
#[derive(Serialize)]
struct DisclosedPassage {
    to: PlaceId,
    here: Option<LocalPosition>,
    there: Option<LocalPosition>,
    to_tags: Vec<Tag>,
}

/// A place's doorways as disclosed: the stored [`Passages`] with each destination's tags added.
#[derive(Serialize)]
struct DisclosedPassages {
    leads_to: Vec<DisclosedPassage>,
}

/// The disclosed form of `passages`, read against the world as it is now.
fn disclosed_passages(world: &WorldRead<'_>, passages: &Passages) -> DisclosedPassages {
    let leads_to = passages
        .iter()
        .map(|passage| DisclosedPassage {
            to: passage.to(),
            here: passage.here(),
            there: passage.there(),
            to_tags: walk::tags_of(world, passage.to()),
        })
        .collect();
    DisclosedPassages { leads_to }
}

impl PerceptionProvider for MovementSystem {
    /// Offers `move` and `walk-to` to any living person — each once, against nobody, without a request
    /// (step-11 SD-N7, `ARC-34`).
    ///
    /// With [`move_offer_requirement`] — nothing required of a target — because an offer's
    /// requirement is evaluated against its target and none has one. Whether one particular
    /// destination is reachable is answered when it is asked, by [`MovementSystem::validate`].
    fn offers(
        &self,
        world: &WorldRead<'_>,
        observer: EntityId,
        target: Option<EntityId>,
    ) -> Vec<Offer> {
        if target.is_some() {
            return Vec::new();
        }
        let is_living_person = world.entity(observer).is_some_and(|entity| {
            entity.entity_type() == EntityType::Person
                && entity.lifecycle() != LifecycleState::Destroyed
        });
        if !is_living_person {
            return Vec::new();
        }
        vec![
            Offer::new::<Move>(move_offer_requirement()),
            Offer::new::<WalkTo>(move_offer_requirement()),
        ]
    }

    /// Discloses a place's [`Passages`] — where its doorways are — to whoever perceives the place, and
    /// a walking person's walk — where to, and the next waypoints — to whoever perceives the person.
    ///
    /// Perception asks only about entities the observation already lists, and it lists only the
    /// observer's own place, so this tells a person the ways out of the room they stand in and of no
    /// other. It states *where* a doorway is, never whether one may pass: that stays
    /// [`MovementSystem::validate`]'s judgement, made when a `move` is asked (`ENGINEERING_RULES.md`
    /// §8). A controller that cannot see the door cannot walk out of the room, which is why this
    /// exists (step-08 §10.1 Q4). A walk is disclosed so that a client draws the server's own plan and
    /// a sender knows to keep stepping (step-11 SD-N8). A person who is not walking, and a place with
    /// no passages, disclose nothing — absence rather than an empty record. A person is also told,
    /// about themself only, their [`Ways`]: the way to each place they can reach and that place's tags
    /// (`ARC-281`), so whoever drives them can tell how early to set out and where there is a café; absent when no passage leads anywhere.
    fn discloses(
        &self,
        world: &WorldRead<'_>,
        observer: EntityId,
        subject: EntityId,
    ) -> Vec<ComponentRecord<Value>> {
        let Some(entity) = world.entity(subject) else {
            return Vec::new();
        };
        match entity.entity_type() {
            EntityType::Place => world
                .component::<Passages>(subject)
                .map(|passages| {
                    vec![ComponentRecord::new::<Passages>(
                        subject,
                        codec::to_value(&disclosed_passages(world, passages)),
                    )]
                })
                .unwrap_or_default(),
            EntityType::Person => {
                let mut records: Vec<ComponentRecord<Value>> = world
                    .component::<Walking>(subject)
                    .map(|walking| {
                        let waypoints = walking.waypoints();
                        let disclosed = Disclosed {
                            destination: walking.destination(),
                            next: &waypoints[..waypoints.len().min(DISCLOSED_WAYPOINTS)],
                            speed_mm_s: walking_speed(world, subject).mm_per_second(),
                        };
                        ComponentRecord::new::<Walking>(subject, codec::to_value(&disclosed))
                    })
                    .into_iter()
                    .collect();
                // A person learns how fast they walk (`ARC-391`), how fast they may go (`ARC-431`) and their own ways, not another's
                // (`ARC-281`).
                if subject == observer {
                    records.push(ComponentRecord::new::<Gait>(
                        subject,
                        codec::to_value(&DisclosedGait::of(world, subject)),
                    ));
                }
                if subject == observer
                    && let Some(barred) = DisclosedBarred::of(world, subject)
                {
                    records.push(ComponentRecord::new::<Barred>(
                        subject,
                        codec::to_value(&barred),
                    ));
                }
                if subject == observer
                    && let Some(here) = walk::presence(world, subject)
                {
                    let ways = walk::ways_from(world, &here);
                    if !ways.is_empty() {
                        records.push(ComponentRecord::new::<Ways>(
                            subject,
                            codec::to_value(&Ways(ways)),
                        ));
                    }
                }
                records
            }
            _ => Vec::new(),
        }
    }
}

/// Whether `to` is one move from `from`. Every distance is decided by the contract layer's one
/// evaluator with the destination or a doorway as the target — there is no distance arithmetic in
/// this function.
///
/// ```text
/// same place      a stride: `to` within MAX_STRIDE of `from`; `to` without a point while `from` has
///                 one: no-point
/// another place   through the passage from `from`'s place to `to`'s:
///                   none                    TooFarAway — not adjoining; that is travel
///                   doorway here known      `from` within MAX_STRIDE of it, else TooFarAway
///                   doorway there known     `to` within MAX_STRIDE of it, else TooFarAway;
///                                           without a point: no-point
/// ```
///
/// A step never drops a point it could have kept (`ARC-431`): from no point any other is one step away, so
/// two such steps would go any distance, and somebody without a point has no body to bump into.
///
/// Where a position is not modelled — on either side of a request or a doorway — the evaluator's
/// own degeneracy applies (`CORE_CONCEPTS.md` §6.3): the range becomes *same place*, so a semantic
/// world moves freely within a place and through its passages. Every stride of a walk is checked
/// here too, so a walk is never a way round the `move` rule.
pub(crate) fn reachable(
    world: &WorldRead<'_>,
    from: &Location,
    to: &Location,
) -> Result<(), Rejection> {
    let stride = stride_requirement();
    if from.place() == to.place() {
        if from.local().is_some() && to.local().is_none() {
            return Err(no_point());
        }
        return stride.evaluate(from, Some(to), true);
    }
    let passage = world
        .component::<Passages>(from.place().entity_id())
        .and_then(|passages| passages.to(to.place()))
        .ok_or(Rejection::TooFarAway)?;
    if let Some(here) = passage.here() {
        let doorway = Location::in_place(from.place()).with_local(here);
        stride.evaluate(from, Some(&doorway), true)?;
    }
    if let Some(there) = passage.there() {
        if to.local().is_none() {
            return Err(no_point());
        }
        let doorway = Location::in_place(to.place()).with_local(there);
        stride.evaluate(to, Some(&doorway), true)?;
    }
    Ok(())
}

/// Why a `move` is refused that names no point where it could: part of this pack's public vocabulary, never
/// renamed.
pub const NO_POINT: RejectionCode = RejectionCode::from_static("no-point");

fn no_point() -> Rejection {
    Rejection::System {
        code: NO_POINT,
        detail: Some("the move names a place and no point in it".to_owned()),
    }
}

/// Whether this world holds a living place by that identity.
fn is_place(world: &WorldRead<'_>, place: PlaceId) -> bool {
    world.entity(place.entity_id()).is_some_and(|record| {
        record.entity_type() == EntityType::Place && record.lifecycle() != LifecycleState::Destroyed
    })
}
