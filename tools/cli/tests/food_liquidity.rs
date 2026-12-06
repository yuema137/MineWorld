//! FE-b's liquidity and stock proof on Market Town (`pr-fe-b-market-town-food-content.md` §5), through
//! the real binary and the world's own genesis facts. Thresholds are the design's, fixed before any run
//! (§5.4); every verdict is printed as PASS or FAIL with its numbers before an assertion fires.
//!
//! ```text
//! the bound      genesis content: ρ_max·(D·300 + C − R₀) + p_max ≤ every rule seat's wallet; each
//!                employer funds 1 000 full shifts; each shop's top food kind is made ≥ 11·u per shift
//!                and opens with two shifts' worth; chance buying is off in the pack's list   default
//! the negative   the same arithmetic on a copy with the croissant at 450 ¢ refuses            default
//! FB-L1/C1/L2/   300 days × seeds 1, 7, 42: spend within the bound with gifts G(t); no wallet below
//! S1/N1/H1       the cheapest price; zero wage-unpaid; money conserved after every fact and in the
//!                stored state; every rule buy is food at a reserve ≤ 800 kcal; the top kinds stocked;
//!                nobody famished > 24 h; wallets and horizons recorded                     milestone
//! FB-A1          30 days, seed 7: purchases by kind and shop, non-food buys, gifts, meals — recorded
//!                for this head and, with MINEWORLD_FB_BASE_WORLD, for the base world      milestone
//! FB-M1          30 days, seed 7, every seat `motivated` (`--decisions`): non-food buys while hungry
//!                and lowest wallets — recorded, outside the guarantee (Q-FEb-7)            milestone
//! ```
//!
//! Facts are read by slug (`market/`, `energy/`), so this test links neither the needs nor a market crate.

mod energy;
mod headless;
mod market;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use mineworld_contracts::{Causation, EntityId, EventEnvelope, WorldTime};
use serde_json::Value;

use energy::{DAY, HOUR, Hunger, Model};
use headless::{Tables, fresh, mineworld, stderr, stdout};
use market::{
    Ledger, MARKET_TOWN, MarketFact, Town, market_fact, run_market, state_matches_replay,
};

/// The rule controller's fetch and eat line (`needs.fetch_from`, `eat_from`; defaults, which the pack's
/// list leaves alone): hunger ≥ 600 of 1 000.
const FETCH_FROM: i64 = 600;
const DAYS: i64 = 300;
/// Employers are prefunded for this many full shifts of wages with no sale (FE-b §4, Q-FEb-5 M1).
const PREFUNDED_SHIFTS: i64 = 1_000;

fn payload(fact: &EventEnvelope) -> Value {
    serde_json::from_slice(fact.payload().payload()).unwrap_or(Value::Null)
}

fn id_of(value: &Value) -> Option<u64> {
    let entity = value.get("entity").unwrap_or(value);
    entity.as_u64().or_else(|| entity.as_str()?.parse().ok())
}

/// `"HH:MM"` as seconds after midnight.
fn clock(value: &Value) -> i64 {
    let text = value.as_str().expect("a time of day");
    let (hours, minutes) = text.split_once(':').expect("HH:MM");
    hours.parse::<i64>().expect("hours") * HOUR + minutes.parse::<i64>().expect("minutes") * 60
}

fn verdict(what: &str, holds: bool, numbers: &str) -> bool {
    println!("{} {what}: {numbers}", if holds { "PASS" } else { "FAIL" });
    holds
}

/// A job as `hired` states it.
#[derive(Debug, Clone)]
struct Job {
    employer: u64,
    /// Seconds in a full shift.
    shift: i64,
    wage: i64,
    produces: BTreeMap<u64, i64>,
}

/// What genesis states that the proof reads.
#[derive(Debug, Default)]
struct Genesis {
    daily_kcal: i64,
    /// Per person with needs: their reserve at genesis.
    initial_kcal: BTreeMap<u64, i64>,
    kcal: BTreeMap<u64, i64>,
    /// Shop operator → (item → price).
    prices: BTreeMap<u64, BTreeMap<u64, i64>>,
    /// Shop operator → its daily hours `[from, until)`, seconds after midnight.
    hours: BTreeMap<u64, Vec<(i64, i64)>>,
    wallets: BTreeMap<u64, i64>,
    jobs: BTreeMap<u64, Job>,
    stocked: BTreeMap<u64, BTreeMap<u64, i64>>,
}

