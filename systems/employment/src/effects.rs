//! What a ballot on a provision would change about lateness, in employment's words (PR BT-a, `ARC-412`): the answer
//! `governance` shows every voter while the ballot is open, if the world says so (`show_effects`).
//!
//! ```text
//! a group      staff of one employer at one workplace whose clauses, now and after, are the same: two lines, "If it
//!              passes, …" then "Now, …", also for a repeal
//! no change    judged on the clauses, not on raw parameters: a new amount for a fine that is off changes nothing
//! undescribed  what changes and no clause says: what counts as being at work; the warning thresholds and the window; the grace where lateness costs
//!              nothing before or after, since it still decides who is recorded as late; how much a shift makes
//! ```

use std::cmp::Reverse;

use mineworld_contracts::{
    EntityId, EntityRole, EntityType, OrganizationId, PlaceId, SystemId, Wording, WordingRef,
};
use mineworld_governance::{Change, Effects, ProvisionEffects, ProvisionId};
use mineworld_kernel::{SystemIdentity, WorldRead};
use mineworld_sdk::interactions;
use mineworld_sdk::wording::words;

use crate::clause::{Bound, Terms, Voice, staff};
use crate::interactions::EmploymentParameters;
use crate::system::EmploymentSystem;

/// The most groups a ballot describes, two lines each; the rest are counted in one line.
const GROUPS_MAX: usize = 4;

type Clause = (String, Vec<WordingRef>);

/// Staff of one employer at one workplace for whom the change means the same.
struct Group {
    employer: OrganizationId,
    workplace: PlaceId,
    then: Clause,
    now: Clause,
    employees: usize,
}

impl ProvisionEffects for EmploymentSystem {
    fn effects_of(&self) -> SystemId {
        Self::ID
    }

    fn effects(
        &self,
        world: &WorldRead<'_>,
        provision: &ProvisionId,
        change: Change,
    ) -> Option<Effects> {
        let condition = provision.condition();
        if !interactions::conditions::<Self>(world).contains(condition) {
            return None;
        }
        // A perception cannot fail: with an unreadable in-force set nothing can be described, and that is said.
        let Ok(held) = crate::provisions::in_force(world) else {
            return Some(Effects::undescribed());
        };
        Some(described(&staff(world, condition, &held), change))
    }
}

/// The lines for `staff`, and whether they say everything that changes.
fn described(staff: &[Bound], change: Change) -> Effects {
    let mut groups: Vec<Group> = Vec::new();
    let mut complete = true;
    for bound in staff {
        complete &= !undescribed(bound);
        // A manager is never fined, so what lateness costs is not about them.
        if bound.manages {
            continue;
        }
        let clause = |parameters: &EmploymentParameters| {
            Terms::of(parameters).clause(bound.manager_decides, Voice::Theirs)
        };
        let (now, then) = match change {
            Change::Enact => (clause(&bound.without), clause(&bound.with)),
            Change::Repeal => (clause(&bound.with), clause(&bound.without)),
        };
        if now == then {
            continue;
        }
        match groups.iter_mut().find(|group| {
            group.employer == bound.employer
                && group.workplace == bound.workplace
                && group.now == now
                && group.then == then
        }) {
            Some(group) => group.employees += 1,
            None => groups.push(Group {
                employer: bound.employer,
                workplace: bound.workplace,
                then,
                now,
                employees: 1,
            }),
        }
    }
    // Largest first. The sort is stable: groups of one size at one workplace stay in the order of their first employee.
    groups.sort_by_key(|group| (Reverse(group.employees), group.employer, group.workplace));
    told(lines(&groups), complete)
}

/// The answer made of `lines`: a line that could not be built is a change nobody was told, so it is not complete.
fn told(lines: Vec<Option<Wording>>, complete: bool) -> Effects {
    Effects {
        complete: complete && lines.iter().all(Option::is_some),
        lines: lines.into_iter().flatten().collect(),
    }
}

/// Whether the provision changes something for this employee that neither clause says. Every parameter is named, so a
/// new one does not compile until it is placed here.
fn undescribed(bound: &Bound) -> bool {
    let EmploymentParameters {
        grace_minutes,
        window_days,
        warning_at,
        final_at,
        attendance,
        // Said by the clauses.
        deduction_enabled: _,
        per_late_minute: _,
        cap_per_shift: _,
        // Compared by `output_changes`, for a job that makes goods.
        produce_permille: _,
        // Where terms are posted: no rule for the staff.
        announce_topic: _,
    } = &bound.without;
    let with = &bound.with;
    let grace_told =
        !bound.manages && Terms::of(&bound.without).cost_money() && Terms::of(with).cost_money();
    // `final_at` is read as at least `warning_at` (`EmploymentParameters::level`), so it is compared as it is read.
    (
        *attendance,
        *window_days,
        *warning_at,
        (*final_at).max(*warning_at),
    ) != (
        with.attendance,
        with.window_days,
        with.warning_at,
        with.final_at.max(with.warning_at),
    ) || (*grace_minutes != with.grace_minutes && !grace_told)
        || bound.output_changes()
}

