//! The installable system: what it declares, the facts it reduces, the wakes that open scheduled
//! ballots and close open ones, and what it offers and discloses (`pr-gov-a-provisions.md` §3.1).

use mineworld_authoring::{ConfigurationContext, PackConfiguration, Seeding};
use mineworld_contracts::{
    ActionIntent, Causation, ComponentRecord, ContractError, EntityId, EntityKey, EntityType,
    Event, EventEnvelope, EventRecord, EventTypeId, PersonId, Rejection, RejectionCode, SystemId,
    Visibility, WorldTime,
};
use mineworld_kernel::{
    Declarations, Emission, KernelError, OwnWillActs, Process, ProcessKind, ProcessStart, System,
    SystemDeclaration, SystemIdentity, SystemVersion, WorldRead, WorldView,
};
use mineworld_presence::{Offer, PerceptionProvider};
use mineworld_sdk::SystemPack;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::action::{Propose, Vote};
use crate::component::{Ballots, Provisions};
use crate::configuration::GovernanceConfiguration;
use crate::event::{
    BallotClosed, BallotOpened, BallotPassedOver, GovernanceConfigured, NoChange, PassOver,
    ProvisionChanged, ProvisionEnacted, ProvisionRepealed, ScheduledChangePassedOver, Voted,
};
use crate::ids::{Change, Outcome};
use crate::process::{BallotProcess, BallotState, ProvisionsProcess, ProvisionsState};
use crate::rules;

/// The world's governance.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct GovernanceSystem;

impl SystemIdentity for GovernanceSystem {
    const ID: SystemId = SystemId::from_static("governance");
}

/// What the build needs to know about this pack beyond [`System`] (`ARC-33`): it takes
/// `configure/governance.yaml` (`ARC-61`), and none of its facts is biographical in this version.
impl SystemPack for GovernanceSystem {
    const PACKAGE: mineworld_sdk::Package = mineworld_sdk::package!();
    mineworld_sdk::configures!();

    /// Ballots and provisions, worded for each observer (`ARC-396`, `src/wording.rs`).
    fn word_fact(
        &self,
        fact: &mineworld_contracts::EventEnvelope,
        observer: EntityId,
        world: &WorldRead<'_>,
    ) -> Option<mineworld_contracts::Wording> {
        crate::wording::fact(fact, observer, world)
    }

    /// `vote` and `propose`, worded by what they choose (`ARC-396`).
    fn word_offer(
        &self,
        offer: &mineworld_contracts::Affordance<Value>,
        _observer: EntityId,
        world: &WorldRead<'_>,
    ) -> Option<mineworld_contracts::Wording> {
        crate::wording::offer(offer, world)
    }

    fn wording_samples() -> Vec<mineworld_sdk::wording::WordingSample> {
        crate::wording::samples()
    }
}

impl PackConfiguration for GovernanceSystem {
    type Configuration = GovernanceConfiguration;
    const FACTS: &'static [EventTypeId] = &[GovernanceConfigured::EVENT_TYPE];

    /// One `governance-configured`, SystemInternal, about nobody (`ARC-61` item 8).
    fn seed(
        _: &Seeding<'_, '_>,
        configuration: &GovernanceConfiguration,
        _: &ConfigurationContext<'_>,
    ) -> Result<Vec<Emission>, Rejection> {
        Ok(vec![Emission::new::<GovernanceConfigured>(
            encode(&GovernanceConfigured::of(configuration)),
            Visibility::SystemInternal,
        )])
    }
}

/// The refusal of a scheduled ballot that does not open after the world begins.
pub const BALLOT_NOT_AFTER_GENESIS: RejectionCode =
    RejectionCode::from_static("ballot-not-after-genesis");

/// Encodes a payload this pack declared; infallible for its structs of ids, times and integers.
pub(crate) fn encode<T: Serialize>(value: &T) -> Vec<u8> {
    serde_json::to_vec(value).expect("this pack's payloads are JSON-representable by construction")
}

