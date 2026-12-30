//! This pack's section of the World's Interaction List: its catalog (`configure/motivation.yaml`;
//! `pr-mt1-traits-social.md` D-MT1-3; `docs/DECISIONS.md` `ARC-63`, `ARC-380`).
//!
//! ```yaml
//! parameters:
//!   - traits:
//!       - { parameter: alone_half_life,   attribute: <pack>.<score>, quantity: { exponent_per_unit: -1000 } }
//!       - { parameter: contact_half_life, attribute: <pack>.<level>, table: { low: 500, high: -500 } }
//!   - { while: curfew, alone_half_life_minutes: 200 }
//! ```
//!
//! ```text
//! actions      none
//! parameters   motives                    which motives the world has: [social, food, sleep]
//!              start                      −1 000 … 1 000, 0     a Person's balance at arrival (authored)
//!              alone_target               −1 000 … 1 000, 1 000
//!              alone_half_life_minutes    1 … 10 080, 378       authored, informed by Tomova et al. 2020
//!              contact_target             −1 000 … 1 000, −1 000
//!              contact_half_life_minutes  1 … 10 080, 90        authored, informed by Leikas & Ilmarinen 2017
//!              contact_from               the facts that open and close contact, with their person fields
//!              company_thresholds, solitude_thresholds   two, strictly increasing; [300, 600] (authored)
//!              felt_margin                0 … 999, 0       points an owned feeling must fall below its mark to ease
//!              food_curve                 felt hunger → urge; anchored on needs' word thresholds
//!              food_thresholds            three; [200, 500, 900]
//!              sleep_curve                KSS tenths → urge; anchored on the KSS (PS-1 §2.3)
//!              tiredness_curve            linear tiredness → urge; needs' word thresholds
//!              sleep_thresholds           three; [500, 700, 900]
//!              sleep_grid_seconds         1 … 3 600, 60   the grid a non-monotone input is read on
//!              traits                     the binding (`binding.rs`); none by default
//!              Every parameter may be scoped by actor (the person) and written `while: <provision>`;
//!              `motives`, `contact_from`, the curves, thresholds, margin and grid are base only.
//! facts        none stated while running; the configured fact at genesis
//! requires     governance, when an entry is written `while:`
//! ```

use std::fmt;

use mineworld_authoring::ConfigurationRefusal;
use mineworld_contracts::{
    ComponentSchemaVersion, ComponentTypeId, EntityId, EventSchemaVersion, EventTypeId,
    RejectionCode, SystemId,
};
use mineworld_kernel::{KernelError, WorldRead};
use mineworld_sdk::interactions::{
    self, InteractionSection, ParameterBound, Resolved, Role, Roles, Section,
};
use serde::{Deserialize, Serialize};

use crate::binding::{Binding, ValidBinding};
use crate::codec;
use crate::contact::{ContactFrom, ShapedContactFrom, unknown};
use crate::system::MotivationSystem;

/// A `contact_from` fact or person field its owner does not declare (`UnknownFactPath`).
pub const UNKNOWN_FACT_PATH: RejectionCode =
    RejectionCode::from_static("motivation-unknown-fact-path");

/// A `felt_margin` as wide as the way down to the next lower mark, or to nothing (`FeltMarginTooWide`).
pub const FELT_MARGIN_TOO_WIDE: RejectionCode =
    RejectionCode::from_static("motivation-felt-margin-too-wide");

/// A motive the catalog may list.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Motive {
    /// The social balance (owned): urges `company` and `solitude`.
    Social,
    /// The food urge (derived from needs' hunger).
    Food,
    /// The sleep urge (derived from needs' sleepiness or tiredness).
    Sleep,
}

/// The motives a world has, each at most once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(transparent)]
pub struct Motives(pub Vec<Motive>);

impl Motives {
    /// Whether `motive` is listed.
    pub fn has(&self, motive: Motive) -> bool {
        self.0.contains(&motive)
    }
}

impl fmt::Display for Motives {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

/// The bound of [`Motives`]: each at most once.
pub struct DistinctMotives;

impl ParameterBound<Motives> for DistinctMotives {
    fn admits(&self, value: &Motives) -> bool {
        let mut sorted = value.0.clone();
        sorted.sort_unstable();
        sorted.dedup();
        sorted.len() == value.0.len()
    }

