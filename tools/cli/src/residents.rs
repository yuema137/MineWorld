//! `mineworld validate <world> --residents TAG --first-food FILE` — what each resident of a town starts with
//! (`pr-day-one-residents.md` §4.2, D-a4).
//!
//! Builds the world at genesis, as `validate` does, and asks the installed providers for each resident's own
//! Observation, so it judges what a person *has*, not what the files intend. It runs no model and writes nothing.
//!
//! ```text
//! resident   a Person who carries TAG; a Person with a home and without TAG is listed and not judged
//! R-1        food in hand       >= their own energy a day x at_home x days_least
//! R-3        their money buys their own energy a day, in one kind of food, at one shop they can reach
//! ```
//!
//! The share eaten at home and the least days come from FILE, the file the town generator reads, and from the town's
//! spec given after it, whose numbers win as they do in the generator; the energy a day,
//! the foods, the prices and the money are the world's. A row whose system is not in the world says so and is never a
//! pass; a world in which nothing can be judged is refused, as is one in which nobody carries TAG.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use mineworld_contracts::{
    Component, EntityId, EntityKey, EntityType, ItemId, Location, PlaceId, Tag,
};
use mineworld_economy::{Asks, Shop, Wallet};
use mineworld_home::Home;
use mineworld_inventory::Holdings;
use mineworld_kernel::{World, WorldRead};
use mineworld_movement::Passages;
use mineworld_needs::Needs;
use mineworld_server::{Perception, PerceptionContext, WireObservation};
use mineworld_worldpack::LoadedWorld;
use serde::Deserialize;

use crate::perceive::PackPerception;

/// The arguments the check adds to `validate`.
#[derive(Debug, clap::Args)]
pub struct ResidentsArgs {
    /// Also check what everybody with this tag starts with: food in hand, and money for food within reach.
    #[arg(long, value_name = "TAG", requires = "first_food", value_parser = tag)]
    residents: Option<Tag>,
    /// The share of energy eaten at home and the least days of food, as the town generator reads them
    /// (tools/worldgen/data/groceries.yaml). Again for a town with numbers of its own: its spec, after the table.
    #[arg(long, value_name = "FILE", requires = "residents")]
    first_food: Vec<PathBuf>,
}

fn tag(text: &str) -> Result<Tag, String> {
    Tag::try_from(text).map_err(|error| format!("'{text}' is not a tag: {error}"))
}

/// The two settings of FILE the check reads; the generator's others are left alone.
#[derive(Debug, Clone, Copy)]
struct FirstFood {
    at_home: f64,
    days_least: f64,
}

/// What one FILE may state; a file without `first_food`, or with a part of it, states that much.
#[derive(Default, Deserialize)]
struct FirstFoodFile {
    #[serde(default)]
    first_food: FirstFoodEntries,
}

#[derive(Default, Deserialize)]
struct FirstFoodEntries {
    at_home: Option<Stated>,
    days_least: Option<Stated>,
}

#[derive(Deserialize)]
struct Stated {
    value: f64,
}

impl FirstFood {
    /// The settings `files` state, a later file's in place of an earlier one's: the generator's table, then the
    /// town's own spec, as the generator reads them.
    fn read(files: &[PathBuf]) -> Result<Self, String> {
        let named: Vec<String> = files
            .iter()
            .map(|file| file.display().to_string())
            .collect();
        let refused = |why: String| format!("[mineworld] {}: {why}", named.join(", "));
        let mut stated = FirstFoodEntries::default();
        for file in files {
            let own = |why: String| format!("[mineworld] {}: {why}", file.display());
            let text = std::fs::read_to_string(file).map_err(|error| own(error.to_string()))?;
            let more = serde_saphyr::from_str::<FirstFoodFile>(&text)
                .map_err(|error| own(error.to_string()))?
                .first_food;
            stated.at_home = more.at_home.or(stated.at_home);
            stated.days_least = more.days_least.or(stated.days_least);
        }
        let value = |entry: Option<Stated>, name: &str| {
            entry
                .map(|stated| stated.value)
                .ok_or_else(|| refused(format!("no first_food.{name} is stated")))
        };
        let read = Self {
            at_home: value(stated.at_home, "at_home")?,
            days_least: value(stated.days_least, "days_least")?,
        };
        if !(read.at_home > 0.0 && read.at_home <= 1.0) {
            return Err(refused(format!(
                "first_food.at_home {} is not a share above 0 and at most 1",
                read.at_home
            )));
        }
        if !(read.days_least > 0.0 && read.days_least.is_finite()) {
            return Err(refused(format!(
                "first_food.days_least {} is not above 0",
                read.days_least
            )));
        }
        Ok(read)
    }
}

