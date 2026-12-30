//! Urges: every motive's intensity on one 0 … 1 000 scale at an instant, and its band
//! (`pr-mt1-traits-social.md` D-MT1-3, D-MT1-5, D-MT1-6; `motivation.md` §§3.4–3.5).
//!
//! ```text
//! company    max(0, balance)                     owned (the social balance)
//! solitude   max(0, −balance)                    owned; both keep the band they had until the intensity is
//!                                                `felt_margin` below where it began (`ARC-419`)
//! food       food_curve(felt hunger)             needs' own `felt_hunger`, never recomputed (M-C, ARC-401)
//! sleep      sleep_curve(KSS tenths)             three-process, awake; read on the grid from the epoch,
//!                                                at the later of the grid instant and needs' last fold
//!            tiredness_curve(tiredness)          linear
//! ```
//!
//! A derived urge is absent where its input is: no `needs` on the Person, or asleep under three-process
//! (KSS rates waking states). Nothing here writes.

use mineworld_contracts::{EntityId, WorldTime};
use mineworld_kernel::WorldRead;
use mineworld_needs::interactions::{TirednessModel, parameters as needs_parameters, rates};
use mineworld_needs::three_process::disclosed_kss;
use mineworld_needs::waking::awake_since;
use mineworld_needs::{Mode, Needs, felt_hunger};

use crate::component::{FeltBands, Motivation};
use crate::interactions::{MotivationParameters, Motive, Thresholds};

/// An urge's identity: the slug the record and the felt list use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum UrgeId {
    /// Wanting company (the balance above zero).
    Company,
    /// Wanting solitude (the balance below zero).
    Solitude,
    /// Wanting food.
    Food,
    /// Wanting sleep.
    Sleep,
}

impl UrgeId {
    /// Its slug.
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Company => "company",
            Self::Solitude => "solitude",
            Self::Food => "food",
            Self::Sleep => "sleep",
        }
    }

    /// Whether it is an owned motive's: only those are felt (D-MT1-3).
    pub const fn owned(self) -> bool {
        matches!(self, Self::Company | Self::Solitude)
    }
}

/// One urge at one instant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Urge {
    /// Which.
    pub id: UrgeId,
    /// Its intensity, 0 … 1 000.
    pub intensity: u16,
    /// Its band.
    pub band: u8,
}

fn urge(id: UrgeId, intensity: u16, thresholds: &Thresholds) -> Urge {
    Urge {
        id,
        intensity,
        band: thresholds.band(intensity),
    }
}

/// The owned urges at `now` from the balance: a band begins at its threshold and eases `felt_margin` below
/// it, from the bands kept at the last fold.
pub fn social(motivation: &Motivation, now: WorldTime, found: &MotivationParameters) -> [Urge; 2] {
    let [company, solitude] = intensities(motivation.level(now));
    // Never folded, or folded under another section: the bands of the level it holds.
    let kept = motivation.felt().unwrap_or_else(|| {
        let [company, solitude] = intensities(motivation.level(motivation.at()));
        FeltBands {
            company: found.company_thresholds.band(company),
            solitude: found.solitude_thresholds.band(solitude),
        }
    });
    let margin = found.felt_margin;
    [
        Urge {
            id: UrgeId::Company,
            intensity: company,
            band: found
                .company_thresholds
                .eased_band(company, kept.company, margin),
        },
        Urge {
            id: UrgeId::Solitude,
            intensity: solitude,
            band: found
                .solitude_thresholds
                .eased_band(solitude, kept.solitude, margin),
        },
    ]
}

/// The two sides of a balance: how much company is wanted, and how much solitude.
fn intensities(level: i16) -> [u16; 2] {
    [level, -level].map(|side| u16::try_from(side.max(0)).expect("non-negative"))
}