impl Genesis {
    fn read(facts: &[EventEnvelope]) -> Self {
        let mut genesis = Self::default();
        let mut operators = BTreeSet::new();
        let mut listed = Vec::new();
        for fact in facts
            .iter()
            .filter(|fact| *fact.caused_by() == Causation::WorldGenesis)
        {
            let value = payload(fact);
            match fact.event_type().as_str() {
                "needs-interactions-configured" => {
                    let base = &value["base"]["parameters"];
                    assert_eq!(base["hunger_model"].as_str(), Some("food-energy"));
                    genesis.daily_kcal = base["energy_kcal_per_day"].as_i64().expect("D");
                }
                "needs-assigned" => {
                    genesis.initial_kcal.insert(
                        id_of(&value["person"]).expect("a person"),
                        value["hunger"]["food-energy"]["initial_kcal"]
                            .as_i64()
                            .expect("a food-energy person"),
                    );
                }
                "nourishment-assigned" => {
                    genesis.kcal.insert(
                        id_of(&value["item"]).expect("an item"),
                        value["nourishment"]["food-energy"]["energy_kcal"]
                            .as_i64()
                            .expect("a food-energy kind"),
                    );
                }
                "shop-opened" => {
                    let operator = id_of(&value["operator"]).expect("an operator");
                    operators.insert(operator);
                    let hours = value["hours"]
                        .as_array()
                        .map(|openings| {
                            openings
                                .iter()
                                .map(|opening| (clock(&opening["from"]), clock(&opening["until"])))
                                .collect()
                        })
                        .unwrap_or_else(|| vec![(0, DAY)]);
                    genesis.hours.insert(operator, hours);
                }
                "listed" => listed.push((
                    id_of(&value["seller"]).expect("a seller"),
                    id_of(&value["item"]).expect("an item"),
                    value["price"].as_i64().expect("a price"),
                )),
                "funded" => {
                    genesis.wallets.insert(
                        id_of(&value["holder"]).expect("a holder"),
                        value["balance"].as_i64().expect("a balance"),
                    );
                }
                "stocked" => {
                    *genesis
                        .stocked
                        .entry(id_of(&value["holder"]).expect("a holder"))
                        .or_default()
                        .entry(id_of(&value["item"]).expect("an item"))
                        .or_default() += value["count"].as_i64().expect("a count");
                }
                "hired" => {
                    let job = &value["job"];
                    let produces = job["produces"]
                        .as_array()
                        .expect("produces is a list")
                        .iter()
                        .map(|made| {
                            (
                                id_of(&made["item"]).expect("an item"),
                                made["per_shift"].as_i64().expect("a count"),
                            )
                        })
                        .collect();
                    genesis.jobs.insert(
                        id_of(&value["employee"]).expect("an employee"),
                        Job {
                            employer: id_of(&job["employer"]).expect("an employer"),
                            shift: (clock(&job["until"]) - clock(&job["from"])).rem_euclid(DAY),
                            wage: job["wage"].as_i64().expect("a wage"),
                            produces,
                        },
                    );
                }
                _ => {}
            }
        }
        for (seller, item, price) in listed {
            if operators.contains(&seller) {
                genesis
                    .prices
                    .entry(seller)
                    .or_default()
                    .insert(item, price);
            }
        }
        genesis
    }

    /// The useful kcal of one purchase: `K`, the whole unit, since FE-d (`pr-fe-d-eat-by-portion.md`
    /// §3.7 (a), the authority for the restated P3): every nourishing portion is eaten by the eat band at a
    /// reserve ≤ 800 kcal, so a portion (≤ meal_kcal ≤ 1 200 of headroom) is never capped and a unit gives
    /// exactly `K`. Formerly `min(K, C − R_fetch)` (FE-b §5.2, P2–P3), when a unit was eaten whole.
    fn useful(&self, kcal: i64) -> i64 {
        kcal
    }

    /// Every food kind sold, with its price and kcal.
    fn food(&self) -> Vec<(u64, u64, i64, i64)> {
        self.prices
            .iter()
            .flat_map(|(shop, prices)| {
                prices
                    .iter()
                    .map(move |(item, price)| (*shop, *item, *price))
            })
            .filter_map(|(shop, item, price)| {
                let kcal = *self.kcal.get(&item)?;
                (kcal > 0).then_some((shop, item, price, kcal))
            })
            .collect()
    }

    /// ρ_max as the fraction `(price, useful kcal)`, and p_max.
    fn dearest(&self) -> ((i64, i64), i64) {
        let food = self.food();
        let rho = food
            .iter()
            .map(|(_, _, price, kcal)| (*price, self.useful(*kcal)))
            .max_by(|(p1, k1), (p2, k2)| {
                (i128::from(*p1) * i128::from(*k2)).cmp(&(i128::from(*p2) * i128::from(*k1)))
            })
            .expect("food is sold");
        let most = food
            .iter()
            .map(|(_, _, price, _)| *price)
            .max()
            .expect("food is sold");
        (rho, most)
    }

    /// The §5.2 bound on what a seat starting at `initial` kcal can have spent `seconds` after genesis
    /// with `gifts` food gifts received, scaled by `useful · DAY` (an exact integer comparison).
    fn scaled_bound(&self, initial: i64, seconds: i64, gifts: i64) -> i128 {
        let ((price, useful), most) = self.dearest();
        let energy = i128::from(self.daily_kcal) * i128::from(seconds)
            + i128::from(self.daily_kcal - initial) * i128::from(DAY);
        i128::from(price) * energy
            + i128::from(most) * i128::from(1 + gifts) * i128::from(useful) * i128::from(DAY)
    }

    fn scale(&self) -> i128 {
        let ((_, useful), _) = self.dearest();
        i128::from(useful) * i128::from(DAY)
    }

    /// The top food kind of `shop` (most kcal) and the seats' worst-case daily demand for it, 11·u(K).
    fn top_kind(&self, shop: u64, seats: i64) -> (u64, i64) {
        let (item, kcal) = self.prices[&shop]
            .keys()
            .filter_map(|item| Some((*item, *self.kcal.get(item)?)))
            .max_by_key(|(item, kcal)| (*kcal, std::cmp::Reverse(*item)))
            .expect("a shop that sells food");
        // u(K) = ⌊(D + R_fetch)/useful(K)⌋ + 1: ⌊2 800 / K⌋ + 1 at D 2 000 since FE-d §3.7 (a) (FE-b
        // §5.3 had min(K, 1 200)).
        let fetch_reserve = self.daily_kcal * (1_000 - FETCH_FROM) / 1_000;
        let per_seat = (self.daily_kcal + fetch_reserve) / self.useful(kcal) + 1;
        (item, seats * per_seat)
    }
}

/// The genesis facts of the pack at `pack`, as `load` states them.
fn genesis_of(pack: &Path) -> Vec<EventEnvelope> {
    mineworld_worldpack::WorldPack::read(pack)
        .expect("the World Pack reads")
        .load(WorldTime::EPOCH)
        .expect("it loads")
        .genesis()
        .to_vec()
}

