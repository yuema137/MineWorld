//! How this pack words a thing passing from one holder to another, for one observer (`docs/DECISIONS.md` `ARC-396`).
//! Who gave, took, put down or picked up, and what: never why, which the deciding pack's own fact says.
//!
//! ```text
//! items-transferred   I handed {0} to {1}.  /  {0} handed me {1}.  /  {0} handed {1} to {2}.
//!                     I put {0} down at {1}.  /  {0} put {1} down at {2}.
//!                     I picked {0} up at {1}.  /  {0} picked {1} up at {2}.
//!                     an organization is left out: I was handed {0}.  /  I handed over {0}.
//! ```
//!
//! An organization has no name a person can learn yet (FR-3), so what a shop sold somebody reads "I was handed Bread."
//! beside economy's "I bought Bread for $2.67 at store." More than one of a kind reads "3 × Bread".

use mineworld_contracts::{
    EntityId, EntityRole, EntityType, EventEnvelope, EventRecord, Wording, WordingRef,
};
use mineworld_kernel::WorldRead;
use mineworld_sdk::wording::words;

use crate::event::ItemsTransferred;

fn moved(record: &EventRecord) -> Option<ItemsTransferred> {
    serde_json::from_slice(record.payload_for::<ItemsTransferred>().ok()?).ok()
}

/// A holder, as a sentence can speak of them.
enum Holder {
    Me,
    Person(WordingRef),
    Place(WordingRef),
    /// An organization, or an entity the world no longer holds.
    Unnamed,
}

impl Holder {
    fn of(world: &WorldRead<'_>, id: EntityId, observer: EntityId) -> Self {
        if id == observer {
            return Self::Me;
        }
        let named = |role| WordingRef::Entity { id, role };
        match world.entity(id).map(|entity| entity.entity_type()) {
            Some(EntityType::Person) => Self::Person(named(EntityRole::Person)),
            Some(EntityType::Place) => Self::Place(named(EntityRole::Place)),
            _ => Self::Unnamed,
        }
    }
}

/// This pack's wording of `fact` for `observer`, or `None` for a kind it does not word yet (FR-2).
pub(crate) fn fact(
    fact: &EventEnvelope,
    observer: EntityId,
    world: &WorldRead<'_>,
) -> Option<Wording> {
    if fact.event_type().as_str() != "items-transferred" {
        return None;
    }
    let moved = moved(fact.payload())?;
    let kind = WordingRef::Kind(moved.item().entity_id().raw().to_string());
    // `{n}` as the thing it is, with how many where it is not one.
    let thing = |n: usize| match moved.count() {
        1 => format!("{{{n}}}"),
        many => format!("{many} × {{{n}}}"),
    };
    let (first, second) = (thing(0), thing(1));
    let from = Holder::of(world, moved.from(), observer);
    let to = Holder::of(world, moved.to(), observer);
    match (from, to) {
        (Holder::Me, Holder::Person(to)) => {
            words(format!("I handed {first} to {{1}}."), vec![kind, to])
        }
        (Holder::Me, Holder::Place(to)) => {
            words(format!("I put {first} down at {{1}}."), vec![kind, to])
        }
        (Holder::Me, _) => words(format!("I handed over {first}."), vec![kind]),
        (Holder::Person(from), Holder::Me) => {
            words(format!("{{0}} handed me {second}."), vec![from, kind])
        }
        (Holder::Place(from), Holder::Me) => {
            words(format!("I picked {first} up at {{1}}."), vec![kind, from])
        }
        (_, Holder::Me) => words(format!("I was handed {first}."), vec![kind]),
        (Holder::Person(from), Holder::Person(to)) => words(
            format!("{{0}} handed {second} to {{2}}."),
            vec![from, kind, to],
        ),
        (Holder::Person(from), Holder::Place(to)) => words(
            format!("{{0}} put {second} down at {{2}}."),
            vec![from, kind, to],
        ),
        (Holder::Place(from), Holder::Person(to)) => words(
            format!("{{0}} picked {second} up at {{2}}."),
            vec![to, kind, from],
        ),
        (Holder::Person(from), Holder::Unnamed) => {
            words(format!("{{0}} handed over {second}."), vec![from, kind])
        }
        (_, Holder::Person(to)) => words(format!("{{0}} was handed {second}."), vec![to, kind]),
        (_, _) => words(format!("{first} changed hands."), vec![kind]),
    }
}

