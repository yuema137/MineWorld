//! How this pack answers Provisions for its `while:` entries (`docs/DECISIONS.md` `ARC-380`, `ARC-384`;
//! `pr-mt1-traits-social.md` D-MT1-3, T-9).
//!
//! **Bounded deviation from `conversation`'s and `employment`'s `provisions.rs`** (recorded in the design,
//! §7): those packs answer a provision with their own `<pack>-provision-applied` / `-lifted` facts; this
//! pack states no fact while running (I-MT1-2), so it folds governance's facts straight into its own
//! process state.
//!
//! ```text
//! governance-configured   the declared ids and those in force at genesis kept in one
//!                         `motivation-provisions` Process; every `while:` id of the section checked
//! provision-enacted       for a provision the section names: every Person's balance folded to the
//! provision-repealed      instant under the old parameters, then the set changed, then the rates
//!                         re-read (system.rs)
//! ```
//!
//! A world without `governance` has no such Process: every lookup is exactly what it is without
//! conditions.

use std::collections::BTreeSet;

use mineworld_contracts::{
    Causation, EntityKey, Event, EventEnvelope, ProcessId, ProcessTypeId, Rejection, RejectionCode,
};
use mineworld_governance::{
    GovernanceConfigured, ProvisionChanged, ProvisionEnacted, ProvisionRepealed,
};
use mineworld_kernel::{
    KernelError, ProcessKind, ProcessStart, SystemIdentity, WorldRead, WorldView,
};
use mineworld_sdk::interactions::{self, Condition};
use serde::{Deserialize, Serialize};

use crate::codec;
use crate::system::MotivationSystem;

/// The process the provisions in force are kept in, owned by [`MotivationSystem`].
pub struct ProvisionsProcess;

impl ProcessKind for ProvisionsProcess {
    const PROCESS_TYPE: ProcessTypeId = ProcessTypeId::from_static("motivation-provisions");
    type Owner = MotivationSystem;
}

/// The declared provision ids and the ones in force.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvisionsState {
    declared: BTreeSet<Condition>,
    in_force: BTreeSet<Condition>,
}

/// A `while:` id the world's `configure/governance.yaml` does not declare, refused at genesis.
pub const WHILE_UNDECLARED: RejectionCode = RejectionCode::from_static("while-undeclared");

fn process(world: &WorldRead<'_>) -> Result<Option<(ProcessId, ProvisionsState)>, KernelError> {
    let Some(found) = world.processes().find(|process| {
        *process.owner() == MotivationSystem::ID
            && *process.process_type() == ProvisionsProcess::PROCESS_TYPE
    }) else {
        return Ok(None);
    };
    codec::state(found.state_for::<ProvisionsProcess>()?)
        .map(|state| Some((found.id(), state)))
        .ok_or(KernelError::ProcessNotRunning {
            process: found.id(),
        })
}

/// The conditions in force; none in a world without governance.
///
/// # Errors
///
/// [`KernelError::ProcessNotRunning`] when the process's state cannot be read: never an empty set.
pub fn in_force(world: &WorldRead<'_>) -> Result<BTreeSet<Condition>, KernelError> {
    Ok(process(world)?
        .map(|(_, state)| state.in_force)
        .unwrap_or_default())
}

/// What a governance fact asks of this pack.
pub enum Answer {
    /// Not a governance fact.
    None,
    /// Handled; nothing to fold.
    Done,
    /// A named provision changes at this instant: fold everyone, then call [`apply`].
    Changes {
        /// The provision.
        provision: Condition,
        /// Whether it comes into force (else it is repealed).
        enacted: bool,
    },
}

