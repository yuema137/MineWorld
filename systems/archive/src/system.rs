//! The installable system: what it hears, what it keeps, and the one act it provides. It dispatches only.

use mineworld_contracts::{
    ActionIntent, Affordance, ComponentRecord, EntityId, Event, EventEnvelope, EventTypeId,
    Rejection, RejectionCode, SystemId, Wording,
};
use mineworld_kernel::{
    Declarations, Emission, KernelError, Process, ProcessStart, System, SystemDeclaration,
    SystemIdentity, SystemVersion, WorldRead, WorldView,
};
use mineworld_presence::{Offer, PerceptionProvider, PersonEnteredPlace, PresenceSystem};
use mineworld_sdk::SystemPack;
use mineworld_sdk::wording::{RefusedRequest, WordingSample};
use mineworld_sleep::FellAsleep;
use serde_json::Value;

use crate::codec;
use crate::disclosure::{CollectionsHere, disclosed, offered};
use crate::event::{
    ArchiveConfigured, EntryFiled, EntryRead, LookUpBegan, LookUpEnded, LookedUp, WhyEnded,
};
use crate::hearing::{filed_kinds, filings};
use crate::lookup::{self, LookUp, LookingUp};
use crate::shelf::{Applied, ArchiveProcess, Register, apply};
use crate::wording;

/// The world enables `archive` and has no `configure/archive.yaml`.
pub const ARCHIVE_UNCONFIGURED: RejectionCode = RejectionCode::from_static("archive-unconfigured");

/// Records kept at Places.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ArchiveSystem;

impl SystemIdentity for ArchiveSystem {
    const ID: SystemId = SystemId::from_static("archive");
}

/// What the build needs to know about this pack beyond [`System`] (`ARC-33`): it takes
/// `configure/archive.yaml` (`ARC-61`), and none of its facts is biographical.
impl SystemPack for ArchiveSystem {
    const PACKAGE: mineworld_sdk::Package = mineworld_sdk::package!();
    mineworld_sdk::configures!();

    fn word_fact(
        &self,
        fact: &EventEnvelope,
        _: EntityId,
        world: &WorldRead<'_>,
    ) -> Option<Wording> {
        wording::fact(fact, world)
    }

    fn word_offer(
        &self,
        offer: &Affordance<Value>,
        _: EntityId,
        world: &WorldRead<'_>,
    ) -> Option<Wording> {
        wording::offer(offer, world)
    }

    fn word_refusal(
        &self,
        rejection: &Rejection,
        request: RefusedRequest<'_>,
        _: EntityId,
        world: &WorldRead<'_>,
    ) -> Option<Wording> {
        wording::refusal(rejection, &request, world)
    }

    fn wording_samples() -> Vec<WordingSample> {
        wording::samples()
    }
}

/// This pack refuses a fact, and with it the request or the genesis it came from.
pub(crate) fn refused(event_type: EventTypeId, reason: Rejection) -> KernelError {
    KernelError::FactRefusedByOwner {
        system: ArchiveSystem::ID,
        event_type,
        reason,
    }
}

impl System for ArchiveSystem {
    const VERSION: SystemVersion = SystemVersion::new(1);

