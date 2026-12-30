//! `configure/governance.yaml`, decoded by this pack's own types (`ARC-61`, `ARC-380`;
//! `pr-gov-a-provisions.md` §3.1): deserializing is validating, so a bad value is refused at assembly
//! with the file, its line and column, and a message naming the key or the entries that disagree.
//!
//! ```yaml
//! provisions:
//!   lateness-fines:
//!     title: Fines for lateness        # display only; no System reads it
//!     in_force: false                  # at genesis
//!     show_effects: false              # true: voters read what a ballot on it would change
//!     electorate: { tag: resident }    # Persons carrying this tag; omitted = every Person
//!     proposers:  { tag: resident }    # who may `propose`; omitted = the electorate
//!     quorum: 3                        # votes cast, 1 … 10 000
//!     pass_permille: 501               # yes × 1 000 ≥ pass_permille × (yes + no), 1 … 1 000
//!     voting_minutes: 720              # 15 … 43 200
//! ballots:                             # scheduled by the author
//!   - { provision: lateness-fines, change: enact, day: 0, at: "18:00" }
//! ```
//!
//! A scheduled ballot opens on world day `day` (day 0 is the day the world begins) at `at`, local time.
//! Whether that instant lies after genesis is known only once the world begins, so it is checked when
//! the configuration is reduced (`system.rs`).

use std::collections::BTreeMap;

use mineworld_contracts::{Tag, WorldTime};
use mineworld_schedule::TimeOfDay;
use serde::{Deserialize, Serialize};

use crate::ids::{Change, ProvisionId};

/// The most provisions, and the most scheduled ballots, one file may list.
pub const ENTRIES_MAX: usize = 64;

/// The latest day a ballot may be scheduled on: a hundred years of days.
pub const DAY_MAX: u32 = 36_500;

/// The longest title, in bytes.
pub const TITLE_MAX_BYTES: usize = 80;

/// Seconds in a world day.
const DAY: i64 = 86_400;

/// Who a provision's electorate or proposers are: every Person carrying `tag`, or every Person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Selection {
    /// The tag, or none: every Person.
    pub tag: Option<Tag>,
}

/// One provision, as the world declares it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provision {
    /// Its id.
    pub id: ProvisionId,
    /// Its title, for display only.
    pub title: Option<String>,
    /// Whether it is in force at genesis.
    pub in_force: bool,
    /// Whether voters are shown what a ballot on it would change (`ARC-412`). Absent from the encoding when false,
    /// so a world that does not say it keeps its bytes.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub show_effects: bool,
    /// Who may vote on it.
    pub electorate: Selection,
    /// Who may propose a ballot on it.
    pub proposers: Selection,
    /// Votes cast needed for a ballot to count.
    pub quorum: u32,
    /// The share of yes votes, per mille of votes cast, a ballot needs to pass.
    pub pass_permille: u32,
    /// How long a ballot on it is open, in minutes.
    pub voting_minutes: u32,
}

impl Provision {
    /// How long a ballot on it is open, in seconds.
    pub fn voting_seconds(&self) -> i64 {
        i64::from(self.voting_minutes) * 60
    }
}

/// One ballot the author scheduled.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scheduled {
    /// The provision it is on.
    pub provision: ProvisionId,
    /// What it asks.
    pub change: Change,
    /// When it opens.
    pub opens_at: WorldTime,
    /// Its index in the file's `ballots:`, for a refusal.
    pub entry: usize,
}

/// One ballot-free change the author scheduled (`ARC-385`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduledChange {
    /// The provision it changes.
    pub provision: ProvisionId,
    /// Enact or repeal.
    pub change: Change,
    /// When it applies.
    pub at: WorldTime,
    /// Its index in the file's `scheduled:`, for a refusal and for the order at one instant.
    pub entry: usize,
}

/// The world's governance: its provisions, by id, its scheduled ballots, by opening instant, and its
/// scheduled ballot-free changes, by instant then file order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawConfiguration")]
pub struct GovernanceConfiguration {
    provisions: Vec<Provision>,
    ballots: Vec<Scheduled>,
    changes: Vec<ScheduledChange>,
}