/// Reduces governance's facts. `section_configured` is whether `event` was this pack's own section.
///
/// # Errors
///
/// An undeclared `while:` id, or an unreadable process.
pub fn react(
    world: &mut WorldView<'_, MotivationSystem>,
    event: &EventEnvelope,
    section_configured: bool,
) -> Result<Answer, KernelError> {
    let kind = event.event_type();
    if section_configured {
        check(&world.read(), event)?;
        return Ok(Answer::Done);
    }
    if *kind == GovernanceConfigured::EVENT_TYPE {
        let configured: GovernanceConfigured = codec::event_payload(event.payload())?;
        let state = ProvisionsState {
            declared: configured
                .provisions()
                .iter()
                .map(|provision| provision.id.condition().clone())
                .collect(),
            in_force: configured
                .provisions()
                .iter()
                .filter(|provision| provision.in_force)
                .map(|provision| provision.id.condition().clone())
                .collect(),
        };
        world.start_process(
            ProcessStart::<ProvisionsProcess>::new(codec::encode(&state)).uninterruptible(),
        )?;
        check(&world.read(), event)?;
        return Ok(Answer::Done);
    }
    if *kind == ProvisionEnacted::EVENT_TYPE || *kind == ProvisionRepealed::EVENT_TYPE {
        let changed: ProvisionChanged =
            serde_json::from_slice(event.payload().payload()).map_err(|_| {
                KernelError::Contract(mineworld_contracts::ContractError::EventTypeMismatch {
                    expected: ProvisionEnacted::EVENT_TYPE,
                    actual: kind.clone(),
                })
            })?;
        let provision = changed.provision().condition().clone();
        if !interactions::conditions::<MotivationSystem>(&world.read()).contains(&provision) {
            return Ok(Answer::Done);
        }
        return Ok(Answer::Changes {
            provision,
            enacted: *kind == ProvisionEnacted::EVENT_TYPE,
        });
    }
    Ok(Answer::None)
}

/// Puts `provision` in force or out of it.
///
/// # Errors
///
/// An unreadable or missing process.
pub fn apply(
    world: &mut WorldView<'_, MotivationSystem>,
    provision: Condition,
    enacted: bool,
) -> Result<(), KernelError> {
    let Some((id, mut state)) = process(&world.read())? else {
        return Ok(());
    };
    if enacted {
        state.in_force.insert(provision);
    } else {
        state.in_force.remove(&provision);
    }
    world.set_process_state::<ProvisionsProcess>(id, codec::encode(&state))
}

/// Every `while:` id of the section is one governance declares, checked once both are known.
fn check(world: &WorldRead<'_>, event: &EventEnvelope) -> Result<(), KernelError> {
    let Some((_, state)) = process(world)? else {
        return Ok(());
    };
    let named = interactions::conditions::<MotivationSystem>(world);
    let Some(undeclared) = named.iter().find(|id| !state.declared.contains(*id)) else {
        return Ok(());
    };
    let detail = format!(
        "configure/motivation.yaml names 'while: {undeclared}', which configure/governance.yaml does \
         not declare"
    );
    Err(match event.caused_by() {
        Causation::WorldGenesis => KernelError::InvalidGenesisContent {
            system: MotivationSystem::ID,
            subject: EntityKey::new(undeclared.as_str()).map_err(KernelError::Contract)?,
            code: WHILE_UNDECLARED,
            field: format!("while: {undeclared}").into(),
            detail: detail.into(),
        },
        _ => KernelError::FactRefusedByOwner {
            system: MotivationSystem::ID,
            event_type: event.event_type().clone(),
            reason: Rejection::System {
                code: WHILE_UNDECLARED,
                detail: Some(detail),
            },
        },
    })
}

/// This pack has no words yet for what a provision changes in its section, so a voter is told that there is something
/// not described (`ARC-412`), never that no rule is tied to it.
impl mineworld_governance::ProvisionEffects for MotivationSystem {
    fn effects_of(&self) -> mineworld_contracts::SystemId {
        Self::ID
    }

    fn effects(
        &self,
        world: &WorldRead<'_>,
        provision: &mineworld_governance::ProvisionId,
        _change: mineworld_governance::Change,
    ) -> Option<mineworld_governance::Effects> {
        interactions::conditions::<Self>(world)
            .contains(provision.condition())
            .then(mineworld_governance::Effects::undescribed)
    }
}
