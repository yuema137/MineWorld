//! This pack's section of the World's Interaction List (`docs/DECISIONS.md` `ARC-63`, `ARC-287`;
//! `configure/employment.yaml`): how patient an employer is about lateness, and whether lateness costs
//! money.
//!
//! ```yaml
//! parameters:
//!   - { grace_minutes: 0, window_days: 7, warning_at: 2, final_at: 3 }
//!   - { deduction_enabled: true, per_late_minute: 10, cap_per_shift: 600 }
//!   - { target: lenient-employer, grace_minutes: 10 }     # scoped by the employer's class
//! ```
//!
//! ```text
//! parameters   grace_minutes       minutes after the shift begins before arriving is late, 0 … 60, default 0
//!              window_days         days a lateness counts towards the next one's level, 1 … 60, default 7
//!              warning_at          the count at which a lateness is a warning, 1 … 20, default 2
//!              final_at            the count at which it is final, 1 … 20, default 3 (read as at least
//!                                  warning_at)
//!              deduction_enabled   whether lateness costs money, default false (`ARC-287`, I-LE2-4)
//!              per_late_minute     minor units per minute late, 0 … 10 000, default 10
//!              cap_per_shift       minor units at most per shift, 0 … 1 000 000, default 600
//!              attendance          engaged (default): at work while at the workplace and taking part in what goes
//!                                  on there; place: while at the workplace, whatever the person does (ARC-413)
//!              produce_permille    per mille of each produced count, after proration, 0 … 2 000, default
//!                                  1 000; written into the section's encoding only when set (ARC-386)
//! roles        actor = the employee, target = the employer, place = the workplace
//! ```
//!
//! With nothing configured every default holds: complaints, and no money moves.
//!
//! **Provisions** (`ARC-380`). A parameter entry may say `while: <provision>`: it applies only while that
//! provision of `configure/governance.yaml` is in force, as this pack answers it (`src/provisions.rs`):
//!
//! ```yaml
//! parameters:
//!   - { deduction_enabled: false }
//!   - { while: lateness-fines, deduction_enabled: true, per_late_minute: 5, cap_per_shift: 300 }
//! ```
//!
//! A section naming any `while:` requires `governance`; an id governance does not declare is refused at
//! genesis. The parameters in force at the instant of `late-for-shift` decide what that lateness costs.

use mineworld_contracts::{ComponentTypeId, EntityId, EventTypeId, PlaceId, SystemId};
use mineworld_kernel::{SystemIdentity, WorldRead};
use mineworld_sdk::interactions::{self, InteractionSection, Resolved, Role, Roles, Section};

use crate::component::{Job, Level};
use crate::system::EmploymentSystem;

mineworld_sdk::parameters! {
    /// What a world may choose about lateness and what it costs.
    pub struct EmploymentParameters, partial EmploymentPartial {
        /// Minutes after a shift begins before arriving counts as late.
        grace_minutes: u32 = 0, 0 ..= 60;
        /// Days a lateness counts towards the level of the next one.
        window_days: u32 = 7, 1 ..= 60;
        /// How many latenesses within the window make one a warning.
        warning_at: u32 = 2, 1 ..= 20;
        /// How many make one final; read as at least `warning_at`.
        final_at: u32 = 3, 1 ..= 20;
        /// Whether lateness costs the employee money. Off, it is a complaint only and no money moves.
        deduction_enabled: bool = false, false ..= true;
        /// Minor units deducted per started minute late.
        per_late_minute: u64 = 10, 0 ..= 10_000;
        /// The most minor units deducted for one shift.
        cap_per_shift: u64 = 600, 0 ..= 1_000_000;
        /// The notices topic an employer posts the terms of a provision on, when the provision changes its
        /// staff's terms (FR-1, `ARC-396` §6.5); empty, the default: nobody is told, and a person learns the rule
        /// through its consequence. Requires `notices`.
        announce_topic: AnnounceTopic = AnnounceTopic::OFF, AnyTopic;
        /// Who is at work during a shift (`ARC-413`): `engaged`, whoever is at the workplace and takes part in what goes
        /// on there, so time asleep there is not worked and not paid; `place`, whoever is at the workplace.
        attendance: Attendance = Attendance::Engaged, EitherAttendance;
        @omitted at default {
            /// Per mille of each `produces` count a shift yields, after its proration by time present,
            /// rounded down: 1 000 is the job's own output, 500 half, 0 none (`ARC-386`; T5's supply cut).
            produce_permille: u32 = 1_000, 0 ..= 2_000;
        }
    }
}

