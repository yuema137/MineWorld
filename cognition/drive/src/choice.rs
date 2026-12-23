//! The decision list: `V` → one act, or nothing (`docs/MODULE_SPEC.md` §5.1).
//!
//! ```text
//! asleep                         nothing: a sleeper decides nothing; their alarm or their body wakes them
//! motives at or past act_from,   band descending, then precedence
//!   what I am doing serves m     stop unless this motive is `keep_margin_bands` stronger than m
//!   I await an answer            stop at a motive ordered after `invite`'s; in `invite`'s, stop at `invite`
//!   a place to `stay` in, here    stay: nothing after it in this list, and no weaker motive, is tried
//!   the first entry offered      do it; ties by a hash of (seed, person, option), which holds no instant
//! nothing chosen                 stop a walk into a shop that has closed; else nothing
//! ```

use core::cmp::Reverse;

use mineworld_contracts::{EntityId, ItemId, PlaceId};
use mineworld_decision::{Seed, mix};
use mineworld_group_activity::ActivityKind;

use crate::motive::Motive;
use crate::parameters::Choice;
use crate::serves::Entry;
use crate::view::View;

/// What was chosen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Act {
    /// An offer the world stated whole.
    Offered {
        /// Its action type.
        act: String,
        /// Its target.
        target: Option<EntityId>,
        /// The kind it names.
        item: Option<ItemId>,
    },
    /// Invite somebody to do something.
    Invite {
        /// Whom.
        to: EntityId,
        /// To do what.
        kind: ActivityKind,
    },
    /// Walk to a place.
    WalkTo(PlaceId),
    /// Stop walking.
    Stop,
}

/// This model's salt: "drive" in ASCII, so its choices are independent of every other model's draws.
const DRIVE_SALT: u64 = 0x64_7269_7665;

/// Where a motive stands: a smaller key is acted on first.
type Rank = (Reverse<u8>, usize);

/// What `view`'s Person does under `choice`.
pub fn choose(choice: &Choice, seed: Seed, me: EntityId, view: &View) -> Option<Act> {
    if view.asleep {
        return None;
    }
    chosen(choice, seed, me, view).or_else(|| {
        // The sign turned while I walked, and there is nothing else to do: I do not walk in.
        let closed = view
            .heading
            .is_some_and(|to| view.shops.get(&to) == Some(&false));
        closed.then_some(Act::Stop)
    })
}

fn chosen(choice: &Choice, seed: Seed, me: EntityId, view: &View) -> Option<Act> {
    let engaged = engaged(choice, view);
    let awaiting = awaiting(choice, view);
    for (motive, band) in candidates(choice, view) {
        if engaged.is_some_and(|with| band < with.saturating_add(choice.keep_margin_bands)) {
            return None;
        }
        let asking = awaiting == Some(motive);
        if let Some(asker) = awaiting
            && rank(choice, view, motive) > rank(choice, view, asker)
        {
            return None;
        }
        for entry in choice.serves.of(motive) {
            if asking && matches!(entry, Entry::Invite(_)) {
                return None;
            }
            if matches!(entry, Entry::WalkTo(filters) if filters.keeps_me_here(view)) {
                return None;
            }
            if let Some(act) = option(entry, seed, me, view) {
                return Some(act);
            }
        }
    }
    None
}

fn rank(choice: &Choice, view: &View, motive: Motive) -> Rank {
    let place = choice.precedence.iter().position(|named| *named == motive);
    (
        Reverse(view.bands.of(motive).unwrap_or(0)),
        place.unwrap_or(usize::MAX),
    )
}

/// The motives to act on, strongest first.
fn candidates(choice: &Choice, view: &View) -> Vec<(Motive, u8)> {
    let mut found: Vec<(Motive, u8)> = Motive::ALL
        .into_iter()
        .filter_map(|motive| view.bands.of(motive).map(|band| (motive, band)))
        .filter(|(motive, band)| band >= choice.act_from.of(*motive))
        .collect();
    found.sort_by_key(|(motive, _)| rank(choice, view, *motive));
    found
}