    fn describe(&self) -> String {
        "a list of social, food and sleep, each at most once".to_owned()
    }
}

/// A monotone non-decreasing piecewise-linear curve from an input to the 0 … 1 000 urge scale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(transparent)]
pub struct Curve(pub Vec<[i32; 2]>);

impl fmt::Display for Curve {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

impl Curve {
    /// The urge at `input`: flat outside the points, linear between them, truncated.
    pub fn at(&self, input: i32) -> u16 {
        let points = &self.0;
        let first = points.first().expect("a curve has two points or more");
        let last = points.last().expect("a curve has two points or more");
        let value = if input <= first[0] {
            first[1]
        } else if input >= last[0] {
            last[1]
        } else {
            let index = points
                .windows(2)
                .position(|pair| input < pair[1][0])
                .expect("inside the curve");
            let [x0, y0] = points[index];
            let [x1, y1] = points[index + 1];
            y0 + (y1 - y0) * (input - x0) / (x1 - x0)
        };
        u16::try_from(value.clamp(0, 1_000)).expect("clamped")
    }
}

/// The bound of [`Curve`]: 2 … 16 points, inputs strictly increasing, outputs in 0 … 1 000 and
/// non-decreasing.
pub struct MonotoneCurve;

impl ParameterBound<Curve> for MonotoneCurve {
    fn admits(&self, value: &Curve) -> bool {
        (2..=16).contains(&value.0.len())
            && value.0.iter().all(|[_, y]| (0..=1_000).contains(y))
            && value
                .0
                .windows(2)
                .all(|pair| pair[0][0] < pair[1][0] && pair[0][1] <= pair[1][1])
    }

    fn describe(&self) -> String {
        "2 … 16 points [input, urge], inputs strictly increasing, urges 0 … 1 000 non-decreasing"
            .to_owned()
    }
}

/// Band thresholds on the 0 … 1 000 urge scale, strictly increasing; one fewer than the motive's words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(transparent)]
pub struct Thresholds(pub Vec<u16>);

impl fmt::Display for Thresholds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

impl Thresholds {
    /// The band of `intensity`: how many thresholds it has reached.
    pub fn band(&self, intensity: u16) -> u8 {
        u8::try_from(self.0.iter().filter(|t| intensity >= **t).count()).expect("a few")
    }

    /// The band of `intensity` for somebody who was in band `kept`: a band begins at its threshold and,
    /// once begun, lasts until the intensity is `margin` points below it. At margin 0 this is
    /// [`Self::band`].
    pub fn eased_band(&self, intensity: u16, kept: u8, margin: u16) -> u8 {
        let lasting = self.band(intensity.saturating_add(margin));
        self.band(intensity).max(lasting.min(kept))
    }

    /// The narrowest way down from a threshold to the one below it, or to 0: a margin must be under it.
    fn narrowest(&self) -> u16 {
        let below = std::iter::once(&0).chain(&self.0);
        below
            .zip(&self.0)
            .map(|(low, high)| high - low)
            .min()
            .unwrap_or(0)
    }
}

/// The bound of [`Thresholds`]: `count` integers in 1 … 1 000, strictly increasing.
pub struct Increasing(pub usize);

impl ParameterBound<Thresholds> for Increasing {
    fn admits(&self, value: &Thresholds) -> bool {
        value.0.len() == self.0
            && value.0.iter().all(|t| (1..=1_000).contains(t))
            && value.0.windows(2).all(|pair| pair[0] < pair[1])
    }

