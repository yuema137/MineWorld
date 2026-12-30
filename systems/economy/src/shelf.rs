//! What a person sees on a shop's shelf: `goods-seen` (`ARC-424`; `pr-drive-remembers-shops.md` §4.2), stated only
//! where `configure/economy.yaml` switches `goods_seen` on.
//!
//! ```text
//! somebody enters an open shop          to them: what they could buy there
//! what is on sale changes               to everybody inside an open shop who may buy there: the last one is sold,
//!                                       goods arrive, a price is another one
//! the shop opens, or its goods are due   to everybody who was already inside, for whom nothing else says it
//! ```
//!
//! One `shelf` Process for each shop holds what is on sale there, so that a change is told from a fact that changes
//! nothing (the second loaf is sold), and wakes at each opening and goods time. Without the switch there is none, and
//! nothing here states or keeps anything.

use mineworld_contracts::{
    EntityId, Event, EventEnvelope, ItemId, PlaceId, ProcessTypeId, Visibility, WorldTime,
};
use mineworld_inventory::Holdings;
use mineworld_kernel::{
    Emission, KernelError, Process, ProcessKind, ProcessStart, WorldRead, WorldView,
};
use mineworld_presence::{PersonEnteredPlace, Presence};
use serde::{Deserialize, Serialize};

use crate::codec;
use crate::component::Shop;
use crate::configuration::GoodsSeenKinds;
use crate::event::GoodsSeen;
use crate::offer::{asking_price, asks_of, living_person};
use crate::system::EconomySystem;

/// One kind on sale, and what one costs there now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OnSale {
    item: ItemId,
    price: u64,
}

impl OnSale {
    pub(crate) const fn new(item: ItemId, price: u64) -> Self {
        Self { item, price }
    }

    /// Which kind.
    pub const fn item(&self) -> ItemId {
        self.item
    }

    /// What a buyer is asked for one, any adjustment included.
    pub const fn price(&self) -> u64 {
        self.price
    }
}

/// The kind of process a shop's shelf is, owned, as a type, by [`EconomySystem`] (`INV-7`).
pub struct ShelfProcess;

impl ProcessKind for ShelfProcess {
    const PROCESS_TYPE: ProcessTypeId = ProcessTypeId::from_static("shelf");
    type Owner = EconomySystem;
}

/// What is on sale in one shop, open or closed, in item order, and how much of it one look states.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ShelfState {
    place: PlaceId,
    kinds: GoodsSeenKinds,
    on_sale: Vec<OnSale>,
    /// Whether the first look is past; before it the goods are still being laid out, one fact after the other.
    laid_out: bool,
}

/// The kinds the shop's operator asks for and has, each at the price asked now. The same kinds `shop-stock` lists for
/// an open shop.
fn on_sale(world: &WorldRead<'_>, shop: &Shop) -> Vec<OnSale> {
    let operator = shop.operator().entity_id();
    let held = world.component::<Holdings>(operator);
    asks_of(world, operator)
        .asks()
        .iter()
        .map(|ask| ask.item())
        .filter(|item| held.is_some_and(|held| held.count(*item) > 0))
        .filter_map(|item| Some(OnSale::new(item, asking_price(world, shop, item)?)))
        .collect()
}

/// Every shelf of the world with its process; none where the switch is off.
fn shelves(world: &WorldRead<'_>) -> Result<Vec<(Process, ShelfState)>, KernelError> {
    world
        .processes()
        .filter(|process| *process.process_type() == ShelfProcess::PROCESS_TYPE)
        .map(|process| Ok((process.clone(), state(process)?)))
        .collect()
}

fn state(process: &Process) -> Result<ShelfState, KernelError> {
    serde_json::from_slice(process.state_for::<ShelfProcess>()?).map_err(|_| {
        KernelError::ProcessNotRunning {
            process: process.id(),
        }
    })
}

/// A new shop's shelf. The first look comes one second after the world begins: who stands in the shop then never
/// entered it, and the goods are laid out after the shop is opened.
pub(crate) fn begin(
    world: &mut WorldView<'_, EconomySystem>,
    place: PlaceId,
    kinds: GoodsSeenKinds,
) -> Result<(), KernelError> {
    let state = ShelfState {
        place,
        kinds,
        on_sale: Vec::new(),
        laid_out: false,
    };
    let first = WorldTime::from_seconds(world.at().seconds() + 1);
    world.start_process(
        ProcessStart::<ShelfProcess>::new(codec::encode(&state))
            .at_place(place)
            .ending_at(first)
            .uninterruptible(),
    )?;
    Ok(())
}

