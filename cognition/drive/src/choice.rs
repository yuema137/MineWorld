//! The decision list: `V` → one act, or nothing (`docs/MODULE_SPEC.md` §5.1).
//!
//! ```text
//! asleep                         nothing: a sleeper decides nothing; their alarm or their body wakes them
//! motives at or past act_from,   band descending, then precedence
//!   what I am doing serves m     stop unless this motive is `keep_margin_bands` stronger than m; an
//!                                invitation that serves m too is accepted first
//!   I await an answer            stop at a motive ordered after `invite`'s; in `invite`'s, stop at `invite`
//!   a place to `stay` in, here    nothing after it in this list is tried; a weaker motive is, but not its walks
//!   where an entry's walk leads   I try its other places, then as above: the stronger motive would bring a walk for a
//!                                weaker one back here
//!   nothing for me there         a list that buys leads to no shop where I found nothing I could eat and pay for, until
//!                                it opens again, its sign announces goods, or I have the money (`ARC-424`)
//!   my hands are full            a list that buys walks nowhere: no shop could sell me anything
//!   the first entry offered      do it; of several foods the one that takes away most hunger; ties by a hash of
//!                                (seed, person, option), which holds no instant
//! nothing chosen                 stop a walk into a shop that has closed, or to company I have found on the
//!                                way; else accept an invitation I hold, if no motive is at or past its act_from, I
//!                                do nothing for another one, and I would rather have more company than less
//!                                (`takes_company_from`); else decline it; else nothing
//! ```

use core::cmp::Reverse;

use mineworld_contracts::{EntityId, ItemId, PlaceId};
use mineworld_decision::{Seed, mix};
use mineworld_group_activity::ActivityKind;

use crate::motive::Motive;
use crate::parameters::{Choice, Unwanted};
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
    /// Walk up to somebody here.
    Approach(EntityId),
    /// Walk to a place.
    WalkTo(PlaceId),
    /// Stop walking.
    Stop,
}

/// The act that takes an invitation up.
pub(crate) const ACCEPT: &str = "accept-invitation";

/// This model's salt: "drive" in ASCII, so its choices are independent of every other model's draws.
const DRIVE_SALT: u64 = 0x64_7269_7665;

/// Where a motive stands: a smaller key is acted on first.
type Rank = (Reverse<u8>, usize);

/// What `view`'s Person does under `choice`.
pub fn choose(choice: &Choice, seed: Seed, me: EntityId, view: &View) -> Option<Act> {
    if view.asleep {
        return None;
    }
    chosen(choice, seed, me, view)
        .or_else(|| pointless_walk(choice, view).then_some(Act::Stop))
        .or_else(|| welcome(choice, seed, me, view))
        .or_else(|| declined(choice, seed, me, view))
}

/// Whether nothing is left to walk for: the sign turned while I walked, and I do not walk in; or I walked to
/// find company and am in company.
fn pointless_walk(choice: &Choice, view: &View) -> bool {
    let closed = view
        .heading
        .is_some_and(|to| view.shops.get(&to) == Some(&false));
    let found = view.taking_part
        && walk_serves(choice, view).is_some_and(|motive| {
            choice
                .serves
                .of(motive)
                .iter()
                .any(|entry| entry.act() == ACCEPT)
        });
    closed || found
}

/// An invitation I hold and take although I would not have looked for company: nothing else has me, and my wish for
/// company is at `takes_company_from`. It says nothing about who asked, nor how often.
fn welcome(choice: &Choice, seed: Seed, me: EntityId, view: &View) -> Option<Act> {
    let taken_up = choice
        .serves
        .company
        .iter()
        .any(|entry| entry.act() == ACCEPT);
    let elsewhere = walk_serves(choice, view).is_some_and(|motive| motive != Motive::Company);
    let free = candidates(choice, view).is_empty() && !view.taking_part && !elsewhere;
    (taken_up && free && view.company_is_welcome)
        .then(|| offered(ACCEPT, seed, me, view, |_| true))?
}

