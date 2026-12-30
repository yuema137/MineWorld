//! What a sleep closes for the sleeper (`DECISIONS.md` `ARC-408`): their senses, unless the world's list lets them
//! perceive while asleep.
//!
//! `alarm-set` says whether this sleep closes them and [`Asleep`] keeps it, so a reader of facts alone and a reader of a
//! running world agree. A change of the parameter reaches the next sleep, not the running one.
//!
//! **Limit:** disabling this pack while somebody sleeps states no fact. A reader of facts then keeps their senses closed
//! until the pack is enabled again and they wake.

use mineworld_contracts::{EntityId, Event, EventEnvelope, RejectionCode, SystemId};
use mineworld_kernel::{SystemIdentity, WorldRead};
use mineworld_presence::{Closed, ClosedChange, ClosesPeople};

use crate::codec;
use crate::component::Asleep;
use crate::event::{AlarmSet, Woke};
use crate::system::SleepSystem;

/// Why a sleeper's senses are closed.
pub const ASLEEP: RejectionCode = RejectionCode::from_static("asleep");

impl ClosesPeople for SleepSystem {
    fn closed_by(&self) -> SystemId {
        Self::ID
    }

    fn closed_in(&self, world: &WorldRead<'_>) -> Vec<(EntityId, Closed, RejectionCode)> {
        world
            .components::<Asleep>()
            .filter(|(_, asleep)| asleep.senses_closed())
            .map(|(sleeper, _)| (sleeper, Closed::Senses, ASLEEP))
            .collect()
    }

    fn change(&self, fact: &EventEnvelope) -> Vec<ClosedChange> {
        if *fact.event_type() == AlarmSet::EVENT_TYPE {
            codec::event_payload::<AlarmSet>(fact.payload())
                .ok()
                .filter(AlarmSet::senses_closed)
                .map(|set| ClosedChange::closes(set.person().entity_id(), Closed::Senses, ASLEEP))
                .into_iter()
                .collect()
        } else if *fact.event_type() == Woke::EVENT_TYPE {
            codec::event_payload::<Woke>(fact.payload())
                .ok()
                .map(|woke| ClosedChange::opens(woke.person().entity_id(), Closed::Senses))
                .into_iter()
                .collect()
        } else {
            Vec::new()
        }
    }
}
