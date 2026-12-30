//! The installable system: what it declares, the facts it reduces and the checks it reduces them
//! under, and what it discloses.

use mineworld_contracts::{
    Action, ActionIntent, ComponentRecord, EntityId, EntityType, Event, EventEnvelope, EventTypeId,
    LocalPosition, Millimetres, PlaceId, Rejection, RejectionCode, SystemId,
};
use mineworld_kernel::{
    Declarations, Emission, KernelError, ProcessStart, System, SystemDeclaration, SystemIdentity,
    SystemVersion, WorldRead, WorldView,
};
use mineworld_presence::{
    Arrived, PerceptionProvider, Presence, PresenceSystem, StoppedShort, require_registered,
};
use mineworld_sdk::SystemPack;
use serde_json::Value;

use crate::action::{Kick, Shove, Throw};
use crate::codec;
use crate::component::{BodyShape, LooseObjects, PlaceShape};
use crate::event::{
    BodyFormed, GaveWay, How, Movement, ObjectMoved, ObjectPlaced, OccupancyChecked, PersonShoved,
    PlaceShaped, gave_way, object_moved, occupancy_checked,
};
use crate::geometry::Point;
use crate::pace::{self, LastWay};
use crate::push::Lay;
use crate::settings::{self, BodiesConfigured, SettingsProcess};
use crate::{anchoring, genesis, launch, objects, offer, shove};

/// Bodies: places with walls and furniture, loose objects lying in them, and people who neither pass
/// through them nor through each other.
///
/// A unit struct, like every System Pack: its state is the [`PlaceShape`]s, [`BodyShape`]s and
/// [`LooseObjects`] it owns, held in the world, and the resolver it registers keeps nothing between
/// calls (`ARC-39`).
#[derive(Default)]
pub struct BodiesSystem;

impl SystemIdentity for BodiesSystem {
    const ID: SystemId = SystemId::from_static("bodies");
}

/// What the build needs to know about this pack beyond [`System`] (`DECISIONS.md` `ARC-33`): the
/// `body:` section of a place or an item file, which its `AuthoredSection` impl (`src/section.rs`)
/// describes, and `configure/bodies.yaml` (`src/settings.rs`). No biographical fact (step-11 QO-17).
impl SystemPack for BodiesSystem {
    const PACKAGE: mineworld_sdk::Package = mineworld_sdk::package!();
    mineworld_sdk::owns_section!();
    mineworld_sdk::configures!();

    /// A thing pushed, kicked or thrown and a shove, worded for each observer (`ARC-396`, `src/wording.rs`).
    fn word_fact(
        &self,
        fact: &EventEnvelope,
        observer: EntityId,
        world: &WorldRead<'_>,
    ) -> Option<mineworld_contracts::Wording> {
        crate::wording::fact(fact, observer, world)
    }

    fn wording_samples() -> Vec<mineworld_sdk::wording::WordingSample> {
        crate::wording::samples()
    }
}

/// A fact this pack may not take, reached at reduction: reported as the owner's refusal (`ARC-26`).
pub(crate) fn refused(event_type: EventTypeId, reason: Rejection) -> KernelError {
    KernelError::FactRefusedByOwner {
        system: BodiesSystem::ID,
        event_type,
        reason,
    }
}