/// The lines for `groups`, in order; [`None`] in place of one that cannot be built.
fn lines(groups: &[Group]) -> Vec<Option<Wording>> {
    if groups.is_empty() {
        return vec![words(
            "If it passes, what is deducted for lateness stays the same for every employee.",
            Vec::new(),
        )];
    }
    let mut lines: Vec<Option<Wording>> = groups
        .iter()
        .take(GROUPS_MAX)
        .flat_map(|group| [passes(group), stands(group)])
        .collect();
    let more = groups.len().saturating_sub(GROUPS_MAX);
    if more > 0 {
        let noun = if more == 1 { "group" } else { "groups" };
        lines.push(words(
            format!("If it passes, what is deducted for lateness also changes for {more} more {noun} of employees."),
            Vec::new(),
        ));
    }
    lines
}

/// "If it passes, for 2 employees at {place}: …"
fn passes(group: &Group) -> Option<Wording> {
    let (clause, mut refs) = group.then.clone();
    let place = refs.len();
    refs.push(WordingRef::Entity {
        id: group.workplace.entity_id(),
        role: EntityRole::Place,
    });
    let who = match group.employees {
        1 => "1 employee".to_owned(),
        many => format!("{many} employees"),
    };
    words(
        format!("If it passes, for {who} at {{{place}}}: {clause}."),
        refs,
    )
}

/// "Now, for the same 2 employees: …"
fn stands(group: &Group) -> Option<Wording> {
    let (clause, refs) = group.now.clone();
    let who = match group.employees {
        1 => "employee".to_owned(),
        many => format!("{many} employees"),
    };
    words(format!("Now, for the same {who}: {clause}."), refs)
}