/// Reads an event payload of this pack's.
fn payload<E: Event + DeserializeOwned>(record: &EventRecord) -> Result<E, ContractError> {
    serde_json::from_slice(record.payload_for::<E>()?).map_err(|_| {
        ContractError::EventTypeMismatch {
            expected: E::EVENT_TYPE,
            actual: record.event_type().clone(),
        }
    })
}

/// A refusal of this pack's own, naming the fact it could not state or reduce.
fn refused(event_type: EventTypeId, reason: Rejection) -> KernelError {
    KernelError::FactRefusedByOwner {
        system: GovernanceSystem::ID,
        event_type,
        reason,
    }
}

fn unconfigured(event_type: EventTypeId) -> KernelError {
    refused(
        event_type,
        Rejection::System {
            code: RejectionCode::from_static("governance-unconfigured"),
            detail: None,
        },
    )
}

/// A public fact about nobody in particular.
fn public<E: Event>(fact: &impl Serialize) -> Emission {
    Emission::new::<E>(encode(fact), Visibility::Public)
}

impl System for GovernanceSystem {
    /// 2 since G20-B (`ARC-385`): scheduled ballot-free changes, `provision-enacted` and `-repealed` at
    /// schema version 2 (`ballot` optional, `by`), and `scheduled-change-passed-over`.
    const VERSION: SystemVersion = SystemVersion::new(2);