/// What `fact` makes people see: whoever entered a shop, its shelf; and, where a fact changed what is on sale, everybody
/// inside who may buy there. Called after this pack and inventory have reduced the fact.
pub(crate) fn follow(
    world: &mut WorldView<'_, EconomySystem>,
    fact: &EventEnvelope,
) -> Result<Vec<Emission>, KernelError> {
    let shelves = shelves(&world.read())?;
    if shelves.is_empty() {
        return Ok(Vec::new());
    }
    if *fact.event_type() == PersonEnteredPlace::EVENT_TYPE {
        let entered: PersonEnteredPlace = codec::event_payload(fact.payload())?;
        let read = world.read();
        return Ok(shelves
            .iter()
            .filter(|(_, shelf)| shelf.place == entered.place())
            .filter_map(|(_, shelf)| look(&read, shelf, entered.person().entity_id()))
            .collect());
    }
    let mut seen = Vec::new();
    for (process, shelf) in shelves {
        let read = world.read();
        let Some(shop) = read.component::<Shop>(shelf.place.entity_id()) else {
            continue;
        };
        let now = on_sale(&read, shop);
        if now == shelf.on_sale {
            continue;
        }
        let shelf = ShelfState {
            on_sale: now,
            ..shelf
        };
        if shelf.laid_out {
            seen.extend(
                inside(&read, shelf.place)
                    .into_iter()
                    .filter(|person| !shop.kept_by(*person))
                    .filter_map(|person| look(&read, &shelf, person)),
            );
        }
        world.set_process_state::<ShelfProcess>(process.id(), codec::encode(&shelf))?;
    }
    Ok(seen)
}

/// The shop opens, or its sign says that goods arrive now: who is inside looks, and the shelf waits for the next such
/// instant. Somebody inside would otherwise not know that nothing came.
pub(crate) fn wake(
    world: &mut WorldView<'_, EconomySystem>,
    process: &Process,
) -> Result<Vec<Emission>, KernelError> {
    let shelf = state(process)?;
    let read = world.read();
    let seen = inside(&read, shelf.place)
        .into_iter()
        .filter_map(|person| look(&read, &shelf, person))
        .collect();
    let next = read
        .component::<Shop>(shelf.place.entity_id())
        .and_then(|shop| next_look(shop, world.at()));
    if !shelf.laid_out {
        let laid_out = ShelfState {
            laid_out: true,
            ..shelf
        };
        world.set_process_state::<ShelfProcess>(process.id(), codec::encode(&laid_out))?;
    }
    world.reschedule_process::<ShelfProcess>(process.id(), next)?;
    Ok(seen)
}

/// Whether nothing on the shop's sign ever gives a reason to look again, though it is not said that nothing will: it never
/// closes, and says nothing about goods.
pub(crate) fn never_changes(shop: &Shop) -> bool {
    let epoch = WorldTime::EPOCH;
    let always_open = shop.open_at(epoch)
        && shop
            .hours()
            .is_none_or(|hours| hours.next_change(epoch).is_none());
    always_open && shop.sign().is_some_and(|sign| sign.goods_at().is_none())
}

/// The first instant after `after` at which the shop opens or its goods are due.
fn next_look(shop: &Shop, after: WorldTime) -> Option<WorldTime> {
    [next_opening(shop, after), shop.next_goods(after)]
        .into_iter()
        .flatten()
        .min()
}

/// The first instant after `after` at which the shop opens. Of two changes in a row one is an opening.
fn next_opening(shop: &Shop, after: WorldTime) -> Option<WorldTime> {
    let hours = shop.hours()?;
    let first = hours.next_change(after)?;
    if hours.open_at(first) {
        return Some(first);
    }
    hours.next_change(first)
}

/// Every living person in `place`, by id.
fn inside(world: &WorldRead<'_>, place: PlaceId) -> Vec<EntityId> {
    let mut people: Vec<EntityId> = world
        .components::<Presence>()
        .filter(|(_, presence)| presence.location().place() == place)
        .map(|(person, _)| person)
        .filter(|person| living_person(world, *person))
        .collect();
    people.sort_unstable();
    people
}

/// What `person`, who is in the shop, sees on its shelf; nothing while it is closed. Somebody who keeps the shop may not
/// buy there and is told of nothing they could buy, as `shop-stock` tells them.
fn look(world: &WorldRead<'_>, shelf: &ShelfState, person: EntityId) -> Option<Emission> {
    let shop = world.component::<Shop>(shelf.place.entity_id())?;
    if !shop.open_at(world.at()) || !living_person(world, person) {
        return None;
    }
    let for_me: &[OnSale] = if shop.kept_by(person) {
        &[]
    } else {
        &shelf.on_sale
    };
    let stated = for_me.len().min(usize::from(shelf.kinds.get()));
    let more = u32::try_from(for_me.len() - stated).unwrap_or(u32::MAX);
    let seen = GoodsSeen::new(shelf.place, for_me[..stated].to_vec(), more);
    Some(
        Emission::new::<GoodsSeen>(
            codec::encode(&seen),
            Visibility::Entities([person].into_iter().collect()),
        )
        .about(vec![shelf.place.entity_id()])
        .at_place(shelf.place),
    )
}
