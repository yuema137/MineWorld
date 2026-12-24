//! How this pack answers Provisions (`docs/DECISIONS.md` `ARC-384`, `ARC-380`; `pr-g20-a1-region-while.md` §3):
//! `governance`'s facts heard through its published types (a types-only link, no system dependency —
//! `economy` ← `happenings`, `ARC-88`), answered in this pack's own facts, so that a region's rule this pack's
//! section wrote under `while: <provision>` applies while the provision is in force.
//!
//! **Copied from `employment`'s `provisions.rs`** (with its #769 genesis fix), not extracted: ruling Q-G20-2
//! extracts at the third user, beside governance's published types, never into the public SDK.
//!
//! ```text
//! governance-configured   the declared provision ids, kept; every `while:` id of the section checked
//!                         against them — an undeclared one is the author's error at genesis; a provision in
//!                         force at genesis and named by the section answered once both are known
//! provision-enacted       for a provision the section names: conversation-provision-applied, caused by it
//! provision-repealed      for a provision the section names: conversation-provision-lifted, caused by it
//! conversation-provision-applied   the condition held  ┐ in one `conversation-provisions` Process, read by
//! conversation-provision-lifted    the condition lifted┘ every rule and parameter lookup
//! ```
//!
//! The facts carry this pack's prefix because an event type has one owner, and `employment` already owns
//! `provision-applied`. For a provision the section does not name nothing is stated, and a world without
//! `governance` has no such Process: every lookup is then exactly what it was before conditions existed.

use std::collections::BTreeSet;

use mineworld_contracts::{
    Causation, EntityKey, Event, EventEnvelope, EventSchemaVersion, EventTypeId, ProcessId,
    ProcessTypeId, Rejection, RejectionCode, SystemId, Visibility,
};
use mineworld_governance::{
    GovernanceConfigured, ProvisionChanged, ProvisionEnacted, ProvisionRepealed,
};
use mineworld_kernel::{
    Emission, KernelError, ProcessKind, ProcessStart, SystemIdentity, WorldRead, WorldView,
};
use mineworld_sdk::interactions::{self, Condition};
use serde::{Deserialize, Serialize};

use crate::codec;
use crate::system::ConversationSystem;

/// The kind of process the provisions this pack answers are kept in, owned — as a type — by
/// [`ConversationSystem`] (`INV-7`).
pub struct ProvisionsProcess;

impl ProcessKind for ProvisionsProcess {
    const PROCESS_TYPE: ProcessTypeId = ProcessTypeId::from_static("conversation-provisions");
    type Owner = ConversationSystem;
}

/// What the process keeps: the provision ids the world declares, the ones it declares in force at genesis,
/// and the conditions in force.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvisionsState {
    declared: BTreeSet<Condition>,
    /// The provisions `governance-configured` says are in force when the world begins (#769): answered
    /// with `provision-applied` once the section is known too, exactly as an enactment is. Absent from the
    /// encoding when empty, so a world whose provisions all start out of force keeps its bytes.
    ///
    /// Genesis-only input, not "currently in force": it is read once, when the second genesis fact is
    /// reduced, and stays in the state after a repeal. What is in force now is `in_force`.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    in_force_at_genesis: BTreeSet<Condition>,
    in_force: BTreeSet<Condition>,
}

impl ProvisionsState {
    /// The conditions in force.
    pub const fn in_force(&self) -> &BTreeSet<Condition> {
        &self.in_force
    }
}

/// `conversation-provision-applied`: a provision this pack's section names is in force, so its `while:`
/// entries apply from this instant. Caused by governance's `provision-enacted`; for a provision in force when the
/// world begins, by whichever of the two genesis facts — `governance-configured` and this pack's configured
/// section — is reduced second (#769). SystemInternal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvisionApplied {
    provision: Condition,
}

impl Event for ProvisionApplied {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("conversation-provision-applied");
    const OWNER: SystemId = ConversationSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl ProvisionApplied {
    /// The provision.
    pub const fn provision(&self) -> &Condition {
        &self.provision
    }
}

/// `conversation-provision-lifted`: a provision this pack's section names is no longer in force. Caused by
/// governance's `provision-repealed`. SystemInternal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvisionLifted {
    provision: Condition,
}

