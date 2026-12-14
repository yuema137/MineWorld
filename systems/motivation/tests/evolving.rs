//! T-8 (`pr-mt1-traits-social.md` D-MT1-4): an evolving trait changed by the existing proposal path
//! (`attribute-change-proposed` → attributes' `trait-changed`) changes the half-life from the next fold, not
//! retroactively.
//!
//! A fixture proposer (`mt1-proposer`, listed in the catalogue's `uses.proposes`) proposes, at 10:00, that
//! Ed's `traits-mbti.ei` become −0.800: from then on he is lonely as slowly as Ivy, from where he stood.

mod support;

use mineworld_attributes_model::{AttributeChangeProposed, QualifiedId, TraitsStated};
use mineworld_contracts::{
    EventEnvelope, EventId, PersonId, ProcessTypeId, SystemId, Visibility, WorldTime,
};
use mineworld_kernel::{
    Declarations, Emission, KernelError, Process, ProcessKind, ProcessStart, System,
    SystemDeclaration, SystemIdentity, SystemVersion, WorldView,
};
use serde::{Deserialize, Serialize};
use support::{Cafe, HOUR, Scratch, Setup, score, t};

/// When the proposal is made: 10:00.
const AT: WorldTime = t(3 * HOUR);

#[derive(Debug, Clone, Default, PartialEq)]
struct Proposer;

impl SystemIdentity for Proposer {
    const ID: SystemId = SystemId::from_static("mt1-proposer");
}

struct Timer;

impl ProcessKind for Timer {
    const PROCESS_TYPE: ProcessTypeId = ProcessTypeId::from_static("mt1-proposer-timer");
    type Owner = Proposer;
}

#[derive(Serialize, Deserialize)]
struct Pending {
    person: PersonId,
    because: EventId,
}

impl System for Proposer {
    const VERSION: SystemVersion = SystemVersion::new(1);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .depending_on([SystemId::from_static("attributes")])
            .subscribing_to::<TraitsStated>()
            .emitting::<AttributeChangeProposed>()
    }

    fn install(&self, _: &mut Declarations<'_, Self>) -> Result<(), KernelError> {
        Ok(())
    }

    /// Ed's traits stated at genesis: a timer to 10:00.
    fn react(
        &self,
        world: &mut WorldView<'_, Self>,
        event: &EventEnvelope,
    ) -> Result<Vec<Emission>, KernelError> {
        let stated: TraitsStated =
            serde_json::from_slice(event.payload().payload()).expect("traits-stated");
        let ed = world
            .read()
            .resolve_key(&mineworld_contracts::EntityKey::new("ed").expect("a key"))?;
        if stated.person.entity_id() == ed {
            let pending = Pending {
                person: stated.person,
                because: event.id(),
            };
            world.start_process(
                ProcessStart::<Timer>::new(serde_json::to_vec(&pending).expect("encodes"))
                    .ending_at(AT),
            )?;
        }
        Ok(Vec::new())
    }

    fn wake(
        &self,
        world: &mut WorldView<'_, Self>,
        process: &Process,
    ) -> Result<Vec<Emission>, KernelError> {
        let pending: Pending =
            serde_json::from_slice(process.state_for::<Timer>()?).expect("pending");
        world.end_process::<Timer>(process.id())?;
        let proposed = AttributeChangeProposed {
            person: pending.person,
            attribute: QualifiedId::new("traits-mbti.ei").expect("an id"),
            to: score(-800),
            because: pending.because,
        };
        Ok(vec![Emission::new::<AttributeChangeProposed>(
            serde_json::to_vec(&proposed).expect("encodes"),
            Visibility::SystemInternal,
        )])
    }
}

#[test]
fn a_changed_trait_takes_effect_from_the_next_fold() {
    let scratch = Scratch::new("motivation-t8");
    let mut cafe = Cafe::begin_with(&scratch, Setup::pair(), |world| {
        world.install(Proposer).expect("the proposer installs");
    });
    cafe.advance(AT);
    assert!(
        cafe.log
            .iter()
            .any(|event| event.event_type().as_str() == "trait-changed"),
        "the proposal was accepted"
    );
    let at_change = cafe.intensity("ed", "company");
    // 3 h alone at Ed's old half-life (13 026 s): 1 000 (1 − 2^(−10 800/13 026)) = 437.12 — not
    // retroactive (bc -l).
    assert!(at_change.abs_diff(437) <= 1, "{at_change}");
    cafe.advance(t(4 * HOUR));
    let later = cafe.intensity("ed", "company");
    // One more hour at Ivy's half-life (39 488 s) from 437.12: 1 000 − 562.88 · 2^(−3 600/39 488) = 471.97.
    assert!(later.abs_diff(472) <= 1, "{later}");
}
