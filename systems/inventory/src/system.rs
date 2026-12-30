//! The installable system: what it declares, the two facts it reduces, and what it discloses.

use mineworld_contracts::SystemId;
use mineworld_contracts::{
    ComponentRecord, EntityId, EntityType, Event, EventEnvelope, EventTypeId, Rejection,
};
use mineworld_item::ItemSystem;
use mineworld_kernel::{
    Declarations, Emission, KernelError, System, SystemDeclaration, SystemIdentity, SystemVersion,
    WorldRead, WorldView,
};
use mineworld_presence::{OwnLine, PerceptionProvider};
use mineworld_sdk::SystemPack;
use serde::Serialize;
use serde_json::Value;

use crate::admit::{admit_consumption, admit_production, admit_stock, admit_transfer, capacity};
use crate::codec;
use crate::component::Holdings;
use crate::event::{ItemsConsumed, ItemsProduced, ItemsTransferred, PortionUsed, Stocked};
use crate::opened::{OpenedUnits, after_portion};
use crate::with_me::with_me;

/// What people and organizations hold.
#[derive(Default)]
pub struct InventorySystem;

impl SystemIdentity for InventorySystem {
    const ID: SystemId = SystemId::from_static("inventory");
}

/// What the build needs to know about this pack beyond [`System`] (`DECISIONS.md` `ARC-33`): nothing
/// biographical — owning a coffee is not an event in a life, and eighteen thousand gives would bury a
/// biography (step-10 QS-29) — and the `holdings:` section, which its `AuthoredSection` impl
/// (`src/section.rs`) describes.
impl SystemPack for InventorySystem {
    const PACKAGE: mineworld_sdk::Package = mineworld_sdk::package!();
    mineworld_sdk::owns_section!();

    /// A thing that passed from one holder to another, worded for each observer (`ARC-396`, `src/wording.rs`). What was
    /// made, used up or opened is still FR-2's.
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

/// A fact another system stated, which holdings may not take. Not a [`Rejection`] result: every
/// stater was required to ask [`admit_transfer`] first, so reaching this is a defect in the stater
/// (`ARC-26`).
fn refused(event_type: EventTypeId, reason: Rejection) -> KernelError {
    KernelError::FactRefusedByOwner {
        system: InventorySystem::ID,
        event_type,
        reason,
    }
}

impl System for InventorySystem {
    /// 2 since units are used by the portion (`ARC-375`): a new owned component and fact, so a
    /// version-1 save is refused (`PersistedSystemOutdated`).
    const VERSION: SystemVersion = SystemVersion::new(2);

    /// Depends on `item`, whose declared kinds are the only things anybody may hold. Provides no
    /// action: a give, a purchase, a shift's production and a meal are other packs' decisions, stated
    /// in this pack's vocabulary.
    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .depending_on([ItemSystem::ID])
            .owning::<Holdings>()
            .owning::<OpenedUnits>()
            .emitting::<Stocked>()
            .emitting::<ItemsTransferred>()
            .emitting::<ItemsProduced>()
            .emitting::<ItemsConsumed>()
            .emitting::<PortionUsed>()
            .subscribing_to::<Stocked>()
            .subscribing_to::<ItemsTransferred>()
            .subscribing_to::<ItemsProduced>()
            .subscribing_to::<ItemsConsumed>()
            .subscribing_to::<PortionUsed>()
    }

    fn install(&self, tables: &mut Declarations<'_, Self>) -> Result<(), KernelError> {
        tables.component::<Holdings>()?;
        tables.component::<OpenedUnits>()
    }