/// The band of the strongest motive that something I am doing serves.
fn engaged(choice: &Choice, view: &View) -> Option<u8> {
    let serves = |test: &dyn Fn(&Entry) -> bool| {
        Motive::ALL
            .into_iter()
            .filter(|motive| choice.serves.of(*motive).iter().any(test))
            .filter_map(|motive| *view.bands.of(motive))
            .max()
    };
    let together = |entry: &Entry| {
        matches!(
            entry.act(),
            "accept-invitation" | "join-group-activity" | "invite"
        )
    };
    let mut doing = Vec::new();
    if view.taking_part || view.conversing {
        doing.push(serves(&together));
    }
    if let Some(to) = view.heading {
        doing.push(serves(
            &|entry| matches!(entry, Entry::WalkTo(filters) if filters.matches(view, to)),
        ));
    }
    doing.into_iter().flatten().max()
}

/// The motive that has me waiting for an answer: the strongest whose list holds `invite`.
fn awaiting(choice: &Choice, view: &View) -> Option<Motive> {
    if !view.waiting() {
        return None;
    }
    Motive::ALL
        .into_iter()
        .filter(|motive| view.bands.of(*motive).is_some())
        .filter(|motive| {
            let entries = choice.serves.of(*motive);
            entries
                .iter()
                .any(|entry| matches!(entry, Entry::Invite(_)))
        })
        .min_by_key(|motive| rank(choice, view, *motive))
}

/// The option `entry` names that is open to me now, if any.
fn option(entry: &Entry, seed: Seed, me: EntityId, view: &View) -> Option<Act> {
    match entry {
        Entry::Offered(act) => {
            let feeding = matches!(act.as_str(), "eat" | "drink");
            offered(act, seed, me, view, |item| {
                !feeding || item.is_some_and(|item| view.nourishing.contains(&item))
            })
        }
        Entry::Buy => offered("buy", seed, me, view, |item| {
            item.is_some_and(|item| view.nourishing.contains(&item))
        }),
        Entry::Invite(kind) => {
            let free = view
                .offers
                .iter()
                .filter(|offer| offer.act == "invite")
                .filter_map(|offer| offer.target)
                .filter(|person| !view.asked.contains_key(person));
            first(seed, me, free, |person| person.raw()).map(|to| Act::Invite {
                to,
                kind: kind.clone(),
            })
        }
        Entry::WalkTo(filters) => {
            view.offers.iter().find(|offer| offer.act == "walk-to")?;
            first(seed, me, filters.destinations(view), |place| {
                place.entity_id().raw()
            })
            .map(Act::WalkTo)
        }
    }
}

/// The offer of `act` to take: complete, and naming a kind that passes.
fn offered(
    act: &str,
    seed: Seed,
    me: EntityId,
    view: &View,
    passes: impl Fn(Option<ItemId>) -> bool,
) -> Option<Act> {
    let open = view
        .offers
        .iter()
        .filter(|offer| offer.act == act && offer.complete && passes(offer.item));
    first(seed, me, open, |offer| {
        let kind = offer.item.map_or(0, |item| item.entity_id().raw());
        mix(offer.target.map_or(0, EntityId::raw), kind)
    })
    .map(|offer| Act::Offered {
        act: offer.act.clone(),
        target: offer.target,
        item: offer.item,
    })
}

/// The option with the smallest hash of (seed, person, option key). **No instant is in the key**, so the same
/// person faced with the same options chooses alike whenever they are asked.
fn first<T>(
    seed: Seed,
    me: EntityId,
    options: impl Iterator<Item = T>,
    key: impl Fn(&T) -> u64,
) -> Option<T> {
    let mine = mix(seed.raw() ^ DRIVE_SALT, me.raw());
    options.min_by_key(|option| {
        let key = key(option);
        (mix(mine, key), key)
    })
}