impl System for BodiesSystem {
    /// Version 2: loose objects, pushes, `kick`, `throw` and `shove` change results and vocabulary, so
    /// a save written by version 1 is refused by name (`ARC-25`; step-11 SD-O20). Version 3: a stride
    /// away from a person within the controller's offset is no longer stopped by them (step-11 SD-Z5,
    /// FU-12c-1), which changes results, so a version-2 save is refused too. Version 4: a walk
    /// starting inside the planner's margin first steps to the nearest free point (step-11 §21.15
    /// M-3), which changes the routes, and so the facts, of every world with bodies and walkers, so a
    /// version-3 save is refused too. Version 5: a doorway point where a person does not fit is
    /// refused at genesis (step-11 SD-D5, QD-6), and a person is 250 mm in radius (step-11 §19.13),
    /// which changes results, so a version-4 save is refused by name, not re-executed. Version 6:
    /// walks end off the threshold, idle people give way and `gave-way` is stated (`ARC-330`), which
    /// changes results and vocabulary, so a version-5 save is refused too. Version 7: walkers yield by
    /// rank — give-way and nudges move only people who rank lower, and a routed stride is always clear
    /// (`ARC-333`) — which changes results, so a version-6 save is refused too. Version 8: a nudge or a
    /// give-way moves a person only to a point a route can start from (`ARC-330`'s 2026-11-27 note,
    /// Q-S34d1-3), which changes results, so a version-7 save is refused too. Version 9: walkers route round
    /// seated people (S34-b A1, `ARC-147`'s 2026-11-27 note), which changes results, so a version-8 save is
    /// refused too. Version 10: a shove, too, moves its target only to a point a route can start from
    /// (`ARC-330`'s 2026-11-29 note), which changes results, so a version-9 save is refused too. Version
    /// 11: a person moved by somebody else lands only where the wayfinder can plan a route back to where
    /// they stood (`ARC-330`'s F-Ni-3 note), which changes results, so a version-10 save is refused too.
    /// Version 12: a person in the way with nowhere to step may take a point up to two idle neighbours
    /// step aside from (`ARC-330`'s F-Ni-4 note), which changes results, so a version-11 save is
    /// refused too. Version 13: a place may carry an occupancy limit, an entry into one that holds it is
    /// refused `place-full` (a resident always admitted home), and its capacity holds `min(reach, limit +
    /// residents)` (`ARC-394`), which changes vocabulary and results, so a version-12 save is refused
    /// too. Version 14: a route goes round a person as a round body, as close as the resolver
    /// allows (`ARC-75` amendment 3), which changes results, so a
    /// version-13 save is refused too. Version 15: whoever asks for room waits for it, and yields to the ways
    /// already gone in the same second (`ARC-427`), which changes vocabulary and results, so a
    /// version-14 save is refused too. A Rapier upgrade also
    /// changes results, so it bumps this version with it (`DEP-13`; `tests/rapier_pin.rs` holds the
    /// two together).
    const VERSION: SystemVersion = SystemVersion::new(15);

