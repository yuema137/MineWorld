//! An employer posts the terms of a provision that changes its staff's terms (`docs/DECISIONS.md` `ARC-396`; PR
//! FR-1 C5, §6). A declared world rule (E-2): `announce_topic` in this pack's parameters, empty by default.
//!
//! ```text
//! provision-applied   for each employer: its employees whose terms the provision changes (not its manager, who is
//!                     never fined), grouped by their resolved terms; one standing notice per group, keyed
//!                     `<provision>.<n>` (n numbering the groups in employee-id order), to exactly that group
//! provision-lifted    each standing notice posted for the provision withdrawn, then one ordinary notice, valid one
//!                     day, to the employer's staff, saying the provision no longer applies
//! ```
//!
//! The requests are this pack's own facts, stated `SystemInternal`, answered by `notices` (the requester owns its
//! request, `ARC-28`'s pattern; the PR ledger's D-10). A world without `notices` answers nothing: the person learns
//! the rule through its consequence, the worded deduction.

use std::collections::BTreeSet;

use mineworld_contracts::{
    EntityType, Event, EventSchemaVersion, EventTypeId, OrganizationId, PersonId, SystemId,
    Visibility, WordingRef,
};
use mineworld_kernel::{Emission, SystemIdentity, WorldRead};
use mineworld_sdk::interactions::Condition;
use serde::{Deserialize, Serialize};

use crate::codec;
use crate::component::Employment;
use crate::interactions::{EmploymentParameters, parameters_held};
use crate::system::EmploymentSystem;
use crate::wording::MONEY;

/// How long the notice that a provision no longer applies stays on the board: one world day.
const LIFTED_FOR: u64 = 86_400;

/// An employer asks `notices` to post a notice on `topic` (FR-1 §6.2): standing under `standing_key` when
/// `valid_for` is absent, to the topic's subscribers in `audience`. `text` and `refs` are the notice's words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoticeRequested {
    topic: String,
    employer: OrganizationId,
    standing_key: String,
    audience: Vec<PersonId>,
    text: String,
    refs: Vec<WordingRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    valid_for: Option<u64>,
}

impl Event for NoticeRequested {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("notice-requested");
    const OWNER: SystemId = EmploymentSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl NoticeRequested {
    /// The topic id.
    pub fn topic(&self) -> &str {
        &self.topic
    }

    /// For whom it is posted.
    pub const fn employer(&self) -> OrganizationId {
        self.employer
    }

    /// Its standing key; empty for an ordinary notice.
    pub fn standing_key(&self) -> &str {
        &self.standing_key
    }

    /// Whom it is for.
    pub fn audience(&self) -> &[PersonId] {
        &self.audience
    }

    /// Its words.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// What its `{n}` refer to.
    pub fn refs(&self) -> &[WordingRef] {
        &self.refs
    }

    /// How long an ordinary notice is valid; `None` for a standing one.
    pub const fn valid_for(&self) -> Option<u64> {
        self.valid_for
    }
}

/// An employer asks `notices` to take down the standing notice under (topic, employer, `standing_key`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoticeWithdrawalRequested {
    topic: String,
    employer: OrganizationId,
    standing_key: String,
}

impl Event for NoticeWithdrawalRequested {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("notice-withdrawal-requested");
    const OWNER: SystemId = EmploymentSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl NoticeWithdrawalRequested {
    /// The topic id.
    pub fn topic(&self) -> &str {
        &self.topic
    }

    /// For whom it was posted.
    pub const fn employer(&self) -> OrganizationId {
        self.employer
    }

    /// The standing key.
    pub fn standing_key(&self) -> &str {
        &self.standing_key
    }
}

/// What employment remembers of what it posted for a provision: one employer's topic and how many standing keys.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Posted {
    provision: Condition,
    employer: OrganizationId,
    topic: String,
    keys: u32,
}

impl Posted {
    /// The provision it was posted for.
    pub const fn provision(&self) -> &Condition {
        &self.provision
    }
}

/// The terms a provision may change, compared to group employees (§6.2 C2).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Terms {
    enabled: bool,
    grace_minutes: u32,
    per_late_minute: u64,
    cap_per_shift: u64,
}

impl Terms {
    fn of(parameters: &EmploymentParameters) -> Self {
        Self {
            enabled: parameters.deduction_enabled,
            grace_minutes: parameters.grace_minutes,
            per_late_minute: parameters.per_late_minute,
            cap_per_shift: parameters.cap_per_shift,
        }
    }