/// Ada hands Ben one loaf, puts one down and picks one up, for the installed set's wording gate (I-FR-6).
pub(crate) fn samples() -> Vec<mineworld_sdk::wording::WordingSample> {
    let sample = |holders: fn([EntityId; 5]) -> (EntityId, EntityId)| {
        let (world, town) = town();
        let (from, to) = holders(town);
        let [ada, ben, _, _, bread] = town;
        mineworld_sdk::wording::WordingSample {
            world,
            fact: handed(from, to, bread, 1),
            actor: ada,
            other: ben,
            perspectives_differ: true,
        }
    };
    vec![
        sample(|[ada, ben, ..]| (ada, ben)),
        sample(|[ada, _, kitchen, ..]| (ada, kitchen)),
        sample(|[ada, _, kitchen, ..]| (kitchen, ada)),
    ]
}

/// Ada, Ben, a kitchen, a shop's operator and bread, in a world with no state.
fn town() -> (mineworld_kernel::World, [EntityId; 5]) {
    let mut world = mineworld_kernel::World::new();
    let made = [
        ("ada", EntityType::Person),
        ("ben", EntityType::Person),
        ("kitchen", EntityType::Place),
        ("operator", EntityType::Organization),
        ("bread", EntityType::Item),
    ]
    .map(|(key, kind)| {
        let key = mineworld_contracts::EntityKey::new(key).expect("a key");
        world.create_entity(key, kind).expect("an entity")
    });
    (world, made)
}

fn handed(from: EntityId, to: EntityId, item: EntityId, count: u32) -> EventEnvelope {
    use mineworld_contracts::{ItemId, Visibility, WorldTime};

    let item = ItemId::new(item, EntityType::Item).expect("an item");
    mineworld_sdk::wording::sample_fact::<ItemsTransferred>(
        crate::codec::encode(&ItemsTransferred::new(from, to, item, count)),
        WorldTime::from_seconds(11 * 3_600),
        Visibility::Participants,
        vec![from, to],
        vec![from, to],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every pair of holders, as each observer reads it.
    #[test]
    fn who_gave_took_put_down_or_picked_up_and_what() {
        let (world, [ada, ben, kitchen, operator, bread]) = town();
        let read = world.read();
        let words = |from, to, count, observer| {
            let wording = fact(&handed(from, to, bread, count), observer, &read).expect("worded");
            assert!(
                wording
                    .refs()
                    .contains(&WordingRef::Kind(bread.raw().to_string())),
                "{wording} names the thing"
            );
            wording.text().to_owned()
        };
        let cid = EntityId::from_raw(99);
        for (from, to, observer, expected) in [
            (ada, ben, ada, "I handed {0} to {1}."),
            (ada, ben, ben, "{0} handed me {1}."),
            (ada, ben, cid, "{0} handed {1} to {2}."),
            (ada, kitchen, ada, "I put {0} down at {1}."),
            (ada, kitchen, ben, "{0} put {1} down at {2}."),
            (kitchen, ada, ada, "I picked {0} up at {1}."),
            (kitchen, ada, ben, "{0} picked {1} up at {2}."),
            (operator, ada, ada, "I was handed {0}."),
            (operator, ada, ben, "{0} was handed {1}."),
            (ada, operator, ada, "I handed over {0}."),
            (ada, operator, ben, "{0} handed over {1}."),
        ] {
            assert_eq!(words(from, to, 1, observer), expected);
        }
        assert_eq!(words(ada, ben, 3, ada), "I handed 3 × {0} to {1}.");
        assert_eq!(words(ada, ben, 3, ben), "{0} handed me 3 × {1}.");
    }
}
