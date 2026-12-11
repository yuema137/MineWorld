//! `configure/messages.yaml`, decoded by this pack's own types (`ARC-61`; `pr-messages-pack.md` §3.1,
//! r6). Every key is optional and defaults to the design's value.
//!
//! ```yaml
//! letter:
//!   local: "1d"                       # within one postal area (ruling Q5)
//!   far: { min: "2d", max: "5d" }     # between postal areas (ruling Q5)
//!   post_hours: "10:00..16:00"        # a letter is put in a mailbox only within these hours
//!   postage: { amount: "0", currency: USD }   # default 0 (ruling Q7)
//!   per_day: 20                       # at most 20 letters by one sender in any 24 h
//! max_recipients: 8
//! max_body_bytes: 4000                # r6: optional, default 4 000
//! mailbox_max: 64
//! postal_areas: {}                    # area → [Place]; empty: the whole world is one area
//! seed: 20261209                      # the far-delay draw's seed (world state, not --seed)
//! postage_payee: post-office          # required only when postage > 0: the Organization paid
//! ```

use std::collections::{BTreeMap, BTreeSet};

use mineworld_authoring::{ConfigurationContext, PackConfiguration, Reference, Seeding};
use mineworld_contracts::{
    EntityKey, EntityType, EventTypeId, OrganizationId, PlaceId, Rejection, SystemId,
};
use mineworld_kernel::Emission;
use serde::{Deserialize, Serialize};

use crate::event::MessagesConfigured;
use crate::system::MessagesSystem;
use crate::timing::{Delay, PostHours};

/// The most letters one sender may post in any 24 hours, as configured: the design's capacity bound on
/// letters in transit (N5) stays finite.
pub const PER_DAY_MAX: u16 = 96;
/// The most recipients one letter may name, as configured.
pub const RECIPIENTS_MAX: u16 = 32;
/// The longest body a world may allow, in bytes.
pub const BODY_MAX_BYTES: u32 = 16_000;
/// The most letters a home mailbox may be configured to hold.
pub const MAILBOX_MAX: u16 = 256;
/// The most decimals a postage amount may be written with (economy's largest exponent, `ARC-111`).
pub const POSTAGE_DECIMALS_MAX: u8 = 4;

/// The economy system's id, for `requires`: economy is read, never a system dependency.
const ECONOMY: SystemId = SystemId::from_static("economy");

/// A postage amount as written: a decimal in the world currency's major units, such as `"0.82"`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(try_from = "String", into = "String")]
#[schemars(with = "String", extend("pattern" = "^[0-9]+(\\.[0-9]{1,4})?$"))]
pub struct Amount {
    /// The digits without the point: `"0.82"` is 82.
    units: u64,
    /// How many of them follow the point: `"0.82"` is 2.
    decimals: u8,
}

impl Amount {
    /// Whether the amount is zero.
    pub const fn is_zero(&self) -> bool {
        self.units == 0
    }

    /// The amount in minor units of a currency with `exponent` decimals, or `None` when it is written
    /// with more decimals than the currency has.
    pub fn in_minor_units(&self, exponent: u8) -> Option<u64> {
        let extra = exponent.checked_sub(self.decimals)?;
        self.units
            .checked_mul(10_u64.checked_pow(u32::from(extra))?)
    }
}

impl TryFrom<String> for Amount {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let refused = || {
            format!(
                "a postage amount is a decimal in the currency's major units with at most \
                 {POSTAGE_DECIMALS_MAX} decimals, such as \"0.82\", not \"{text}\""
            )
        };
        let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
        let digits = |part: &str| part.bytes().all(|b| b.is_ascii_digit());
        if whole.is_empty()
            || !digits(whole)
            || !digits(fraction)
            || (text.contains('.') && fraction.is_empty())
            || fraction.len() > usize::from(POSTAGE_DECIMALS_MAX)
            || whole.len() > 12
        {
            return Err(refused());
        }
        let units: u64 = format!("{whole}{fraction}")
            .parse()
            .map_err(|_| refused())?;
        Ok(Self {
            units,
            decimals: u8::try_from(fraction.len()).map_err(|_| refused())?,
        })
    }
}

