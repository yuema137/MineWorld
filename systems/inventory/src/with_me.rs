//! What a person has with them, as they are told it themself (`DECISIONS.md` `ARC-421`).
//!
//! ```text
//! With me: 2 × {0}, {1} (1 of 3 portions left), {2}.
//! With me: 3 × {0} (one of them with 1 of 3 portions left).
//! With me: {0}, {1} and 3 other kinds.                            what does not fit in one sentence
//! With me: nothing.
//! ```
//!
//! In the order of the kinds' names, whatever they are for: this pack knows no use of a thing, and the first
//! place in a list is a hint.

use mineworld_contracts::{EntityId, EntityType, ItemId, MAX_WORDING_BYTES, WordingRef};
use mineworld_item::ItemKind;
use mineworld_kernel::WorldRead;
use mineworld_presence::OwnLine;
use mineworld_sdk::wording::words;

use crate::component::{Held, Holdings};
use crate::opened::{Opened, OpenedUnits};

const START: &str = "With me: ";

/// Where a kind's name goes in its entry, before the entry is numbered.
const NAME: char = '@';

/// The sentence for `person`; none for whom this is no question: not a person, or not in the world.
pub(crate) fn with_me(world: &WorldRead<'_>, person: EntityId) -> Option<OwnLine> {
    if world.entity(person)?.entity_type() != EntityType::Person {
        return None;
    }
    let opened = world.component::<OpenedUnits>(person);
    let mut kinds: Vec<(&str, ItemId, String)> = world
        .component::<Holdings>(person)
        .map_or(&[][..], Holdings::held)
        .iter()
        .map(|held| {
            let started = opened.and_then(|units| units.of(held.item()));
            (name(world, held.item()), held.item(), entry(held, started))
        })
        .collect();
    kinds.sort_by_key(|(name, item, _)| (*name, *item));
    let (text, listed) = sentence(&kinds);
    let refs = kinds[..listed]
        .iter()
        .map(|(_, item, _)| WordingRef::Kind(item.entity_id().raw().to_string()))
        .collect();
    words(text, refs).map(OwnLine::state::<Holdings>)
}

fn name<'w>(world: &WorldRead<'w>, item: ItemId) -> &'w str {
    world
        .component::<ItemKind>(item.entity_id())
        .map_or("", |kind| kind.name().as_str())
}

/// One kind as the list has it, with [`NAME`] where its name goes.
fn entry(held: &Held, started: Option<&Opened>) -> String {
    let left = started.map(|unit| {
        let (left, of) = (unit.left().get(), unit.of().get());
        format!("{left} of {of} portions left")
    });
    match (held.count(), left) {
        (1, None) => NAME.to_string(),
        (1, Some(left)) => format!("{NAME} ({left})"),
        (count, None) => format!("{count} × {NAME}"),
        (count, Some(left)) => format!("{count} × {NAME} (one of them with {left})"),
    }
}

/// The text, and how many of `kinds` it lists: whole entries while they fit with the ending. The length is that of
/// the sentence as it is read, with the names in it, so that it is one line for its reader too.
fn sentence(kinds: &[(&str, ItemId, String)]) -> (String, usize) {
    if kinds.is_empty() {
        return (format!("{START}nothing."), 0);
    }
    let mut listed = 0;
    let mut text = START.to_owned();
    let mut length = START.len();
    for (index, (name, _, entry)) in kinds.iter().enumerate() {
        let comma = if index == 0 { "" } else { ", " };
        let placed = entry.replace(NAME, &format!("{{{index}}}"));
        let more = comma.len() + placed.len().max(entry.len() - NAME.len_utf8() + name.len());
        if length + more + ending(kinds.len() - index - 1).len() > MAX_WORDING_BYTES {
            break;
        }
        length += more;
        text.push_str(comma);
        text.push_str(&placed);
        listed = index + 1;
    }
    (text + &ending(kinds.len() - listed), listed)
}

fn ending(left_out: usize) -> String {
    match left_out {
        0 => ".".to_owned(),
        1 => " and 1 other kind.".to_owned(),
        many => format!(" and {many} other kinds."),
    }
}