    fn describe(&self) -> String {
        format!(
            "{} integers in 1 … 1 000, strictly increasing (one fewer than the words)",
            self.0
        )
    }
}

fn points(points: &[[i32; 2]]) -> Curve {
    Curve(points.to_vec())
}

mineworld_sdk::parameters! {
    /// What a world may choose about motivation.
    pub struct MotivationParameters, partial MotivationPartial {
        /// Which motives the world has: `social` (owned), `food` and `sleep` (derived). Leaving one out
        /// removes its urge and its record entry.
        motives: Motives = Motives(vec![Motive::Social, Motive::Food, Motive::Sleep]), DistinctMotives;
        /// Every Person's balance when they first arrive (−1 000 had enough … +1 000 wanting company):
        /// 0, content. Authored.
        start: i16 = 0, -1_000 ..= 1_000;
        /// The balance's target while alone: +1 000, wanting company (Altman 1975; Hall 2018).
        alone_target: i16 = 1_000, -1_000 ..= 1_000;
        /// The half-life toward it, minutes, before the trait binding: 378 (6.3 h; from 0 the `lonely`
        /// band, +600, after ≈ 8.3 h alone). Authored, informed by Tomova et al. 2020 (craving after 10 h
        /// of isolation comparable to hunger after 10 h of fasting), which gives no half-life.
        alone_half_life_minutes: u16 = 378, 1 ..= 10_080;
        /// The balance's target while in contact: −1 000, had enough (Hall 2018).
        contact_target: i16 = -1_000, -1_000 ..= 1_000;
        /// The half-life toward it, minutes, before the binding: 90 (1.5 h; +600 → −600 in ≈ 3.0 h).
        /// Authored, informed by Leikas & Ilmarinen 2017 (fatigue ≈ 3 h after extraverted behaviour),
        /// which gives no half-life.
        contact_half_life_minutes: u16 = 90, 1 ..= 10_080;
        /// The facts that open and close contact and the payload fields naming whom each concerns:
        /// today's conversation and group-activity facts. Base only.
        contact_from: ContactFrom = ContactFrom::default(), ShapedContactFrom;
        /// The `company` urge's thresholds between `content`, `wanting-company` and `lonely`: [300, 600].
        /// Authored (momentary loneliness items, van Roekel et al. 2015, give no cut-points).
        company_thresholds: Thresholds = Thresholds(vec![300, 600]), Increasing(2);
        /// The `solitude` urge's thresholds between `content`, `had-enough-company` and
        /// `craving-solitude`: [300, 600]. Authored.
        solitude_thresholds: Thresholds = Thresholds(vec![300, 600]), Increasing(2);
        /// Points of the balance by which `company` or `solitude` must fall below the threshold where its word
        /// began before the word eases: 0, it eases at the threshold itself. Holds for every threshold of both
        /// and must be under the narrowest gap between two of them. Authored, no study gives one: 25 is about
        /// 2.5 minutes of talk at the default rates, for somebody who talks as soon as they want company.
        felt_margin: u16 = 0, 0 ..= 999;
        /// Felt hunger (needs' published value: the level, or under `meal-swells` what is felt of it) to the
        /// food urge: anchored on needs' word thresholds (400 peckish → 200, 600 hungry → 500, 900 famished → 900).
        food_curve: Curve = points(&[[0, 0], [400, 200], [600, 500], [900, 900], [1_000, 1_000]]), MonotoneCurve;
        /// The food urge's thresholds between `not-hungry`, `peckish`, `hungry` and `famished`.
        food_thresholds: Thresholds = Thresholds(vec![200, 500, 900]), Increasing(3);
        /// KSS tenths (three-process) to the sleep urge: anchored on the KSS (Åkerstedt & Gillberg 1990;
        /// PS-1 §2.3): 50 neither → 0, 65 sleepy → 500, 85 fighting sleep → 900.
        sleep_curve: Curve = points(&[[50, 0], [65, 500], [75, 700], [85, 900], [95, 1_000]]), MonotoneCurve;
        /// Linear tiredness to the sleep urge: anchored on needs' word thresholds.
        tiredness_curve: Curve = points(&[[0, 0], [600, 500], [900, 900], [1_000, 1_000]]), MonotoneCurve;
        /// The sleep urge's thresholds between `alert`, `sleepy`, `struggling-to-stay-awake` and
        /// `fighting-sleep`.
        sleep_thresholds: Thresholds = Thresholds(vec![500, 700, 900]), Increasing(3);
        /// Seconds between the instants, counted from the epoch, at which a non-monotone input (KSS) is
        /// read; the urge holds between them (D-MT1-6). 60. A property of the pack, not of any consult.
        sleep_grid_seconds: u16 = 60, 1 ..= 3_600;
        /// The trait binding: which attribute modulates which half-life (D-MT1-4). None by default.
        traits: Binding = Binding::default(), ValidBinding;
    }
}

/// Scoped by the person alone.
const PERSON: &[Role] = &[Role::Actor];

/// Base only.
const BASE: &[Role] = &[];

impl InteractionSection for MotivationSystem {
    type Parameters = MotivationParameters;
    type Knobs = ();
    const CONFIGURED: EventTypeId = EventTypeId::from_static("motivation-interactions-configured");
    const COMPONENT: ComponentTypeId = ComponentTypeId::from_static("motivation-interactions");
    // 2 since `felt_margin` (`ARC-419`): the encoding of the resolved section gained a field, so a save
    // configured before it is refused at resume by name (`ARC-370`'s precedent).
    const CONFIGURED_SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(2);
    const COMPONENT_SCHEMA_VERSION: ComponentSchemaVersion = ComponentSchemaVersion::new(2);
    const PARAMETER_ROLES: &'static [Role] = PERSON;
    const FIELD_ROLES: &'static [(&'static str, &'static [Role])] = &[
        ("motives", BASE),
        ("contact_from", BASE),
        ("company_thresholds", BASE),
        ("solitude_thresholds", BASE),
        ("felt_margin", BASE),
        ("food_curve", BASE),
        ("food_thresholds", BASE),
        ("sleep_curve", BASE),
        ("tiredness_curve", BASE),
        ("sleep_thresholds", BASE),
        ("sleep_grid_seconds", BASE),
        // Listed so a region entry setting them is refused at its line and column: the lookup is by the
        // person alone, so a region's value would otherwise be silently inert (red team on #860, N3;
        // `pr-mt2-drive-occasions.md` T-18). A field this list omits may be scoped by every parameter role.
        ("start", PERSON),
        ("alone_target", PERSON),
        ("alone_half_life_minutes", PERSON),
        ("contact_target", PERSON),
        ("contact_half_life_minutes", PERSON),
        ("traits", PERSON),
    ];
    /// A parameter entry may apply only while a Provision is in force (`ARC-380`; `src/provisions.rs`).
    const CONDITIONS: bool = true;