/// §5.2 and §5.3 against the pack's genesis: every failure, named.
fn bound_failures(pack: &Path) -> Vec<String> {
    let town = Town::read(pack);
    let genesis = Genesis::read(&genesis_of(pack));
    let mut failures = Vec::new();
    let ((price, useful), most) = genesis.dearest();
    println!(
        "ρ_max {price}/{useful} ¢/kcal ({:.4}), p_max {most} ¢, D {} kcal",
        price as f64 / useful as f64,
        genesis.daily_kcal
    );
    let seats: Vec<u64> = town.seat_ids().iter().map(|(_, id)| id.raw()).collect();
    for seat in &seats {
        let initial = genesis.initial_kcal[seat];
        let bound = genesis.scaled_bound(initial, DAYS * DAY, 0);
        let wallet = i128::from(genesis.wallets[seat]) * genesis.scale();
        let margin = (wallet - bound) / genesis.scale();
        println!(
            "  {}: wallet {} ¢, 300-day bound {} ¢, margin {margin} ¢",
            town.key(EntityId::from_raw(*seat)),
            genesis.wallets[seat],
            bound / genesis.scale()
        );
        if wallet < bound {
            failures.push(format!(
                "{}: the 300-day spend bound exceeds the wallet by {} ¢",
                town.key(EntityId::from_raw(*seat)),
                -margin
            ));
        }
    }
    let mut owed: BTreeMap<u64, i64> = BTreeMap::new();
    for job in genesis.jobs.values() {
        *owed.entry(job.employer).or_default() += job.wage * job.shift / HOUR * PREFUNDED_SHIFTS;
    }
    for (employer, owed) in owed {
        let wallet = genesis.wallets[&employer];
        println!("  employer #{employer}: wallet {wallet} ¢, 1 000 shifts of wages {owed} ¢");
        if wallet < owed {
            failures.push(format!(
                "employer #{employer}: {wallet} ¢ funds fewer than 1 000 shifts ({owed} ¢)"
            ));
        }
    }
    let seats = i64::try_from(seats.len()).expect("fits");
    for shop in genesis.prices.keys() {
        if !genesis.prices[shop]
            .keys()
            .any(|item| genesis.kcal.get(item).copied().unwrap_or(0) > 0)
        {
            continue;
        }
        let (item, demand) = genesis.top_kind(*shop, seats);
        let made: i64 = genesis
            .jobs
            .values()
            .filter(|job| job.employer == *shop)
            .filter_map(|job| job.produces.get(&item))
            .sum();
        let opening = genesis
            .stocked
            .get(shop)
            .and_then(|held| held.get(&item))
            .copied()
            .unwrap_or(0);
        println!(
            "  shop #{shop}: top kind #{item}, made {made} a shift, opens with {opening}, seats' worst day {demand}"
        );
        if made < demand || opening < 2 * made {
            failures.push(format!(
                "shop #{shop}: top kind #{item} made {made} (< {demand}?) or opening {opening} < {}",
                2 * made
            ));
        }
    }
    failures
}

