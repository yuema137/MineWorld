//! The installable system: what it declares, and the one thing it does — reduce.

use mineworld_contracts::{
    Causation, ComponentRecord, EntityId, EntityType, EntityTypeSet, Event, EventEnvelope,
    EventTypeId, PersonId, Rejection, RejectionCode, RelationTypeDeclaration, RelationTypeId,
    SystemId,
};
use mineworld_conversation::{Closing, ConversationEnded, Spoke};
use mineworld_group_activity::{GroupActivityEnded, InvitationAccepted, InvitationDeclined};
use mineworld_kernel::{
    Declarations, Emission, KernelError, System, SystemDeclaration, SystemIdentity, SystemVersion,
    WorldRead, WorldView,
};
use mineworld_presence::PerceptionProvider;
use mineworld_sdk::SystemPack;
use mineworld_sdk::interactions as section;
use serde::Serialize;
use serde_json::Value;

use crate::codec;
use crate::component::{Acquaintances, RelationshipValues};
use crate::decay::CurveName;
use crate::event::{
    AcquaintanceAuthored, AcquaintanceForgotten, BecameAcquainted, RelationshipChanged,
};
use crate::interactions::{
    RelationshipParameters, audience, decay_rule, increments, known_at_most, may_acquaint,
    may_have_acquainted,
};
use crate::wording;

/// What one exchange of words adds to familiarity, in both directions (SD-6 (1)).
pub const SPOKE_FAMILIARITY: i32 = 10;
/// What an accepted invitation adds to regard, in both directions (SD-6 (2)).
pub const ACCEPTED_REGARD: i32 = 50;
/// What a declined invitation does to the inviter's regard for the person who declined (SD-6 (3)).
pub const DECLINED_REGARD: i32 = -30;
/// What an activity done together adds to familiarity, for every ordered pair of members (SD-6 (4)).
pub const ACTIVITY_FAMILIARITY: i32 = 50;
/// What an activity done together adds to regard, for every ordered pair of members (SD-6 (4)).
pub const ACTIVITY_REGARD: i32 = 20;
// Since S17's PR IL-e the five values above are the compiled defaults of the section's parameters
// (`spoke_familiarity` … `activity_regard`, `crate::interactions`), which a world may change.

/// Which of this pack's facts belong in a person's objective biography (`ARC-29`): all four. Forgetting
/// somebody is part of a life, as meeting them is (QFGA-5), and a life opens with the ties it began with
/// (`ARC-400`).
pub const BIOGRAPHICAL: &[EventTypeId] = &[
    AcquaintanceAuthored::EVENT_TYPE,
    BecameAcquainted::EVENT_TYPE,
    RelationshipChanged::EVENT_TYPE,
    AcquaintanceForgotten::EVENT_TYPE,
];

/// The codes this pack refuses an authored tie with (`ARC-400`).
pub mod code {
    use mineworld_contracts::RejectionCode;

    /// An `acquaintance-authored` not caused by genesis: a tie in a running world forms by contact.
    pub const AUTHORED_AFTER_GENESIS: RejectionCode =
        RejectionCode::from_static("authored-after-genesis");
    /// A person's file lists that person.
    pub const KNOWS_ONESELF: RejectionCode = RejectionCode::from_static("knows-oneself");
    /// The holder already knows the counterpart: one tie per pair and direction.
    pub const ALREADY_KNOWN: RejectionCode = RejectionCode::from_static("already-known");
    /// An unconditional `acquaint` rule of the world forbids the pair.
    pub const ACQUAINT_FORBIDDEN: RejectionCode = RejectionCode::from_static("acquaint-forbidden");
    /// More people than the holder keeps (`known_at_most`). Never evicted at genesis.
    pub const KNOWS_TOO_MANY: RejectionCode = RejectionCode::from_static("knows-too-many");
}

/// Who knows whom.
///
/// A unit struct with no state (`INV-7`); `Clone`, `Debug` and `PartialEq` cost nothing and are what
/// its section's types require.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RelationshipsSystem;

impl SystemIdentity for RelationshipsSystem {
    const ID: SystemId = SystemId::from_static("relationships");
}