    /// Reduces `stocked`, `items-transferred`, `items-produced` and `items-consumed` into
    /// [`Holdings`], and `portion-used` into [`OpenedUnits`] and, with a unit's last portion, its
    /// [`Holdings`] in the same reduction — the only writes of either anywhere.
    ///
    /// **The owner still decides** (`ARC-26`). Before writing, the fact is put to the same rule its
    /// constructor asked: [`admit_transfer`] for a transfer, [`admit_production`] and
    /// [`admit_consumption`] for the other two, the stock rule for `stocked`, and
    /// [`admit_portion`](crate::admit_portion) with the fact's `left` for `portion-used`. A refusal writes
    /// nothing and fails with [`KernelError::FactRefusedByOwner`].
    fn react(
        &self,
        world: &mut WorldView<'_, Self>,
        event: &EventEnvelope,
    ) -> Result<Vec<Emission>, KernelError> {
        if *event.event_type() == Stocked::EVENT_TYPE {
            let stocked: Stocked = codec::event_payload(event.payload())?;
            let read = world.read();
            admit_stock(&read, stocked.holder(), stocked.item(), stocked.count())
                .map_err(|reason| refused(Stocked::EVENT_TYPE, reason))?;
            let next = held_by(&read, stocked.holder())
                .adding(stocked.item(), stocked.count())
                .ok_or_else(|| refused(Stocked::EVENT_TYPE, Rejection::PreconditionFailed))?;
            world.insert(stocked.holder(), next)?;
        } else if *event.event_type() == ItemsTransferred::EVENT_TYPE {
            let moved: ItemsTransferred = codec::event_payload(event.payload())?;
            let read = world.read();
            admit_transfer(&read, moved.from(), moved.to(), moved.item(), moved.count())
                .map_err(|reason| refused(ItemsTransferred::EVENT_TYPE, reason))?;
            let unchanged = || refused(ItemsTransferred::EVENT_TYPE, Rejection::PreconditionFailed);
            let from = held_by(&read, moved.from())
                .removing(moved.item(), moved.count())
                .ok_or_else(unchanged)?;
            let to = held_by(&read, moved.to())
                .adding(moved.item(), moved.count())
                .ok_or_else(unchanged)?;
            world.insert(moved.from(), from)?;
            world.insert(moved.to(), to)?;
        } else if *event.event_type() == ItemsProduced::EVENT_TYPE {
            let made: ItemsProduced = codec::event_payload(event.payload())?;
            let read = world.read();
            admit_production(&read, made.holder(), made.item(), made.count())
                .map_err(|reason| refused(ItemsProduced::EVENT_TYPE, reason))?;
            let next = held_by(&read, made.holder())
                .adding(made.item(), made.count())
                .ok_or_else(|| refused(ItemsProduced::EVENT_TYPE, Rejection::PreconditionFailed))?;
            world.insert(made.holder(), next)?;
        } else if *event.event_type() == ItemsConsumed::EVENT_TYPE {
            let used: ItemsConsumed = codec::event_payload(event.payload())?;
            let read = world.read();
            admit_consumption(&read, used.holder(), used.item(), used.count())
                .map_err(|reason| refused(ItemsConsumed::EVENT_TYPE, reason))?;
            let next = held_by(&read, used.holder())
                .removing(used.item(), used.count())
                .ok_or_else(|| refused(ItemsConsumed::EVENT_TYPE, Rejection::PreconditionFailed))?;
            world.insert(used.holder(), next)?;
        } else if *event.event_type() == PortionUsed::EVENT_TYPE {
            let used: PortionUsed = codec::event_payload(event.payload())?;
            let (holdings, opened) = after_portion(&world.read(), &used)
                .map_err(|reason| refused(PortionUsed::EVENT_TYPE, reason))?;
            world.insert(used.holder(), holdings)?;
            if opened.is_empty() {
                world.remove::<OpenedUnits>(used.holder())?;
            } else {
                world.insert(used.holder(), opened)?;
            }
        }
        Ok(Vec::new())
    }
}

fn held_by(world: &WorldRead<'_>, holder: EntityId) -> Holdings {
    world
        .component::<Holdings>(holder)
        .cloned()
        .unwrap_or_default()
}

impl PerceptionProvider for InventorySystem {
    /// A Person's or Organization's [`Holdings`] to the holder alone: what somebody carries is theirs
    /// to know (`INV-13`); a stranger learns of a give only as its participant. A Place's to whoever
    /// perceives it: things lying in a room are seen (S35 N-h R4). Each record carries `capacity`, the
    /// most the holder can carry in all, absent when unbounded (R2), so no controller hard-codes it.
    fn discloses(
        &self,
        world: &WorldRead<'_>,
        observer: EntityId,
        subject: EntityId,
    ) -> Vec<ComponentRecord<Value>> {
        let is_place = world
            .entity(subject)
            .is_some_and(|record| record.entity_type() == EntityType::Place);
        if observer != subject && !is_place {
            return Vec::new();
        }
        let held = world.component::<Holdings>(subject).map(|held| {
            ComponentRecord::new::<Holdings>(
                subject,
                codec::to_value(&DisclosedHoldings {
                    holdings: held,
                    capacity: capacity(world, subject),
                }),
            )
        });
        // A holder's opened units to the holder alone, beside its holdings (`ARC-375`); a Place never
        // holds one.
        let opened = world
            .component::<OpenedUnits>(subject)
            .filter(|_| observer == subject)
            .map(|opened| ComponentRecord::new::<OpenedUnits>(subject, codec::to_value(opened)));
        held.into_iter().chain(opened).collect()
    }

    /// What a person has with them (`src/with_me.rs`).
    fn own_state(&self, world: &WorldRead<'_>, person: EntityId) -> Vec<OwnLine> {
        with_me(world, person).into_iter().collect()
    }
}

/// The disclosed `holdings` record: the stored [`Holdings`] unchanged, plus `capacity` when bounded.
/// A decoder of [`Holdings`] reads it unchanged.
#[derive(Serialize)]
struct DisclosedHoldings<'a> {
    #[serde(flatten)]
    holdings: &'a Holdings,
    #[serde(skip_serializing_if = "Option::is_none")]
    capacity: Option<u32>,
}