/// The pack's own decision list turns chance buying off for `rule`, and runs every seat on `rule`.
fn chance_buying_is_off(pack: &Path) -> Vec<String> {
    let manifest: Value = serde_saphyr::from_str(
        &std::fs::read_to_string(pack.join("world.yaml")).expect("world.yaml reads"),
    )
    .expect("parses");
    let Some(file) = manifest["decisions"].as_str() else {
        return vec!["world.yaml names no decision list".to_owned()];
    };
    let list: Value =
        serde_saphyr::from_str(&std::fs::read_to_string(pack.join(file)).expect("the list reads"))
            .expect("parses");
    let mut failures = Vec::new();
    if list["models"]["rule"]["parameters"]["needs"]["chance_spend_permille"].as_i64() != Some(0) {
        failures.push("rule's chance_spend_permille is not 0".to_owned());
    }
    let pack = pack.to_str().expect("a path");
    let output = mineworld(&["decisions", pack, "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let document: Value = serde_json::from_str(&stdout(&output)).expect("JSON");
    let seats = document["seats"].as_array().expect("seats");
    if seats.len() != 11
        || seats
            .iter()
            .any(|seat| seat["model"]["id"].as_str() != Some("rule"))
    {
        failures.push(format!("not every one of 11 seats runs rule: {seats:?}"));
    }
    failures
}

/// §5.2–§5.3 from the real Market Town's genesis, and Q-FEb-1's list.
#[test]
fn market_towns_content_keeps_the_liquidity_margin_and_the_stock_rule() {
    let pack = Path::new(MARKET_TOWN);
    let mut failures = bound_failures(pack);
    failures.extend(chance_buying_is_off(pack));
    assert!(failures.is_empty(), "FE-b §5: {failures:#?}");
}

/// The bound is load-bearing: a croissant at 450 ¢ (1.80 ¢/kcal, above the 1.66 ceiling) leaves the
/// visitor's 300-day bound above USD 10,000 (§5.2: the margin closes at ρ_max > 1.6636).
#[test]
fn a_croissant_above_its_ceiling_breaks_the_margin() {
    let scratch = fresh("food-liquidity-dear-croissant").within("market-town");
    market::copy_tree(Path::new(MARKET_TOWN), &scratch);
    let cafe = scratch.join("organizations/cafe-company.yaml");
    let text = std::fs::read_to_string(&cafe).expect("reads");
    let dearer = text.replacen("croissant: 400,", "croissant: 450,", 1);
    assert_ne!(dearer, text, "the café lists the croissant at 400");
    std::fs::write(&cafe, dearer).expect("writes");
    let failures = bound_failures(&scratch);
    assert!(
        failures
            .iter()
            .any(|failure| failure.starts_with("visitor:")),
        "the visitor's margin is negative: {failures:#?}"
    );
}

// ── The 300-day runs (FB-L1, FB-C1, FB-L2, FB-S1, FB-N1, FB-H1) ──────────────────────────────────

fn facts_of(save: &Path) -> Vec<EventEnvelope> {
    Tables::read(save)
        .facts
        .iter()
        .map(|(_, bytes)| mineworld_persistence::format::decode(bytes, "fact").expect("a fact"))
        .collect()
}

fn day_of(at: i64) -> i64 {
    at / DAY
}

/// Every §5.4 check of one 300-day run; returns whether every gated one held.
#[allow(clippy::too_many_lines)]
fn proof(town: &Town, seed: u64, facts: &[EventEnvelope], save: &Path) -> bool {
    let genesis = Genesis::read(facts);
    let seats: BTreeMap<u64, String> = town
        .seat_ids()
        .into_iter()
        .map(|(seat, id)| (id.raw(), seat))
        .collect();
    let people: BTreeSet<u64> = town.people.iter().map(|id| id.raw()).collect();
    let model = Model::FoodEnergy {
        daily_kcal: genesis.daily_kcal,
    };
    let start = facts.first().map_or(0, |fact| fact.at().seconds());
    let end = start + DAYS * DAY;
    let mut reserve: BTreeMap<u64, Hunger> = genesis
        .initial_kcal
        .iter()
        .map(|(person, kcal)| {
            (
                *person,
                Hunger::new(model, start, genesis.daily_kcal - kcal),
            )
        })
        .collect();
    let mut ledger = Ledger::default();
    let money = genesis.wallets.values().sum::<i64>();
    let cheapest = genesis
        .food()
        .iter()
        .map(|(_, _, price, _)| *price)
        .min()
        .expect("food");
    let mut spent: BTreeMap<u64, i64> = BTreeMap::new();
    let mut gifts: BTreeMap<u64, i64> = BTreeMap::new();
    let mut lowest: BTreeMap<u64, (i64, i64)> = BTreeMap::new();
    let mut over_bound = Vec::new();
    let mut not_conserved = Vec::new();
    let mut not_food = Vec::new();
    let mut not_hungry = Vec::new();
    // FE-d §3.7 (a): nourishing eats by a seat above the eat line (gated).
    let mut nibbled = Vec::new();
    let mut unpaid = 0;
    // P3 sequencing (reported): units each seat bought and has not eaten, with the buy's fact id.
    let mut uneaten: BTreeMap<u64, Vec<(u64, u64)>> = BTreeMap::new();
    let mut sequencing = Vec::new();
    // FB-S1: the two top kinds' shelves, and the days whose shift fell short.
    let shops: Vec<(u64, u64, i64)> = genesis
        .prices
        .keys()
        .filter(|shop| {
            genesis.prices[shop]
                .keys()
                .any(|item| genesis.kcal.get(item).copied().unwrap_or(0) > 0)
        })
        .map(|shop| {
            let (item, demand) = genesis.top_kind(*shop, i64::try_from(seats.len()).expect("fits"));
            (*shop, item, demand)
        })
        .collect();
    let mut short_days: BTreeMap<u64, BTreeSet<i64>> = BTreeMap::new();
    let mut made_on: BTreeMap<(u64, i64), i64> = BTreeMap::new();
    let mut empty_since: BTreeMap<u64, i64> = BTreeMap::new();
    let mut empty_spells: BTreeMap<u64, Vec<(i64, i64)>> = BTreeMap::new();
    let mut shelves_at: BTreeMap<i64, BTreeMap<u64, BTreeMap<u64, u32>>> = BTreeMap::new();
    let mut monthly_spend: BTreeMap<u64, i64> = BTreeMap::new();
    let mut employer_flow: BTreeMap<u64, i64> = BTreeMap::new();
    let mut timeline: BTreeMap<u64, Vec<(i64, String)>> = BTreeMap::new();
    let top = |shop: u64, ledger: &Ledger| -> u32 {
        let item = shops.iter().find(|(s, _, _)| *s == shop).expect("a shop").1;
        ledger
            .holdings
            .get(&EntityId::from_raw(shop))
            .and_then(|held| held.get(&EntityId::from_raw(item)))
            .copied()
            .unwrap_or(0)
    };
    for fact in facts {
        let at = fact.at().seconds();
        for day in [30, 300] {
            let mark = start + day * DAY;
            if at >= mark && !shelves_at.contains_key(&day) {
                shelves_at.insert(
                    day,
                    ledger
                        .non_empty_holdings()
                        .into_iter()
                        .map(|(k, v)| (k.raw(), v.into_iter().map(|(i, c)| (i.raw(), c)).collect()))
                        .collect(),
                );
            }
        }
        let value = payload(fact);
        // FB-N1's located report: what each seat did, by slug and place.
        let slug = fact.event_type().as_str();
        if matches!(
            slug,
            "sold"
                | "items-consumed"
                | "portion-used"
                | "fell-asleep"
                | "woke"
                | "person-entered-place"
                | "walk-started"
                | "walk-ended"
                | "sat-down"
                | "stood-up"
                | "stopped-short"
        ) {
            let who = id_of(&value["buyer"])
                .or_else(|| id_of(&value["holder"]))
                .or_else(|| id_of(&value["person"]));
            if let Some(who) = who.filter(|who| seats.contains_key(who)) {
                let at_day = at % DAY;
                let place = id_of(&value["place"])
                    .or_else(|| id_of(&value["to"]["place"]))
                    .map_or(String::new(), |place| format!(" #{place}"));
                timeline.entry(who).or_default().push((
                    at,
                    format!(
                        "{:02}:{:02} {slug}{place}",
                        at_day / HOUR,
                        at_day % HOUR / 60
                    ),
                ));
            }
        }
        match fact.event_type().as_str() {
            "items-consumed" | "portion-used" => {
                let holder = id_of(&value["holder"]).expect("a holder");
                let item = id_of(&value["item"]).expect("an item");
                let kcal = genesis.kcal.get(&item).copied().unwrap_or(0);
                // One eat: a whole unit (`count` of them), or portion j = of − left of a unit divided
                // into `of`, ⌊K·j/of⌋ − ⌊K·(j−1)/of⌋ kcal (FE-d §3.1); the unit is gone at left 0.
                let (eats, fed, gone) = if slug == "portion-used" {
                    let of = value["of"].as_i64().expect("of");
                    let left = value["left"].as_i64().expect("left");
                    let j = of - left;
                    (1, kcal * j / of - kcal * (j - 1) / of, left == 0)
                } else {
                    (value["count"].as_i64().unwrap_or(1), kcal, true)
                };
                if let Some(level) = reserve.get_mut(&holder) {
                    for _ in 0..eats {
                        // FE-d §3.7 (a), gated: a seat eats food that feeds it only at a reserve ≤
                        // 800 kcal (zero-kcal drinks are not counted).
                        if kcal > 0 && seats.contains_key(&holder) && !level.hungry(at) {
                            nibbled.push(format!(
                                "#{} {} ate #{item} at {} kcal",
                                fact.id().raw(),
                                seats[&holder],
                                level.available_kcal()
                            ));
                        }
                        level.eat(at, fed);
                    }
                }
                if gone
                    && let Some(bought) = uneaten.get_mut(&holder)
                    && let Some(index) = bought.iter().position(|(kind, _)| *kind == item)
                {
                    bought.remove(index);
                }
            }
            "sold" => {
                let buyer = id_of(&value["buyer"]).expect("a buyer");
                let item = id_of(&value["item"]).expect("an item");
                if seats.contains_key(&buyer) {
                    let kcal = genesis.kcal.get(&item).copied().unwrap_or(0);
                    if kcal <= 0 {
                        not_food.push(format!(
                            "#{} {} bought #{item}",
                            fact.id().raw(),
                            seats[&buyer]
                        ));
                    }
                    let level = reserve.get_mut(&buyer).expect("a seat has needs");
                    level.advance(at);
                    // hunger ≥ 600 ⇔ 1 000·deficit ≥ 600·C·86 400, i.e. a reserve ≤ 800 kcal at D 2 000.
                    if 1_000 * i128::from(level.level)
                        < i128::from(FETCH_FROM) * i128::from(genesis.daily_kcal) * i128::from(DAY)
                    {
                        not_hungry.push(format!(
                            "#{} {} bought at {} kcal",
                            fact.id().raw(),
                            seats[&buyer],
                            level.available_kcal()
                        ));
                    }
                    let bought = uneaten.entry(buyer).or_default();
                    if !bought.is_empty() {
                        sequencing.push(format!(
                            "#{} {}: bought again holding uneaten purchases {:?} (gifts so far {})",
                            fact.id().raw(),
                            seats[&buyer],
                            bought,
                            gifts.get(&buyer).copied().unwrap_or(0)
                        ));
                    }
                    bought.push((item, fact.id().raw()));
                }
            }
            "items-produced" => {
                let holder = id_of(&value["holder"]).expect("a holder");
                let item = id_of(&value["item"]).expect("an item");
                if shops
                    .iter()
                    .any(|(shop, top, _)| *shop == holder && *top == item)
                {
                    *made_on.entry((holder, day_of(at))).or_default() +=
                        value["count"].as_i64().unwrap_or(0);
                }
            }
            "items-transferred" => {
                let from = id_of(&value["from"]).expect("from");
                let to = id_of(&value["to"]).expect("to");
                let item = id_of(&value["item"]).expect("an item");
                if people.contains(&from)
                    && seats.contains_key(&to)
                    && genesis.kcal.get(&item).copied().unwrap_or(0) > 0
                    && matches!(fact.caused_by(), Causation::Action(_))
                {
                    *gifts.entry(to).or_default() += value["count"].as_i64().unwrap_or(1);
                }
            }
            "wage-unpaid" => unpaid += 1,
            "funded" if *fact.caused_by() != Causation::WorldGenesis => {
                not_conserved.push(format!("#{} funded after genesis", fact.id().raw()));
            }
            _ => {}
        }
        if let Some(market) = market_fact(fact) {
            ledger
                .apply(&market)
                .unwrap_or_else(|error| panic!("#{} replays: {error}", fact.id().raw()));
            if let MarketFact::MoneyTransferred { from, to, amount } = market {
                let amount = i64::try_from(amount).expect("fits");
                *employer_flow.entry(from.raw()).or_default() -= amount;
                *employer_flow.entry(to.raw()).or_default() += amount;
                if seats.contains_key(&from.raw()) {
                    let total = spent.entry(from.raw()).or_default();
                    *total += amount;
                    if at >= start + (DAYS - 30) * DAY {
                        *monthly_spend.entry(from.raw()).or_default() += amount;
                    }
                    let given = gifts.get(&from.raw()).copied().unwrap_or(0);
                    let bound =
                        genesis.scaled_bound(genesis.initial_kcal[&from.raw()], at - start, given);
                    if i128::from(*total) * genesis.scale() > bound {
                        over_bound.push(format!(
                            "#{} {} spent {total} ¢ by day {}, over the bound {} ¢ (G {given})",
                            fact.id().raw(),
                            seats[&from.raw()],
                            day_of(at - start) + 1,
                            bound / genesis.scale()
                        ));
                    }
                    let balance = i64::try_from(ledger.wallets[&from]).expect("fits");
                    let low = lowest
                        .entry(from.raw())
                        .or_insert((balance, day_of(at - start) + 1));
                    if balance < low.0 {
                        *low = (balance, day_of(at - start) + 1);
                    }
                }
            }
            let sum: u64 = ledger.wallets.values().sum();
            // After genesis, whose `funded` facts build the total one by one.
            if *fact.caused_by() != Causation::WorldGenesis
                && i64::try_from(sum).expect("fits") != money
            {
                not_conserved.push(format!(
                    "#{}: wallets total {sum}, genesis {money}",
                    fact.id().raw()
                ));
            }
            // Shelf spells: a top kind at 0, from when until when.
            for (shop, _, _) in &shops {
                let held = top(*shop, &ledger);
                match (held, empty_since.get(shop)) {
                    (0, None) => {
                        empty_since.insert(*shop, at);
                    }
                    (1.., Some(from)) => {
                        // A spell of no duration (genesis states the shelf after the shop) is no spell.
                        if at > *from {
                            empty_spells.entry(*shop).or_default().push((*from, at));
                        }
                        empty_since.remove(shop);
                    }
                    _ => {}
                }
            }
        }
    }
    let last = ledger
        .non_empty_holdings()
        .into_iter()
        .map(|(k, v)| (k.raw(), v.into_iter().map(|(i, c)| (i.raw(), c)).collect()))
        .collect();
    shelves_at.entry(DAYS).or_insert(last);
    for (shop, from) in empty_since {
        empty_spells.entry(shop).or_default().push((from, end));
    }
    for (shop, item, demand) in &shops {
        // Days whose shift made less than a full shift's top kind (the first, partial day included).
        let full = genesis
            .jobs
            .values()
            .filter(|job| job.employer == *shop)
            .filter_map(|job| job.produces.get(item))
            .sum::<i64>();
        let first = day_of(start);
        let set = short_days.entry(*shop).or_default();
        for day in first..first + DAYS + 1 {
            if made_on.get(&(*shop, day)).copied().unwrap_or(0) < full {
                set.insert(day);
            }
        }
        println!(
            "seed {seed}: shop #{shop} top kind #{item} ({demand} a worst day): {} short shift(s) {:?}",
            set.len(),
            set.iter().take(12).collect::<Vec<_>>()
        );
    }
    // FB-S1: within 06:00–22:00 at least one top kind in stock; each shop's top kind in stock in its own
    // hours on a day whose preceding two shifts were full.
    let midnight = start - start.rem_euclid(DAY);
    let overlaps = |spells: &[(i64, i64)], from: i64, until: i64| {
        spells.iter().any(|(a, b)| *a < until && from < *b)
    };
    let mut stock_failures = Vec::new();
    for day in 0..=DAYS {
        let base = midnight + day * DAY;
        let (from, until) = (base + 6 * HOUR, base + 22 * HOUR);
        let both_empty = shops.iter().all(|(shop, _, _)| {
            overlaps(
                empty_spells.get(shop).map_or(&[][..], Vec::as_slice),
                from,
                until,
            )
        });
        if both_empty && shops.len() > 1 {
            // Located: a shared instant, not two disjoint spells.
            let spells: Vec<&Vec<(i64, i64)>> = shops
                .iter()
                .filter_map(|(s, _, _)| empty_spells.get(s))
                .collect();
            let shared = spells[0].iter().any(|(a, b)| {
                spells[1].iter().any(|(c, d)| {
                    let (lo, hi) = ((*a).max(*c).max(from), (*b).min(*d).min(until));
                    lo < hi
                })
            });
            if shared {
                stock_failures.push(format!("day {day}: both top kinds out inside 06:00–22:00"));
            }
        }
        for (shop, _, _) in &shops {
            let calendar_day = day_of(base);
            let short = &short_days[shop];
            if short.contains(&calendar_day) || short.contains(&(calendar_day - 1)) {
                continue;
            }
            for (open, close) in &genesis.hours[shop] {
                if overlaps(
                    empty_spells.get(shop).map_or(&[][..], Vec::as_slice),
                    base + open,
                    base + close,
                ) {
                    stock_failures.push(format!(
                        "day {day}: shop #{shop}'s top kind out in its hours"
                    ));
                }
            }
        }
    }
    // FB-N1.
    let mut famished = Vec::new();
    for (person, mut level) in reserve {
        level.advance(end);
        level.close(end);
        if seats.contains_key(&person) && level.longest > 24 * HOUR {
            let (from, to) = level.worst;
            // The last eight things the seat did before the spell, and the first four after it began.
            let none = Vec::new();
            let events = timeline.get(&person).unwrap_or(&none);
            let split = events.partition_point(|(at, _)| *at < from);
            let seen: Vec<&(i64, String)> = events
                [split.saturating_sub(8)..(split + 4).min(events.len())]
                .iter()
                .filter(|(at, _)| *at <= to)
                .collect();
            famished.push(format!(
                "{} famished {:.1} h from day {} {:02}:{:02} (wallet {}); around it {seen:?}",
                seats[&person],
                level.longest as f64 / HOUR as f64,
                from / DAY,
                from % DAY / HOUR,
                from % HOUR / 60,
                ledger
                    .wallets
                    .get(&EntityId::from_raw(person))
                    .copied()
                    .unwrap_or(0)
            ));
        }
    }

    let mut holds = true;
    holds &= verdict(
        &format!("seed {seed} FB-L1 spend within ρ_max·(D·t + C − R₀) + p_max·(1 + G)"),
        over_bound.is_empty(),
        &format!(
            "{} breach(es) {:?}; G per seat {gifts:?}",
            over_bound.len(),
            over_bound.iter().take(5).collect::<Vec<_>>()
        ),
    );
    let below: Vec<String> = lowest
        .iter()
        .filter(|(_, (balance, _))| *balance < cheapest)
        .map(|(seat, (balance, day))| format!("{} {balance} ¢ day {day}", seats[seat]))
        .collect();
    holds &= verdict(
        &format!("seed {seed} FB-L1 no wallet below {cheapest} ¢, zero wage-unpaid"),
        below.is_empty() && unpaid == 0,
        &format!("below {below:?}; wage-unpaid {unpaid}"),
    );
    holds &= verdict(
        &format!("seed {seed} FB-C1 wallets total {money} ¢ after every fact"),
        not_conserved.is_empty(),
        &format!("{:?}", not_conserved.iter().take(5).collect::<Vec<_>>()),
    );
    holds &= verdict(
        &format!("seed {seed} FB-L2 P1 every rule buy is food, at a reserve ≤ 800 kcal"),
        not_food.is_empty() && not_hungry.is_empty(),
        &format!(
            "non-food {:?}; not hungry {:?} ({} in all)",
            not_food.iter().take(5).collect::<Vec<_>>(),
            not_hungry.iter().take(5).collect::<Vec<_>>(),
            not_hungry.len()
        ),
    );
    holds &= verdict(
        &format!("seed {seed} FE-d (a) every nourishing eat by a seat at a reserve ≤ 800 kcal"),
        nibbled.is_empty(),
        &format!(
            "{} above the line {:?}",
            nibbled.len(),
            nibbled.iter().take(5).collect::<Vec<_>>()
        ),
    );
    println!(
        "RECORDED seed {seed} FB-L2 P3 sequencing: {} buy(s) with an uneaten purchase {:?}",
        sequencing.len(),
        sequencing.iter().take(5).collect::<Vec<_>>()
    );
    holds &= verdict(
        &format!("seed {seed} FB-S1 top kinds stocked"),
        stock_failures.is_empty(),
        &format!(
            "{} failure(s) {:?}",
            stock_failures.len(),
            stock_failures.iter().take(5).collect::<Vec<_>>()
        ),
    );
    holds &= verdict(
        &format!("seed {seed} FB-N1 nobody famished > 24 h"),
        famished.is_empty(),
        &format!("{famished:?}"),
    );
    for (day, shelves) in &shelves_at {
        let shown: Vec<String> = shops
            .iter()
            .map(|(shop, _, _)| format!("#{shop} {:?}", shelves.get(shop)))
            .collect();
        println!(
            "RECORDED seed {seed} shelves at day {day}: {}",
            shown.join("; ")
        );
    }
    // FB-H1: wallets, the last 30 days' spend, and the projected insolvency day.
    let (min_seat, (min_balance, min_day)) = lowest
        .iter()
        .min_by_key(|(_, (balance, _))| *balance)
        .map(|(seat, low)| (seats[seat].clone(), *low))
        .unwrap_or_default();
    println!("RECORDED seed {seed} lowest wallet: {min_seat} {min_balance} ¢ on day {min_day}");
    for (seat, name) in &seats {
        let wallet = i64::try_from(ledger.wallets[&EntityId::from_raw(*seat)]).expect("fits");
        let per_day = monthly_spend.get(seat).copied().unwrap_or(0) / 30;
        let income = genesis.jobs.contains_key(seat);
        let horizon = if income || per_day == 0 {
            "none (income or no spend)".to_owned()
        } else {
            format!("day {}", DAYS + wallet / per_day)
        };
        println!(
            "RECORDED seed {seed} FB-H1 {name}: wallet {wallet} ¢ at day 300, spend {per_day} ¢/day over days 271–300, insolvent at {horizon}"
        );
    }
    let employers: BTreeSet<u64> = genesis.jobs.values().map(|job| job.employer).collect();
    for employer in employers {
        println!(
            "RECORDED seed {seed} FB-H1 employer #{employer}: net {} ¢/day",
            employer_flow.get(&employer).copied().unwrap_or(0) / DAYS
        );
    }
    state_matches_replay(town, save, facts);
    holds
}

#[test]
#[ignore = "acceptance at the milestone (SPEED FIRST): FE-b §5.4, 300 days × seeds 1, 7, 42"]
fn three_hundred_days_keep_every_rule_seat_solvent_fed_and_stocked() {
    let town = Town::read(Path::new(MARKET_TOWN));
    // MINEWORLD_FB_SEEDS=1,7 narrows a diagnosis; the acceptance is the three seeds.
    let seeds: Vec<u64> = std::env::var("MINEWORLD_FB_SEEDS").map_or_else(
        |_| vec![1, 7, 42],
        |seeds| {
            seeds
                .split(',')
                .map(|seed| seed.trim().parse().expect("a seed"))
                .collect()
        },
    );
    let saves: Vec<(u64, headless::Scratch)> = seeds
        .into_iter()
        .map(|seed| (seed, fresh(&format!("food-liquidity-{seed}"))))
        .collect();
    std::thread::scope(|scope| {
        for (seed, save) in &saves {
            scope.spawn(move || run_market(*seed, 300, Some(save)));
        }
    });
    let mut holds = true;
    for (seed, save) in &saves {
        holds &= proof(&town, *seed, &facts_of(save), save);
    }
    assert!(holds, "FE-b §5.4: see the FAIL lines above");
}

// ── FB-A1 and FB-M1: recorded, not gated ─────────────────────────────────────────────────────────

/// Purchases by kind and shop per day, non-food purchases per 30-day bucket, gifts and meals per day,
/// and the lowest wallet per seat, of one 30-day run of `pack`.
fn record_aliveness(label: &str, pack: &Path, decisions: Option<&str>) {
    let save = fresh(&format!("food-liquidity-aliveness-{label}"));
    let pack_text = pack.to_str().expect("a path").to_owned();
    let save_text = save.to_str().expect("a path").to_owned();
    let mut arguments = vec![
        "run",
        &pack_text,
        "--headless",
        "--seed",
        "7",
        "--days",
        "30",
        "--save",
        &save_text,
    ];
    if let Some(decisions) = decisions {
        arguments.extend(["--decisions", decisions]);
    }
    let output = mineworld(&arguments);
    assert!(output.status.success(), "{label}: {}", stderr(&output));
    let town = Town::read(pack);
    let facts = facts_of(&save);
    let nourishing: BTreeSet<u64> = facts
        .iter()
        .filter(|fact| fact.event_type().as_str() == "nourishment-assigned")
        .filter_map(|fact| {
            let value = payload(fact);
            let fed = value["nourishment"]["food-energy"]["energy_kcal"]
                .as_i64()
                .or_else(|| value["nourishment"]["unitless"]["hunger"].as_i64())?;
            (fed > 0).then(|| id_of(&value["item"]))?
        })
        .collect();
    let mut by_kind: BTreeMap<(String, String), u64> = BTreeMap::new();
    let mut non_food = 0u64;
    let (mut given, mut eaten) = (0u64, 0u64);
    let mut ledger = Ledger::default();
    let mut lowest: BTreeMap<String, u64> = BTreeMap::new();
    for fact in &facts {
        let value = payload(fact);
        match fact.event_type().as_str() {
            "sold" => {
                let item = id_of(&value["item"]).expect("an item");
                let seller = id_of(&value["seller"]).expect("a seller");
                *by_kind
                    .entry((
                        town.key(EntityId::from_raw(seller)),
                        town.key(EntityId::from_raw(item)),
                    ))
                    .or_default() += 1;
                if !nourishing.contains(&item) {
                    non_food += 1;
                }
            }
            "items-transferred"
                if matches!(fact.caused_by(), Causation::Action(_))
                    && town
                        .people
                        .iter()
                        .any(|p| Some(p.raw()) == id_of(&value["from"])) =>
            {
                given += 1;
            }
            // An eat: a whole unit or, since FE-d, one portion (Q-FEd-8).
            "items-consumed" | "portion-used" => eaten += 1,
            _ => {}
        }
        if let Some(market) = market_fact(fact) {
            ledger.apply(&market).expect("replays");
            if let MarketFact::MoneyTransferred { from, .. } = market
                && town.people.contains(&from)
            {
                let balance = ledger.wallets[&from];
                let low = lowest.entry(town.key(from)).or_insert(balance);
                *low = (*low).min(balance);
            }
        }
    }
    // The sold facts that are gifts' halves are not gifts: `given` counts people's hand-overs only.
    let sales: u64 = by_kind.values().sum();
    println!(
        "RECORDED FB-A1 {label}: {sales} purchases in 30 days ({:.1}/day)",
        sales as f64 / 30.0
    );
    for ((shop, kind), count) in &by_kind {
        println!(
            "RECORDED FB-A1 {label}:   {shop} {kind}: {count} ({:.2}/day)",
            *count as f64 / 30.0
        );
    }
    println!(
        "RECORDED FB-A1 {label}: non-food purchases (coffee, tea, newspaper) {non_food} in days 1–30; \
         gifts {:.1}/day; consumptions {:.1}/day; lowest wallets {lowest:?}",
        given as f64 / 30.0,
        eaten as f64 / 30.0
    );
}

#[test]
#[ignore = "recorded at the milestone (FE-b FB-A1): MINEWORLD_FB_BASE_WORLD=<base market-town copy> to compare"]
fn aliveness_before_and_after_is_recorded() {
    if let Some(base) = std::env::var_os("MINEWORLD_FB_BASE_WORLD") {
        record_aliveness("base", Path::new(&base), None);
    }
    record_aliveness("head", Path::new(MARKET_TOWN), None);
}

#[test]
#[ignore = "recorded at the milestone (FE-b FB-M1): every seat motivated, outside the guarantee"]
fn all_motivated_market_town_is_recorded() {
    let all_motivated = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../cognition/motivated/examples/social-cafe-all-motivated.yaml"
    );
    record_aliveness("all-motivated", Path::new(MARKET_TOWN), Some(all_motivated));
}

/// FB-N1's diagnosis (recorded): each seat's longest spell without a walk, a sleep or a wake over 300
/// days of seed `MINEWORLD_FB_SEEDS` (first; default 1), for this head and, with
/// MINEWORLD_FB_BASE_WORLD, the base world — whether a seat that stops acting is FE-b's or older.
#[test]
#[ignore = "diagnosis (FE-b FB-N1): longest idle spell per seat, 300 days"]
fn idle_spells_are_recorded() {
    let seed: u64 = std::env::var("MINEWORLD_FB_SEEDS")
        .ok()
        .and_then(|seeds| seeds.split(',').next()?.trim().parse().ok())
        .unwrap_or(1);
    let mut worlds = vec![("head", std::path::PathBuf::from(MARKET_TOWN))];
    if let Some(base) = std::env::var_os("MINEWORLD_FB_BASE_WORLD") {
        worlds.push(("base", base.into()));
    }
    for (label, pack) in worlds {
        let save = fresh(&format!("food-liquidity-idle-{label}"));
        market::run_pack(&pack, seed, 300, Some(&save));
        let town = Town::read(&pack);
        let seats: BTreeMap<u64, String> = town
            .seat_ids()
            .into_iter()
            .map(|(seat, id)| (id.raw(), seat))
            .collect();
        let mut last: BTreeMap<u64, i64> = BTreeMap::new();
        let mut longest: BTreeMap<u64, (i64, i64)> = BTreeMap::new();
        for fact in facts_of(&save) {
            if !matches!(
                fact.event_type().as_str(),
                "walk-started" | "fell-asleep" | "woke"
            ) {
                continue;
            }
            let Some(person) = id_of(&payload(&fact)["person"]).filter(|p| seats.contains_key(p))
            else {
                continue;
            };
            let at = fact.at().seconds();
            if let Some(before) = last.insert(person, at) {
                let spell = longest.entry(person).or_insert((0, 0));
                if at - before > spell.0 {
                    *spell = (at - before, before);
                }
            }
        }
        for (person, (spell, from)) in &longest {
            println!(
                "RECORDED idle {label} seed {seed} {}: longest {:.1} h from day {} {:02}:{:02}",
                seats[person],
                *spell as f64 / HOUR as f64,
                from / DAY,
                from % DAY / HOUR,
                from % HOUR / 60
            );
        }
    }
}