/// The bands of the owned urges at `now`: what a fold keeps.
pub(crate) fn felt_bands(
    motivation: &Motivation,
    now: WorldTime,
    found: &MotivationParameters,
) -> FeltBands {
    let [company, solitude] = social(motivation, now, found);
    FeltBands {
        company: company.band,
        solitude: solitude.band,
    }
}

/// The food urge a felt hunger of `hunger` makes.
pub(crate) fn food_urge(hunger: u16, found: &MotivationParameters) -> Urge {
    let intensity = found.food_curve.at(i32::from(hunger));
    urge(UrgeId::Food, intensity, &found.food_thresholds)
}

/// The food urge at `now`, from the hunger needs says the person feels.
pub fn food(
    read: &WorldRead<'_>,
    person: EntityId,
    now: WorldTime,
    found: &MotivationParameters,
) -> Option<Urge> {
    let needs = read.component::<Needs>(person)?;
    let body = needs_parameters(read, person);
    Some(food_urge(felt_hunger(needs, now, &body)?, found))
}

/// The grid instant at or before `now`: `⌊now / g⌋ · g` from the epoch.
pub fn grid_floor(now: WorldTime, grid_seconds: u16) -> WorldTime {
    let grid = i64::from(grid_seconds.max(1));
    WorldTime::from_seconds(now.seconds().div_euclid(grid) * grid)
}

/// Whether the sleep urge is read on the grid for `person` (three-process tiredness).
pub fn on_grid(read: &WorldRead<'_>, person: EntityId) -> bool {
    needs_parameters(read, person).tiredness_model == TirednessModel::ThreeProcess
}

/// The sleep urge at `now`, from needs' own KSS (three-process, awake) or tiredness (linear).
pub fn sleep(
    read: &WorldRead<'_>,
    person: EntityId,
    now: WorldTime,
    found: &MotivationParameters,
) -> Option<Urge> {
    let needs = read.component::<Needs>(person)?;
    let body = needs_parameters(read, person);
    let intensity = match body.tiredness_model {
        TirednessModel::Linear => {
            let (_, tiredness) = needs.current(now, &rates(&body), body.energy_kcal_per_day)?;
            found.tiredness_curve.at(i32::from(tiredness))
        }
        TirednessModel::ThreeProcess => {
            let kss = grid_kss(read, person, now, found.sleep_grid_seconds)?;
            found.sleep_curve.at(i32::from(kss))
        }
    };
    Some(urge(UrgeId::Sleep, intensity, &found.sleep_thresholds))
}

/// The disclosed KSS tenths the three-process sleep urge reads at `now`: needs' own value at the grid
/// instant `⌊now / g⌋ · g`, or at needs' last fold if later. `None` asleep or without needs.
pub fn grid_kss(
    read: &WorldRead<'_>,
    person: EntityId,
    now: WorldTime,
    grid_seconds: u16,
) -> Option<u16> {
    let needs = read.component::<Needs>(person)?;
    if needs.mode() == Mode::Asleep {
        return None;
    }
    let body = needs_parameters(read, person);
    let grid = grid_floor(now, grid_seconds);
    let instant = if grid < needs.tiredness().at() {
        needs.tiredness().at()
    } else {
        grid
    };
    let since = awake_since(read, person, needs)?;
    let raw = needs.raw_kss_tenths(instant, &body, since)?;
    Some(disclosed_kss(raw))
}

/// Every urge the world's catalog lists for `person` at `now`, in the record's order.
pub fn urges(
    read: &WorldRead<'_>,
    person: EntityId,
    motivation: &Motivation,
    now: WorldTime,
    found: &MotivationParameters,
) -> Vec<Urge> {
    let mut all = Vec::new();
    if found.motives.has(Motive::Social) {
        all.extend(social(motivation, now, found));
    }
    if found.motives.has(Motive::Food) {
        all.extend(food(read, person, now, found));
    }
    if found.motives.has(Motive::Sleep) {
        all.extend(sleep(read, person, now, found));
    }
    all
}