/// What being at work takes. Which states keep a person from taking part is each such pack's to say
/// (`mineworld_presence::ClosesPeople`); this pack names none.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Attendance {
    /// To be at the workplace and take part in what goes on there.
    Engaged,
    /// To be at the workplace: the rule before `ARC-413`, for comparison with older runs.
    Place,
}

impl core::fmt::Display for Attendance {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Engaged => "engaged",
            Self::Place => "place",
        })
    }
}

/// The bound of [`Attendance`]: either; the type already says so.
#[derive(Debug, Clone, Copy)]
pub struct EitherAttendance;

impl mineworld_sdk::interactions::ParameterBound<Attendance> for EitherAttendance {
    fn admits(&self, _: &Attendance) -> bool {
        true
    }

    fn describe(&self) -> String {
        "engaged or place".to_owned()
    }
}

/// A notices topic id as `announce_topic` names it; empty for none. Its form (dot-separated segments of `a-z`,
/// `0-9` and `-`, at most 64 bytes, as notices writes topic ids) is checked here, its existence by `notices` when
/// the first notice is requested.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
#[serde(transparent)]
pub struct AnnounceTopic(String);

impl AnnounceTopic {
    /// No topic: terms are not posted.
    pub const OFF: Self = Self(String::new());

    /// The topic, when one is named.
    pub fn topic(&self) -> Option<&str> {
        (!self.0.is_empty()).then_some(self.0.as_str())
    }
}

/// A notices topic id's form.
fn topic_form(text: &str) -> bool {
    let segment = |segment: &str| {
        !segment.is_empty()
            && segment
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    text.len() <= 64 && text.split('.').all(segment)
}

impl core::fmt::Display for AnnounceTopic {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

impl<'de> serde::Deserialize<'de> for AnnounceTopic {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        if text.is_empty() {
            return Ok(Self::OFF);
        }
        if !topic_form(&text) {
            return Err(serde::de::Error::custom(format!(
                "'{text}' is not a topic id: dot-separated a-z, 0-9 and -, at most 64 bytes"
            )));
        }
        Ok(Self(text))
    }
}

impl schemars::JsonSchema for AnnounceTopic {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        std::borrow::Cow::Borrowed("AnnounceTopic")
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "description": "A notices topic id, such as staff.rules, or empty for none.",
        })
    }
}

/// Any topic of a valid form: whether the world declares it is notices' to answer.
#[derive(Debug, Clone, Copy)]
pub struct AnyTopic;

impl mineworld_sdk::interactions::ParameterBound<AnnounceTopic> for AnyTopic {
    fn admits(&self, _: &AnnounceTopic) -> bool {
        true
    }

    fn describe(&self) -> String {
        "a notices topic id, or empty".to_owned()
    }
}

/// Seconds in a minute and in a day.
const MINUTE: u64 = 60;
const DAY: i64 = 86_400;

impl EmploymentParameters {
    /// Seconds after a shift's start before arriving is late.
    pub fn grace(&self) -> u64 {
        u64::from(self.grace_minutes) * MINUTE
    }

    /// The window, in seconds.
    pub fn window(&self) -> i64 {
        i64::from(self.window_days) * DAY
    }

    /// The level of the `count`th lateness within the window.
    pub fn level(&self, count: u32) -> Level {
        if count >= self.final_at.max(self.warning_at) {
            Level::Final
        } else if count >= self.warning_at {
            Level::Warning
        } else {
            Level::Notice
        }
    }

    /// What `late_by` seconds cost: `min(cap_per_shift, per_late_minute × ⌈late_by ÷ 60⌉)`.
    pub fn deduction(&self, late_by: u64) -> u64 {
        self.per_late_minute
            .saturating_mul(late_by.div_ceil(MINUTE))
            .min(self.cap_per_shift)
    }
}