impl Event for ProvisionLifted {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("conversation-provision-lifted");
    const OWNER: SystemId = ConversationSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl ProvisionLifted {
    /// The provision.
    pub const fn provision(&self) -> &Condition {
        &self.provision
    }
}

/// A `while:` id the world's `configure/governance.yaml` does not declare, refused at genesis.
pub const WHILE_UNDECLARED: RejectionCode = RejectionCode::from_static("while-undeclared");

/// The process and its state, if the world configures governance.
fn process(world: &WorldRead<'_>) -> Result<Option<(ProcessId, ProvisionsState)>, KernelError> {
    let Some(found) = world.processes().find(|process| {
        *process.owner() == ConversationSystem::ID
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

/// The conditions in force: what every parameter lookup is given. None in a world without governance.
///
/// # Errors
///
/// [`KernelError::ProcessNotRunning`] when the process's state cannot be read: never an empty set, so a
/// record that cannot be decoded can neither switch a `while:` entry off nor on (review of #706, item 3).
pub(crate) fn in_force(world: &WorldRead<'_>) -> Result<BTreeSet<Condition>, KernelError> {
    Ok(process(world)?
        .map(|(_, state)| state.in_force)
        .unwrap_or_default())
}

/// Reduces `event` if it is one of the five this module answers; `None` for any other fact.
/// `section_configured` is whether `event` was this pack's own configured section, just reduced.
pub(crate) fn react(
    world: &mut WorldView<'_, ConversationSystem>,
    event: &EventEnvelope,
    section_configured: bool,
) -> Option<Result<Vec<Emission>, KernelError>> {
    let kind = event.event_type();
    if section_configured {
        return Some(check(&world.read(), event));
    }
    if *kind == GovernanceConfigured::EVENT_TYPE {
        return Some(configured(world, event));
    }
    if *kind == ProvisionEnacted::EVENT_TYPE || *kind == ProvisionRepealed::EVENT_TYPE {
        return Some(answer(&world.read(), event));
    }
    if *kind == ProvisionApplied::EVENT_TYPE {
        return Some(fold(world, event, |state, provision| {
            state.in_force.insert(provision);
        }));
    }
    if *kind == ProvisionLifted::EVENT_TYPE {
        return Some(fold(world, event, |state, provision| {
            state.in_force.remove(&provision);
        }));
    }
    None
}

/// `governance-configured`: the declared ids kept in a new process, then the section checked.
fn configured(
    world: &mut WorldView<'_, ConversationSystem>,
    event: &EventEnvelope,
) -> Result<Vec<Emission>, KernelError> {
    let configured: GovernanceConfigured = codec::event_payload(event.payload())?;
    let state = ProvisionsState {
        declared: configured
            .provisions()
            .iter()
            .map(|provision| provision.id.condition().clone())
            .collect(),
        in_force_at_genesis: configured
            .provisions()
            .iter()
            .filter(|provision| provision.in_force)
            .map(|provision| provision.id.condition().clone())
            .collect(),
        in_force: BTreeSet::new(),
    };
    world.start_process(
        ProcessStart::<ProvisionsProcess>::new(codec::encode(&state)).uninterruptible(),
    )?;
    check(&world.read(), event)
}

/// Every `while:` id of the configured section is one the world's governance declares — checked once
/// both are known, so whichever of the two genesis facts comes second does it. An undeclared id is the
/// author's error at genesis (`ARC-370`'s domain-neutral error), so no save is made (review H2: a typo
/// must never make an experiment arm silently inert).
///
/// The same moment answers the provisions in force at genesis that the section names: one
/// `provision-applied` each, caused by the fact being reduced, so a provision in force from the start
/// applies exactly as one enacted later (#769). Whichever genesis fact comes first finds the other
/// missing — no process, or no section and so no condition named — and states nothing, so each is
/// answered once.
fn check(world: &WorldRead<'_>, event: &EventEnvelope) -> Result<Vec<Emission>, KernelError> {
    let Some((_, state)) = process(world)? else {
        return Ok(Vec::new());
    };
    let named = interactions::conditions::<ConversationSystem>(world);
    let Some(undeclared) = named.iter().find(|id| !state.declared.contains(*id)) else {
        return Ok(named
            .intersection(&state.in_force_at_genesis)
            .map(|provision| applied(provision.clone()))
            .collect());
    };
    let detail = format!(
        "configure/conversation.yaml names 'while: {undeclared}', which configure/governance.yaml does \
         not declare (nearest declared: {})",
        nearest(undeclared, &state.declared)
    );
    Err(match event.caused_by() {
        Causation::WorldGenesis => KernelError::InvalidGenesisContent {
            system: ConversationSystem::ID,
            subject: EntityKey::new(undeclared.as_str()).map_err(KernelError::Contract)?,
            code: WHILE_UNDECLARED,
            field: format!("while: {undeclared}").into(),
            detail: detail.into(),
        },
        _ => KernelError::FactRefusedByOwner {
            system: ConversationSystem::ID,
            event_type: event.event_type().clone(),
            reason: Rejection::System {
                code: WHILE_UNDECLARED,
                detail: Some(detail),
            },
        },
    })
}

/// Up to three declared ids nearest `id` by edit distance, for the author; `none` when none is.
fn nearest(id: &Condition, declared: &BTreeSet<Condition>) -> String {
    let mut ranked: Vec<(usize, &str)> = declared
        .iter()
        .map(|candidate| {
            (
                distance(id.as_str(), candidate.as_str()),
                candidate.as_str(),
            )
        })
        .collect();
    ranked.sort_unstable();
    let names: Vec<&str> = ranked.into_iter().take(3).map(|(_, name)| name).collect();
    if names.is_empty() {
        "none".to_owned()
    } else {
        names.join(", ")
    }
}

/// Levenshtein distance over bytes (ids are ASCII).
fn distance(a: &str, b: &str) -> usize {
    let b = b.as_bytes();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.bytes().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = (above + 1)
                .min(row[j] + 1)
                .min(diagonal + usize::from(x != *y));
            diagonal = above;
        }
    }
    row[b.len()]
}

/// `provision-enacted` or `provision-repealed` for a provision the section names: this pack's own
/// `provision-applied` or `provision-lifted`, caused by it. Anything else: nothing.
fn answer(world: &WorldRead<'_>, event: &EventEnvelope) -> Result<Vec<Emission>, KernelError> {
    let changed: ProvisionChanged =
        serde_json::from_slice(event.payload().payload()).map_err(|_| {
            KernelError::Contract(mineworld_contracts::ContractError::EventTypeMismatch {
                expected: ProvisionEnacted::EVENT_TYPE,
                actual: event.event_type().clone(),
            })
        })?;
    let provision = changed.provision().condition().clone();
    if !interactions::conditions::<ConversationSystem>(world).contains(&provision) {
        return Ok(Vec::new());
    }
    Ok(vec![
        if *event.event_type() == ProvisionEnacted::EVENT_TYPE {
            applied(provision)
        } else {
            Emission::new::<ProvisionLifted>(
                codec::encode(&ProvisionLifted { provision }),
                Visibility::SystemInternal,
            )
        },
    ])
}

/// `provision-applied` for `provision`: the one answer to its being in force, at genesis or enacted.
fn applied(provision: Condition) -> Emission {
    Emission::new::<ProvisionApplied>(
        codec::encode(&ProvisionApplied { provision }),
        Visibility::SystemInternal,
    )
}

/// `provision-applied` or `provision-lifted` folded into the process by `change`.
fn fold(
    world: &mut WorldView<'_, ConversationSystem>,
    event: &EventEnvelope,
    change: impl FnOnce(&mut ProvisionsState, Condition),
) -> Result<Vec<Emission>, KernelError> {
    #[derive(Deserialize)]
    struct Named {
        provision: Condition,
    }
    let named: Named = serde_json::from_slice(event.payload().payload()).map_err(|_| {
        KernelError::Contract(mineworld_contracts::ContractError::EventTypeMismatch {
            expected: ProvisionApplied::EVENT_TYPE,
            actual: event.event_type().clone(),
        })
    })?;
    let Some((id, mut state)) = process(&world.read())? else {
        return Err(KernelError::FactRefusedByOwner {
            system: ConversationSystem::ID,
            event_type: event.event_type().clone(),
            reason: Rejection::PreconditionFailed,
        });
    };
    change(&mut state, named.provision);
    world.set_process_state::<ProvisionsProcess>(id, codec::encode(&state))?;
    Ok(Vec::new())
}

/// This pack has no words yet for what a provision changes in its section, so a voter is told that there is something
/// not described (`ARC-412`), never that no rule is tied to it.
impl mineworld_governance::ProvisionEffects for ConversationSystem {
    fn effects_of(&self) -> SystemId {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_declared_ids_lead_with_the_closest() {
        let declared: BTreeSet<Condition> = ["lateness-fines", "curfew", "levy"]
            .into_iter()
            .map(|id| Condition::new(id).expect("an id"))
            .collect();
        let typo = Condition::new("lateness-fine").expect("an id");
        assert!(nearest(&typo, &declared).starts_with("lateness-fines"));
        assert_eq!(nearest(&typo, &BTreeSet::new()), "none");
        assert_eq!(distance("kitten", "sitting"), 3);
    }
}
