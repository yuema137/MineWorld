//! This pack's section, `configure/recollection.yaml` (`docs/DECISIONS.md` `ARC-63`, `ARC-405`): how long
//! people remember, and how much.
//!
//! ```yaml
//! parameters:
//!   - { held_days: 30, lasting_held_days: 180, held_at_most_days: 365, rows_max: 128 }
//!   - { slot_days: { economy.price-at: 14 }, slots_off: [economy.i-was-paid] }
//!   - { actor: forgetful, held_percent: 50 }
//! ```
//!
//! ```text
//! held for = min(days, 8) × held_days of the slot × held_percent ÷ 100 world days after it was last
//!            perceived, at least 1 and never more than held_at_most_days
//! ```
//!
//! Every field may be scoped by the person (`actor`), so a class can remember for longer or for less.
//! The numbers are authored, not fitted (`person-memory.md` §3.5): a study that rests on them sets and
//! reports them. No action and no fact is governed: the pack has none a person perceives.

use std::collections::{BTreeMap, BTreeSet};

use mineworld_contracts::{ComponentTypeId, EntityId, EventTypeId};
use mineworld_kernel::WorldRead;
use mineworld_presence::lesson::{SlotId, declared_slot, registered_lessons};
use mineworld_sdk::interactions::{
    self, InteractionSection, ParameterBound, Resolved, Role, Roles,
};
use serde::{Deserialize, Serialize};

use crate::codec;
use crate::component::Row;
use crate::system::RecollectionSystem;

/// How many different days count: perceived on eight days, a thing is held eight times as long.
const DAYS_COUNTED: u16 = 8;

/// Held days per slot, where a world wants other than the general ones.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SlotDays(pub BTreeMap<SlotId, u16>);

impl core::fmt::Display for SlotDays {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let days: Vec<String> = self
            .0
            .iter()
            .map(|(slot, days)| format!("{slot}: {days}"))
            .collect();
        write!(f, "{{ {} }}", days.join(", "))
    }
}

impl schemars::JsonSchema for SlotDays {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        std::borrow::Cow::Borrowed("SlotDays")
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "object",
            "additionalProperties": { "type": "integer", "minimum": 1, "maximum": DAYS_MAX },
            "description": "World days a row of the named slot is held; the general days for any other.",
        })
    }
}

/// Slots nobody learns.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SlotsOff(pub BTreeSet<SlotId>);

impl core::fmt::Display for SlotsOff {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let slots: Vec<&str> = self.0.iter().map(SlotId::as_str).collect();
        write!(f, "[{}]", slots.join(", "))
    }
}

impl schemars::JsonSchema for SlotsOff {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        std::borrow::Cow::Borrowed("SlotsOff")
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "array",
            "items": { "type": "string" },
            "description": "Slots nobody learns.",
        })
    }
}

/// The most days any setting may state.
const DAYS_MAX: u16 = 3_650;

/// The bound of [`SlotDays`] and [`SlotsOff`]: slots this build's packs declare.
pub struct DeclaredSlots;

impl DeclaredSlots {
    fn names() -> String {
        let mut names: Vec<String> = registered_lessons()
            .iter()
            .flat_map(|provider| provider.slots())
            .map(|declared| declared.slot().to_string())
            .collect();
        names.sort();
        names.join(", ")
    }
}

impl ParameterBound<SlotDays> for DeclaredSlots {
    fn admits(&self, value: &SlotDays) -> bool {
        value
            .0
            .iter()
            .all(|(slot, days)| (1..=DAYS_MAX).contains(days) && declared_slot(slot).is_some())
    }

    fn describe(&self) -> String {
        format!("1 … {DAYS_MAX} days per slot, of {}", Self::names())
    }
}

impl ParameterBound<SlotsOff> for DeclaredSlots {
    fn admits(&self, value: &SlotsOff) -> bool {
        value.0.iter().all(|slot| declared_slot(slot).is_some())
    }

    fn describe(&self) -> String {
        format!("a list of slots, of {}", Self::names())
    }
}

mineworld_sdk::parameters! {
    /// What a world may choose about how people remember.
    pub struct RecollectionParameters, partial RecollectionPartial {
        /// World days an ordinary thing is held after it was last perceived.
        held_days: u16 = 30, 1 ..= DAYS_MAX;
        /// World days a thing its owner calls lasting is held: a vote.
        lasting_held_days: u16 = 180, 1 ..= DAYS_MAX;
        /// The most world days anything is held, however often it was perceived.
        held_at_most_days: u16 = 365, 1 ..= DAYS_MAX;
        /// The most rows a person keeps.
        rows_max: u16 = 128, 1 ..= 1_024;
        /// Every held time in per cent: 50 for somebody who forgets twice as fast.
        held_percent: u16 = 100, 1 ..= 1_000;
        /// World days for named slots, instead of the two general numbers.
        slot_days: SlotDays = SlotDays::default(), DeclaredSlots;
        /// Slots nobody learns.
        slots_off: SlotsOff = SlotsOff::default(), DeclaredSlots;
    }
}

impl RecollectionParameters {
    /// How many world days `row` is held after it was last perceived.
    pub(crate) fn held(&self, row: &Row) -> i64 {
        let general = if is_lasting(row.slot()) {
            self.lasting_held_days
        } else {
            self.held_days
        };
        let days = self.slot_days.0.get(row.slot()).copied().unwrap_or(general);
        let held = i64::from(days)
            * i64::from(row.days().min(DAYS_COUNTED))
            * i64::from(self.held_percent)
            / 100;
        held.clamp(1, i64::from(self.held_at_most_days))
    }
}

/// Whether `slot`'s owner declares it lasting.
pub(crate) fn is_lasting(slot: &SlotId) -> bool {
    declared_slot(slot).is_some_and(|declared| declared.is_lasting())
}

impl InteractionSection for RecollectionSystem {
    type Parameters = RecollectionParameters;
    type Knobs = ();
    const CONFIGURED: EventTypeId =
        EventTypeId::from_static("recollection-interactions-configured");
    const COMPONENT: ComponentTypeId = ComponentTypeId::from_static("recollection-interactions");
    const PARAMETER_ROLES: &'static [Role] = &[Role::Actor];

    fn encode(resolved: &Resolved<Self>) -> Vec<u8> {
        codec::encode(resolved)
    }

    fn decode(payload: &[u8]) -> Result<Resolved<Self>, String> {
        serde_json::from_slice(payload).map_err(|error| error.to_string())
    }
}

/// The parameters in force for `person`: the world's, looked up with the person alone and no place, or
/// the compiled defaults.
pub fn parameters(world: &WorldRead<'_>, person: EntityId) -> RecollectionParameters {
    let roles = Roles::new().with(Role::Actor, person);
    interactions::parameters_unplaced::<RecollectionSystem>(world, &roles)
}
