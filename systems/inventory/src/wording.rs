//! How this pack words a thing passing from one holder to another or being used up, for one observer
//! (`docs/DECISIONS.md` `ARC-396`). Who gave, took, put down, picked up or had, and what: never why, which the
//! deciding pack's own fact says.
//!
//! ```text
//! items-transferred   I handed {0} to {1}.  /  {0} handed me {1}.  /  {0} handed {1} to {2}.
//!                     I put {0} down at {1}.  /  {0} put {1} down at {2}.
//!                     I picked {0} up at {1}.  /  {0} picked {1} up at {2}.
//!                     an organization is left out: I was handed {0}.  /  I handed over {0}.
//! items-consumed      I had {0}.  /  {0} had {1}.
//! portion-used        I had a portion of {0}; 2 of 3 are left.  /  {0} had a portion of {1}; …
//!                     the last one: I had the last portion of {0}.  /  {0} had the last portion of {1}.
//! ```
//!
//! A thing is used up at the instant of the act, and a meal goes on after it (`consumption`'s `meal-ended`). So the
//! sentence says that I had it, which is true during the meal and after it, and never that I finished.
//!
//! An organization has no name a person can learn yet (FR-3), so what a shop sold somebody reads "I was handed Bread."
//! beside economy's "I bought Bread for $2.67 at store." More than one of a kind reads "3 × Bread".

use mineworld_contracts::{
    EntityId, EntityRole, EntityType, EventEnvelope, EventRecord, Wording, WordingRef,
};
use mineworld_kernel::WorldRead;
use mineworld_sdk::wording::words;

use crate::event::{ItemsConsumed, ItemsTransferred, PortionUsed};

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

/// This pack's wording of `fact` for `observer`, or `None` for a kind it does not word.
pub(crate) fn fact(
    fact: &EventEnvelope,
    observer: EntityId,
    world: &WorldRead<'_>,
) -> Option<Wording> {
    match fact.event_type().as_str() {
        "items-transferred" => passed(&moved(fact.payload())?, observer, world),
        "items-consumed" => {
            let used: ItemsConsumed = crate::codec::event_payload(fact.payload()).ok()?;
            let many = match used.count() {
                1 => String::new(),
                count => format!("{count} × "),
            };
            had(used.holder(), used.item(), &many, observer, world)
        }
        "portion-used" => {
            let used: PortionUsed = crate::codec::event_payload(fact.payload()).ok()?;
            portion(&used, observer, world)
        }
        _ => None,
    }
}

/// `what` of a thing (`""`, `"2 × "`, `"the last portion of "`) is used up.
fn had(
    holder: EntityId,
    item: mineworld_contracts::ItemId,
    what: &str,
    observer: EntityId,
    world: &WorldRead<'_>,
) -> Option<Wording> {
    let kind = WordingRef::Kind(item.entity_id().raw().to_string());
    match Holder::of(world, holder, observer) {
        Holder::Me => words(format!("I had {what}{{0}}."), vec![kind]),
        Holder::Person(who) => words(format!("{{0}} had {what}{{1}}."), vec![who, kind]),
        Holder::Place(_) | Holder::Unnamed => {
            words(format!("{what}{{0}} was used up."), vec![kind])
        }
    }
}

fn portion(used: &PortionUsed, observer: EntityId, world: &WorldRead<'_>) -> Option<Wording> {
    let (left, of) = (used.left(), used.of().get());
    if left == 0 {
        return had(
            used.holder(),
            used.item(),
            "the last portion of ",
            observer,
            world,
        );
    }
    let kind = WordingRef::Kind(used.item().entity_id().raw().to_string());
    let are = if left == 1 { "is" } else { "are" };
    let rest = format!("{left} of {of} {are} left");
    match Holder::of(world, used.holder(), observer) {
        Holder::Me => words(format!("I had a portion of {{0}}; {rest}."), vec![kind]),
        Holder::Person(who) => words(
            format!("{{0}} had a portion of {{1}}; {rest}."),
            vec![who, kind],
        ),
        Holder::Place(_) | Holder::Unnamed => {
            words(format!("A portion of {{0}} was used; {rest}."), vec![kind])
        }
    }
}

fn passed(moved: &ItemsTransferred, observer: EntityId, world: &WorldRead<'_>) -> Option<Wording> {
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

/// Ada hands Ben one loaf, puts one down, picks one up, has one and a portion of one, for the installed set's
/// wording gate (I-FR-6).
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
        used::<ItemsConsumed>(&serde_json::json!({"count": 1})),
        used::<PortionUsed>(&serde_json::json!({"of": 3, "left": 2})),
    ]
}

/// Ada used some bread: `rest` is what the fact says beside who and what.
fn used<E: mineworld_contracts::Event>(
    rest: &serde_json::Value,
) -> mineworld_sdk::wording::WordingSample {
    use mineworld_contracts::{Visibility, WorldTime};

    let (world, [ada, ben, _, _, bread]) = town();
    let mut payload = rest.clone();
    payload["holder"] = ada.raw().to_string().into();
    payload["item"] = serde_json::json!({"entity": bread.raw().to_string(), "entity_type": "item"});
    mineworld_sdk::wording::WordingSample {
        world,
        fact: mineworld_sdk::wording::sample_fact::<E>(
            serde_json::to_vec(&payload).expect("JSON"),
            WorldTime::from_seconds(12 * 3_600),
            Visibility::Participants,
            vec![ada],
            vec![ada],
        ),
        actor: ada,
        other: ben,
        perspectives_differ: true,
    }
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

    /// What was used up, and how much of an opened one is left, true at the act and after the meal.
    #[test]
    fn what_was_used_up_and_what_is_left() {
        let text = |sample: mineworld_sdk::wording::WordingSample, observer: EntityId| {
            let read = sample.world.read();
            let wording = fact(&sample.fact, observer, &read).expect("worded");
            wording.text().to_owned()
        };
        let ada = town().1[0];
        let ben = town().1[1];
        let eaten = |count: u32| used::<ItemsConsumed>(&serde_json::json!({"count": count}));
        let opened = |left: u32| used::<PortionUsed>(&serde_json::json!({"of": 3, "left": left}));
        assert_eq!(text(eaten(1), ada), "I had {0}.");
        assert_eq!(text(eaten(2), ada), "I had 2 × {0}.");
        assert_eq!(text(eaten(1), ben), "{0} had {1}.");
        assert_eq!(
            text(opened(2), ada),
            "I had a portion of {0}; 2 of 3 are left."
        );
        assert_eq!(
            text(opened(1), ada),
            "I had a portion of {0}; 1 of 3 is left."
        );
        assert_eq!(text(opened(0), ada), "I had the last portion of {0}.");
        assert_eq!(
            text(opened(2), ben),
            "{0} had a portion of {1}; 2 of 3 are left."
        );
    }
}