/// One cell of a row: what was found, and whether it passes.
enum Cell {
    Judged { found: String, passes: bool },
    NotInThisWorld,
}

impl Cell {
    fn text(&self) -> String {
        match self {
            Self::Judged { found, passes } => {
                format!("{found} {}", if *passes { "PASS" } else { "FAIL" })
            }
            Self::NotInThisWorld => "not in this world".to_owned(),
        }
    }

    const fn fails(&self) -> bool {
        matches!(self, Self::Judged { passes: false, .. })
    }
}

/// How much energy one of each kind of food gives, and how much a person uses a day: from their own `needs` record.
struct Energy {
    a_day: u64,
    kinds: Vec<(ItemId, u64)>,
}

impl Energy {
    /// `None` in a world without `needs`, or whose hunger is not a reserve of energy.
    fn of(observation: &WireObservation, person: EntityId) -> Option<Self> {
        let record = observation
            .entity(person)?
            .components()
            .iter()
            .find(|record| *record.component_type() == Needs::COMPONENT_TYPE)?
            .payload();
        let a_day = record["food_energy"]["use_kcal_per_world_day"].as_u64()?;
        let kinds = record["kinds"].as_array()?;
        let kinds = kinds
            .iter()
            .filter_map(|kind| {
                let item = serde_json::from_value(kind["item"].clone()).ok()?;
                Some((item, kind["energy_kcal"].as_u64()?))
            })
            .collect();
        Some(Self { a_day, kinds })
    }

    fn in_one(&self, item: ItemId) -> u64 {
        self.kinds
            .iter()
            .find(|(kind, _)| *kind == item)
            .map_or(0, |(_, kcal)| *kcal)
    }
}

/// What `person`'s own Observation says they hold, or `None` in a world without `inventory`.
fn held(observation: &WireObservation, person: EntityId) -> Option<Holdings> {
    let record = observation
        .entity(person)?
        .components()
        .iter()
        .find(|record| *record.component_type() == Holdings::COMPONENT_TYPE)?;
    serde_json::from_value(record.payload().clone()).ok()
}

/// R-1: food in hand against the least days at home.
#[allow(clippy::cast_precision_loss)] // kilocalories: far below 2^52
fn food_in_hand(energy: Option<&Energy>, holdings: Option<&Holdings>, least: FirstFood) -> Cell {
    let Some(energy) = energy else {
        return Cell::NotInThisWorld;
    };
    let in_hand: u64 = holdings.map_or(0, |holdings| {
        let held = holdings.held().iter();
        held.map(|held| u64::from(held.count()) * energy.in_one(held.item()))
            .sum()
    });
    let asked = energy.a_day as f64 * least.at_home * least.days_least;
    Cell::Judged {
        found: format!("{in_hand} of {} kcal", asked.ceil()),
        passes: in_hand as f64 >= asked,
    }
}

/// The places `person` can walk to, theirs included: every place joined to it by doorways.
fn within_reach(read: &WorldRead<'_>, from: PlaceId) -> BTreeSet<PlaceId> {
    let mut found = BTreeSet::from([from]);
    let mut open = vec![from];
    while let Some(place) = open.pop() {
        let Some(passages) = read.component::<Passages>(place.entity_id()) else {
            continue;
        };
        for passage in passages.iter() {
            if found.insert(passage.to()) {
                open.push(passage.to());
            }
        }
    }
    found
}

