//! The one clause that says what lateness costs, and the one lookup of whom a provision binds and how (PR BT-a,
//! `ARC-412`). Every statement of these terms — the notice to the staff (`src/terms.rs`), the ballot
//! (`src/effects.rs`) — takes its words
//! from [`Terms::clause`] and its people from [`staff`], so no two statements can disagree.
//!
//! What the clause has to say rightly, because the rule does it (`src/lateness.rs`, `src/system.rs`):
//!
//! ```text
//! a manager     where the employer has one, nothing is deducted until the manager decides it: "may deduct up to"
//! the grace     minutes count from its end, not from the shift's start: "after that"
//! absence       a missed shift is charged for its whole length, without the grace: "missed"
//! ```

use std::collections::BTreeSet;

use mineworld_contracts::{EntityType, OrganizationId, PersonId, PlaceId, WordingRef};
use mineworld_kernel::WorldRead;
use mineworld_sdk::interactions::Condition;

use crate::component::Employment;
use crate::interactions::{EmploymentParameters, parameters_held};
use crate::wording::MONEY;

/// Who speaks of the manager in a clause.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Voice {
    /// The staff themselves: "my manager".
    Mine,
    /// Anybody else: "their manager".
    Theirs,
}

impl Voice {
    const fn manager(self) -> &'static str {
        match self {
            Self::Mine => "my manager",
            Self::Theirs => "their manager",
        }
    }
}

/// The terms of lateness a provision may change, as they are compared and worded.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Terms {
    enabled: bool,
    grace_minutes: u32,
    per_late_minute: u64,
    cap_per_shift: u64,
}

impl Terms {
    pub(crate) fn of(parameters: &EmploymentParameters) -> Self {
        Self {
            enabled: parameters.deduction_enabled,
            grace_minutes: parameters.grace_minutes,
            per_late_minute: parameters.per_late_minute,
            cap_per_shift: parameters.cap_per_shift,
        }
    }

    /// Whether lateness costs any money under these terms.
    pub(crate) const fn cost_money(&self) -> bool {
        self.enabled && self.per_late_minute > 0 && self.cap_per_shift > 0
    }

    /// What lateness costs under these terms, as a clause without a title or an "if", and its references: `{0}` the
    /// amount a minute, `{1}` the cap, `{2}` the grace. `manager_decides`: the employer has a manager, so nothing is
    /// deducted unless they do it.
    pub(crate) fn clause(&self, manager_decides: bool, voice: Voice) -> (String, Vec<WordingRef>) {
        if !self.cost_money() {
            return ("nothing is deducted for lateness".to_owned(), Vec::new());
        }
        let money = |value: u64| WordingRef::Amount {
            value: i64::try_from(value).unwrap_or(i64::MAX),
            unit: MONEY.to_owned(),
        };
        let mut refs = vec![money(self.per_late_minute), money(self.cap_per_shift)];
        let (late, minutes) = if self.grace_minutes == 0 {
            ("a shift started late or missed", "for each started minute")
        } else {
            refs.push(WordingRef::Duration(u64::from(self.grace_minutes) * 60));
            (
                "a shift started more than {2} late",
                "for each started minute after that, or for every minute of a missed shift",
            )
        };
        let text = if manager_decides {
            format!(
                "for {late}, {} may deduct up to {{0}} {minutes}, at most {{1}} a shift",
                voice.manager()
            )
        } else {
            format!("{late} costs {{0}} {minutes}, at most {{1}} a shift")
        };
        (text, refs)
    }
}

/// How much a shift makes at `permille` of the job's own output (`ARC-386`), as a clause without a title. The rule is read
/// when the shift ends, for the whole shift (`src/system.rs`), so the clause is about a shift that ends.
pub(crate) fn output(permille: u32) -> String {
    match permille {
        0 => "each shift that ends makes no goods".to_owned(),
        1_000 => "each shift that ends makes its usual goods".to_owned(),
        _ => {
            let (percent, tenth) = (permille / 10, permille % 10);
            let point = if tenth == 0 {
                String::new()
            } else {
                format!(".{tenth}")
            };
            format!(
                "each shift that ends makes {percent}{point}% of its usual goods, rounded down for each kind"
            )
        }
    }
}