    /// Depends on presence (where people are, and the seam this pack resolves through); owns the
    /// shapes of places and objects and where the objects lie; provides `kick`, `throw` and `shove`;
    /// states and reduces its own facts; and, for `shove` only, states presence's `arrived` and
    /// `stopped-short` through `arrivals()` (`ARC-26`; step-11 SD-O7: with `shove` it is a mover). It
    /// hears presence's `arrived`, its own included (step-11 F-R7).
    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .depending_on([PresenceSystem::ID])
            .owning::<PlaceShape>()
            .owning::<BodyShape>()
            .owning::<LooseObjects>()
            .owning::<LastWay>()
            .providing::<Kick>()
            .providing::<Throw>()
            .providing::<Shove>()
            .emitting::<PlaceShaped>()
            .emitting::<BodyFormed>()
            .emitting::<ObjectPlaced>()
            .emitting::<ObjectMoved>()
            .emitting::<PersonShoved>()
            .emitting::<GaveWay>()
            .emitting::<Arrived>()
            .emitting::<StoppedShort>()
            .subscribing_to::<PlaceShaped>()
            .subscribing_to::<BodyFormed>()
            .subscribing_to::<ObjectPlaced>()
            .subscribing_to::<ObjectMoved>()
            .subscribing_to::<Arrived>()
            .subscribing_to::<StoppedShort>()
            .emitting_internal::<BodiesConfigured>()
            .subscribing_to::<BodiesConfigured>()
            .emitting_internal::<OccupancyChecked>()
            .subscribing_to::<OccupancyChecked>()
    }

    /// Refuses to join a world whose host never registered this pack's resolver — before anything
    /// else, as `ARC-39` item 7 requires — or its wayfinder (`ARC-75`, `ARC-39` note 5), and then
    /// declares its four tables.
    fn install(&self, tables: &mut Declarations<'_, Self>) -> Result<(), KernelError> {
        require_registered(&Self::ID);
        mineworld_movement::require_wayfinder(&Self::ID);
        tables.component::<PlaceShape>()?;
        tables.component::<BodyShape>()?;
        tables.component::<LooseObjects>()?;
        tables.component::<LastWay>()
    }

    /// Reduces this pack's facts — the only writes it makes — each after the owner's check:
    ///
    /// ```text
    /// place-shaped   → PlaceShape       the people authored into the place fit it (SD-B4)
    /// body-formed    → BodyShape        a living Item with no shape yet; states object-placed
    /// object-placed  → LooseObjects     SD-O5's checks, in order
    /// object-moved   → LooseObjects     the object lies at `from`; `to` keeps SD-O2's invariant
    /// place-shaped of a place with an occupancy limit also states occupancy-checked (ARC-394)
    /// occupancy-checked (gen 2)         the place's floor holds min(reach, limit + residents) and no more
    ///                                   non-residents were authored into it than its limit, every home
    ///                                   now known; nothing is written
    /// arrived        (presence's)       → object-moved { pushed } for every object the person's
    ///                                   disc now overlaps (SD-O8); → LastWay, their way of this second
    /// stopped-short  (presence's)       → LastWay, of a walker who waits: until when, for which stride
    /// bodies-configured                 → the settings Process, once
    /// ```
    ///
    /// A refusal writes nothing and fails with [`KernelError::FactRefusedByOwner`], naming the
    /// subjects and the numbers.
    fn react(
        &self,
        world: &mut WorldView<'_, Self>,
        event: &EventEnvelope,
    ) -> Result<Vec<Emission>, KernelError> {
        let kind = event.event_type();
        if *kind == PlaceShaped::EVENT_TYPE {
            let shaped: PlaceShaped = codec::event_payload(event.payload())?;
            let read = world.read();
            genesis::fits(&read, shaped.place(), shaped.shape())
                .and_then(|()| {
                    // SD-b-5: the fixed points stated before this shape (empty otherwise; the
                    // implementer's own reduction checks the ones stated after it).
                    let points = anchoring::fixed_points_of(&read, shaped.place());
                    anchoring::points_fit(&read, shaped.place(), &shaped.shape().room(), &points)
                })
                .map_err(|reason| refused(PlaceShaped::EVENT_TYPE, reason))?;
            world.insert(shaped.place().entity_id(), shaped.shape().clone())?;
            if shaped.shape().occupancy().is_some() {
                return Ok(vec![occupancy_checked(shaped.place())]);
            }
        } else if *kind == BodyFormed::EVENT_TYPE {
            let formed: BodyFormed = codec::event_payload(event.payload())?;
            let placed = genesis::formed(&world.read(), &formed)
                .map_err(|reason| refused(BodyFormed::EVENT_TYPE, reason))?;
            world.insert(formed.object().entity_id(), formed.shape())?;
            return Ok(vec![placed]);
        } else if *kind == ObjectPlaced::EVENT_TYPE {
            let placed: ObjectPlaced = codec::event_payload(event.payload())?;
            let row = genesis::placed(&world.read(), &placed)
                .map_err(|reason| refused(ObjectPlaced::EVENT_TYPE, reason))?;
            world.insert(placed.place().entity_id(), row)?;
        } else if *kind == ObjectMoved::EVENT_TYPE {
            let moved: ObjectMoved = codec::event_payload(event.payload())?;
            let row = objects::moved(&world.read(), &moved)
                .map_err(|reason| refused(ObjectMoved::EVENT_TYPE, reason))?;
            world.insert(moved.place().entity_id(), row)?;
        } else if *kind == OccupancyChecked::EVENT_TYPE {
            let checked: OccupancyChecked = codec::event_payload(event.payload())?;
            genesis::settled(&world.read(), checked.place())
                .map_err(|reason| refused(OccupancyChecked::EVENT_TYPE, reason))?;
        } else if *kind == Arrived::EVENT_TYPE {
            let arrived: Arrived = codec::event_payload(event.payload())?;
            pace::heard_arrived(world, &arrived)?;
            let read = world.read();
            let mut facts = gave_way_for(&read, &arrived, event);
            facts.extend(pushed_by(&read, &arrived)?);
            return Ok(facts);
        } else if *kind == StoppedShort::EVENT_TYPE {
            let stopped: StoppedShort = codec::event_payload(event.payload())?;
            pace::heard_stopped_short(world, &stopped)?;
        } else if *kind == BodiesConfigured::EVENT_TYPE {
            let configured: BodiesConfigured = codec::event_payload(event.payload())?;
            if settings::process(&world.read()).is_some() {
                return Err(refused(
                    BodiesConfigured::EVENT_TYPE,
                    Rejection::PreconditionFailed,
                ));
            }
            let settings = codec::encode(&configured.settings());
            world
                .start_process(ProcessStart::<SettingsProcess>::new(settings).uninterruptible())?;
        }
        Ok(Vec::new())
    }

    /// Whether this `kick`, `throw` or `shove` may happen (step-11 SD-O11, SD-O13, SD-O15;
    /// `launch.rs`, `shove.rs`).
    fn validate(&self, world: &WorldRead<'_>, intent: &ActionIntent) -> Result<(), Rejection> {
        let action = intent.action_type();
        if *action == Kick::ACTION_TYPE {
            launch::validate_kick(world, intent)
        } else if *action == Throw::ACTION_TYPE {
            launch::validate_throw(world, intent)
        } else if *action == Shove::ACTION_TYPE {
            shove::validate(world, intent)
        } else {
            Err(Rejection::NoSupportedInteraction)
        }
    }

    /// A `kick` or `throw`, resolved at the instant (QB-6): one `object-moved`. A `shove`:
    /// `person-shoved`, then presence's facts for the shoved person's arrival.
    fn resolve(
        &self,
        world: &mut WorldView<'_, Self>,
        intent: &ActionIntent,
    ) -> Result<Vec<Emission>, KernelError> {
        let action = intent.action_type();
        let read = world.read();
        if *action == Kick::ACTION_TYPE {
            launch::resolve_kick(&read, intent)
        } else if *action == Throw::ACTION_TYPE {
            launch::resolve_throw(&read, intent)
        } else if *action == Shove::ACTION_TYPE {
            shove::resolve(&read, intent)
        } else {
            Err(refused(
                ObjectMoved::EVENT_TYPE,
                Rejection::NoSupportedInteraction,
            ))
        }
    }
}