/// What the build needs to know about this pack beyond [`System`] (`DECISIONS.md` `ARC-33`): its
/// biographical facts, and its section of the World's Interaction List (`ARC-63`, since S17's PR
/// IL-e), which is its configuration. It owns the `knows:` section of a person's file (`ARC-400`,
/// `src/section.rs`), and words the ties it states (`src/wording.rs`).
impl SystemPack for RelationshipsSystem {
    const PACKAGE: mineworld_sdk::Package = mineworld_sdk::package!();
    const BIOGRAPHICAL: &'static [EventTypeId] = BIOGRAPHICAL;
    mineworld_sdk::owns_section!();
    mineworld_sdk::interactions!();

    /// A tie from before the world, worded for its holder (`ARC-396`).
    fn word_fact(
        &self,
        fact: &EventEnvelope,
        observer: EntityId,
        _world: &WorldRead<'_>,
    ) -> Option<mineworld_contracts::Wording> {
        wording::fact(fact, observer)
    }

    fn wording_samples() -> Vec<mineworld_sdk::wording::WordingSample> {
        wording::samples()
    }
}

/// The edge this pack declares.
pub fn knows() -> RelationTypeId {
    RelationTypeId::new("knows").expect("a legal relation type name")
}

/// `knows`: directed, from a person to a person, never to oneself.
pub fn knows_declaration() -> RelationTypeDeclaration {
    let people = || EntityTypeSet::new([EntityType::Person]).expect("a non-empty set");
    RelationTypeDeclaration::directed(knows(), RelationshipsSystem::ID, people(), people())
}

impl System for RelationshipsSystem {
    /// 2 since S17's PR IL-e: the declaration gained the section's component and configured fact.
    /// 3 since S24's PR FG-a: the section's parameters gained decay (the configured fact's payload
    /// grows) and the declaration the fact `acquaintance-forgotten` (D-FGA-9).
    /// 4 since PR RI-a: the declaration gained the fact `acquaintance-authored` (`ARC-400`).
    /// 5 since PR MC-1: it hears `conversation-ended`, and the section gained `unanswered_regard`,
    /// `departed_regard` and `farewell_regard`.
    const VERSION: SystemVersion = SystemVersion::new(5);

    /// No `depending_on`, no `providing`: it hears facts and writes only its own state.
    fn declaration(&self) -> SystemDeclaration {
        section::declare::<Self>(
            SystemDeclaration::of::<Self>()
                .owning::<Acquaintances>()
                .emitting::<AcquaintanceAuthored>()
                .emitting::<BecameAcquainted>()
                .emitting::<RelationshipChanged>()
                .emitting::<AcquaintanceForgotten>()
                .subscribing_to::<AcquaintanceAuthored>()
                .subscribing_to::<Spoke>()
                .subscribing_to::<ConversationEnded>()
                .subscribing_to::<InvitationAccepted>()
                .subscribing_to::<InvitationDeclined>()
                .subscribing_to::<GroupActivityEnded>(),
        )
    }

    fn install(&self, tables: &mut Declarations<'_, Self>) -> Result<(), KernelError> {
        section::install::<Self>(tables)?;
        tables.component::<Acquaintances>()?;
        tables.relation(knows_declaration())
    }

    /// Reduces a social fact another pack stated into the relationship state this pack owns, and
    /// states what a reader can name: a new acquaintance, a level crossed.
    ///
    /// The world's Interaction List decides, per direction, whether the pair may form a relationship
    /// at all (`acquaint`) and how much the contact moves it (the increments), both at the place
    /// the causing fact happened.
    fn react(
        &self,
        world: &mut WorldView<'_, Self>,
        event: &EventEnvelope,
    ) -> Result<Vec<Emission>, KernelError> {
        if section::reduce(world, event)? {
            return Ok(Vec::new());
        }
        if *event.event_type() == AcquaintanceAuthored::EVENT_TYPE {
            reduce_authored(world, event)?;
            return Ok(Vec::new());
        }
        let changes = changes(&world.read(), event)?;
        let mut emissions = Vec::new();
        for change in changes {
            emissions.extend(apply(world, event, &change)?);
        }
        Ok(emissions)
    }
}