impl From<Amount> for String {
    fn from(amount: Amount) -> Self {
        let digits = format!(
            "{:0>width$}",
            amount.units,
            width = usize::from(amount.decimals) + 1
        );
        if amount.decimals == 0 {
            digits
        } else {
            let point = digits.len() - usize::from(amount.decimals);
            format!("{}.{}", &digits[..point], &digits[point..])
        }
    }
}

/// `letter.postage`: what one letter costs to post, in the world's currency (ruling Q7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Postage {
    /// The amount, a decimal in major units; `"0"` (the default) moves no money and consults no economy.
    pub amount: Amount,
    /// The world currency, by the name or the symbol `configure/economy.yaml` declares, such as `USD`.
    /// Required when the amount is above 0, and checked against economy's currency at genesis.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
}

impl Default for Postage {
    fn default() -> Self {
        Self {
            amount: Amount {
                units: 0,
                decimals: 0,
            },
            currency: None,
        }
    }
}

/// `letter.far` as written.
#[derive(Debug, Clone, Copy, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawFar {
    /// The shortest delay between postal areas.
    min: Delay,
    /// The longest delay between postal areas.
    max: Delay,
}

/// `letter:` as written.
#[derive(Debug, Clone, Default, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawLetter {
    /// Delivery within one postal area; default `"1d"`.
    #[serde(default)]
    local: Option<Delay>,
    /// Delivery between postal areas, drawn uniformly in `[min, max]`; default 2d … 5d.
    #[serde(default)]
    far: Option<RawFar>,
    /// The daily hours a letter is put in a mailbox; default `"10:00..16:00"`.
    #[serde(default)]
    post_hours: Option<PostHours>,
    /// The postage; default 0.
    #[serde(default)]
    postage: Option<Postage>,
    /// The most letters one sender may post in any 24 hours, 1 to 96; default 20.
    #[serde(default)]
    per_day: Option<u16>,
}

/// `configure/messages.yaml` as written, before the cross-field rules are checked.
#[derive(Debug, Clone, Default, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(example = serde_json::json!({
    "letter": {
        "local": "1d", "far": { "min": "2d", "max": "5d" }, "post_hours": "10:00..16:00",
        "postage": { "amount": "0.82", "currency": "USD" }, "per_day": 20
    },
    "max_recipients": 8, "max_body_bytes": 4000, "mailbox_max": 64,
    "postal_areas": { "town": ["apartments", "cafe"], "farm": ["farmhouse"] },
    "seed": 20_261_209, "postage_payee": "post-office"
}))]
pub struct RawMessagesConfiguration {
    /// How letters travel and what they cost.
    #[serde(default)]
    letter: RawLetter,
    /// The most recipients one letter may name, 1 to 32; default 8.
    #[serde(default)]
    max_recipients: Option<u16>,
    /// The longest body, in bytes after NFC normalization, 1 to 16 000; default 4 000.
    #[serde(default)]
    max_body_bytes: Option<u32>,
    /// The letters a home mailbox holds before further letters are returned, 1 to 256; default 64.
    #[serde(default)]
    mailbox_max: Option<u16>,
    /// Postal areas: a name, then the Places in it. A Place in no area is its own area; empty (the
    /// default) puts the whole world in one area, so every letter is local.
    #[serde(default)]
    #[schemars(with = "BTreeMap<String, Vec<mineworld_authoring::schema::Key>>")]
    postal_areas: BTreeMap<String, Vec<EntityKey>>,
    /// The far-delay draw's seed; part of the world, not of a run's `--seed`. Default 20261209.
    #[serde(default)]
    seed: Option<u64>,
    /// The Organization postage is paid to; required when postage is above 0, and it must hold an
    /// `economy: { wallet }`.
    #[serde(default)]
    #[schemars(with = "Option<mineworld_authoring::schema::Key>")]
    postage_payee: Option<EntityKey>,
}

/// The world's letter rules, checked.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(try_from = "RawMessagesConfiguration")]
#[schemars(with = "RawMessagesConfiguration")]
pub struct MessagesConfiguration {
    local: Delay,
    far: (Delay, Delay),
    post_hours: PostHours,
    postage: Postage,
    per_day: u16,
    max_recipients: u16,
    max_body_bytes: u32,
    mailbox_max: u16,
    postal_areas: BTreeMap<String, Vec<EntityKey>>,
    seed: u64,
    postage_payee: Option<EntityKey>,
}