    /// The notice's words, in the employees' own perspective, from these resolved terms.
    fn words(&self, title: &str) -> (String, Vec<WordingRef>) {
        let money = |value: u64| WordingRef::Amount {
            value: i64::try_from(value).unwrap_or(i64::MAX),
            unit: MONEY.to_owned(),
        };
        if !self.enabled {
            return (
                format!(
                    "My employer's rule: while \"{title}\" is in force, lateness costs no money."
                ),
                Vec::new(),
            );
        }
        let mut refs = vec![money(self.per_late_minute), money(self.cap_per_shift)];
        let late = if self.grace_minutes == 0 {
            "a shift started late".to_owned()
        } else {
            refs.push(WordingRef::Duration(u64::from(self.grace_minutes) * 60));
            "a shift started late by more than {2}".to_owned()
        };
        (
            format!(
                "My employer's rule: while \"{title}\" is in force, {late} costs {{0}} for each started minute, \
                 at most {{1}} a shift."
            ),
            refs,
        )
    }
}

/// One group of employees with the same resolved terms under the provision, and the topic they are told on.
struct Group {
    employer: OrganizationId,
    topic: String,
    terms: Terms,
    audience: Vec<PersonId>,
}

/// The groups `provision` binds while `held` (which includes it) holds: per employer, employees whose terms differ
/// with and without it, by their resolved terms, in employee-id order; only where `announce_topic` names a topic.
fn groups(world: &WorldRead<'_>, provision: &Condition, held: &BTreeSet<Condition>) -> Vec<Group> {
    let mut without = held.clone();
    without.remove(provision);
    let mut groups: Vec<Group> = Vec::new();
    for (person, employment) in world.components::<Employment>() {
        let job = employment.job();
        if job.manages() {
            continue;
        }
        let with = parameters_held(world, person, job, held);
        let before = parameters_held(world, person, job, &without);
        let Some(topic) = with.announce_topic.topic().map(str::to_owned) else {
            continue;
        };
        let terms = Terms::of(&with);
        if terms == Terms::of(&before) {
            continue;
        }
        let Ok(person) = PersonId::new(person, EntityType::Person) else {
            continue;
        };
        let employer = job.employer();
        match groups.iter_mut().find(|group| {
            group.employer == employer && group.topic == topic && group.terms == terms
        }) {
            Some(group) => group.audience.push(person),
            None => groups.push(Group {
                employer,
                topic,
                terms,
                audience: vec![person],
            }),
        }
    }
    groups
}

/// The standing notices of `provision`, just applied, and what employment keeps of them.
pub(crate) fn posted(
    world: &WorldRead<'_>,
    provision: &Condition,
    held: &BTreeSet<Condition>,
) -> (Vec<Emission>, Vec<Posted>) {
    let title = mineworld_governance::ProvisionId::new(provision.as_str())
        .ok()
        .and_then(|id| mineworld_governance::title(world, &id))
        .unwrap_or_else(|| provision.as_str().to_owned());
    let mut emissions = Vec::new();
    let mut kept: Vec<Posted> = Vec::new();
    for group in groups(world, provision, held) {
        let n = match kept
            .iter_mut()
            .find(|posted| posted.employer == group.employer && posted.topic == group.topic)
        {
            Some(posted) => {
                posted.keys += 1;
                posted.keys
            }
            None => {
                kept.push(Posted {
                    provision: provision.clone(),
                    employer: group.employer,
                    topic: group.topic.clone(),
                    keys: 1,
                });
                1
            }
        };
        let (text, refs) = group.terms.words(&title);
        emissions.push(internal(&NoticeRequested {
            topic: group.topic,
            employer: group.employer,
            standing_key: format!("{provision}.{n}"),
            audience: group.audience,
            text,
            refs,
            valid_for: None,
        }));
    }
    (emissions, kept)
}

/// The withdrawals of what was posted for `provision`, just lifted, and the notice that it no longer applies.
pub(crate) fn lifted(
    world: &WorldRead<'_>,
    provision: &Condition,
    posted: &[Posted],
) -> Vec<Emission> {
    let title = mineworld_governance::ProvisionId::new(provision.as_str())
        .ok()
        .and_then(|id| mineworld_governance::title(world, &id))
        .unwrap_or_else(|| provision.as_str().to_owned());
    let mut emissions = Vec::new();
    for posted in posted
        .iter()
        .filter(|posted| posted.provision == *provision)
    {
        for n in 1..=posted.keys {
            emissions.push(internal(&NoticeWithdrawalRequested {
                topic: posted.topic.clone(),
                employer: posted.employer,
                standing_key: format!("{provision}.{n}"),
            }));
        }
        let staff: Vec<PersonId> = world
            .components::<Employment>()
            .filter(|(_, employment)| {
                employment.job().employer() == posted.employer && !employment.job().manages()
            })
            .filter_map(|(person, _)| PersonId::new(person, EntityType::Person).ok())
            .collect();
        emissions.push(internal(&NoticeRequested {
            topic: posted.topic.clone(),
            employer: posted.employer,
            standing_key: String::new(),
            audience: staff,
            text: format!("My employer's rule under \"{title}\" no longer applies."),
            refs: Vec::new(),
            valid_for: Some(LIFTED_FOR),
        }));
    }
    emissions
}

fn internal<E: Event + Serialize>(event: &E) -> Emission {
    Emission::new::<E>(codec::encode(event), Visibility::SystemInternal)
}