    /// Depends on nothing: who may vote is read from entity tags, and nothing spatial is asked.
    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .owning::<Provisions>()
            .owning::<Ballots>()
            .providing::<Vote>()
            .providing::<Propose>()
            .emitting_internal::<GovernanceConfigured>()
            .emitting::<BallotOpened>()
            .emitting::<BallotPassedOver>()
            .emitting::<ScheduledChangePassedOver>()
            .emitting::<Voted>()
            .emitting::<BallotClosed>()
            .emitting::<ProvisionEnacted>()
            .emitting::<ProvisionRepealed>()
            .subscribing_to::<GovernanceConfigured>()
            .subscribing_to::<BallotOpened>()
            .subscribing_to::<Voted>()
            .subscribing_to::<BallotClosed>()
            .subscribing_to::<ProvisionEnacted>()
            .subscribing_to::<ProvisionRepealed>()
    }

    /// A vote and a proposal count as this Person's voice and as nothing else (`ARC-407`).
    fn own_will(&self) -> OwnWillActs {
        OwnWillActs::none().with::<Vote>().with::<Propose>()
    }

    fn install(&self, tables: &mut Declarations<'_, Self>) -> Result<(), KernelError> {
        tables.component::<Provisions>()?;
        tables.component::<Ballots>()
    }

    /// `vote`: an open ballot, the actor in its electorate, not voted yet. `propose`: a declared
    /// provision, the actor a proposer, no open ballot on it, the change applying (`rules.rs`).
    fn validate(&self, world: &WorldRead<'_>, intent: &ActionIntent) -> Result<(), Rejection> {
        if *intent.action_type() == <Vote as mineworld_contracts::Action>::ACTION_TYPE {
            let vote: Vote = rules::read(intent)?;
            rules::admit_vote(world, intent.actor(), &vote).map(|_| ())
        } else {
            let proposal: Propose = rules::read(intent)?;
            rules::admit_proposal(world, intent.actor(), &proposal).map(|_| ())
        }
    }

    /// An accepted `vote` states `voted`, to the voter only; an accepted `propose` states
    /// `ballot-opened`, public, closing after the provision's voting time.
    fn resolve(
        &self,
        world: &mut WorldView<'_, Self>,
        intent: &ActionIntent,
    ) -> Result<Vec<Emission>, KernelError> {
        let read = world.read();
        let actor = intent.actor();
        let voter = PersonId::new(actor, EntityType::Person)?;
        if *intent.action_type() == <Vote as mineworld_contracts::Action>::ACTION_TYPE {
            let refuse = |reason| refused(Voted::EVENT_TYPE, reason);
            let vote: Vote = rules::read(intent).map_err(refuse)?;
            rules::admit_vote(&read, actor, &vote).map_err(refuse)?;
            return Ok(vec![
                Emission::new::<Voted>(
                    encode(&Voted::new(vote.ballot(), voter, vote.choice())),
                    Visibility::Entities([actor].into_iter().collect()),
                )
                .about(vec![actor])
                .with_participants(vec![actor]),
            ]);
        }
        let refuse = |reason| refused(BallotOpened::EVENT_TYPE, reason);
        let proposal: Propose = rules::read(intent).map_err(refuse)?;
        let (voting, ballot) = rules::admit_proposal(&read, actor, &proposal).map_err(refuse)?;
        let closes_at = WorldTime::from_seconds(world.at().seconds() + voting);
        Ok(vec![public::<BallotOpened>(&BallotOpened::new(
            ballot,
            proposal.provision().clone(),
            proposal.change(),
            closes_at,
            Some(voter),
        ))])
    }

    /// The only writes of this pack's state:
    ///
    /// - `governance-configured` → the provisions process, due at the first scheduled ballot; a
    ///   scheduled ballot not after the world's beginning is the author's error at genesis;
    /// - `ballot-opened` → the ballot process, due at `closes_at`, and the provision's open ballot;
    /// - `voted` → the vote counted;
    /// - `ballot-closed` → the ballot process ended; when passed, `provision-enacted` or
    ///   `provision-repealed`, caused by it;
    /// - `provision-enacted` and `provision-repealed` → what is in force.
    fn react(
        &self,
        world: &mut WorldView<'_, Self>,
        event: &EventEnvelope,
    ) -> Result<Vec<Emission>, KernelError> {
        let kind = event.event_type().clone();
        if kind == GovernanceConfigured::EVENT_TYPE {
            let configured: GovernanceConfigured = payload(event.payload())?;
            return configure(world, event, configured);
        }
        let Some((provisions, state)) = rules::provisions(&world.read())? else {
            return Err(unconfigured(kind));
        };
        if kind == BallotOpened::EVENT_TYPE {
            let opened: BallotOpened = payload(event.payload())?;
            world.start_process(
                ProcessStart::<BallotProcess>::new(encode(&BallotState::opened(
                    opened.ballot(),
                    opened.provision().clone(),
                    opened.change(),
                    opened.closes_at(),
                    opened.proposer(),
                )))
                .ending_at(opened.closes_at())
                .uninterruptible(),
            )?;
            let state = state.opened(opened.provision().clone(), opened.ballot());
            world.set_process_state::<ProvisionsProcess>(provisions, encode(&state))?;
        } else if kind == Voted::EVENT_TYPE {
            let voted: Voted = payload(event.payload())?;
            let Some((process, ballot)) = rules::ballot(&world.read(), voted.ballot()) else {
                return Err(refused(kind, Rejection::NoSupportedInteraction));
            };
            let counted = ballot.with_vote(voted.voter().entity_id(), voted.choice());
            world.set_process_state::<BallotProcess>(process, encode(&counted))?;
        } else if kind == BallotClosed::EVENT_TYPE {
            let closed: BallotClosed = payload(event.payload())?;
            if let Some((process, _)) = rules::ballot(&world.read(), closed.ballot()) {
                world.end_process::<BallotProcess>(process)?;
            }
            let applies =
                closed.change() == Change::applying_to(state.in_force(closed.provision()));
            let state = state.closed(closed.provision());
            world.set_process_state::<ProvisionsProcess>(provisions, encode(&state))?;
            if closed.outcome() == Outcome::Passed && applies {
                let changed =
                    ProvisionChanged::by_ballot(closed.provision().clone(), closed.ballot());
                return Ok(vec![match closed.change() {
                    Change::Enact => public::<ProvisionEnacted>(&ProvisionEnacted(changed)),
                    Change::Repeal => public::<ProvisionRepealed>(&ProvisionRepealed(changed)),
                }]);
            }
        } else if kind == ProvisionEnacted::EVENT_TYPE || kind == ProvisionRepealed::EVENT_TYPE {
            let changed: ProvisionChanged = serde_json::from_slice(event.payload().payload())
                .map_err(|_| refused(kind.clone(), Rejection::PreconditionFailed))?;
            let in_force = kind == ProvisionEnacted::EVENT_TYPE;
            let state = state.changed(changed.provision(), in_force);
            world.set_process_state::<ProvisionsProcess>(provisions, encode(&state))?;
        }
        Ok(Vec::new())
    }

    /// The provisions process: every scheduled ballot due now opens — unless its provision has an open
    /// ballot or its change no longer applies, when `ballot-passed-over` says so — and the process is
    /// due at the next. A ballot process: it closes, with its tallies and outcome.
    fn wake(
        &self,
        world: &mut WorldView<'_, Self>,
        process: &Process,
    ) -> Result<Vec<Emission>, KernelError> {
        let Some((provisions, state)) = rules::provisions(&world.read())? else {
            return Err(unconfigured(BallotOpened::EVENT_TYPE));
        };
        if *process.process_type() == BallotProcess::PROCESS_TYPE {
            let ballot: BallotState = serde_json::from_slice(process.state_for::<BallotProcess>()?)
                .map_err(|_| KernelError::ProcessNotRunning {
                    process: process.id(),
                })?;
            let provision = state
                .configuration()
                .provision(ballot.provision())
                .ok_or_else(|| unconfigured(BallotClosed::EVENT_TYPE))?;
            let (yes, no) = ballot.tallies();
            let outcome = Outcome::of(yes, no, provision.quorum, provision.pass_permille);
            return Ok(vec![public::<BallotClosed>(&BallotClosed::new(
                ballot.ballot(),
                ballot.provision().clone(),
                ballot.change(),
                (yes, no),
                outcome,
            ))]);
        }
        open_scheduled(world, provisions, state)
    }
}

