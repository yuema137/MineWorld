//! The `motives` component: a Person's social balance as last reduced, the contact they are in, and the
//! rates in force since then (`pr-mt1-traits-social.md` D-MT1-5).
//!
//! ```text
//! Motivation { level −1 000 … 1 000, at, contact { conversations ≤ 32, activities ≤ 4, ignored },
//!              rates { alone target and half-life, contact target and half-life },
//!              felt { company, solitude } }
//! ```
//!
//! The rates are the catalog's after the trait binding and the provisions in force, fixed when the
//! level was last folded: so the level at any later instant is a pure function of this component and
//! the instant (I-MT1-3), and a trait or provision changed afterwards takes effect from the next fold,
//! never retroactively (T-8, T-9).
//!
//! `felt` is the band of each owned feeling when the level was last folded: with a `felt_margin` a word lasts
//! a little below the threshold where it began, so the level alone does not say it (`ARC-419`). Between two
//! folds the level moves one way only, so these bands and the level are all the history needed. Absent, the
//! bands are those of the level itself: a balance never folded, or one whose thresholds have just been set.

use std::collections::BTreeSet;

use mineworld_contracts::{EntityId, ProcessId, WorldTime};
use mineworld_kernel::owned_component;
use serde::{Deserialize, Serialize};

use crate::half_life::relax;
use crate::system::MotivationSystem;

/// The most open conversations kept for one Person; a further one is counted, not kept.
pub const CONVERSATIONS_LIMIT: usize = 32;

/// The most group activities kept for one Person.
pub const ACTIVITIES_LIMIT: usize = 4;

/// The balance's rates in force: each situation's target and half-life, seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rates {
    /// The target while alone.
    pub alone_target: i16,
    /// The half-life while alone, seconds.
    pub alone_half_life: u32,
    /// The target while in contact.
    pub contact_target: i16,
    /// The half-life while in contact, seconds.
    pub contact_half_life: u32,
}

/// The contact episodes a Person is in.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContactSet {
    /// The partners of each open conversation.
    pub conversations: BTreeSet<EntityId>,
    /// The group activities they take part in.
    pub activities: BTreeSet<ProcessId>,
    /// Episodes past the limits, counted (the pack's diagnostics; never a fact).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub ignored: u32,
}

fn is_zero(count: &u32) -> bool {
    *count == 0
}

/// The band of each owned feeling at one instant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeltBands {
    /// Wanting company.
    pub company: u8,
    /// Wanting solitude.
    pub solitude: u8,
}

impl ContactSet {
    /// Whether any episode is open.
    pub fn any(&self) -> bool {
        !self.conversations.is_empty() || !self.activities.is_empty()
    }
}

/// A Person's social balance as last reduced.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Motivation {
    level: i16,
    at: WorldTime,
    contact: ContactSet,
    rates: Rates,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    felt: Option<FeltBands>,
}

owned_component! {
    component = Motivation,
    owner = MotivationSystem,
    component_type = "motives",
    schema_version = 1,
}

impl Motivation {
    /// A balance of `level` at `at`, alone, under `rates`.
    pub const fn new(level: i16, at: WorldTime, rates: Rates) -> Self {
        Self {
            level,
            at,
            contact: ContactSet {
                conversations: BTreeSet::new(),
                activities: BTreeSet::new(),
                ignored: 0,
            },
            rates,
            felt: None,
        }
    }

    /// The instant it was last folded.
    pub const fn at(&self) -> WorldTime {
        self.at
    }

    /// The contact episodes open.
    pub const fn contact(&self) -> &ContactSet {
        &self.contact
    }

    /// The rates in force since the last fold.
    pub const fn rates(&self) -> Rates {
        self.rates
    }

    /// The bands kept at the last fold; `None` where they are those of the level it holds.
    pub const fn felt(&self) -> Option<FeltBands> {
        self.felt
    }

    /// The target and half-life of the situation it is in.
    fn situation(&self) -> (i32, u64) {
        if self.contact.any() {
            (
                i32::from(self.rates.contact_target),
                u64::from(self.rates.contact_half_life),
            )
        } else {
            (
                i32::from(self.rates.alone_target),
                u64::from(self.rates.alone_half_life),
            )
        }
    }

    /// The balance at `now` (closed form; `now` before the fold reads the folded level).
    pub fn level(&self, now: WorldTime) -> i16 {
        let (target, half_life) = self.situation();
        let elapsed = now.seconds() - self.at.seconds();
        let level = relax(i32::from(self.level), target, elapsed, half_life);
        i16::try_from(level.clamp(-1_000, 1_000)).expect("clamped")
    }

    /// Brought to `at` under the old situation and rates, where its bands are `felt`, then given `rates`.
    pub fn folded(&self, at: WorldTime, rates: Rates, felt: FeltBands) -> Self {
        Self {
            level: self.level(at),
            at,
            contact: self.contact.clone(),
            rates,
            felt: Some(felt),
        }
    }

    /// The same balance without its kept bands: the thresholds they were read with are no longer in force.
    pub fn unfelt(self) -> Self {
        Self { felt: None, ..self }
    }

    /// The contact set, for a change already folded to its instant.
    pub fn contact_mut(&mut self) -> &mut ContactSet {
        &mut self.contact
    }
}