/// The default seed (`pr-messages-pack.md` §3.1).
pub const DEFAULT_SEED: u64 = 20_261_209;

fn bounded<T: PartialOrd + Copy + core::fmt::Display>(
    key: &str,
    value: Option<T>,
    default: T,
    (min, max): (T, T),
) -> Result<T, String> {
    let value = value.unwrap_or(default);
    if value < min || value > max {
        return Err(format!("{key} is {min} to {max}, not {value}"));
    }
    Ok(value)
}

impl TryFrom<RawMessagesConfiguration> for MessagesConfiguration {
    type Error = String;

    fn try_from(raw: RawMessagesConfiguration) -> Result<Self, Self::Error> {
        let delay = |text: &str| Delay::try_from(text.to_owned()).expect("a legal default");
        let far = raw
            .letter
            .far
            .map_or((delay("2d"), delay("5d")), |far| (far.min, far.max));
        if far.0 > far.1 {
            return Err("letter.far: min is longer than max".to_owned());
        }
        let post_hours = raw
            .letter
            .post_hours
            .unwrap_or_else(|| PostHours::new(36_000, 57_600));
        // Every far letter must be able to arrive inside post hours within [min, max] (§12): the
        // window, max − min long, must span the daily closed time, whatever hour it starts.
        let closed = 86_400 - (post_hours.close() - post_hours.open());
        if far.1.seconds() - far.0.seconds() < closed {
            return Err(format!(
                "letter.far: max − min is {} s, shorter than the {closed} s a day the post is \
                 closed under post_hours, so a far letter could find no opening between min and max",
                far.1.seconds() - far.0.seconds()
            ));
        }
        let postage = raw.letter.postage.unwrap_or_default();
        if !postage.amount.is_zero() {
            if raw.postage_payee.is_none() {
                return Err(
                    "postage-payee-missing: a postage above 0 needs postage_payee, the \
                     Organization paid"
                        .to_owned(),
                );
            }
            if postage.currency.is_none() {
                return Err(
                    "letter.postage: an amount above 0 names its currency, as economy declares it"
                        .to_owned(),
                );
            }
        }
        let mut seen = BTreeSet::new();
        for (area, places) in &raw.postal_areas {
            if area.is_empty() || area.len() > 64 || area.chars().any(char::is_control) {
                return Err(format!(
                    "postal_areas: an area name is 1 to 64 bytes, not {area:?}"
                ));
            }
            for place in places {
                if !seen.insert(place.clone()) {
                    return Err(format!(
                        "postal_areas: `{place}` is in more than one area, or twice in one"
                    ));
                }
            }
        }
        Ok(Self {
            local: raw.letter.local.unwrap_or_else(|| delay("1d")),
            far,
            post_hours,
            postage,
            per_day: bounded("letter.per_day", raw.letter.per_day, 20, (1, PER_DAY_MAX))?,
            max_recipients: bounded("max_recipients", raw.max_recipients, 8, (1, RECIPIENTS_MAX))?,
            max_body_bytes: bounded(
                "max_body_bytes",
                raw.max_body_bytes,
                4_000,
                (1, BODY_MAX_BYTES),
            )?,
            mailbox_max: bounded("mailbox_max", raw.mailbox_max, 64, (1, MAILBOX_MAX))?,
            postal_areas: raw.postal_areas,
            seed: raw.seed.unwrap_or(DEFAULT_SEED),
            postage_payee: raw.postage_payee,
        })
    }
}

impl MessagesConfiguration {
    /// Whether posting a letter costs anything.
    pub const fn charges_postage(&self) -> bool {
        !self.postage.amount.is_zero()
    }
}

/// One postal area, its Places resolved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Area {
    /// Its name.
    pub name: String,
    /// Its Places, in id order.
    pub places: Vec<PlaceId>,
}

