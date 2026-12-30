//! Which places a `walk-to` entry matches. Every filter reads what the Person is told: their own home, the
//! tags of places, a shop's sign. **None reads what another place has in stock**: a shop with nothing left
//! is found out by going there (`pr-mt2-drive-occasions.md` D-MT2-8, C1), and remembered where people remember it.
//!
//! In a list that buys, an entry leads to no shop that has nothing for me as far as I know (`ARC-420`): where to go,
//! whether I am already there, and what my present walk is for. In every other list the same shop is still a place to be.

use mineworld_contracts::PlaceId;

use crate::serves::{Entry, WalkTo};
use crate::view::View;

impl WalkTo {
    /// Whether `place` passes every filter of this entry of `list`, wherever I am. A filter about something I am not told
    /// does not pass.
    pub(crate) fn matches(&self, list: &[Entry], view: &View, place: PlaceId) -> bool {
        if view.nothing_for_me.contains(&place) && list.contains(&Entry::Buy) {
            return false;
        }
        let sign = view.shops.get(&place).copied();
        let shop_only = self.home.is_none() && self.tags.is_empty();
        (self.home.is_none() || view.home == Some(place))
            && (self.tags.is_empty()
                || view
                    .tags
                    .get(&place)
                    .is_some_and(|tags| self.tags.iter().any(|tag| tags.contains(tag))))
            && (self.shop.is_none() || sign.unwrap_or(!shop_only))
    }

    /// Whether I am where this entry has me stay. When the place stops matching, as a café that closes does, I
    /// no longer am.
    pub(crate) fn keeps_me_here(&self, list: &[Entry], view: &View) -> bool {
        self.stay && self.matches_here(list, view)
    }

    /// Whether I am at a place this entry would lead me to.
    pub(crate) fn matches_here(&self, list: &[Entry], view: &View) -> bool {
        view.here.is_some_and(|here| self.matches(list, view, here))
    }

    /// The places it could lead to from here: never the place I am in.
    pub(crate) fn destinations<'a>(
        &'a self,
        list: &'a [Entry],
        view: &'a View,
    ) -> impl Iterator<Item = PlaceId> + 'a {
        view.reachable
            .iter()
            .copied()
            .filter(|place| view.here != Some(*place) && self.matches(list, view, *place))
    }
}