impl GovernanceConfiguration {
    /// The provisions, by id.
    pub fn provisions(&self) -> &[Provision] {
        &self.provisions
    }

    /// The provision `id`.
    pub fn provision(&self, id: &ProvisionId) -> Option<&Provision> {
        self.provisions
            .binary_search_by(|provision| provision.id.cmp(id))
            .ok()
            .map(|index| &self.provisions[index])
    }

    /// The scheduled ballots, by opening instant, then file order.
    pub fn ballots(&self) -> &[Scheduled] {
        &self.ballots
    }

    /// The scheduled ballot-free changes, by instant, then file order (`ARC-385`).
    pub fn scheduled(&self) -> &[ScheduledChange] {
        &self.changes
    }
}

/// The schema is the file's shape: deserializing goes through [`RawConfiguration`].
impl schemars::JsonSchema for GovernanceConfiguration {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        std::borrow::Cow::Borrowed("GovernanceConfiguration")
    }

    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        <RawConfiguration as schemars::JsonSchema>::json_schema(generator)
    }
}

/// The example the generated reference prints: the design's one provision and one ballot.
fn example() -> serde_json::Value {
    serde_json::json!({
        "provisions": {
            "lateness-fines": {
                "title": "Fines for lateness",
                "in_force": false,
                "electorate": { "tag": "resident" },
                "quorum": 3,
                "pass_permille": 501,
                "voting_minutes": 720,
            }
        },
        "ballots": [{ "provision": "lateness-fines", "change": "enact", "day": 0, "at": "18:00" }],
    })
}

/// `{ tag: <tag> }`.
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct RawSelection {
    /// The tag every selected Person carries.
    #[schemars(with = "String")]
    tag: Tag,
}

/// One provision as written.
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct RawProvision {
    /// A title for display, at most 80 bytes; no System reads it.
    #[serde(default)]
    title: Option<String>,
    /// Whether the provision is in force when the world begins; false when unsaid.
    #[serde(default)]
    in_force: bool,
    /// Whether every eligible voter reads, while a ballot on it is open, what it would change, in the words of the
    /// packs whose rules change; false when unsaid. Where a rule applies to a single employee, voters may recognise
    /// that person.
    #[serde(default)]
    show_effects: bool,
    /// Who may vote: the Persons carrying this tag; every Person when unsaid.
    #[serde(default)]
    electorate: Option<RawSelection>,
    /// Who may propose a ballot on it: the Persons carrying this tag; the electorate when unsaid.
    #[serde(default)]
    proposers: Option<RawSelection>,
    /// Votes cast a ballot needs to count, 1 … 10 000; abstentions do not count.
    quorum: u32,
    /// Yes votes needed, per mille of votes cast, 1 … 1 000: passed when yes × 1 000 ≥ this × cast.
    pass_permille: u32,
    /// How long a ballot is open, in minutes, 15 … 43 200.
    voting_minutes: u32,
}

/// One scheduled ballot as written.
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct RawBallot {
    /// The provision it is on: one `provisions` declares.
    provision: ProvisionId,
    /// enact or repeal: the change must apply to the provision at that point of the schedule.
    change: Change,
    /// The world day it opens on, 0 … 36 500; day 0 is the day the world begins.
    day: u32,
    /// The local time it opens at, HH:MM; it must lie after the world's beginning.
    at: TimeOfDay,
}

/// The file as written.
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(example = example())]
struct RawConfiguration {
    /// The world's provisions, by id: 1 to 64.
    provisions: BTreeMap<ProvisionId, RawProvision>,
    /// Ballots the author schedules, at most 64. Two on one provision may not overlap in time.
    #[serde(default)]
    ballots: Vec<RawBallot>,
    /// Ballot-free changes the author schedules, at most 64 (`ARC-385`): each enacts or repeals a provision at
    /// its instant, with no vote. Never within a scheduled ballot's window on the same provision, and never two
    /// for one provision at one instant; at one instant, applied in list order.
    #[serde(default)]
    scheduled: Vec<RawChange>,
}

