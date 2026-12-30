//! How a composition asks its packs to word a fact, an offer or a refusal for one observer (`ARC-396`).
//!
//! Each [`SystemPack`] may word what it owns through [`SystemPack::word_fact`],
//! [`SystemPack::word_offer`] and [`SystemPack::word_refusal`]; all default to `None`. [`Wordings`] is the
//! composition's registry of those answers, one entry per installed pack, built where the perception providers
//! are built (the installed set's `Capability::wording`). A host asks it; it routes each question to the one pack
//! that owns the answer (I-FR-1):
//!
//! ```text
//! a fact      the pack that owns its event type (E::OWNER), read off the emitter's declaration
//! an offer    the pack that provides the action type (the kernel's route map)
//! a refusal   the pack that provides the refused action type, which judged it; but a System that restrains the person
//!             (`ARC-414`) words its own refusal, in the answer and in the offer
//! ```
//!
//! A wording is presentation: nothing here writes, and the kernel never calls it. A pack's wording function that
//! panics leaves the fact unworded and is counted, never dropped; a text past the limit is shortened by
//! [`Wording::fit`] and counted (the PR design's C1 failure cases).

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicU64, Ordering};

use mineworld_contracts::{
    ActionTypeId, Affordance, EntityId, EventEnvelope, Rejection, SystemId, Wording, WordingRef,
};
use mineworld_kernel::{World, WorldRead};
use serde_json::Value;

use crate::SystemPack;

/// A refused request, as the pack that refused it is asked to word it.
#[derive(Debug, Clone, Copy)]
pub struct RefusedRequest<'a> {
    /// The action type that was refused.
    pub action_type: &'a ActionTypeId,
    /// What it was directed at, if anything.
    pub target: Option<EntityId>,
    /// Its payload as the requester sent it, when it was JSON.
    pub payload: Option<&'a Value>,
}

/// One pack's wording answers, object-safe so a registry can hold every installed pack.
///
/// Implemented for every [`SystemPack`]; a pack implements the `SystemPack` methods, never this.
pub trait Words {
    /// [`SystemPack::word_fact`].
    fn fact(
        &self,
        fact: &EventEnvelope,
        observer: EntityId,
        world: &WorldRead<'_>,
    ) -> Option<Wording>;
    /// [`SystemPack::word_offer`].
    fn offer(
        &self,
        offer: &Affordance<Value>,
        observer: EntityId,
        world: &WorldRead<'_>,
    ) -> Option<Wording>;
    /// [`SystemPack::word_refusal`].
    fn refusal(
        &self,
        rejection: &Rejection,
        request: RefusedRequest<'_>,
        observer: EntityId,
        world: &WorldRead<'_>,
    ) -> Option<Wording>;
}

impl<T: SystemPack> Words for T {
    fn fact(
        &self,
        fact: &EventEnvelope,
        observer: EntityId,
        world: &WorldRead<'_>,
    ) -> Option<Wording> {
        self.word_fact(fact, observer, world)
    }

    fn offer(
        &self,
        offer: &Affordance<Value>,
        observer: EntityId,
        world: &WorldRead<'_>,
    ) -> Option<Wording> {
        self.word_offer(offer, observer, world)
    }

    fn refusal(
        &self,
        rejection: &Rejection,
        request: RefusedRequest<'_>,
        observer: EntityId,
        world: &WorldRead<'_>,
    ) -> Option<Wording> {
        self.word_refusal(rejection, request, observer, world)
    }
}

/// Builds a wording at run time: a too-long text is shortened and counted, a malformed one is dropped and counted.
/// What a pack's wording function returns through; tests check the counters stay at zero.
pub fn words(text: impl Into<String>, refs: Vec<WordingRef>) -> Option<Wording> {
    match Wording::fit(text, refs) {
        Ok((wording, shortened)) => {
            if shortened {
                SHORTENED.fetch_add(1, Ordering::Relaxed);
            }
            Some(wording)
        }
        Err(error) => {
            MALFORMED.fetch_add(1, Ordering::Relaxed);
            eprintln!("[wording] a pack wrote a malformed wording, sent unworded: {error}");
            None
        }
    }
}

static SHORTENED: AtomicU64 = AtomicU64::new(0);
static MALFORMED: AtomicU64 = AtomicU64::new(0);
static PANICKED: AtomicU64 = AtomicU64::new(0);

/// How often, in this process, a wording was shortened to fit, was malformed, or its function panicked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WordingFaults {
    /// Texts past the limit, shortened with `…`.
    pub shortened: u64,
    /// Wordings refused as malformed and sent unworded.
    pub malformed: u64,
    /// Wording functions that panicked; their facts were sent unworded.
    pub panicked: u64,
}

/// The process's wording fault counts so far.
pub fn wording_faults() -> WordingFaults {
    WordingFaults {
        shortened: SHORTENED.load(Ordering::Relaxed),
        malformed: MALFORMED.load(Ordering::Relaxed),
        panicked: PANICKED.load(Ordering::Relaxed),
    }
}

/// A composition's wording registry: one [`Words`] per installed pack, by system id.
#[derive(Default)]
pub struct Wordings {
    packs: Vec<(SystemId, Box<dyn Words>)>,
}

impl std::fmt::Debug for Wordings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list()
            .entries(self.packs.iter().map(|(id, _)| id))
            .finish()
    }
}

