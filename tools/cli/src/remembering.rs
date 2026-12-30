//! Refuses a world in which somebody remembers too few lines for what drives them (`docs/DECISIONS.md`
//! `ARC-420`; `pr-740-own-words.md`).
//!
//! ```text
//! the model      counts at most n remembered lines of one speaker to decide what to say
//!                (`SeatModel::lines_counted`)
//! the world      says how many lines each listener keeps (conversation's `remembered`)
//! refused        remembered <= n for a seat: the count could never pass its end, so two residents would tell
//!                each other the same thing for ever
//! ```
//!
//! Neither side knows the other, so the host, which reads both, asks here when it resolves the decision list.

use mineworld_contracts::{EntityType, Tags};
use mineworld_conversation::ConversationSystem;
use mineworld_conversation::interactions::ConversationParameters;
use mineworld_decision::ResolvedDecisions;
use mineworld_kernel::SystemIdentity;
use mineworld_sdk::interactions::{
    InteractionSection, ParamEntry, Partial, Resolution, Resolved, Role, RoleSubjects,
};
use mineworld_worldpack::WorldPack;

use crate::described;

type Section = Resolved<ConversationSystem>;
type Entry = ParamEntry<Partial<ConversationSystem>>;

/// Every seat of `pack` remembers more lines than what drives it counts.
///
/// # Errors
///
/// The first seat that does not, by name, with both numbers.
pub fn check(pack: &WorldPack, resolved: &ResolvedDecisions) -> Result<(), String> {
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
    if counted.is_empty() || !talks {
        return Ok(());
    }
    let section = configured(pack)?;
    for (seat, model) in counted {
        let tags = &pack.people()[seat].tags;
        let remembered = fewest_remembered(section.as_ref(), tags);
        let counts = model.lines_counted();
        if remembered <= counts {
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
    Ok(())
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

/// The fewest lines a listener with `tags` can come to keep, whoever speaks, wherever, and whatever provision is
/// in force.
fn fewest_remembered(section: Option<&Section>, tags: &Tags) -> usize {
    let Some(section) = section else {
        return usize::from(ConversationParameters::default().remembered);
    };
    core::iter::once(&section.base)
        .chain(section.regions.iter().map(|(_, resolution)| resolution))
        .map(|resolution| usize::from(fewest_here(section, resolution, tags)))
        .min()
        .unwrap_or_default()
}

/// [`fewest_remembered`] at one level: what always applies to this listener, or less where an entry that may
/// apply on top of it says less.
fn fewest_here(section: &Section, here: &Resolution<ConversationSystem>, tags: &Tags) -> u16 {
    let listener = RoleSubjects::none().with(Role::Target, EntityType::Person, tags);
    let sets = |entry: &&Entry| entry.fields.remembered.is_some();
    // Named by the listener alone (or by nobody): it applies to every line they are told.
    let always = |entry: &&Entry| entry.selectors.matches(&section.classes, &listener);
    let (value, rank) = here
        .scoped
        .iter()
        .filter(sets)
        .filter(always)
        .filter_map(|entry| Some((entry.fields.remembered?, entry.selectors.specificity())))
        .max_by_key(|(_, rank)| *rank)
        .unwrap_or((here.parameters.remembered, 0));
    // One that also names a speaker, a place or a provision applies to some lines, over what is less specific.
    here.scoped
        .iter()
        .chain(&here.conditional)
        .filter(|entry| entry.selectors.specificity() >= rank)
        .filter(|entry| may_apply(section, entry, tags))
        .filter_map(|entry| entry.fields.remembered)
        .fold(value, u16::min)
}

/// Whether some line told to a listener with `tags` could be decided by `entry`.
fn may_apply(section: &Section, entry: &Entry, tags: &Tags) -> bool {
    let only_listener = mineworld_sdk::interactions::Selectors::any()
        .with(Role::Target, entry.selectors.of(Role::Target).clone());
    let listener = RoleSubjects::none().with(Role::Target, EntityType::Person, tags);
    only_listener.matches(&section.classes, &listener)
}