/// One scheduled ballot-free change as written.
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct RawChange {
    /// The provision it changes: one `provisions` declares.
    provision: ProvisionId,
    /// enact or repeal. A change that makes no difference when it comes due is stated as passed over.
    change: Change,
    /// The world day it applies on, 0 … 36 500; day 0 is the day the world begins.
    day: u32,
    /// The local time it applies at, HH:MM; it must lie after the world's beginning.
    at: TimeOfDay,
}

/// Refuses `value` of `field` outside `low ..= high`.
fn bounded(id: &ProvisionId, field: &str, value: u32, low: u32, high: u32) -> Result<u32, String> {
    if (low..=high).contains(&value) {
        Ok(value)
    } else {
        Err(format!(
            "provisions.{id}.{field} is {low} … {high}, not {value}"
        ))
    }
}

impl TryFrom<RawConfiguration> for GovernanceConfiguration {
    type Error = String;

    fn try_from(raw: RawConfiguration) -> Result<Self, Self::Error> {
        let count = raw.provisions.len();
        if count == 0 || count > ENTRIES_MAX {
            return Err(format!(
                "provisions lists 1 … {ENTRIES_MAX} provisions, not {count}"
            ));
        }
        if raw.ballots.len() > ENTRIES_MAX {
            return Err(format!(
                "ballots lists at most {ENTRIES_MAX} entries, not {}",
                raw.ballots.len()
            ));
        }
        let mut provisions = Vec::with_capacity(count);
        for (id, written) in raw.provisions {
            if let Some(title) = &written.title
                && (title.is_empty() || title.len() > TITLE_MAX_BYTES)
            {
                return Err(format!(
                    "provisions.{id}.title is 1 … {TITLE_MAX_BYTES} bytes, not {}",
                    title.len()
                ));
            }
            let electorate = Selection {
                tag: written.electorate.map(|selection| selection.tag),
            };
            let proposers = written.proposers.map_or_else(
                || electorate.clone(),
                |selection| Selection {
                    tag: Some(selection.tag),
                },
            );
            provisions.push(Provision {
                quorum: bounded(&id, "quorum", written.quorum, 1, 10_000)?,
                pass_permille: bounded(&id, "pass_permille", written.pass_permille, 1, 1_000)?,
                voting_minutes: bounded(&id, "voting_minutes", written.voting_minutes, 15, 43_200)?,
                id,
                title: written.title,
                in_force: written.in_force,
                show_effects: written.show_effects,
                electorate,
                proposers,
            });
        }
        if raw.scheduled.len() > ENTRIES_MAX {
            return Err(format!(
                "scheduled lists at most {ENTRIES_MAX} entries, not {}",
                raw.scheduled.len()
            ));
        }
        let configuration = Self {
            provisions,
            ballots: Vec::new(),
            changes: Vec::new(),
        };
        let changes = scheduled_changes(&configuration, raw.scheduled)?;
        let ballots = schedule(&configuration, raw.ballots, &changes)?;
        Ok(Self {
            ballots,
            changes,
            ..configuration
        })
    }
}

