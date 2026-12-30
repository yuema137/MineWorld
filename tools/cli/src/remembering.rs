//! What the world says about conversation, for the models that drive its seats (`docs/DECISIONS.md` `ARC-423`; `pr-740-own-words.md`).
//!
//! ```text
//! the model      counts at most n remembered lines of one speaker to decide what to say
//!                (`SeatModel::lines_counted`)
//! the world      says how many lines each listener keeps (conversation's `remembered`)
//!                and after which silence a talk is over (`gap`) and how fast people speak, which each model is told
//!                (`SeatModel::in_a_world`)
//! refused        remembered <= n for a seat: the count could never pass its end, so two residents would tell
//!                each other the same thing for ever
//! ```
//!
//! Neither side knows the other, so the host, which reads both, asks here when it resolves the decision list.

use mineworld_contracts::{EntityKey, EntityType, SimDuration, Tags};
use mineworld_conversation::interactions::ConversationParameters;
use mineworld_conversation::{ConversationSystem, SpeakingRates, units};
use mineworld_decision::ResolvedDecisions;
use mineworld_kernel::SystemIdentity;
use mineworld_sdk::interactions::{
    InteractionSection, ParamEntry, Partial, Resolution, Resolved, Role, RoleSubjects,
};
use mineworld_worldpack::WorldPack;

use crate::described;

type Section = Resolved<ConversationSystem>;
type Entry = ParamEntry<Partial<ConversationSystem>>;

/// Every seat of `pack` remembers more lines than what drives it counts; the same list, each seat's model told which
/// silence ends a talk in this world.
///
/// # Errors
///
/// The first seat that does not, by name, with both numbers.
pub fn in_its_world(
    pack: &WorldPack,
    resolved: ResolvedDecisions,
) -> Result<ResolvedDecisions, String> {
    let counted: Vec<_> = resolved
        .seats()
        .iter()
        .filter_map(|seat| Some((&seat.seat, seat.drives.as_ref()?.model())))
        .filter(|(_, model)| model.lines_counted() > 0)
        .collect();
    let talks = pack
        .systems()
        .iter()
        .any(|system| system.id() == ConversationSystem::ID);
    if !talks {
        return Ok(resolved);
    }
    let section = configured(pack)?;
    for (seat, model) in counted {
        let tags = &pack.people()[seat].tags;
        let remembered = least(section.as_ref(), tags, REMEMBERED);
        let counts = model.lines_counted();
        if remembered as usize <= counts {
            let class = section.as_ref().map_or_else(String::new, |section| {
                let class = section.classes.class_of(mineworld_worldpack::Classed {
                    entity_type: EntityType::Person,
                    tags,
                });
                format!(" (class {})", class.as_str())
            });
            return Err(format!(
                "[mineworld] {seat}{class}: '{}' counts {counts} line(s) of one speaker to decide what to \
                 tell them, and this person remembers as few as {remembered}, so they would repeat \
                 themselves for ever. Raise 'remembered' in configure/conversation.yaml above {counts}, or \
                 list fewer 'tells' in the decision list",
                model.id()
            ));
        }
    }
    let rates = SpeakingRates::of(
        &section
            .as_ref()
            .map_or_else(ConversationParameters::default, |section| {
                section.base.parameters.clone()
            }),
    );
    let gap = |seat: &EntityKey| {
        let gap = least(section.as_ref(), &pack.people()[seat].tags, GAP);
        SimDuration::from_seconds(i64::from(gap))
    };
    Ok(resolved.in_a_world(gap, &|line| rates.duration_of(units(line))))
}

/// Conversation's section as `pack` configures it; none when it configures nothing.
fn configured(pack: &WorldPack) -> Result<Option<Section>, String> {
    let written = pack
        .configuration()
        .iter()
        .any(|found| found.owner.id() == ConversationSystem::ID);
    if !written {
        return Ok(None);
    }
    let assembled = pack.assemble().map_err(described)?;
    assembled
        .facts
        .iter()
        .find(|fact| *fact.event_type() == ConversationSystem::CONFIGURED)
        .map(|fact| ConversationSystem::decode(fact.record().payload()))
        .transpose()
        .map_err(|error| format!("[mineworld] conversation's configuration: {error}"))
}

/// One number of conversation's section: how a level states it and how an entry does.
#[derive(Clone, Copy)]
struct Number {
    level: fn(&ConversationParameters) -> u32,
    entry: fn(&Partial<ConversationSystem>) -> Option<u32>,
}

/// How many lines a listener keeps.
const REMEMBERED: Number = Number {
    level: |parameters| u32::from(parameters.remembered),
    entry: |fields| fields.remembered.map(u32::from),
};

/// The silence that ends a conversation, in seconds. The least that can apply is the one a model is told: with a
/// longer one it would take a new talk for the old one and leave it unanswered.
const GAP: Number = Number {
    level: |parameters| parameters.gap,
    entry: |fields| fields.gap,
};

/// The least `number` that can apply to a listener with `tags`, whoever speaks, wherever, and whatever provision is in
/// force.
fn least(section: Option<&Section>, tags: &Tags, number: Number) -> u32 {
    let Some(section) = section else {
        return (number.level)(&ConversationParameters::default());
    };
    core::iter::once(&section.base)
        .chain(section.regions.iter().map(|(_, resolution)| resolution))
        .map(|resolution| least_here(section, resolution, tags, number))
        .min()
        .unwrap_or_default()
}

/// [`least`] at one level: what always applies to this listener, or less where an entry that may apply on top of it
/// says less.
fn least_here(
    section: &Section,
    here: &Resolution<ConversationSystem>,
    tags: &Tags,
    number: Number,
) -> u32 {
    let listener = RoleSubjects::none().with(Role::Target, EntityType::Person, tags);
    // Named by the listener alone (or by nobody): it applies to every line they are told.
    let always = |entry: &&Entry| entry.selectors.matches(&section.classes, &listener);
    let (value, rank) = here
        .scoped
        .iter()
        .filter(always)
        .filter_map(|entry| {
            Some((
                (number.entry)(&entry.fields)?,
                entry.selectors.specificity(),
            ))
        })
        .max_by_key(|(_, rank)| *rank)
        .unwrap_or(((number.level)(&here.parameters), 0));
    // One that also names a speaker, a place or a provision applies to some lines, over what is less specific.
    here.scoped
        .iter()
        .chain(&here.conditional)
        .filter(|entry| entry.selectors.specificity() >= rank)
        .filter(|entry| may_apply(section, entry, tags))
        .filter_map(|entry| (number.entry)(&entry.fields))
        .fold(value, u32::min)
}

/// Whether some line told to a listener with `tags` could be decided by `entry`.
fn may_apply(section: &Section, entry: &Entry, tags: &Tags) -> bool {
    let only_listener = mineworld_sdk::interactions::Selectors::any()
        .with(Role::Target, entry.selectors.of(Role::Target).clone());
    let listener = RoleSubjects::none().with(Role::Target, EntityType::Person, tags);
    only_listener.matches(&section.classes, &listener)
}