/// An invitation I hold and have not taken: nothing in my list took it, so I do not want company now, or
/// something more pressing has me. It says nothing about who asked, nor how often.
fn declined(choice: &Choice, seed: Seed, me: EntityId, view: &View) -> Option<Act> {
    if choice.unwanted_invitations == Unwanted::Ignore {
        return None;
    }
    offered("decline-invitation", seed, me, view, |_| true)
}

fn chosen(choice: &Choice, seed: Seed, me: EntityId, view: &View) -> Option<Act> {
    let engaged = engaged(choice, view);
    let awaiting = awaiting(choice, view);
    let mut staying = false;
    for (motive, band) in candidates(choice, view) {
        if let Some((doing, with)) = engaged
            && band < with.saturating_add(choice.keep_margin_bands)
        {
            let joins = with >= *choice.act_from.of(doing)
                && choice
                    .serves
                    .of(doing)
                    .iter()
                    .any(|entry| entry.act() == ACCEPT);
            return joins.then(|| offered(ACCEPT, seed, me, view, |_| true))?;
        }
        let asking = awaiting == Some(motive);
        if let Some(asker) = awaiting
            && rank(choice, view, motive) > rank(choice, view, asker)
        {
            return None;
        }
        let list = choice.serves.of(motive);
        for entry in list {
            if asking && matches!(entry, Entry::Invite(_)) {
                return None;
            }
            if let Entry::WalkTo(filters) = entry {
                if list.contains(&Entry::Buy) && view.hands_full {
                    continue; // no shop can serve this want, and I know it here: it leads nowhere
                }
                staying |= filters.keeps_me_here(list, view);
                if staying {
                    break;
                }
                // Here, where this entry would lead: from outside it would bring me back, so nothing I want less, or
                // less directly, may walk me away. Without this I pass the door for ever.
                staying = filters.matches_here(list, view);
            }
            if let Some(act) = option(entry, list, seed, me, view) {
                return Some(act);
            }
        }
    }
    None
}