impl Wordings {
    /// No pack words anything: every fact, offer and refusal goes unworded.
    pub fn none() -> Self {
        Self::default()
    }

    /// The registry of these packs.
    pub fn new(packs: Vec<(SystemId, Box<dyn Words>)>) -> Self {
        Self { packs }
    }

    fn pack(&self, system: &SystemId) -> Option<&dyn Words> {
        self.packs
            .iter()
            .find(|(id, _)| id == system)
            .map(|(_, words)| words.as_ref())
    }

    /// The owning pack's wording of `fact` for `observer`, read against `world` as it is now.
    ///
    /// The owner is the fact's event type's vocabulary owner: the emitting system, unless its declaration says it
    /// speaks another system's vocabulary for that type (`ARC-26`).
    pub fn fact(&self, world: &World, fact: &EventEnvelope, observer: EntityId) -> Option<Wording> {
        let emitter = fact.provenance().emitted_by();
        let owner = world
            .systems()
            .declaration(emitter)
            .and_then(|declaration| {
                declaration
                    .emits_owned_by_others()
                    .iter()
                    .find(|(event_type, _)| event_type == fact.event_type())
                    .map(|(_, owner)| owner)
            })
            .unwrap_or(emitter);
        let words = self.pack(owner)?;
        let read = world.read();
        guarded(|| words.fact(fact, observer, &read))
    }

    /// The providing pack's wording of `offer` for `observer`.
    pub fn offer(
        &self,
        world: &World,
        offer: &Affordance<Value>,
        observer: EntityId,
    ) -> Option<Wording> {
        let provider = world.systems().provider(offer.action_type())?;
        let read = world.read();
        if let Some(reason) = offer.unavailable_reason()
            && let Some(restraining) = restraining(world, reason, offer.action_type(), observer)
        {
            let request = RefusedRequest {
                action_type: offer.action_type(),
                target: offer.target(),
                payload: offer.payload(),
            };
            let words = self.pack(&restraining)?;
            return guarded(|| words.refusal(reason, request, observer, &read));
        }
        let words = self.pack(provider)?;
        guarded(|| words.offer(offer, observer, &read))
    }

    /// The wording of `rejection` of `request` for its actor `observer`, by the pack that refused it: the one that provides
    /// the act, or a System that restrains the person. `world` is as it was when the request was refused.
    pub fn refusal(
        &self,
        world: &World,
        rejection: &Rejection,
        request: RefusedRequest<'_>,
        observer: EntityId,
    ) -> Option<Wording> {
        let provider = world.systems().provider(request.action_type)?;
        let restraining = restraining(world, rejection, request.action_type, observer);
        let words = self.pack(restraining.as_ref().unwrap_or(provider))?;
        let read = world.read();
        guarded(|| words.refusal(rejection, request, observer, &read))
    }
}

/// The System whose restraint of `actor` this refusal is, if it is one.
fn restraining(
    world: &World,
    refusal: &Rejection,
    action: &ActionTypeId,
    actor: EntityId,
) -> Option<SystemId> {
    world
        .restrained(actor, action)
        .filter(|(_, reason)| reason == refusal)
        .map(|(system, _)| system)
}

/// Runs one wording function; a panic leaves the thing unworded and is counted.
fn guarded(word: impl FnOnce() -> Option<Wording>) -> Option<Wording> {
    catch_unwind(AssertUnwindSafe(word)).unwrap_or_else(|_| {
        PANICKED.fetch_add(1, Ordering::Relaxed);
        eprintln!("[wording] a pack's wording function panicked; sent unworded");
        None
    })
}

/// One worded kind of fact, as its pack's own fixture states it, for the installed set's wording gate
/// (I-FR-6, the PR design's C2): a world to read against, the fact, its actor, and one other perceiver from its
/// audience. The gate asks the pack to word the fact for both, and both must be worded.
pub struct WordingSample {
    /// A world with the pack (and what it needs) installed, in the state the fact is read against.
    pub world: World,
    /// The fact, as the pack would record it.
    pub fact: EventEnvelope,
    /// Its actor: the person it is about first.
    pub actor: EntityId,
    /// Another person who perceives it.
    pub other: EntityId,
    /// Whether the two perspectives read differently (`I was late` against `{0} was late`); a fact every
    /// perceiver reads alike (a town's announcement) says `false`.
    pub perspectives_differ: bool,
}

/// A fact as a pack's wording sample states it: `E`'s payload, at `at`, to `visibility`, about `subjects`, with
/// `participants`. Its id, causation and provenance are fixed placeholders — a wording never reads them.
pub fn sample_fact<E: mineworld_contracts::Event>(
    payload: Vec<u8>,
    at: mineworld_contracts::WorldTime,
    visibility: mineworld_contracts::Visibility,
    subjects: Vec<EntityId>,
    participants: Vec<EntityId>,
) -> EventEnvelope {
    EventEnvelope::new(
        mineworld_contracts::EventId::from_raw(1),
        at,
        mineworld_contracts::EventRecord::new::<E>(payload),
        mineworld_contracts::Causation::WorldGenesis,
        visibility,
        mineworld_contracts::Provenance::new(E::OWNER),
    )
    .about(subjects)
    .with_participants(participants)
}
