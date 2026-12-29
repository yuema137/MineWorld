//! An employer posts the terms of a provision that changes its staff's terms (`docs/DECISIONS.md` `ARC-396`; PR
//! FR-1 C5, §6). A declared world rule (E-2): `announce_topic` in this pack's parameters, empty by default.
//!
//! ```text
//! provision-applied   for each employer: its employees whose terms the provision changes (not its manager, who is
//!                     never fined), grouped by their resolved terms; one standing notice per group, keyed
//!                     `<provision>.<n>` (n numbering the groups in employee-id order), to exactly that group;
//!                     then, as notices of their own, how much a shift makes, to each whose job makes goods and whose
//!                     output the provision changes, a manager too (`ARC-386`)
//! provision-lifted    each standing notice posted for the provision withdrawn, then one ordinary notice, valid one
//!                     day, to the employer's staff, saying the provision no longer applies; to a manager only where
//!                     the provision changed what their own shifts make
//! ```
//!
//! The requests are this pack's own facts (types in `mineworld-employment-notice-requests`), stated `SystemInternal`,
//! answered by `notices` (the requester owns its request, `ARC-28`'s pattern; the PR ledger's D-10). A world without `notices` answers nothing: the person learns
//! the rule through its consequence, the worded deduction.

use std::collections::BTreeSet;

use mineworld_contracts::{EntityType, Event, OrganizationId, PersonId, Visibility, WordingRef};
use mineworld_employment_notice_requests::{NoticeRequested, NoticeWithdrawalRequested, text_room};
use mineworld_kernel::{Emission, WorldRead};
use mineworld_sdk::interactions::Condition;
use serde::{Deserialize, Serialize};

use crate::clause::{Bound, Terms, Voice, output, staff};
use crate::codec;
use crate::component::Employment;

/// How long the notice that a provision no longer applies stays on the board: one world day.
const LIFTED_FOR: u64 = 86_400;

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

/// The fewest bytes of a title worth showing; with less room the notice has no title.
const TITLE_ROOM_MIN: usize = 10;

/// `title` in at most `room` bytes, its end replaced by `…` when it is longer; `None` when there is no room for it.
fn fitted(title: &str, room: usize) -> Option<String> {
    const CUT: char = '…';
    if title.len() <= room {
        return Some(title.to_owned());
    }
    if room < TITLE_ROOM_MIN {
        return None;
    }
    let mut end = room - CUT.len_utf8();
    while !title.is_char_boundary(end) {
        end -= 1;
    }
    Some(format!("{}{CUT}", title[..end].trim_end()))
}

/// The notice's words on `topic`, in the employees' own perspective. A text past what notices can show would be
/// refused or lose its end, where the largest fine stands, so the title gives way, never the clause.
pub(crate) fn words(
    terms: &Terms,
    manager_decides: bool,
    title: &str,
    topic: &str,
) -> (String, Vec<WordingRef>) {
    let (clause, refs) = terms.clause(manager_decides, Voice::Mine);
    (framed(&clause, title, topic), refs)
}

/// The notice's words on `topic` about how much a shift makes.
pub(crate) fn output_words(permille: u32, title: &str, topic: &str) -> String {
    framed(&output(permille), title, topic)
}

/// `clause` as the employer's rule while `title` is in force, the title cut to what there is room for.
fn framed(clause: &str, title: &str, topic: &str) -> String {
    let framed =
        |title: &str| format!("My employer's rule: while \"{title}\" is in force, {clause}.");
    let room = text_room(topic).saturating_sub(framed("").len());
    fitted(title, room).map_or_else(
        || format!("My employer's rule: {clause}."),
        |title| framed(&title),
    )
}

/// What one notice is about.
#[derive(PartialEq, Eq)]
enum Rule {
    /// What lateness costs.
    Lateness { terms: Terms, manager_decides: bool },
    /// How much a shift makes, per mille of the job's own output.
    Output(u32),
}

impl Rule {
    fn words(&self, title: &str, topic: &str) -> (String, Vec<WordingRef>) {
        match self {
            Self::Lateness {
                terms,
                manager_decides,
            } => words(terms, *manager_decides, title, topic),
            Self::Output(permille) => (output_words(*permille, title, topic), Vec::new()),
        }
    }
}

/// One group of employees for whom the provision means the same, and the topic they are told on.
struct Group {
    employer: OrganizationId,
    topic: String,
    rule: Rule,
    audience: Vec<PersonId>,
}

/// What `provision` changes for `bound` about lateness. A manager is never fined, so is told nothing here.
fn lateness(bound: &Bound) -> Option<Rule> {
    let terms = Terms::of(&bound.with);
    (!bound.manages && terms != Terms::of(&bound.without)).then_some(Rule::Lateness {
        terms,
        manager_decides: bound.manager_decides,
    })
}

/// What it changes about the goods their shifts make.
fn made(bound: &Bound) -> Option<Rule> {
    bound
        .output_changes()
        .then_some(Rule::Output(bound.with.produce_permille))
}