/// Reduces a tie from before the world into the holder's entry and its edge, written together, and states
/// nothing: nobody met, and no level was crossed. Refused by name: any causation but genesis, a pair already
/// known, a pair the world's unconditional `acquaint` rules forbid, and one tie more than the holder keeps.
fn reduce_authored(
    world: &mut WorldView<'_, RelationshipsSystem>,
    event: &EventEnvelope,
) -> Result<(), KernelError> {
    let tie: AcquaintanceAuthored = codec::event_payload(event.payload())?;
    let holder = tie.person().entity_id();
    let refuse = |world: &WorldView<'_, RelationshipsSystem>, code, detail| {
        refused_tie(&world.read(), event, holder, code, detail)
    };
    if *event.caused_by() != Causation::WorldGenesis {
        return Err(refuse(
            world,
            code::AUTHORED_AFTER_GENESIS,
            "a tie is authored only at genesis; afterwards people come to know each other by contact"
                .to_owned(),
        ));
    }
    let whom = named(&world.read(), tie.counterpart());
    if !may_have_acquainted(&world.read(), tie.person(), tie.counterpart()) {
        return Err(refuse(
            world,
            code::ACQUAINT_FORBIDDEN,
            format!("the world's `acquaint` rules forbid them to know {whom}"),
        ));
    }
    let mut known = world
        .read()
        .component::<Acquaintances>(holder)
        .cloned()
        .unwrap_or_default();
    let (_, new) = known.entry(
        tie.counterpart(),
        RelationshipValues::authored(event.at(), event.id(), tie.familiarity(), tie.regard()),
    );
    if !new {
        return Err(refuse(
            world,
            code::ALREADY_KNOWN,
            format!("they already know {whom}"),
        ));
    }
    let at_most = known_at_most(&world.read(), tie.person());
    if known.len() > at_most {
        return Err(refuse(
            world,
            code::KNOWS_TOO_MANY,
            format!("{whom} is one more than the {at_most} people they keep (`known_at_most`)"),
        ));
    }
    world.relate(&knows(), holder, tie.counterpart().entity_id())?;
    world.insert(holder, known)?;
    Ok(())
}

/// A person as a refusal names them: by key.
fn named(world: &WorldRead<'_>, person: PersonId) -> String {
    world.entity(person.entity_id()).map_or_else(
        || format!("entity #{}", person.entity_id().raw()),
        |entity| format!("'{}'", entity.key()),
    )
}

/// The refusal of an authored tie: the author's error at genesis (`ARC-370`), a stating system's otherwise.
fn refused_tie(
    world: &WorldRead<'_>,
    event: &EventEnvelope,
    holder: EntityId,
    code: RejectionCode,
    detail: String,
) -> KernelError {
    let key = world.entity(holder).map(|entity| entity.key().clone());
    match (event.caused_by(), key) {
        (Causation::WorldGenesis, Some(subject)) => KernelError::InvalidGenesisContent {
            system: RelationshipsSystem::ID,
            subject,
            code,
            field: <RelationshipsSystem as mineworld_authoring::AuthoredSection>::SECTION
                .as_str()
                .into(),
            detail: detail.into(),
        },
        _ => KernelError::FactRefusedByOwner {
            system: RelationshipsSystem::ID,
            event_type: event.event_type().clone(),
            reason: Rejection::System {
                code,
                detail: Some(detail),
            },
        },
    }
}

/// One directed change: what `person` comes to hold about `counterpart`.
struct Change {
    person: PersonId,
    counterpart: PersonId,
    familiarity: i32,
    regard: i32,
    exchange: bool,
    activity: bool,
}

impl Change {
    const fn new(person: PersonId, counterpart: PersonId) -> Self {
        Self {
            person,
            counterpart,
            familiarity: 0,
            regard: 0,
            exchange: false,
            activity: false,
        }
    }
}