/// The configuration as the world holds it: durations in seconds, keys resolved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rules {
    /// Local delivery.
    pub local: Delay,
    /// Far delivery, `(min, max)`.
    pub far: (Delay, Delay),
    /// Post hours.
    pub post_hours: PostHours,
    /// The postage, as written.
    pub postage: Postage,
    /// The rolling limit per 24 hours.
    pub per_day: u16,
    /// The most recipients.
    pub max_recipients: u16,
    /// The longest body, in bytes.
    pub max_body_bytes: u32,
    /// A mailbox's capacity.
    pub mailbox_max: u16,
    /// The postal areas, in name order.
    pub areas: Vec<Area>,
    /// The draw's seed.
    pub seed: u64,
    /// The postal Organization, when postage is above 0.
    pub payee: Option<OrganizationId>,
}

impl Rules {
    /// The postal area `place` is in: the whole world when no area is declared; else its named area,
    /// or the Place itself when it is in none (§3.2).
    pub(crate) fn area_of(&self, place: PlaceId) -> AreaKey<'_> {
        if self.areas.is_empty() {
            return AreaKey::World;
        }
        self.areas
            .iter()
            .find(|area| area.places.contains(&place))
            .map_or(AreaKey::Alone(place), |area| AreaKey::Named(&area.name))
    }
}

/// Which postal area a Place is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AreaKey<'a> {
    /// No area is declared: the whole world is one.
    World,
    /// A named area.
    Named(&'a str),
    /// A Place in no area: its own.
    Alone(PlaceId),
}

impl PackConfiguration for MessagesSystem {
    type Configuration = MessagesConfiguration;
    const FACTS: &'static [EventTypeId] =
        &[<MessagesConfigured as mineworld_contracts::Event>::EVENT_TYPE];

    /// Every postal-area Place, and the payee Organization; the loader refuses any other by name.
    fn references(configuration: &MessagesConfiguration) -> Vec<Reference<'_>> {
        let places = configuration
            .postal_areas
            .values()
            .flatten()
            .map(|key| Reference {
                key,
                entity_type: EntityType::Place,
            });
        let payee = configuration.postage_payee.iter().map(|key| Reference {
            key,
            entity_type: EntityType::Organization,
        });
        places.chain(payee).collect()
    }

    /// `economy` when postage is above 0 (`postage-needs-economy`): the loader refuses a world that
    /// does not enable it, naming it. Postage 0 needs nothing.
    fn requires(configuration: &MessagesConfiguration) -> Vec<SystemId> {
        if configuration.charges_postage() {
            vec![ECONOMY]
        } else {
            Vec::new()
        }
    }

    /// One `messages-configured`, SystemInternal and about nobody (`ARC-61` item 8).
    fn seed(
        seeding: &Seeding<'_, '_>,
        configuration: &MessagesConfiguration,
        _: &ConfigurationContext<'_>,
    ) -> Result<Vec<Emission>, Rejection> {
        let mut areas = Vec::with_capacity(configuration.postal_areas.len());
        for (name, keys) in &configuration.postal_areas {
            let mut places = Vec::with_capacity(keys.len());
            for key in keys {
                let entity = seeding
                    .resolve(key, EntityType::Place)
                    .ok_or(Rejection::PreconditionFailed)?;
                places.push(
                    PlaceId::new(entity, EntityType::Place)
                        .map_err(|_| Rejection::PreconditionFailed)?,
                );
            }
            places.sort();
            areas.push(Area {
                name: name.clone(),
                places,
            });
        }
        let payee = match &configuration.postage_payee {
            Some(key) if configuration.charges_postage() => {
                let entity = seeding
                    .resolve(key, EntityType::Organization)
                    .ok_or(Rejection::PreconditionFailed)?;
                Some(
                    OrganizationId::new(entity, EntityType::Organization)
                        .map_err(|_| Rejection::PreconditionFailed)?,
                )
            }
            _ => None,
        };
        let rules = Rules {
            local: configuration.local,
            far: configuration.far,
            post_hours: configuration.post_hours,
            postage: configuration.postage.clone(),
            per_day: configuration.per_day,
            max_recipients: configuration.max_recipients,
            max_body_bytes: configuration.max_body_bytes,
            mailbox_max: configuration.mailbox_max,
            areas,
            seed: configuration.seed,
            payee,
        };
        Ok(vec![MessagesConfigured::new(rules).emission()])
    }
}