/// R-3: whether `person`'s money buys their energy for a day, in one kind of food, at one shop within reach.
fn pays_a_day(
    read: &WorldRead<'_>,
    person: EntityId,
    at: Option<PlaceId>,
    energy: Option<&Energy>,
) -> Cell {
    let trades =
        read.components::<Shop>().next().is_some() || read.components::<Wallet>().next().is_some();
    let Some(energy) = energy.filter(|_| trades) else {
        return Cell::NotInThisWorld;
    };
    let money = read.component::<Wallet>(person).map_or(0, Wallet::balance);
    let reach = at.map_or_else(BTreeSet::new, |place| within_reach(read, place));
    let cheapest = read
        .components::<Shop>()
        .filter(|(place, _)| reach.iter().any(|near| near.entity_id() == *place))
        .filter_map(|(_, shop)| {
            let asks = read.component::<Asks>(shop.operator().entity_id())?;
            asks.asks()
                .iter()
                .filter_map(|ask| {
                    let kcal = energy.in_one(ask.item());
                    (kcal > 0).then(|| shop.adjust(ask.price()) * energy.a_day.div_ceil(kcal))
                })
                .min()
        })
        .min();
    match cheapest {
        None => Cell::Judged {
            found: "no shop with food within reach".to_owned(),
            passes: false,
        },
        Some(cost) => Cell::Judged {
            found: format!("{money} of {cost}"),
            passes: money >= cost,
        },
    }
}

/// Runs the check when it was asked for: one row a resident, then the names of those who fail.
pub fn check(args: ResidentsArgs, loaded: LoadedWorld) -> Result<(), String> {
    let Some(tag) = args.residents else {
        return Ok(());
    };
    let least = FirstFood::read(&args.first_food)?;
    let keys = loaded.ids().clone();
    let running = loaded.into_running();
    let perception = PackPerception::new(running.providers, running.wordings);
    let rows = rows(&running.world, &perception, &keys, &tag, least);
    if rows.iter().all(|row| row.cells.is_none()) {
        return Err(format!(
            "[mineworld] nobody carries the tag '{tag}', so there is no resident to check"
        ));
    }
    print(&rows);
    let judged = |cell: &Cell| matches!(cell, Cell::Judged { .. });
    let mut cells = rows.iter().filter_map(|row| row.cells.as_ref()).flatten();
    if !cells.any(judged) {
        return Err(
            "[mineworld] nothing was judged: this world has no energy to eat for and no money"
                .to_owned(),
        );
    }
    let failing: Vec<&str> = rows
        .iter()
        .filter(|row| {
            row.cells
                .as_ref()
                .is_some_and(|cells| cells.iter().any(Cell::fails))
        })
        .map(|row| row.key.as_str())
        .collect();
    if failing.is_empty() {
        return Ok(());
    }
    Err(format!(
        "[mineworld] {} of the residents start without food or without money for it: {}",
        failing.len(),
        failing.join(", ")
    ))
}

/// One Person of the report: a resident's cells, or none for somebody with a home and without the tag.
struct Row<'a> {
    key: &'a EntityKey,
    cells: Option<[Cell; 2]>,
}

fn rows<'a>(
    world: &World,
    perception: &PackPerception,
    keys: &'a BTreeMap<EntityKey, EntityId>,
    tag: &Tag,
    least: FirstFood,
) -> Vec<Row<'a>> {
    let read = world.read();
    keys.iter()
        .filter_map(|(key, id)| {
            let person = read
                .entity(*id)
                .filter(|entity| entity.entity_type() == EntityType::Person)?;
            if !person.tags().contains(tag) {
                let lodges = read.component::<Home>(*id).is_some();
                return lodges.then_some(Row { key, cells: None });
            }
            let context = PerceptionContext::new(world, *id, read.at(), &[]);
            let observation = perception.observe(&context);
            let energy = Energy::of(&observation, *id);
            let holdings = held(&observation, *id);
            let me = observation.entity(*id);
            let at = me.and_then(|me| me.location()).map(Location::place);
            let cells = [
                food_in_hand(energy.as_ref(), holdings.as_ref(), least),
                pays_a_day(&read, *id, at, energy.as_ref()),
            ];
            Some(Row {
                key,
                cells: Some(cells),
            })
        })
        .collect()
}

fn print(rows: &[Row<'_>]) {
    println!();
    println!(
        "  {:<24}  {:<28}  money for a day's food",
        "resident", "food in hand"
    );
    for row in rows {
        match &row.cells {
            Some([food, money]) => {
                println!(
                    "  {:<24}  {:<28}  {}",
                    row.key.as_str(),
                    food.text(),
                    money.text()
                );
            }
            None => println!("  {:<24}  not a resident", row.key.as_str()),
        }
    }
}