/// The directed changes a fact implies (SD-6), decoded with the owner's published type. Each
/// direction's increments are the world's for that holder, counterpart and the fact's place — the
/// compiled constants above when it configures none.
fn changes(world: &WorldRead<'_>, event: &EventEnvelope) -> Result<Vec<Change>, KernelError> {
    let kind = event.event_type();
    let at = event.place();
    let by = |a: PersonId, b: PersonId| -> RelationshipParameters { increments(world, at, a, b) };
    let both = |a: PersonId, b: PersonId, make: &dyn Fn(PersonId, PersonId) -> Change| {
        vec![make(a, b), make(b, a)]
    };
    if *kind == Spoke::EVENT_TYPE {
        let spoke: Spoke = codec::event_payload(event.payload())?;
        return Ok(both(spoke.speaker(), spoke.listener(), &|a, b| Change {
            familiarity: by(a, b).spoke_familiarity,
            exchange: true,
            ..Change::new(a, b)
        }));
    }
    if *kind == ConversationEnded::EVENT_TYPE {
        let ended: ConversationEnded = codec::event_payload(event.payload())?;
        return Ok(after_an_ending(&ended, &by));
    }
    if *kind == InvitationAccepted::EVENT_TYPE {
        let accepted: InvitationAccepted = codec::event_payload(event.payload())?;
        return Ok(both(accepted.inviter(), accepted.invitee(), &|a, b| {
            Change {
                regard: by(a, b).accepted_regard,
                ..Change::new(a, b)
            }
        }));
    }
    if *kind == InvitationDeclined::EVENT_TYPE {
        let declined: InvitationDeclined = codec::event_payload(event.payload())?;
        let (inviter, invitee) = (declined.inviter(), declined.invitee());
        return Ok(vec![Change {
            regard: by(inviter, invitee).declined_regard,
            ..Change::new(inviter, invitee)
        }]);
    }
    if *kind == GroupActivityEnded::EVENT_TYPE {
        let ended: GroupActivityEnded = codec::event_payload(event.payload())?;
        let members = ended.members();
        let mut pairs = Vec::new();
        for person in members {
            for counterpart in members {
                if person != counterpart {
                    let increments = by(*person, *counterpart);
                    pairs.push(Change {
                        familiarity: increments.activity_familiarity,
                        regard: increments.activity_regard,
                        activity: true,
                        ..Change::new(*person, *counterpart)
                    });
                }
            }
        }
        return Ok(pairs);
    }
    Ok(Vec::new())
}

/// What the end of a conversation does to regard, `by` giving the world's increments for a pair: the ignored
/// speaker's for the one who never answered, the one left's for whoever walked out on them, and the other's for
/// the one who took leave. An increment of 0 is no contact at all.
fn after_an_ending(
    ended: &ConversationEnded,
    by: &dyn Fn(PersonId, PersonId) -> RelationshipParameters,
) -> Vec<Change> {
    let other = |person: PersonId| {
        if person == ended.speaker() {
            ended.listener()
        } else {
            ended.speaker()
        }
    };
    let closing = match ended.how() {
        Closing::Departed {
            by: leaver,
            walked_out: true,
        } => {
            let left = other(leaver);
            Some((left, leaver, by(left, leaver).departed_regard))
        }
        Closing::Farewell { by: leaver } => {
            let left = other(leaver);
            Some((left, leaver, by(left, leaver).farewell_regard))
        }
        Closing::Departed { .. } | Closing::Silence | Closing::Length | Closing::BegunAnew => None,
    };
    let ignored = ended.unanswered().map(|line| {
        let regard = by(line.speaker, line.addressee).unanswered_regard;
        (line.speaker, line.addressee, regard)
    });
    [closing, ignored]
        .into_iter()
        .flatten()
        .filter(|(_, _, regard)| *regard != 0)
        .map(|(person, counterpart, regard)| Change {
            regard,
            ..Change::new(person, counterpart)
        })
        .collect()
}