/// One employee, and the parameters that apply to them without and with a provision.
pub(crate) struct Bound {
    pub(crate) person: PersonId,
    pub(crate) employer: OrganizationId,
    pub(crate) workplace: PlaceId,
    /// Whether they manage the employer's staff: a manager is never fined.
    pub(crate) manages: bool,
    /// Whether the employer has a manager, who then decides about every fine.
    pub(crate) manager_decides: bool,
    /// Whether their job makes goods.
    pub(crate) produces: bool,
    pub(crate) without: EmploymentParameters,
    pub(crate) with: EmploymentParameters,
}

impl Bound {
    /// Whether the provision changes how much their shifts make (`ARC-386`), managers included.
    pub(crate) const fn output_changes(&self) -> bool {
        self.produces && self.without.produce_permille != self.with.produce_permille
    }
}

/// Every employee, managers included and marked, in employee-id order, with the parameters that apply while `held`
/// holds without `provision` and with it.
pub(crate) fn staff(
    world: &WorldRead<'_>,
    provision: &Condition,
    held: &BTreeSet<Condition>,
) -> Vec<Bound> {
    let mut without = held.clone();
    without.remove(provision);
    let mut with = held.clone();
    with.insert(provision.clone());
    let managed: BTreeSet<OrganizationId> = world
        .components::<Employment>()
        .filter(|(_, employment)| employment.job().manages())
        .map(|(_, employment)| employment.job().employer())
        .collect();
    world
        .components::<Employment>()
        .filter_map(|(person, employment)| {
            let job = employment.job();
            Some(Bound {
                person: PersonId::new(person, EntityType::Person).ok()?,
                employer: job.employer(),
                workplace: job.workplace(),
                manages: job.manages(),
                manager_decides: managed.contains(&job.employer()),
                produces: !job.produces().is_empty(),
                without: parameters_held(world, person, job, &without),
                with: parameters_held(world, person, job, &with),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn terms(enabled: bool, grace_minutes: u32, per_late_minute: u64, cap_per_shift: u64) -> Terms {
        Terms {
            enabled,
            grace_minutes,
            per_late_minute,
            cap_per_shift,
        }
    }

    /// The five cases, each as the exact text a reader gets.
    #[test]
    fn every_case_has_its_exact_words() {
        let text = |terms: Terms, manager| terms.clause(manager, Voice::Mine).0;
        assert_eq!(
            text(terms(true, 0, 5, 300), false),
            "a shift started late or missed costs {0} for each started minute, at most {1} a shift"
        );
        assert_eq!(
            text(terms(true, 10, 5, 300), false),
            "a shift started more than {2} late costs {0} for each started minute after that, or for every minute \
             of a missed shift, at most {1} a shift"
        );
        assert_eq!(
            text(terms(true, 0, 5, 300), true),
            "for a shift started late or missed, my manager may deduct up to {0} for each started minute, at most \
             {1} a shift"
        );
        assert_eq!(
            text(terms(true, 10, 5, 300), true),
            "for a shift started more than {2} late, my manager may deduct up to {0} for each started minute after \
             that, or for every minute of a missed shift, at most {1} a shift"
        );
        for free in [
            terms(false, 10, 5, 300),
            terms(true, 10, 0, 300),
            terms(true, 10, 5, 0),
        ] {
            for manager in [false, true] {
                assert_eq!(
                    free.clause(manager, Voice::Mine),
                    ("nothing is deducted for lateness".to_owned(), Vec::new())
                );
            }
        }
    }

    #[test]
    fn output_is_said_in_percent() {
        for (permille, words) in [
            (0, "each shift that ends makes no goods"),
            (
                5,
                "each shift that ends makes 0.5% of its usual goods, rounded down for each kind",
            ),
            (
                500,
                "each shift that ends makes 50% of its usual goods, rounded down for each kind",
            ),
            (1_000, "each shift that ends makes its usual goods"),
            (
                1_255,
                "each shift that ends makes 125.5% of its usual goods, rounded down for each kind",
            ),
        ] {
            assert_eq!(output(permille), words);
        }
    }

    #[test]
    fn the_references_are_the_amount_the_cap_and_the_grace() {
        let amount = |value| WordingRef::Amount {
            value,
            unit: "money".to_owned(),
        };
        assert_eq!(
            terms(true, 10, 5, 300).clause(false, Voice::Mine).1,
            [amount(5), amount(300), WordingRef::Duration(600)]
        );
        assert_eq!(
            terms(true, 0, 5, 300).clause(true, Voice::Mine).1,
            [amount(5), amount(300)]
        );
    }
}