/// The groups `provision` binds while `held` (which includes it) holds: per employer, employees whose terms differ
/// with and without it, by their resolved terms, in employee-id order; only where `announce_topic` names a topic. All
/// groups about lateness come first, so their keys do not depend on whether output changes too.
fn groups(world: &WorldRead<'_>, provision: &Condition, held: &BTreeSet<Condition>) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    let staff = staff(world, provision, held);
    for changed in [lateness, made] {
        for bound in &staff {
            let Some(topic) = bound.with.announce_topic.topic().map(str::to_owned) else {
                continue;
            };
            let Some(rule) = changed(bound) else {
                continue;
            };
            let (person, employer) = (bound.person, bound.employer);
            match groups.iter_mut().find(|group| {
                group.employer == employer && group.topic == topic && group.rule == rule
            }) {
                Some(group) => group.audience.push(person),
                None => groups.push(Group {
                    employer,
                    topic,
                    rule,
                    audience: vec![person],
                }),
            }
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
        let (text, refs) = group.rule.words(&title, &group.topic);
        emissions.push(internal(&NoticeRequested::standing(
            group.topic,
            group.employer,
            format!("{provision}.{n}"),
            group.audience,
            text,
            refs,
        )));
    }
    (emissions, kept)
}

/// The withdrawals of what was posted for `provision`, just lifted, and the notice that it no longer applies. `held` is
/// what holds beside it.
pub(crate) fn lifted(
    world: &WorldRead<'_>,
    provision: &Condition,
    held: &BTreeSet<Condition>,
    posted: &[Posted],
) -> Vec<Emission> {
    let title = mineworld_governance::ProvisionId::new(provision.as_str())
        .ok()
        .and_then(|id| mineworld_governance::title(world, &id))
        .unwrap_or_else(|| provision.as_str().to_owned());
    // The managers who were told how much their own shifts make.
    let told: BTreeSet<PersonId> = staff(world, provision, held)
        .iter()
        .filter(|bound| bound.manages && bound.output_changes())
        .map(|bound| bound.person)
        .collect();
    let mut emissions = Vec::new();
    for posted in posted
        .iter()
        .filter(|posted| posted.provision == *provision)
    {
        for n in 1..=posted.keys {
            emissions.push(internal(&NoticeWithdrawalRequested::new(
                posted.topic.clone(),
                posted.employer,
                format!("{provision}.{n}"),
            )));
        }
        let staff: Vec<PersonId> = world
            .components::<Employment>()
            .filter(|(_, employment)| employment.job().employer() == posted.employer)
            .filter_map(|(person, employment)| {
                let person = PersonId::new(person, EntityType::Person).ok()?;
                (!employment.job().manages() || told.contains(&person)).then_some(person)
            })
            .collect();
        emissions.push(internal(&NoticeRequested::ordinary(
            posted.topic.clone(),
            posted.employer,
            staff,
            format!("My employer's rule under \"{title}\" no longer applies."),
            LIFTED_FOR,
        )));
    }
    emissions
}

fn internal<E: Event + Serialize>(event: &E) -> Emission {
    Emission::new::<E>(codec::encode(event), Visibility::SystemInternal)
}

#[cfg(test)]
mod tests {
    use mineworld_contracts::MAX_WORDING_BYTES;

    use super::*;

    /// The longest clause: a manager and a grace.
    fn longest() -> Terms {
        Terms::of(&crate::interactions::EmploymentParameters {
            deduction_enabled: true,
            grace_minutes: 60,
            per_late_minute: 10_000,
            cap_per_shift: 1_000_000,
            ..Default::default()
        })
    }

    #[test]
    fn a_long_title_gives_way_and_every_number_stays() {
        let title = "T".repeat(80);
        let (text, refs) = words(&longest(), true, &title, "staff.rules");
        assert!(text.len() <= text_room("staff.rules"));
        assert!(
            text.contains("T…\" is in force, for a shift started"),
            "{text}"
        );
        assert!(text.ends_with("at most {1} a shift."), "{text}");
        assert_eq!(refs.len(), 3);
        assert!(["{0}", "{1}", "{2}"].iter().all(|n| text.contains(n)));
    }

    /// The longest topic leaves no room for a title: the rule is still told, in exactly the bytes there are.
    #[test]
    fn the_longest_topic_leaves_the_rule_without_a_title() {
        let topic = "t".repeat(64);
        let (text, _) = words(&longest(), true, "Fines for lateness", &topic);
        assert!(text.starts_with("My employer's rule: for a shift started more than"));
        assert_eq!(text.len(), text_room(&topic));
        assert_eq!(text_room(&topic), MAX_WORDING_BYTES - 93);
    }

    /// The clause about goods fits whole with the longest topic, and keeps some of the title.
    #[test]
    fn the_longest_clause_about_goods_fits() {
        let topic = "t".repeat(64);
        let text = output_words(1_255, &"T".repeat(80), &topic);
        assert!(text.len() <= text_room(&topic));
        assert!(
            text.ends_with("T…\" is in force, each shift that ends makes 125.5% of its usual goods, rounded down for each kind."),
            "{text}"
        );
    }

    #[test]
    fn a_title_is_cut_between_characters() {
        assert_eq!(fitted("Fines", 5).as_deref(), Some("Fines"));
        assert_eq!(fitted("迟到罚款规定", 12).as_deref(), Some("迟到罚…"));
        assert_eq!(fitted("迟到罚款规定", 11).as_deref(), Some("迟到…"));
        assert_eq!(fitted("Fines for lateness", 9), None);
    }
}