/// Applies one change: the edge and the entry together, then the facts a reader can name. A
/// direction the world's list forbids (`acquaint`) is skipped before anything is read or written:
/// no entry, no edge, no fact.
fn apply(
    world: &mut WorldView<'_, RelationshipsSystem>,
    event: &EventEnvelope,
    change: &Change,
) -> Result<Vec<Emission>, KernelError> {
    if change.person == change.counterpart
        || !may_acquaint(
            &world.read(),
            event.place(),
            change.person,
            change.counterpart,
        )
    {
        return Ok(Vec::new());
    }
    let holder = change.person.entity_id();
    let rule = decay_rule(&world.read(), change.person, change.counterpart)
        .map_err(|curve| unknown_curve(event, &curve))?;
    let mut known = world
        .read()
        .component::<Acquaintances>(holder)
        .cloned()
        .unwrap_or_default();
    let (values, new) = known.entry(
        change.counterpart,
        RelationshipValues::met(event.at(), event.id()),
    );
    // The level last stated for this pair is the stored values' (every crossing at a reduction is
    // stated); the contact adds to the values as they read now, faded (`ARC-86`, §5.2, §5.4).
    let before = values.level();
    values.rebase(&rule, event.at());
    values.adjust(change.familiarity, change.regard, event.at());
    if change.exchange {
        values.exchanged();
    }
    if change.activity {
        values.shared_an_activity();
    }
    let after = values.level();
    let forgotten = if new {
        beyond_the_cap(&world.read(), event, change, &mut known)?
    } else {
        Vec::new()
    };
    world.relate(&knows(), holder, change.counterpart.entity_id())?;
    for victim in &forgotten {
        unknow(world, event, holder, *victim)?;
    }
    world.insert(holder, known)?;

    let mut emissions = Vec::new();
    if new {
        emissions.push(fact(
            &world.read(),
            event,
            change,
            &BecameAcquainted::new(change.person, change.counterpart),
        ));
    }
    if before != after {
        emissions.push(fact(
            &world.read(),
            event,
            change,
            &RelationshipChanged::new(change.person, change.counterpart, before, after),
        ));
    }
    for victim in forgotten {
        emissions.push(fact(
            &world.read(),
            event,
            &Change::new(change.person, victim),
            &AcquaintanceForgotten::new(change.person, victim),
        ));
    }
    Ok(emissions)
}

/// The cap (§5.5): with a new acquaintance just formed, evicts from `known` the weakest ties beyond
/// the number the holder keeps, never the one just met; whom, in order.
fn beyond_the_cap(
    world: &WorldRead<'_>,
    event: &EventEnvelope,
    change: &Change,
    known: &mut Acquaintances,
) -> Result<Vec<PersonId>, KernelError> {
    let at_most = known_at_most(world, change.person);
    if known.len() <= at_most {
        return Ok(Vec::new());
    }
    known
        .evict_beyond(
            at_most,
            |counterpart| decay_rule(world, change.person, counterpart),
            event.at(),
            change.counterpart,
        )
        .map_err(|curve| unknown_curve(event, &curve))
}

/// Removes `holder → victim`'s `knows` edge, which every entry has (the edge and the entry are written
/// together); one that is not there is a broken invariant, named.
fn unknow(
    world: &mut WorldView<'_, RelationshipsSystem>,
    event: &EventEnvelope,
    holder: EntityId,
    victim: PersonId,
) -> Result<(), KernelError> {
    let edge = world
        .read()
        .relations_touching(holder)
        .find(|edge| {
            *edge.relation_type() == knows()
                && edge.from() == holder
                && edge.to() == victim.entity_id()
        })
        .cloned();
    match edge {
        Some(edge) if world.unrelate(&edge)? => Ok(()),
        _ => Err(KernelError::FactRefusedByOwner {
            system: RelationshipsSystem::ID,
            event_type: event.event_type().clone(),
            reason: Rejection::System {
                code: EDGELESS,
                detail: Some(format!(
                    "the acquaintance {holder} → {} had no knows edge to remove",
                    victim.entity_id()
                )),
            },
        }),
    }
}

/// The code of [`unknow`]'s refusal.
const EDGELESS: RejectionCode = RejectionCode::from_static("acquaintance-without-edge");

/// The fault a reduction raises for a curve this build does not know, naming it (§5.3): journaled as a
/// fault, never reduced with undecayed values.
fn unknown_curve(event: &EventEnvelope, curve: &CurveName) -> KernelError {
    KernelError::FactRefusedByOwner {
        system: RelationshipsSystem::ID,
        event_type: event.event_type().clone(),
        reason: Rejection::System {
            code: UNKNOWN_CURVE,
            detail: Some(format!(
                "the decay curve '{curve}' is not bundled with relationships nor registered in \
                 this build"
            )),
        },
    }
}