/// `governance-configured` reduced: refused a second time, and refused as the author's error at genesis
/// when a scheduled ballot does not open after the world begins; otherwise the provisions process,
/// due at the first scheduled ballot.
fn configure(
    world: &mut WorldView<'_, GovernanceSystem>,
    event: &EventEnvelope,
    configured: GovernanceConfigured,
) -> Result<Vec<Emission>, KernelError> {
    let kind = GovernanceConfigured::EVENT_TYPE;
    if rules::provisions(&world.read())?.is_some() {
        return Err(refused(kind, Rejection::PreconditionFailed));
    }
    let now = world.at();
    let early_ballot = configured
        .ballots()
        .iter()
        .find(|ballot| ballot.opens_at <= now)
        .map(|ballot| {
            (
                &ballot.provision,
                format!("ballots[{}]", ballot.entry),
                ballot.opens_at,
            )
        });
    let early_change = configured
        .scheduled()
        .iter()
        .find(|change| change.at <= now)
        .map(|change| {
            (
                &change.provision,
                format!("scheduled[{}]", change.entry),
                change.at,
            )
        });
    if let Some((provision, field, at)) = early_ballot.or(early_change) {
        let detail = format!(
            "configure/governance.yaml {field} applies at world second {}, not after the world \
             begins (second {})",
            at.seconds(),
            now.seconds()
        );
        return Err(match event.caused_by() {
            Causation::WorldGenesis => KernelError::InvalidGenesisContent {
                system: GovernanceSystem::ID,
                subject: EntityKey::new(provision.as_str()).map_err(KernelError::Contract)?,
                code: BALLOT_NOT_AFTER_GENESIS,
                field: field.into(),
                detail: detail.into(),
            },
            _ => refused(
                kind,
                Rejection::System {
                    code: BALLOT_NOT_AFTER_GENESIS,
                    detail: Some(detail),
                },
            ),
        });
    }
    let state = ProvisionsState::configured(configured);
    let mut start = ProcessStart::<ProvisionsProcess>::new(encode(&state)).uninterruptible();
    if let Some(first) = state.next_wake() {
        start = start.ending_at(first);
    }
    world.start_process(start)?;
    Ok(Vec::new())
}