    /// `governance`, when an entry is written `while:`: removing governance and leaving the entry is
    /// refused by name, never silently inert (`ARC-384`).
    fn requires(section: &Section<Self>) -> Vec<SystemId> {
        let conditional = section
            .entries
            .parameters
            .iter()
            .any(|entry| entry.condition.is_some());
        if conditional {
            vec![<mineworld_governance::GovernanceSystem as mineworld_kernel::SystemIdentity>::ID]
        } else {
            Vec::new()
        }
    }

    /// Every `contact_from` fact and person field is one its owner declares (C2, `UnknownFactPath`), and
    /// `felt_margin` ends every word above the threshold below it (`FeltMarginTooWide`).
    fn validate_authored(
        section: &Section<Self>,
        resolved: &Resolved<Self>,
    ) -> Result<(), ConfigurationRefusal> {
        margin_fits(section, &resolved.base.parameters)?;
        let Some((fact, path)) = unknown(&resolved.base.parameters.contact_from) else {
            return Ok(());
        };
        let detail = if path.is_empty() {
            format!("UnknownFactPath: '{fact}' is not a contact fact this pack can read")
        } else {
            format!("UnknownFactPath: '{fact}' has no field '{path}'")
        };
        Err(ConfigurationRefusal::Owner {
            entry: section.entries_setting("contact_from").into_iter().last(),
            code: UNKNOWN_FACT_PATH,
            detail,
        })
    }

    fn encode(resolved: &Resolved<Self>) -> Vec<u8> {
        codec::encode(resolved)
    }

    fn decode(payload: &[u8]) -> Result<Resolved<Self>, String> {
        serde_json::from_slice(payload).map_err(|error| error.to_string())
    }
}

/// `felt_margin` is under the narrowest gap of both threshold lists, or refused at its line.
fn margin_fits(
    section: &Section<MotivationSystem>,
    base: &MotivationParameters,
) -> Result<(), ConfigurationRefusal> {
    let narrowest = base
        .company_thresholds
        .narrowest()
        .min(base.solitude_thresholds.narrowest());
    if base.felt_margin < narrowest {
        return Ok(());
    }
    Err(ConfigurationRefusal::Owner {
        entry: section.entries_setting("felt_margin").into_iter().last(),
        code: FELT_MARGIN_TOO_WIDE,
        detail: format!(
            "FeltMarginTooWide: felt_margin {} must be under {narrowest}, the narrowest gap between two \
             thresholds of company or solitude (or from 0 to the first)",
            base.felt_margin
        ),
    })
}

/// The parameters in force for `person`, with the provisions in force: looked up with the person alone
/// and no place.
///
/// # Errors
///
/// The in-force set's, when its record cannot be read.
pub fn parameters(
    read: &WorldRead<'_>,
    person: EntityId,
) -> Result<MotivationParameters, KernelError> {
    let held = crate::provisions::in_force(read)?;
    let roles = Roles::new().with(Role::Actor, person);
    Ok(interactions::parameters_unplaced_while::<MotivationSystem>(
        read, &roles, &held,
    ))
}

/// The parameters every Person shares: the base, no role filled, no condition.
pub fn base_parameters(read: &WorldRead<'_>) -> MotivationParameters {
    interactions::parameters_unplaced::<MotivationSystem>(read, &Roles::new())
}