/// The code of [`unknown_curve`]'s refusal.
const UNKNOWN_CURVE: RejectionCode = RejectionCode::from_static("unknown-decay-curve");

/// What `holder` holds about `counterpart`, read now — familiarity and regard faded by the world's
/// decay for the time since their last contact (`ARC-86`) — or [`None`] when `holder` does not know
/// them, or the world names a curve this build does not know (fail closed, as disclosure does).
///
/// The reading a disclosure shows, for Rust readers: tests, and an in-process decision model.
pub fn current(
    world: &WorldRead<'_>,
    holder: PersonId,
    counterpart: PersonId,
) -> Option<RelationshipValues> {
    let stored = world
        .component::<Acquaintances>(holder.entity_id())?
        .of(counterpart)?;
    let rule = decay_rule(world, holder, counterpart).ok()?;
    Some(stored.reading(&rule, world.at()))
}

/// One of this pack's facts about a directed pair: about the person, with both as participants, heard
/// by the two of them (as the world's list routes it), where the fact that caused it happened.
fn fact<E: Event>(
    world: &WorldRead<'_>,
    cause: &EventEnvelope,
    change: &Change,
    payload: &E,
) -> Emission {
    let heard_by = audience(
        world,
        cause.place(),
        &E::EVENT_TYPE,
        change.person,
        change.counterpart,
    );
    let emission = Emission::new::<E>(codec::encode(payload), heard_by)
        .about(vec![change.person.entity_id()])
        .with_participants(vec![
            change.person.entity_id(),
            change.counterpart.entity_id(),
        ]);
    match cause.place() {
        Some(place) => emission.at_place(place),
        None => emission,
    }
}

/// A holder's `Acquaintances` as disclosed to them: the record as it reads now, and beside each tie from
/// before the world its words (`ARC-400`). A tie formed in the world carries none, so its entry is exactly
/// the stored shape.
#[derive(Serialize)]
struct Disclosed<'a> {
    known: Vec<DisclosedTie<'a>>,
}

#[derive(Serialize)]
struct DisclosedTie<'a> {
    counterpart: PersonId,
    values: &'a RelationshipValues,
    #[serde(skip_serializing_if = "Option::is_none")]
    words: Option<mineworld_contracts::Wording>,
}

impl<'a> Disclosed<'a> {
    fn of(now: &'a Acquaintances) -> Self {
        Self {
            known: now
                .known()
                .iter()
                .map(|entry| DisclosedTie {
                    counterpart: entry.counterpart(),
                    values: entry.values(),
                    words: wording::tie(entry.counterpart(), entry.values()),
                })
                .collect(),
        }
    }
}

impl PerceptionProvider for RelationshipsSystem {
    /// A person's `Acquaintances`, **to that person and nobody else** (SD-9, `INV-13`): how Alice
    /// regards Bob is Alice's to know.
    ///
    /// The same record as stored, with each familiarity and regard read at the world's instant —
    /// faded by the world's decay (`ARC-86`, D-FGA-2). A world that configures no decay discloses the
    /// stored values. An entry from before the world also carries its words, written from the values as
    /// they read at that instant, so they follow the tie as it changes. A curve this build does not know withholds the record rather than show
    /// undecayed values (§5.3).
    fn discloses(
        &self,
        world: &WorldRead<'_>,
        observer: EntityId,
        subject: EntityId,
    ) -> Vec<ComponentRecord<Value>> {
        if subject != observer {
            return Vec::new();
        }
        let (Some(known), Ok(holder)) = (
            world.component::<Acquaintances>(observer),
            PersonId::new(observer, EntityType::Person),
        ) else {
            return Vec::new();
        };
        known
            .reading(
                |counterpart| decay_rule(world, holder, counterpart),
                world.at(),
            )
            .map(|now| {
                vec![ComponentRecord::new::<Acquaintances>(
                    observer,
                    codec::to_value(&Disclosed::of(&now)),
                )]
            })
            .unwrap_or_default()
    }
}
