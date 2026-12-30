//! How fast people walk: the world's default and a person's own, both this pack's rule
//! (`DECISIONS.md` `ARC-391`).
//!
//! ```text
//! default          1 340 mm per world second (Weidmann 1993), or configure/movement.yaml
//!                  `walking_speed_mm_s` (`settings.rs`)
//! a person's own   the `gait:` section of a person file → gait-declared → Gait on the person
//! a walker's speed Gait, else the configured default, else WALKING_SPEED
//! ```
//!
//! A speed is a world rule: no host, client or controller holds one that changes where a person is
//! (`INV-RP-3`), and nothing here reads the time scale (`INV-RP-2`).

use mineworld_authoring::{AuthoredSection, ContentKind, SectionName, Seeding};
use mineworld_contracts::{
    EntityId, EntityType, Event, EventSchemaVersion, EventTypeId, Millimetres, PersonId, Rejection,
    SystemId, Visibility,
};
use mineworld_kernel::{Emission, SystemIdentity, WorldRead, owned_component};
use serde::{Deserialize, Serialize};

use crate::action::MAX_STRIDE;
use crate::codec;
use crate::reach::fastest_pace;
use crate::settings::settings;
use crate::system::MovementSystem;

/// The mean free walking speed of pedestrians, 1 340 mm per second: Weidmann (1993),
/// *Transporttechnik der Fussgänger*, ETH Zürich, Schriftenreihe IVT 90 (1.34 m/s, SD 0.26 m/s);
/// Bohannon (1997), *Age and Ageing* 26:15–19, measured 1.27–1.46 m/s comfortable gait for adults
/// aged 20–59. A world that configures nothing walks at this speed.
pub const WALKING_SPEED: WalkingSpeed = WalkingSpeed(1_340);

/// The slowest speed a world or a person may be given: 300 mm/s, a shuffle.
pub const SLOWEST: u32 = 300;

/// The fastest: 2 000 mm/s, so that one stride a world second is never longer than [`MAX_STRIDE`]
/// and every stride of a walk is one `move` would allow (`ARC-391` item 1).
pub const FASTEST: u32 = 2_000;

/// A walking speed in millimetres per world second, [`SLOWEST`] … [`FASTEST`]. Deserializing is
/// validating: a value outside the range is refused, naming the bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct WalkingSpeed(u32);

impl WalkingSpeed {
    /// A speed, if it lies in [`SLOWEST`] … [`FASTEST`].
    pub const fn new(mm_per_second: u32) -> Option<Self> {
        if mm_per_second >= SLOWEST && mm_per_second <= FASTEST {
            Some(Self(mm_per_second))
        } else {
            None
        }
    }

    /// Millimetres per world second.
    pub const fn mm_per_second(self) -> u32 {
        self.0
    }

    /// The length of one stride, one world second of walking at this speed.
    pub const fn stride(self) -> Millimetres {
        // FASTEST (2 000) fits an i32 and is MAX_STRIDE; checked at compile time below.
        Millimetres::new(self.0 as i32)
    }
}

const _: () = assert!(FASTEST as i32 == MAX_STRIDE.value());

impl TryFrom<u32> for WalkingSpeed {
    type Error = String;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        Self::new(value).ok_or_else(|| {
            format!("a walking speed is {SLOWEST} … {FASTEST} millimetres per second, not {value}")
        })
    }
}

impl From<WalkingSpeed> for u32 {
    fn from(speed: WalkingSpeed) -> Self {
        speed.0
    }
}

impl schemars::JsonSchema for WalkingSpeed {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "WalkingSpeed".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "integer",
            "minimum": SLOWEST,
            "maximum": FASTEST,
            "description": "Millimetres per world second."
        })
    }
}

/// The `gait:` section of a person file: how fast this person walks.
///
/// ```yaml
/// gait: { speed_mm_s: 1100 }   # 300 … 2000
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(example = serde_json::json!({ "speed_mm_s": 1100 }))]
pub struct Gait {
    /// Millimetres per world second, 300 … 2000.
    speed_mm_s: WalkingSpeed,
}