/// Every scheduled ballot due at this instant, opened in schedule order with consecutive numbers; the
/// provisions process then due at the next scheduled opening, or at none.
fn open_scheduled(
    world: &mut WorldView<'_, GovernanceSystem>,
    provisions: mineworld_contracts::ProcessId,
    state: ProvisionsState,
) -> Result<Vec<Emission>, KernelError> {
    let now = world.at();
    let mut index = state.next_scheduled();
    let mut number = state.next_ballot();
    let mut facts = Vec::new();
    let scheduled = state.configuration().ballots().to_vec();
    while let Some(due) = scheduled.get(index).filter(|due| due.opens_at <= now) {
        index += 1;
        let provision = state
            .configuration()
            .provision(&due.provision)
            .ok_or_else(|| unconfigured(BallotOpened::EVENT_TYPE))?;
        let reason = if state.open(&due.provision).is_some() {
            Some(PassOver::AlreadyOpen)
        } else if due.change != Change::applying_to(state.in_force(&due.provision)) {
            Some(PassOver::ChangeNotApplicable)
        } else {
            None
        };
        if let Some(reason) = reason {
            // Consumed without opening, and said so (D-GA-4, coordinator ruling on #706).
            facts.push(public::<BallotPassedOver>(&BallotPassedOver::new(
                due.provision.clone(),
                due.change,
                due.entry,
                reason,
            )));
            continue;
        }
        let closes_at = WorldTime::from_seconds(now.seconds() + provision.voting_seconds());
        facts.push(public::<BallotOpened>(&BallotOpened::new(
            number,
            due.provision.clone(),
            due.change,
            closes_at,
            None,
        )));
        number = number.next();
    }
    let state = state.scheduled_through(index);
    // Then the scheduled ballot-free changes due now, in list order (`ARC-385`).
    let mut change_index = state.next_change();
    let changes = state.configuration().scheduled().to_vec();
    while let Some(due) = changes.get(change_index).filter(|due| due.at <= now) {
        change_index += 1;
        let in_force = state.in_force(&due.provision);
        let no_change = match (due.change, in_force) {
            (Change::Enact, true) => Some(NoChange::AlreadyInForce),
            (Change::Repeal, false) => Some(NoChange::NotInForce),
            _ => None,
        };
        if let Some(reason) = no_change {
            facts.push(public::<ScheduledChangePassedOver>(
                &ScheduledChangePassedOver::new(
                    due.provision.clone(),
                    due.change,
                    due.entry,
                    reason,
                ),
            ));
            continue;
        }
        let changed = ProvisionChanged::by_schedule(due.provision.clone());
        facts.push(match due.change {
            Change::Enact => public::<ProvisionEnacted>(&ProvisionEnacted(changed)),
            Change::Repeal => public::<ProvisionRepealed>(&ProvisionRepealed(changed)),
        });
    }
    let state = state.changed_through(change_index);
    let next = state.next_wake().filter(|at| *at > now);
    world.set_process_state::<ProvisionsProcess>(provisions, encode(&state))?;
    world.reschedule_process::<ProvisionsProcess>(provisions, next)?;
    Ok(facts)
}

impl PerceptionProvider for GovernanceSystem {
    /// To a voter, `vote yes` and `vote no` per open ballot they may vote on and have not; to a
    /// proposer, one `propose` per provision with no open ballot. Complete, target-less (`rules.rs`).
    fn offers(
        &self,
        world: &WorldRead<'_>,
        observer: EntityId,
        target: Option<EntityId>,
    ) -> Vec<Offer> {
        if target.is_some() {
            return Vec::new();
        }
        rules::offers(world, observer)
    }

    /// `provisions` to every Person, and `ballots` to one who may vote on an open ballot — about
    /// themself, to themself.
    fn discloses(
        &self,
        world: &WorldRead<'_>,
        observer: EntityId,
        subject: EntityId,
    ) -> Vec<ComponentRecord<Value>> {
        if subject != observer {
            return Vec::new();
        }
        rules::records(world, observer)
    }
}
