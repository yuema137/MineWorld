//! The motives a `drive` seat compares, as `motivation`'s `motives` record names them.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One motive.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Motive {
    /// Wanting company.
    Company,
    /// Wanting to be alone.
    Solitude,
    /// Wanting food.
    Food,
    /// Wanting sleep.
    Sleep,
}

impl Motive {
    /// Every motive.
    pub const ALL: [Self; 4] = [Self::Company, Self::Solitude, Self::Food, Self::Sleep];

    /// Its id in the `motives` record and in `decisions.yaml`.
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Company => "company",
            Self::Solitude => "solitude",
            Self::Food => "food",
            Self::Sleep => "sleep",
        }
    }

    /// The motive `slug` names.
    pub fn named(slug: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|motive| motive.slug() == slug)
    }

    /// How many bands `motivation` divides it into: one more than its thresholds.
    pub const fn bands(self) -> u8 {
        match self {
            Self::Company | Self::Solitude => 3,
            Self::Food | Self::Sleep => 4,
        }
    }
}

/// One value for each motive.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, JsonSchema)]
pub struct PerMotive<T> {
    /// `company`'s.
    pub company: T,
    /// `solitude`'s.
    pub solitude: T,
    /// `food`'s.
    pub food: T,
    /// `sleep`'s.
    pub sleep: T,
}

impl<T> PerMotive<T> {
    /// `motive`'s value.
    pub const fn of(&self, motive: Motive) -> &T {
        match motive {
            Motive::Company => &self.company,
            Motive::Solitude => &self.solitude,
            Motive::Food => &self.food,
            Motive::Sleep => &self.sleep,
        }
    }

    /// `motive`'s value, to set.
    pub const fn of_mut(&mut self, motive: Motive) -> &mut T {
        match motive {
            Motive::Company => &mut self.company,
            Motive::Solitude => &mut self.solitude,
            Motive::Food => &mut self.food,
            Motive::Sleep => &mut self.sleep,
        }
    }
}
