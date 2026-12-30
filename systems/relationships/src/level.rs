//! The levels a relationship is named by — what a biography and a client can say, derived from values.

use serde::{Deserialize, Serialize};

/// How well one person knows and regards another, as a name (`step-09-social.md` SD-7).
///
/// Ordered, so a crossing has a direction. Derived from the values, never stored: the values are the
/// state, the level is a reading of it.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    /// Known, and no more.
    Acquaintance,
    /// Familiarity at least 300 and regard at least 100.
    Friendly,
    /// Familiarity at least 600 and regard at least 300.
    Friend,
    /// Familiarity at least 900 and regard at least 600.
    Close,
}

impl Level {
    /// The lowest familiarity and regard that read as this level: the one table of the thresholds, which
    /// [`level`] reads and an authored `level:` starts at (`ARC-400`).
    pub const fn lowest(self) -> (i32, i32) {
        match self {
            Self::Close => (900, 600),
            Self::Friend => (600, 300),
            Self::Friendly => (300, 100),
            Self::Acquaintance => (0, 0),
        }
    }

    const fn reached(self, familiarity: i32, regard: i32) -> bool {
        let (least_familiarity, least_regard) = self.lowest();
        familiarity >= least_familiarity && regard >= least_regard
    }
}

/// The level these values read as. Both thresholds must hold: knowing somebody well and thinking
/// little of them is not friendship.
pub const fn level(familiarity: i32, regard: i32) -> Level {
    if Level::Close.reached(familiarity, regard) {
        Level::Close
    } else if Level::Friend.reached(familiarity, regard) {
        Level::Friend
    } else if Level::Friendly.reached(familiarity, regard) {
        Level::Friendly
    } else {
        Level::Acquaintance
    }
}

#[cfg(test)]
mod tests {
    use super::{Level, level};

    /// An authored `level:` starts at values that read back as that level, at its literal lowest.
    #[test]
    fn a_levels_lowest_values_read_as_that_level() {
        for (expected, lowest) in [
            (Level::Close, (900, 600)),
            (Level::Friend, (600, 300)),
            (Level::Friendly, (300, 100)),
            (Level::Acquaintance, (0, 0)),
        ] {
            assert_eq!(expected.lowest(), lowest);
            assert_eq!(level(lowest.0, lowest.1), expected);
        }
    }

    /// Each boundary, one either side, as SD-7's literals.
    #[test]
    fn every_boundary_is_where_sd_7_puts_it() {
        for (familiarity, regard, expected) in [
            (299, 1_000, Level::Acquaintance),
            (300, 99, Level::Acquaintance),
            (300, 100, Level::Friendly),
            (599, 1_000, Level::Friendly),
            (600, 299, Level::Friendly),
            (600, 300, Level::Friend),
            (899, 1_000, Level::Friend),
            (900, 599, Level::Friend),
            (900, 600, Level::Close),
            (1_000, 1_000, Level::Close),
            (1_000, -1_000, Level::Acquaintance),
        ] {
            assert_eq!(
                level(familiarity, regard),
                expected,
                "familiarity {familiarity}, regard {regard}"
            );
        }
    }
}