/// The scheduled ballots, by opening instant then file order, each refused when its provision is not
/// declared, its day is out of bound, its window overlaps the previous ballot's on the same provision or
/// holds one of `changes` on it, or its change does not apply to the provision at that point of the
/// schedule — read as though every earlier ballot on it passed and every earlier one of `changes` came due.
fn schedule(
    configuration: &GovernanceConfiguration,
    written: Vec<RawBallot>,
    changes: &[ScheduledChange],
) -> Result<Vec<Scheduled>, String> {
    let mut ballots = Vec::with_capacity(written.len());
    for (entry, ballot) in written.into_iter().enumerate() {
        if configuration.provision(&ballot.provision).is_none() {
            return Err(format!(
                "ballots[{entry}] is on '{}', which provisions does not declare",
                ballot.provision
            ));
        }
        if ballot.day > DAY_MAX {
            return Err(format!(
                "ballots[{entry}].day is 0 … {DAY_MAX}, not {}",
                ballot.day
            ));
        }
        let opens_at = WorldTime::from_seconds(i64::from(ballot.day) * DAY + ballot.at.seconds());
        ballots.push(Scheduled {
            provision: ballot.provision,
            change: ballot.change,
            opens_at,
            entry,
        });
    }
    ballots.sort_by_key(|ballot| (ballot.opens_at, ballot.entry));
    // Per provision: whether it is in force at that point of the schedule, and the previous ballot.
    let mut state: BTreeMap<&ProvisionId, (bool, Option<&Scheduled>)> = configuration
        .provisions
        .iter()
        .map(|provision| (&provision.id, (provision.in_force, None)))
        .collect();
    for ballot in &ballots {
        let provision = configuration
            .provision(&ballot.provision)
            .expect("checked above");
        let (in_force, previous) = state.get_mut(&ballot.provision).expect("every provision");
        if let Some(previous) = previous
            && ballot.opens_at.seconds() < previous.opens_at.seconds() + provision.voting_seconds()
        {
            return Err(format!(
                "ballots[{}] and ballots[{}] on '{}' overlap: a ballot opens only once the previous one \
                 on the same provision has closed ({} minutes)",
                previous.entry, ballot.entry, ballot.provision, provision.voting_minutes
            ));
        }
        if let Some(change) = changes.iter().find(|change| {
            change.provision == ballot.provision
                && ballot.opens_at <= change.at
                && change.at.seconds() <= ballot.opens_at.seconds() + provision.voting_seconds()
        }) {
            return Err(format!(
                "scheduled[{}] changes '{}' within ballots[{}]'s window, from its opening to its \
                 closing: the change would race the ballot's result",
                change.entry, change.provision, ballot.entry
            ));
        }
        // The latest change since the previous ballot decides; none since it leaves what that ballot did.
        if let Some(change) = changes.iter().rev().find(|change| {
            change.provision == ballot.provision
                && change.at < ballot.opens_at
                && previous.is_none_or(|previous| previous.opens_at < change.at)
        }) {
            *in_force = change.change == Change::Enact;
        }
        if ballot.change != Change::applying_to(*in_force) {
            let state = if *in_force {
                "in force"
            } else {
                "not in force"
            };
            return Err(format!(
                "ballots[{}] asks to {} '{}', which is {state} at that point of the schedule",
                ballot.entry,
                match ballot.change {
                    Change::Enact => "enact",
                    Change::Repeal => "repeal",
                },
                ballot.provision
            ));
        }
        *in_force = !*in_force;
        *previous = Some(ballot);
    }
    Ok(ballots)
}

/// The scheduled ballot-free changes, by instant then file order (`ARC-385`), each refused when its provision
/// is not declared, its day is out of bound, or another change names the same provision at the same instant.
/// Whether it falls within a ballot's window is [`schedule`]'s check; whether it makes a difference is known
/// only when it comes due.
fn scheduled_changes(
    configuration: &GovernanceConfiguration,
    written: Vec<RawChange>,
) -> Result<Vec<ScheduledChange>, String> {
    let mut changes: Vec<ScheduledChange> = Vec::with_capacity(written.len());
    for (entry, change) in written.into_iter().enumerate() {
        if configuration.provision(&change.provision).is_none() {
            return Err(format!(
                "scheduled[{entry}] is on '{}', which provisions does not declare",
                change.provision
            ));
        }
        if change.day > DAY_MAX {
            return Err(format!(
                "scheduled[{entry}].day is 0 … {DAY_MAX}, not {}",
                change.day
            ));
        }
        let at = WorldTime::from_seconds(i64::from(change.day) * DAY + change.at.seconds());
        if let Some(twin) = changes
            .iter()
            .find(|other| other.provision == change.provision && other.at == at)
        {
            return Err(format!(
                "scheduled[{}] and scheduled[{entry}] both change '{}' at the same instant",
                twin.entry, change.provision
            ));
        }
        changes.push(ScheduledChange {
            provision: change.provision,
            change: change.change,
            at,
            entry,
        });
    }
    changes.sort_by_key(|change| (change.at, change.entry));
    Ok(changes)
}
