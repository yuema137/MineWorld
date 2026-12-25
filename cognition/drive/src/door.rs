//! Which places a `walk-to` entry matches. Every filter reads what the Person is told: their own home, the
//! tags of places, a shop's sign. **None reads what another place has in stock**: a shop with nothing left
//! is found out by going there (`pr-mt2-drive-occasions.md` D-MT2-8, C1).

use mineworld_contracts::PlaceId;

use crate::serves::WalkTo;
use crate::view::View;

impl WalkTo {
    /// Whether `place` passes every filter, wherever I am. A filter about something I am not told does not
    /// pass.
    pub(crate) fn matches(&self, view: &View, place: PlaceId) -> bool {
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
    pub(crate) fn keeps_me_here(&self, view: &View) -> bool {
        self.stay && view.here.is_some_and(|here| self.matches(view, here))
    }

    /// Whether I stand at such a place now and am refused the food sold here for a reason of my own, which I would
    /// take along to the next. Without this a hungry person with full hands walks between two shops for ever.
    pub(crate) fn no_better_than_here(&self, view: &View) -> bool {
        !view.barred.is_empty() && view.here.is_some_and(|here| self.matches(view, here))
    }

    /// The places it could lead to from here: never the place I am in.
    pub(crate) fn destinations<'a>(&'a self, view: &'a View) -> impl Iterator<Item = PlaceId> + 'a {
        view.reachable
            .iter()
            .copied()
            .filter(|place| view.here != Some(*place) && self.matches(view, *place))
    }
}