/// The reaction to a recorded `arrived` (step-11 SD-O8): the person pushes every loose object their
/// disc now overlaps, each stated as `object-moved { how: pushed }`, caused by the arrival and so by
/// the request (`AC-9`). Inert for an arrival without a position, a place without a shape or without
/// objects — which includes every genesis placement, since no object lies anywhere before genesis's
/// second generation.
///
/// The resolver predicted exactly these pushes from the same inputs (SD-O10), so for a resolved
/// arrival none jams. A jam here means an arrival escaped resolution — `ARC-39` item 7's guard, which
/// for objects can be built at the reaction — and the dispatch fails with `bodies-object-jammed`.
fn pushed_by(world: &WorldRead<'_>, arrived: &Arrived) -> Result<Vec<Emission>, KernelError> {
    let location = arrived.location();
    let Some(local) = location.local() else {
        return Ok(Vec::new());
    };
    let place = location.place();
    let Some(shape) = world.component::<PlaceShape>(place.entity_id()) else {
        return Ok(Vec::new());
    };
    let lying = objects::lying_in(world, place);
    if lying.is_empty() {
        return Ok(Vec::new());
    }
    let room = shape.room();
    let person = arrived.person();
    let at = Point::new(local.x().value(), local.y().value());
    let pushes = Lay::new(&room, &lying).pushes(at).map_err(|jam| {
        refused(
            ObjectMoved::EVENT_TYPE,
            Rejection::System {
                code: JAMMED,
                detail: Some(format!(
                    "{} cannot be pushed out of {}'s way at ({}, {}) in {}: the arrival was not \
                     resolved with objects solid (DECISIONS.md ARC-39 note 2)",
                    name(world, jam.object.entity_id()),
                    name(world, person.entity_id()),
                    at.x,
                    at.y,
                    name(world, place.entity_id()),
                )),
            },
        )
    })?;
    Ok(pushes
        .into_iter()
        .map(|push| {
            let from = lying[push.index].1;
            object_moved(Movement {
                object: push.object,
                place,
                from: LocalPosition::new(
                    Millimetres::new(from.centre.x),
                    Millimetres::new(from.centre.y),
                    Millimetres::new(from.z),
                ),
                to: LocalPosition::new(
                    Millimetres::new(push.to.x),
                    Millimetres::new(push.to.y),
                    Millimetres::new(from.z),
                ),
                how: How::Pushed,
                by: person,
                path: Vec::new(),
            })
        })
        .collect())
}