impl Gait {
    /// A gait of `speed`.
    pub const fn new(speed: WalkingSpeed) -> Self {
        Self { speed_mm_s: speed }
    }

    /// How fast.
    pub const fn speed(&self) -> WalkingSpeed {
        self.speed_mm_s
    }
}

owned_component! {
    component = Gait,
    owner = MovementSystem,
    component_type = "gait",
    schema_version = 1,
}

/// What a person reads about their own pace: the `gait` record as disclosed. Computed when it is disclosed and never
/// stored, so that neither the `gait:` section nor a save knows the second field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisclosedGait {
    speed_mm_s: WalkingSpeed,
    /// Absent in what an older world says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fastest_mm_s: Option<u32>,
}

impl DisclosedGait {
    /// What `person` reads about themself in `world`.
    pub(crate) fn of(world: &WorldRead<'_>, person: EntityId) -> Self {
        Self {
            speed_mm_s: walking_speed(world, person),
            fastest_mm_s: Some(fastest_pace(world, person)),
        }
    }

    /// How fast they walk.
    pub const fn speed(&self) -> WalkingSpeed {
        self.speed_mm_s
    }

    /// The fastest their own steps may carry them for long, in millimetres a world second (`ARC-431`).
    pub const fn fastest_mm_s(&self) -> Option<u32> {
        self.fastest_mm_s
    }
}

/// A person's own walking speed, from their `gait:` section (genesis). Reduced into [`Gait`].
/// SystemInternal: a gait is seen in how a person walks, not read in a biography.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GaitDeclared {
    person: PersonId,
    gait: Gait,
}

impl Event for GaitDeclared {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("gait-declared");
    const OWNER: SystemId = MovementSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl GaitDeclared {
    /// `person` walks with `gait`.
    pub const fn new(person: PersonId, gait: Gait) -> Self {
        Self { person, gait }
    }

    /// As a fact ready to record: SystemInternal, about the person.
    pub fn emission(&self) -> Emission {
        Emission::new::<Self>(codec::encode(self), Visibility::SystemInternal)
            .about(vec![self.person.entity_id()])
    }

    /// Whose.
    pub const fn person(&self) -> PersonId {
        self.person
    }

    /// The gait.
    pub const fn gait(&self) -> Gait {
        self.gait
    }
}

/// The speed of a person without a [`Gait`] in this world.
pub fn default_speed(world: &WorldRead<'_>) -> WalkingSpeed {
    settings(world).walking_speed_mm_s
}

/// How fast `person` walks: their [`Gait`], or the world's default.
pub fn walking_speed(world: &WorldRead<'_>, person: EntityId) -> WalkingSpeed {
    world
        .component::<Gait>(person)
        .map_or_else(|| default_speed(world), Gait::speed)
}

impl AuthoredSection for MovementSystem {
    /// `gait:` — how fast this person walks, carried by a person's file.
    const SECTION: SectionName = SectionName::from_static("gait");
    const CARRIED_BY: &'static [ContentKind] = &[ContentKind::Person];

    /// The gait, as written: decoding it is [`WalkingSpeed`]'s check.
    type Authored = Gait;

    /// One `gait-declared` about the person whose file it is.
    fn seed(
        seeding: &Seeding<'_, '_>,
        subject: EntityId,
        authored: &Gait,
    ) -> Result<Vec<Emission>, Rejection> {
        let entity_type = seeding
            .world()
            .entity(subject)
            .map(|record| record.entity_type())
            .ok_or(Rejection::PreconditionFailed)?;
        // Refused by the loader outside a person's file (`CARRIED_BY`); refused here too, because
        // the type of the subject is this pack's to check.
        let person =
            PersonId::new(subject, entity_type).map_err(|_| Rejection::PreconditionFailed)?;
        debug_assert_eq!(entity_type, EntityType::Person);
        Ok(vec![GaitDeclared::new(person, *authored).emission()])
    }
}
