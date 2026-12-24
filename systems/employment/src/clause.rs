//! The one clause that says what lateness costs, and the one lookup of whom a provision binds and how (PR BT-a,
//! `ARC-412`). Every statement of these terms — the notice to the staff (`src/terms.rs`) first — takes its words
//! from [`Terms::clause`] and its people from [`staff`], so no two statements can disagree.

use std::collections::BTreeSet;

use mineworld_contracts::{EntityType, OrganizationId, PersonId, WordingRef};
use mineworld_kernel::WorldRead;
use mineworld_sdk::interactions::Condition;

use crate::component::Employment;
use crate::interactions::{EmploymentParameters, parameters_held};
use crate::wording::MONEY;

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

    /// What lateness costs under these terms, as a clause without a title or an "if", and its references.
    pub(crate) fn clause(&self) -> (String, Vec<WordingRef>) {
        let money = |value: u64| WordingRef::Amount {
            value: i64::try_from(value).unwrap_or(i64::MAX),
            unit: MONEY.to_owned(),
        };
        if !self.enabled {
            return ("lateness costs no money".to_owned(), Vec::new());
        }
        let mut refs = vec![money(self.per_late_minute), money(self.cap_per_shift)];
        let late = if self.grace_minutes == 0 {
            "a shift started late".to_owned()
        } else {
            refs.push(WordingRef::Duration(u64::from(self.grace_minutes) * 60));
            "a shift started late by more than {2}".to_owned()
        };
        (
            format!("{late} costs {{0}} for each started minute, at most {{1}} a shift"),
            refs,
        )
    }
}

/// One employee, and the parameters that apply to them without and with a provision.
pub(crate) struct Bound {
    pub(crate) person: PersonId,
    pub(crate) employer: OrganizationId,
    pub(crate) without: EmploymentParameters,
    pub(crate) with: EmploymentParameters,
}

/// Every employee who can be fined — a manager never is — in employee-id order, with the parameters that apply
/// while `held` holds without `provision` and with it.
pub(crate) fn staff(
    world: &WorldRead<'_>,
    provision: &Condition,
    held: &BTreeSet<Condition>,
) -> Vec<Bound> {
    let mut without = held.clone();
    without.remove(provision);
    let mut with = held.clone();
    with.insert(provision.clone());
    world
        .components::<Employment>()
        .filter(|(_, employment)| !employment.job().manages())
        .filter_map(|(person, employment)| {
            let job = employment.job();
            Some(Bound {
                person: PersonId::new(person, EntityType::Person).ok()?,
                employer: job.employer(),
                without: parameters_held(world, person, job, &without),
                with: parameters_held(world, person, job, &with),
            })
        })
        .collect()
}