/// `ARC-330` R4: an `arrived` of a person moved aside by somebody else's arrival — presence names the
/// mover as a second participant — is stated as `gave-way { person, for }`.
fn gave_way_for(world: &WorldRead<'_>, arrived: &Arrived, event: &EventEnvelope) -> Vec<Emission> {
    let person = arrived.person();
    event
        .participants()
        .iter()
        .filter(|other| **other != person.entity_id())
        .find_map(|other| {
            let entity = world.entity(*other)?;
            mineworld_contracts::PersonId::new(*other, entity.entity_type()).ok()
        })
        .map(|walker| gave_way(person, walker, arrived.location().place()))
        .into_iter()
        .collect()
}

/// Why a push was refused at the reaction: it jams, so the arrival escaped resolution.
const JAMMED: RejectionCode = RejectionCode::from_static("bodies-object-jammed");

/// Every person whose presence puts them in `place` at a position, in `EntityId` order — the order a
/// scene inserts people in (step-11 DC-2). A person in the place with no position has no body here.
pub(crate) fn standing_in(world: &WorldRead<'_>, place: PlaceId) -> Vec<(EntityId, Point)> {
    world
        .components::<Presence>()
        .filter_map(|(person, presence)| {
            let location = presence.location();
            let local = location.local()?;
            (location.place() == place)
                .then(|| (person, Point::new(local.x().value(), local.y().value())))
        })
        .collect()
}

/// An entity as a message names it: its authoring key, which a world author recognizes.
pub(crate) fn name(world: &WorldRead<'_>, entity: EntityId) -> String {
    world.entity(entity).map_or_else(
        || format!("{entity:?}"),
        |record| record.key().as_str().to_owned(),
    )
}

impl PerceptionProvider for BodiesSystem {
    /// This pack's complete affordances (step-11 SD-O12; `offer.rs`).
    fn offers(
        &self,
        world: &WorldRead<'_>,
        observer: EntityId,
        target: Option<EntityId>,
    ) -> Vec<mineworld_presence::Offer> {
        offer::offers(world, observer, target)
    }

    /// Discloses a place's [`PlaceShape`] — its floor and solids — and a listing of the loose objects
    /// lying in it — each one's shape and position — to whoever perceives the place.
    ///
    /// Perception asks only about entities the observation already lists, and it lists only the
    /// observer's own place, so a person learns the walls and the objects of the room they stand in
    /// and of no other. It states where things are, never whether one may pass: that is decided on
    /// the server, when an arrival is resolved (`ENGINEERING_RULES.md` §8). A client builds its
    /// colliders from these numbers, so what it predicts is what the server resolves against
    /// (step-11 R-B4). A person, and a place without a shape, disclose nothing.
    fn discloses(
        &self,
        world: &WorldRead<'_>,
        _observer: EntityId,
        subject: EntityId,
    ) -> Vec<ComponentRecord<Value>> {
        let is_place = world
            .entity(subject)
            .is_some_and(|entity| entity.entity_type() == EntityType::Place);
        if !is_place {
            return Vec::new();
        }
        let mut records: Vec<ComponentRecord<Value>> = world
            .component::<PlaceShape>(subject)
            .map(|shape| ComponentRecord::new::<PlaceShape>(subject, codec::to_value(shape)))
            .into_iter()
            .collect();
        if let Some(listing) = objects::listing(world, subject) {
            records.push(ComponentRecord::new::<LooseObjects>(
                subject,
                codec::to_value(&listing),
            ));
        }
        records
    }
}