/// Every sentence this pack writes about what lateness costs, by name, for the installed set's wording fingerprint: a
/// notice is another pack's fact and a ballot's lines are no fact at all, so no wording sample holds them.
pub fn terms_wordings() -> Vec<(String, Wording)> {
    let place = PlaceId::new(EntityId::from_raw(2), EntityType::Place).expect("a place");
    let employer = OrganizationId::new(EntityId::from_raw(1), EntityType::Organization)
        .expect("an organization");
    let mut written = Vec::new();
    for (name, enabled, grace_minutes, manager) in [
        ("free", false, 0, false),
        ("fine", true, 0, false),
        ("fine-after-grace", true, 10, false),
        ("manager", true, 0, true),
        ("manager-after-grace", true, 10, true),
    ] {
        let terms = Terms::of(&EmploymentParameters {
            deduction_enabled: enabled,
            grace_minutes,
            ..Default::default()
        });
        let (text, refs) =
            crate::terms::words(&terms, manager, "Fines for lateness", "staff.rules");
        written.push((format!("notice {name}"), words(text, refs)));
        let clause = terms.clause(manager, Voice::Theirs);
        for employees in [1, 2] {
            let group = Group {
                employer,
                workplace: place,
                then: clause.clone(),
                now: clause.clone(),
                employees,
            };
            written.push((format!("ballot {name} {employees} passes"), passes(&group)));
            written.push((format!("ballot {name} {employees} stands"), stands(&group)));
        }
    }
    for (name, permille) in [("none", 0), ("half", 500), ("usual", 1_000)] {
        let text = crate::terms::output_words(permille, "Short shifts", "staff.rules");
        written.push((format!("notice output {name}"), words(text, Vec::new())));
    }
    written
        .into_iter()
        .filter_map(|(name, wording)| Some((name, wording?)))
        .chain(
            lines(&[])
                .into_iter()
                .flatten()
                .map(|line| ("ballot unchanged".to_owned(), line)),
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use mineworld_contracts::MAX_WORDING_BYTES;

    use super::*;

    fn group(place: u64, employees: usize) -> Group {
        let fine = |per_late_minute| {
            Terms::of(&EmploymentParameters {
                deduction_enabled: true,
                grace_minutes: 60,
                per_late_minute,
                cap_per_shift: 1_000_000,
                ..Default::default()
            })
            .clause(true, Voice::Theirs)
        };
        Group {
            employer: OrganizationId::new(EntityId::from_raw(1), EntityType::Organization)
                .expect("an organization"),
            workplace: PlaceId::new(EntityId::from_raw(place), EntityType::Place).expect("a place"),
            then: fine(10_000),
            now: fine(5),
            employees,
        }
    }

    /// The longest pair: a manager and a grace on both sides, and ten thousand employees. Nothing is cut.
    #[test]
    fn the_longest_lines_fit_whole() {
        for line in told(lines(&[group(2, 10_000)]), true).lines {
            assert!(line.text().len() <= MAX_WORDING_BYTES);
            assert!(line.text().ends_with("at most {1} a shift."), "{line}");
        }
    }

    /// Past four groups the rest are counted, not listed.
    #[test]
    fn further_groups_are_counted_in_one_line() {
        let groups = |n: u64| (0..n).map(|at| group(2 + at, 3)).collect::<Vec<_>>();
        assert_eq!(lines(&groups(4)).len(), 8);
        let last = |n| {
            told(lines(&groups(n)), true)
                .lines
                .last()
                .expect("a line")
                .text()
                .to_owned()
        };
        assert_eq!(lines(&groups(5)).len(), 9);
        assert_eq!(
            last(5),
            "If it passes, what is deducted for lateness also changes for 1 more group of employees."
        );
        assert_eq!(
            last(7),
            "If it passes, what is deducted for lateness also changes for 3 more groups of employees."
        );
    }

    /// At one workplace, people are one group only where both clauses are the same: Carol and Dave are; Erin's fine is
    /// larger if it passes; Frank already pays one now.
    #[test]
    fn colleagues_on_different_terms_are_different_groups() {
        use mineworld_contracts::PersonId;

        let fine = |per_late_minute| EmploymentParameters {
            deduction_enabled: per_late_minute > 0,
            per_late_minute,
            cap_per_shift: 300,
            ..Default::default()
        };
        let bound = |person, now, then| Bound {
            person: PersonId::new(EntityId::from_raw(person), EntityType::Person)
                .expect("a person"),
            employer: OrganizationId::new(EntityId::from_raw(1), EntityType::Organization)
                .expect("an organization"),
            workplace: PlaceId::new(EntityId::from_raw(2), EntityType::Place).expect("a place"),
            manages: false,
            manager_decides: false,
            produces: false,
            without: fine(now),
            with: fine(then),
        };
        let staff = [
            bound(3, 0, 5),
            bound(4, 0, 5),
            bound(5, 0, 9),
            bound(6, 2, 5),
        ];
        let told = described(&staff, Change::Enact);
        let read: Vec<(&str, Option<&WordingRef>)> = told
            .lines
            .iter()
            .map(|line| (line.text(), line.refs().first()))
            .collect();
        let money = |value| WordingRef::Amount {
            value,
            unit: "money".to_owned(),
        };
        let costs = "a shift started late or missed costs {0} for each started minute, at most {1} a shift.";
        let (two, one) = (
            format!("If it passes, for 2 employees at {{2}}: {costs}"),
            format!("If it passes, for 1 employee at {{2}}: {costs}"),
        );
        let already = format!("Now, for the same employee: {costs}");
        assert_eq!(
            read,
            [
                (two.as_str(), Some(&money(5))),
                (
                    "Now, for the same 2 employees: nothing is deducted for lateness.",
                    None
                ),
                (one.as_str(), Some(&money(9))),
                (
                    "Now, for the same employee: nothing is deducted for lateness.",
                    None
                ),
                (one.as_str(), Some(&money(5))),
                (already.as_str(), Some(&money(2))),
            ]
        );
        assert!(told.complete);
    }

    /// How much a shift makes is said to be undescribed, for a manager too, and only where the job makes goods.
    #[test]
    fn a_change_of_output_is_said_to_be_undescribed() {
        use mineworld_contracts::PersonId;

        let complete = |manages, produces| {
            let bound = Bound {
                person: PersonId::new(EntityId::from_raw(3), EntityType::Person).expect("a person"),
                employer: OrganizationId::new(EntityId::from_raw(1), EntityType::Organization)
                    .expect("an organization"),
                workplace: PlaceId::new(EntityId::from_raw(2), EntityType::Place).expect("a place"),
                manages,
                manager_decides: false,
                produces,
                without: EmploymentParameters::default(),
                with: EmploymentParameters {
                    produce_permille: 500,
                    ..Default::default()
                },
            };
            described(&[bound], Change::Enact).complete
        };
        assert!(!complete(false, true) && !complete(true, true));
        assert!(complete(false, false));
    }

    /// A line that cannot be built is not silently missing.
    #[test]
    fn a_missing_line_is_not_complete() {
        assert!(told(lines(&[]), true).complete);
        let mut broken = lines(&[group(2, 1)]);
        broken[1] = None;
        let answer = told(broken, true);
        assert_eq!((answer.lines.len(), answer.complete), (1, false));
    }
}
