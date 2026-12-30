//! What a sleep closes for the sleeper: their taking part in what goes on where they are, always (`DECISIONS.md`
//! `ARC-413`), and their senses, unless the world's list lets them perceive while asleep (`ARC-408`).
//!
//! `alarm-set` says whether this sleep closes them and [`Asleep`] keeps it, so a reader of facts alone and a reader of a
//! running world agree. A change of the parameter reaches the next sleep, not the running one.
//!
//! **Limit:** disabling this pack while somebody sleeps states no fact. A reader of facts then keeps their senses closed
//! until the pack is enabled again and they wake.

use mineworld_contracts::{EntityId, Event, EventEnvelope, EventTypeId, RejectionCode, SystemId};
use mineworld_kernel::{SystemIdentity, WorldRead};
use mineworld_presence::{Closed, ClosedChange, ClosesPeople};

use crate::codec;
use crate::component::Asleep;
use crate::event::{AlarmSet, Woke};
use crate::system::SleepSystem;

/// Why a sleeper's senses are closed, and why they take no part.
pub const ASLEEP: RejectionCode = RejectionCode::from_static("asleep");

impl ClosesPeople for SleepSystem {
    fn closed_by(&self) -> SystemId {
        Self::ID
    }

    fn closed_in(&self, world: &WorldRead<'_>) -> Vec<(EntityId, Closed, RejectionCode)> {
        world
            .components::<Asleep>()
            .flat_map(|(sleeper, asleep)| {
                closed(asleep.senses_closed()).map(move |what| (sleeper, what, ASLEEP))
            })
            .collect()
    }

    fn change(&self, fact: &EventEnvelope) -> Vec<ClosedChange> {
        if *fact.event_type() == AlarmSet::EVENT_TYPE {
            codec::event_payload::<AlarmSet>(fact.payload())
                .into_iter()
                .flat_map(|set| {
                    let sleeper = set.person().entity_id();
                    closed(set.senses_closed())
                        .map(move |what| ClosedChange::closes(sleeper, what, ASLEEP))
                })
                .collect()
        } else if *fact.event_type() == Woke::EVENT_TYPE {
            codec::event_payload::<Woke>(fact.payload())
                .into_iter()
                .flat_map(|woke| {
                    let sleeper = woke.person().entity_id();
                    closed(true).map(move |what| ClosedChange::opens(sleeper, what))
                })
                .collect()
        } else {
            Vec::new()
        }
    }

    fn kinds(&self) -> Vec<EventTypeId> {
        vec![AlarmSet::EVENT_TYPE, Woke::EVENT_TYPE]
    }

    fn words(&self, reason: &RejectionCode) -> Option<&'static str> {
        (*reason == ASLEEP).then_some("I was asleep")
    }
}

/// What a sleep closes, given whether it closes the senses.
fn closed(senses: bool) -> impl Iterator<Item = Closed> {
    core::iter::once(Closed::TakingPart).chain(senses.then_some(Closed::Senses))
}