/// The roles every parameter entry may scope by.
const ROLES: &[Role] = &[Role::Actor, Role::Target, Role::Place];

impl InteractionSection for EmploymentSystem {
    type Parameters = EmploymentParameters;
    type Knobs = ();
    const CONFIGURED: EventTypeId = EventTypeId::from_static("employment-interactions-configured");
    const COMPONENT: ComponentTypeId = ComponentTypeId::from_static("employment-interactions");
    const PARAMETER_ROLES: &'static [Role] = ROLES;
    const CONDITIONS: bool = true;

    /// `governance`, when an entry names a provision with `while:`: removing governance and leaving the
    /// entries behind is refused by name, never silently inert (`ARC-380`).
    fn requires(section: &Section<Self>) -> Vec<SystemId> {
        let conditional = section
            .entries
            .parameters
            .iter()
            .any(|entry| entry.condition.is_some());
        let announcing = section.entries.parameters.iter().any(|entry| {
            entry
                .fields
                .announce_topic
                .as_ref()
                .is_some_and(|topic| topic.topic().is_some())
        });
        let mut required = Vec::new();
        if conditional {
            required.push(mineworld_governance::GovernanceSystem::ID);
        }
        if announcing {
            required.push(SystemId::from_static("notices"));
        }
        required
    }

    fn encode(resolved: &Resolved<Self>) -> Vec<u8> {
        serde_json::to_vec(resolved).expect("a resolved section encodes")
    }

    fn decode(payload: &[u8]) -> Result<Resolved<Self>, String> {
        serde_json::from_slice(payload).map_err(|error| error.to_string())
    }
}

/// The parameters in force for `employee`'s `job`, at its workplace, at the read's instant: a
/// `while:` entry applies while its provision is in force (`src/provisions.rs`, `ARC-380`).
///
/// # Errors
///
/// The in-force set's, when its record cannot be read (`provisions::in_force`).
pub(crate) fn parameters(
    world: &WorldRead<'_>,
    employee: EntityId,
    job: &Job,
) -> Result<EmploymentParameters, mineworld_kernel::KernelError> {
    let held = crate::provisions::in_force(world)?;
    Ok(parameters_held(world, employee, job, &held))
}

/// The parameters for `employee`'s `job` at its workplace while exactly the conditions `held` hold: what
/// [`parameters`] reads with the in-force set, and what a terms notice and a deduction's rule compare against.
pub(crate) fn parameters_held(
    world: &WorldRead<'_>,
    employee: EntityId,
    job: &Job,
    held: &std::collections::BTreeSet<interactions::Condition>,
) -> EmploymentParameters {
    let roles = Roles::new()
        .with(Role::Actor, employee)
        .with(Role::Target, job.employer().entity_id());
    let place: PlaceId = job.workplace();
    interactions::parameters_while::<EmploymentSystem>(world, place, &roles, held)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every default is the one §0.6 fixed before any run; deduction is off (I-LE2-4).
    #[test]
    fn the_defaults_complain_and_move_no_money() {
        let defaults = EmploymentParameters::default();
        assert!(!defaults.deduction_enabled);
        assert_eq!(
            (
                defaults.grace(),
                defaults.window(),
                defaults.warning_at,
                defaults.final_at
            ),
            (0, 7 * DAY, 2, 3)
        );
        assert_eq!(
            [1, 2, 3, 4].map(|count| defaults.level(count)),
            [Level::Notice, Level::Warning, Level::Final, Level::Final]
        );
        // 10 per started minute, capped at 600.
        assert_eq!(defaults.deduction(1), 10);
        assert_eq!(defaults.deduction(60), 10);
        assert_eq!(defaults.deduction(61), 20);
        assert_eq!(defaults.deduction(720), 120);
        assert_eq!(defaults.deduction(4 * 3_600), 600);
    }

    /// A final threshold below the warning threshold is read as the warning threshold.
    #[test]
    fn a_final_threshold_below_the_warning_threshold_is_the_warning_threshold() {
        let parameters = EmploymentParameters {
            warning_at: 4,
            final_at: 2,
            ..EmploymentParameters::default()
        };
        assert_eq!(parameters.level(3), Level::Notice);
        assert_eq!(parameters.level(4), Level::Final);
    }
}