    /// Depends on presence, which says who is where. Hears sleep's `fell-asleep` through its published type,
    /// with no dependency on sleep (`ARC-28`), and what the build's filers read (`ARC-62`):
    /// a filer or a kind added later changes this declaration, so an older save of a world with this
    /// pack is refused by name.
    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .depending_on([PresenceSystem::ID])
            .owning::<LookingUp>()
            .owning::<CollectionsHere>()
            .providing::<LookUp>()
            .emitting::<LookUpBegan>()
            .emitting::<LookedUp>()
            .emitting::<EntryRead>()
            .emitting::<LookUpEnded>()
            .emitting_internal::<ArchiveConfigured>()
            .emitting_internal::<EntryFiled>()
            .subscribing_to::<ArchiveConfigured>()
            .subscribing_to::<EntryFiled>()
            .subscribing_to::<LookUpBegan>()
            .subscribing_to::<PersonEnteredPlace>()
            .subscribing_to::<FellAsleep>()
            .subscribing_to_kinds(filed_kinds())
    }

    fn install(&self, tables: &mut Declarations<'_, Self>) -> Result<(), KernelError> {
        mineworld_archive_filing::require_filers(&Self::ID);
        tables.component::<LookingUp>()?;
        tables.component::<CollectionsHere>()
    }

    /// `look-up`: the payload decodes (`PreconditionFailed` otherwise), there is no target
    /// (`NoSupportedInteraction`), then [`lookup::judged`].
    fn validate(&self, world: &WorldRead<'_>, intent: &ActionIntent) -> Result<(), Rejection> {
        let act: LookUp =
            codec::action_payload(intent.payload()).map_err(|_| Rejection::PreconditionFailed)?;
        if intent.target().is_some() {
            return Err(Rejection::NoSupportedInteraction);
        }
        lookup::judged(world, intent.actor(), &act).map(|_| ())
    }

    /// `look-up-began`, judged again on the state `validate` saw. Writes nothing: the reduction does.
    fn resolve(
        &self,
        world: &mut WorldView<'_, Self>,
        intent: &ActionIntent,
    ) -> Result<Vec<Emission>, KernelError> {
        let act: LookUp = codec::action_payload(intent.payload())?;
        let began = lookup::begun(&world.read(), intent.actor(), &act);
        began
            .map(|fact| vec![fact])
            .ok_or_else(|| KernelError::ActionNotResolvedBySystem {
                system: Self::ID,
                action_type: intent.action_type().clone(),
            })
    }

    /// - `archive-configured` starts the register, once;
    /// - `entry-filed` puts one filing on its shelves. It is reduced after every genesis fact, so names
    ///   are known and the order of `configure:` does not matter;
    /// - `look-up-began` takes what will be read and starts the look-up's Process; entering another Place, or
    ///   falling asleep, ends it with nothing read;
    /// - any fact, those too, may be one some pack files: one `entry-filed` for each filing that changes the
    ///   records.
    fn react(
        &self,
        world: &mut WorldView<'_, Self>,
        event: &EventEnvelope,
    ) -> Result<Vec<Emission>, KernelError> {
        let kind = event.event_type();
        if *kind == ArchiveConfigured::EVENT_TYPE {
            configure(world, event)?;
            return Ok(Vec::new());
        }
        if *kind == EntryFiled::EVENT_TYPE {
            let filed: EntryFiled = codec::event_payload(event.payload())?;
            return match apply(world, filed.filing())? {
                Applied::Placed => Ok(Vec::new()),
                Applied::Unconfigured => Err(unconfigured(kind.clone())),
            };
        }
        if *kind == LookUpBegan::EVENT_TYPE {
            lookup::start(world, codec::event_payload(event.payload())?)?;
            return Ok(Vec::new());
        }
        let mut facts = Vec::new();
        if *kind == PersonEnteredPlace::EVENT_TYPE {
            let entered: PersonEnteredPlace = codec::event_payload(event.payload())?;
            facts = lookup::broken_off(world, entered.person().entity_id(), WhyEnded::Left)?;
        } else if *kind == FellAsleep::EVENT_TYPE {
            let fell: FellAsleep = codec::event_payload(event.payload())?;
            facts = lookup::broken_off(world, fell.person().entity_id(), WhyEnded::FellAsleep)?;
        }
        facts.extend(filed(&world.read(), event)?);
        Ok(facts)
    }

    /// The end of a look-up: `looked-up`, then what was read. A reader who is no longer a living Person
    /// reads nothing.
    fn wake(
        &self,
        world: &mut WorldView<'_, Self>,
        process: &Process,
    ) -> Result<Vec<Emission>, KernelError> {
        lookup::finish(world, process)
    }
}

/// One `entry-filed` for each filing of `event` that changes the records.
fn filed(read: &WorldRead<'_>, event: &EventEnvelope) -> Result<Vec<Emission>, KernelError> {
    let filings = filings(read, event)?;
    if filings.is_empty() {
        // Nearly every fact heard here: the register is not decoded for it.
        return Ok(Vec::new());
    }
    let register = Register::read(read).map(|(_, register)| register);
    // While genesis runs the register may still be missing: `entry-filed` itself judges then.
    let changes = |filing: &_| {
        register
            .as_ref()
            .is_none_or(|register| register.changed_by(read, filing))
    };
    Ok(filings
        .into_iter()
        .filter(changes)
        .map(|filing| EntryFiled::new(filing).emission())
        .collect())
}

fn configure(
    world: &mut WorldView<'_, ArchiveSystem>,
    event: &EventEnvelope,
) -> Result<(), KernelError> {
    if Register::read(&world.read()).is_some() {
        return Err(refused(
            event.event_type().clone(),
            Rejection::PreconditionFailed,
        ));
    }
    let configured: ArchiveConfigured = codec::event_payload(event.payload())?;
    let register = Register::of(configured.collections().to_vec());
    let start = ProcessStart::<ArchiveProcess>::new(codec::encode(&register)).uninterruptible();
    world.start_process(start)?;
    Ok(())
}

fn unconfigured(event_type: EventTypeId) -> KernelError {
    let detail = "the world enables 'archive' and has no configure/archive.yaml";
    refused(
        event_type,
        Rejection::System {
            code: ARCHIVE_UNCONFIGURED,
            detail: Some(detail.to_owned()),
        },
    )
}

impl PerceptionProvider for ArchiveSystem {
    /// Where a collection is kept, one complete `look-up` for each of its headings; nothing elsewhere.
    fn offers(
        &self,
        world: &WorldRead<'_>,
        observer: EntityId,
        target: Option<EntityId>,
    ) -> Vec<Offer> {
        offered(world, observer, target)
    }

    /// `looking-up` of a Person: the collection alone. `collections-here` of the Place the observer is in.
    fn discloses(
        &self,
        world: &WorldRead<'_>,
        observer: EntityId,
        subject: EntityId,
    ) -> Vec<ComponentRecord<Value>> {
        disclosed(world, observer, subject)
    }
}