/// Of each want whose list buys: whether I act on it and know of nothing that could serve it now (`ARC-424`). No entry offers
/// anything, and I am not in a shop I have yet to look round. A sleeper acts on nothing.
pub fn outlook(
    choice: &Choice,
    seed: Seed,
    me: EntityId,
    view: &View,
) -> Vec<(Motive, Option<bool>)> {
    let acting = candidates(choice, view);
    // Whoever eats is offered no second bite meanwhile.
    let holding = view
        .held
        .keys()
        .any(|item| view.nourishing.contains_key(item));
    Motive::ALL
        .into_iter()
        .filter(|motive| choice.serves.of(*motive).contains(&Entry::Buy))
        .map(|motive| {
            let list = choice.serves.of(motive);
            let served = |entry: &Entry| {
                option(entry, list, seed, me, view).is_some()
                    || matches!(entry, Entry::WalkTo(filters) if filters.matches_here(list, view))
            };
            let acts = !view.asleep && acting.iter().any(|(wanted, _)| *wanted == motive);
            let nowhere = acts && !holding && !list.iter().any(served);
            (motive, view.shops_have_signs.then_some(nowhere))
        })
        .collect()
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

/// The strongest motive that something I am doing serves, and its band.
fn engaged(choice: &Choice, view: &View) -> Option<(Motive, u8)> {
    let together = (view.taking_part || view.conversing)
        .then(|| {
            strongest(choice, view, |_, entry| {
                matches!(entry.act(), ACCEPT | "join-group-activity" | "invite")
            })
        })
        .flatten();
    let doing = [together, walk_serves(choice, view)];
    let motive = doing
        .into_iter()
        .flatten()
        .min_by_key(|motive| rank(choice, view, *motive))?;
    Some((motive, (*view.bands.of(motive))?))
}

/// The strongest motive my walk serves: the one that would choose where, or to whom, it goes.
fn walk_serves(choice: &Choice, view: &View) -> Option<Motive> {
    strongest(choice, view, |list, entry| match entry {
        Entry::WalkTo(filters) => view
            .heading
            .is_some_and(|to| filters.matches(list, view, to)),
        Entry::Approach => view.approaching.is_some(),
        _ => false,
    })
}

/// The strongest motive I have whose list holds an entry that passes `test`.
fn strongest(
    choice: &Choice,
    view: &View,
    test: impl Fn(&[Entry], &Entry) -> bool,
) -> Option<Motive> {
    Motive::ALL
        .into_iter()
        .filter(|motive| view.bands.of(*motive).is_some())
        .filter(|motive| {
            let list = choice.serves.of(*motive);
            list.iter().any(|entry| test(list, entry))
        })
        .min_by_key(|motive| rank(choice, view, *motive))
}

/// The motive that has me waiting for an answer: the strongest whose list holds `invite`.
fn awaiting(choice: &Choice, view: &View) -> Option<Motive> {
    if !view.waiting() {
        return None;
    }
    strongest(choice, view, |_, entry| matches!(entry, Entry::Invite(_)))
}

/// The option `entry` of `list` names that is open to me now, if any.
fn option(entry: &Entry, list: &[Entry], seed: Seed, me: EntityId, view: &View) -> Option<Act> {
    match entry {
        Entry::Offered(act) if matches!(act.as_str(), "eat" | "drink") => {
            most_filling(act, seed, me, view)
        }
        Entry::Offered(act) => offered(act, seed, me, view, |_| true),
        Entry::PickUp | Entry::Buy => most_filling(entry.act(), seed, me, view),
        Entry::MakeRoom if view.hands_full && a_free_hand_would_feed_me(list, view) => {
            let held = |item| view.held.get(&item).copied().unwrap_or(0);
            let open = view.offers.iter().filter(|offer| offer.act == "put-down");
            let most = open
                .filter(|offer| offer.complete)
                .filter_map(|offer| offer.item)
                .filter(|item| !view.nourishing.contains_key(item))
                .map(held)
                .max()?;
            offered("put-down", seed, me, view, |item| {
                item.is_some_and(|item| !view.nourishing.contains_key(&item) && held(item) == most)
            })
        }
        Entry::MakeRoom => None,
        Entry::Invite(kind) => {
            let free = view
                .offers
                .iter()
                .filter(|offer| offer.act == "invite")
                .filter_map(|offer| offer.target)
                .filter(|person| {
                    !view.asked.contains_key(person) && !view.sleeping.contains(person)
                });
            first(seed, me, free, |person| person.raw()).map(|to| Act::Invite {
                to,
                kind: kind.clone(),
            })
        }
        Entry::Approach => {
            view.offers.iter().find(|offer| offer.act == "walk-to")?;
            let free = view.out_of_reach.iter().copied().filter(|person| {
                !view.asked.contains_key(person) && !view.sleeping.contains(person)
            });
            first(seed, me, free, |person| person.raw()).map(Act::Approach)
        }
        Entry::WalkTo(filters) => {
            view.offers.iter().find(|offer| offer.act == "walk-to")?;
            first(seed, me, filters.destinations(list, view), |place| {
                place.entity_id().raw()
            })
            .map(Act::WalkTo)
        }
    }
}

/// Whether food waits for a free hand: some shop is open, or some lies here and my list takes it.
fn a_free_hand_would_feed_me(list: &[Entry], view: &View) -> bool {
    view.shops.values().any(|open| *open) || (view.food_lies_here && list.contains(&Entry::PickUp))
}

/// The offer of `act` for the food that takes away most hunger, by what my own record says of each kind.
fn most_filling(act: &str, seed: Seed, me: EntityId, view: &View) -> Option<Act> {
    let fills = |item: Option<ItemId>| view.nourishing.get(&item?).copied();
    let most = view
        .offers
        .iter()
        .filter(|offer| offer.act == act && offer.complete)
        .filter_map(|offer| fills(offer.item))
        .max()?;
    offered(act, seed, me, view, |item| fills(item) == Some(most))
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
