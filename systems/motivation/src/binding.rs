//! The trait binding: which attribute modulates which parameter, and how (`pr-mt1-traits-social.md`
//! D-MT1-4). The pack names no trait: a world's `configure/motivation.yaml` does.
//!
//! ```text
//! entry      { parameter: alone_half_life | contact_half_life, attribute: <qualified id>,
//!              quantity: { exponent_per_unit: k } | table: { <slug>: e, … } }
//! exponent   quantity: e = k × score (score at the declaration's scale, truncated toward zero);
//!            level / category: e = table[slug]; flag: e = table["true" | "false"]; absent or unlisted: 0
//! sum        the entries on one parameter add, refused at load if their largest possible sum passes
//!            ±4 000 (×1/16 … ×16)
//! effect     parameter × 2^(e / 1 000)  (`half_life::scaled`)
//! ```
//!
//! The binding is read when a level is folded (`system.rs`), so an evolving trait takes effect from the
//! next fold, never retroactively.

use std::collections::BTreeMap;
use std::fmt;

use mineworld_attributes_model::{AttributeValue, QualifiedId, Traits};
use mineworld_contracts::EntityId;
use mineworld_kernel::WorldRead;
use mineworld_sdk::interactions::ParameterBound;
use serde::{Deserialize, Serialize};

/// The largest summed exponent on one parameter, per-mille: ×16.
pub const EXPONENT_LIMIT: i32 = 4_000;

/// The most entries a binding holds.
pub const ENTRIES_LIMIT: usize = 16;

/// A parameter a trait may modulate.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Modulated {
    /// The social balance's half-life while alone.
    AloneHalfLife,
    /// The social balance's half-life while in contact.
    ContactHalfLife,
}

/// A `quantity` attribute's map: per-mille exponent per unit of score.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PerUnit {
    /// Per-mille exponent per whole unit of the score.
    pub exponent_per_unit: i32,
}

/// One binding entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// The parameter it modulates.
    pub parameter: Modulated,
    /// The attribute's qualified id (`<pack>.<attribute>`).
    pub attribute: String,
    /// For a `quantity` attribute.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity: Option<PerUnit>,
    /// For a `level`, `category` or `flag` attribute: per-mille exponent per value slug.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub table: Option<BTreeMap<String, i32>>,
}

impl Entry {
    /// The largest exponent this entry can give, in magnitude, for a score in −1 … +1 or any slug.
    fn largest(&self) -> i32 {
        match (&self.quantity, &self.table) {
            (Some(per_unit), None) => per_unit.exponent_per_unit.saturating_abs(),
            (None, Some(table)) => table
                .values()
                .map(|e| e.saturating_abs())
                .max()
                .unwrap_or(0),
            _ => i32::MAX,
        }
    }

    /// Its exponent for `value`.
    fn exponent(&self, value: &AttributeValue) -> i32 {
        match (value, &self.quantity, &self.table) {
            (AttributeValue::Quantity(score), Some(per_unit), _) => {
                let unit = 10i64.pow(u32::from(score.scale()));
                let e = i64::from(per_unit.exponent_per_unit) * score.value() / unit;
                i32::try_from(e.clamp(-i64::from(EXPONENT_LIMIT), i64::from(EXPONENT_LIMIT)))
                    .expect("clamped")
            }
            (AttributeValue::Level(level), _, Some(table)) => {
                table.get(level.slug.as_str()).copied().unwrap_or(0)
            }
            (AttributeValue::Category(slug), _, Some(table)) => {
                table.get(slug.as_str()).copied().unwrap_or(0)
            }
            (AttributeValue::Flag(flag), _, Some(table)) => table
                .get(if *flag { "true" } else { "false" })
                .copied()
                .unwrap_or(0),
            _ => 0,
        }
    }
}

/// A world's binding: no entry by default, so an unconfigured world modulates nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(transparent)]
pub struct Binding(pub Vec<Entry>);

impl fmt::Display for Binding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} entries", self.0.len())
    }
}

impl Binding {
    /// The summed per-mille exponent `person`'s stored traits give `parameter`, clamped to the limit.
    /// `overlay` holds values a fact being reduced states, read before the stored ones: so the result
    /// does not depend on whether `attributes` reduced that fact first (registration order).
    pub fn exponent(
        &self,
        read: &WorldRead<'_>,
        person: EntityId,
        parameter: Modulated,
        overlay: &[(QualifiedId, AttributeValue)],
    ) -> i32 {
        let traits = read.component::<Traits>(person);
        let sum: i32 = self
            .0
            .iter()
            .filter(|entry| entry.parameter == parameter)
            .filter_map(|entry| {
                let id = QualifiedId::new(&entry.attribute).ok()?;
                let stated = overlay
                    .iter()
                    .find(|(overlaid, _)| *overlaid == id)
                    .map(|(_, value)| value);
                stated
                    .or_else(|| traits.and_then(|traits| traits.value(&id)))
                    .map(|value| entry.exponent(value))
            })
            .sum();
        sum.clamp(-EXPONENT_LIMIT, EXPONENT_LIMIT)
    }
}

/// The bound of [`Binding`]: at most 16 entries, each a qualified id with exactly one map, and on each
/// parameter a largest possible sum within ±4 000.
pub struct ValidBinding;

impl ParameterBound<Binding> for ValidBinding {
    fn admits(&self, value: &Binding) -> bool {
        if value.0.len() > ENTRIES_LIMIT {
            return false;
        }
        let shaped = value.0.iter().all(|entry| {
            QualifiedId::new(&entry.attribute).is_ok()
                && (entry.quantity.is_some() != entry.table.is_some())
        });
        let within = [Modulated::AloneHalfLife, Modulated::ContactHalfLife]
            .iter()
            .all(|parameter| {
                value
                    .0
                    .iter()
                    .filter(|entry| entry.parameter == *parameter)
                    .map(Entry::largest)
                    .fold(0i64, |sum, largest| sum + i64::from(largest))
                    <= i64::from(EXPONENT_LIMIT)
            });
        shaped && within
    }

    fn describe(&self) -> String {
        "at most 16 entries, each a qualified attribute id with exactly one of `quantity` or `table`, \
         whose largest exponents on one parameter sum to at most 4 000 per-mille"
            .to_owned()
    }
}
