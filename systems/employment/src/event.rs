//! The facts this pack records.
//!
//! `hired`, `shift-started` and `shift-ended` are this pack's own state changes, reduced by it alone.
//! `wage-due` is a statement for another pack to act on: this pack never reduces it, and `economy`
//! answers it by moving money, or by recording that it could not (`ARC-28`, `CORE_CONCEPTS.md`
//! §13.1). None has a public constructor: only this pack states them.

use std::collections::BTreeSet;

use mineworld_contracts::{
    Event, EventSchemaVersion, EventTypeId, OrganizationId, PersonId, RejectionCode, SystemId,
    WorldTime,
};
use mineworld_kernel::SystemIdentity;
use serde::{Deserialize, Serialize};

use mineworld_governance::ProvisionId;

use crate::component::{Job, Level, is_zero};
use crate::system::EmploymentSystem;

/// `employee` holds `job`: a genesis fact from the person's `job:` section. Biographical — once per
/// job, a life event (step-10 QS-49).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hired {
    employee: PersonId,
    job: Job,
}

impl Event for Hired {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("hired");
    const OWNER: SystemId = EmploymentSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl Hired {
    pub(crate) const fn new(employee: PersonId, job: Job) -> Self {
        Self { employee, job }
    }

    /// Who was hired.
    pub const fn employee(&self) -> PersonId {
        self.employee
    }

    /// The job.
    pub const fn job(&self) -> &Job {
        &self.job
    }
}

/// `employee`'s shift began; `present` says whether they were at work when it did.
///
/// Schema 2 (`ARC-413`): `present` takes being at the workplace **and** taking part; `why` says what kept somebody who was
/// there from taking part, and is left out of the encoding when nothing did, so a schema-1 payload decodes as it was.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShiftStarted {
    employee: PersonId,
    present: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    why: Vec<RejectionCode>,
}

impl Event for ShiftStarted {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("shift-started");
    const OWNER: SystemId = EmploymentSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(2);
}

impl ShiftStarted {
    pub(crate) const fn new(employee: PersonId, present: bool, why: Vec<RejectionCode>) -> Self {
        Self {
            employee,
            present,
            why,
        }
    }

    /// Whose shift.
    pub const fn employee(&self) -> PersonId {
        self.employee
    }

    /// Whether they were at work when it began.
    pub const fn present(&self) -> bool {
        self.present
    }

    /// Why they were at the workplace and not at work; empty when they were at work, or not there.
    pub fn why(&self) -> &[RejectionCode] {
        &self.why
    }
}

/// `employee`'s shift ended, `worked` seconds of it at work.
///
/// Schema 2 (`ARC-413`): `unpaid` is the seconds at the workplace that did not count, `why` every reason for them, and
/// `unpaid_amount` the money they would have earned, so that it and `wage-due` add up to the wage of the whole time. Each
/// is left out of the encoding when there is none, so a schema-1 payload decodes as it was.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShiftEnded {
    employee: PersonId,
    worked: u64,
    #[serde(default, skip_serializing_if = "is_zero")]
    unpaid: u64,
    #[serde(default, skip_serializing_if = "is_zero")]
    unpaid_amount: u64,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    why: BTreeSet<RejectionCode>,
}

impl Event for ShiftEnded {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("shift-ended");
    const OWNER: SystemId = EmploymentSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(2);
}

impl ShiftEnded {
    pub(crate) const fn new(employee: PersonId, worked: u64) -> Self {
        Self {
            employee,
            worked,
            unpaid: 0,
            unpaid_amount: 0,
            why: BTreeSet::new(),
        }
    }

    /// The same, with `unpaid` seconds at the workplace that did not count, for `why`, worth `amount` minor units.
    #[must_use]
    pub(crate) fn unpaid_for(
        mut self,
        unpaid: u64,
        amount: u64,
        why: BTreeSet<RejectionCode>,
    ) -> Self {
        (self.unpaid, self.unpaid_amount, self.why) = (unpaid, amount, why);
        self
    }

    /// Whose shift.
    pub const fn employee(&self) -> PersonId {
        self.employee
    }

    /// Seconds worked during it.
    pub const fn worked(&self) -> u64 {
        self.worked
    }

    /// Seconds at the workplace during it that did not count as worked.
    pub const fn unpaid(&self) -> u64 {
        self.unpaid
    }

    /// What [`unpaid`](Self::unpaid) would have earned, in minor units; 0 for a job without a wage.
    pub const fn unpaid_amount(&self) -> u64 {
        self.unpaid_amount
    }

    /// Why that time did not count.
    pub const fn why(&self) -> &BTreeSet<RejectionCode> {
        &self.why
    }
}

/// `employer` owes `employee` `amount` minor units for a shift worked.
///
/// The fact `economy` subscribes to, decoding it through this published type with no system
/// dependency on this pack (`ARC-28`). Stating it moves no money: economy decides, and records either
/// the payment, caused by this fact, or `wage-unpaid`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WageDue {
    employee: PersonId,
    employer: OrganizationId,
    amount: u64,
}

impl Event for WageDue {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("wage-due");
    const OWNER: SystemId = EmploymentSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl WageDue {
    pub(crate) const fn new(employee: PersonId, employer: OrganizationId, amount: u64) -> Self {
        Self {
            employee,
            employer,
            amount,
        }
    }

    /// Who is owed.
    pub const fn employee(&self) -> PersonId {
        self.employee
    }

    /// Who owes.
    pub const fn employer(&self) -> OrganizationId {
        self.employer
    }

    /// How much, in integer minor units; never zero.
    pub const fn amount(&self) -> u64 {
        self.amount
    }
}

/// `employee` came late to a shift, or never came (`ARC-287`): a complaint, stated to the employee and
/// to the employer's manager, if there is one. Biographical — a few a month at most, a life event a
/// person remembers.
///
/// `late_by` is the seconds after the shift's start plus the grace at which the employee first was
/// at work; for `absent`, the shift's length. `count` is the latenesses of this job within the
/// window, this one included, and `level` how serious that makes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LateForShift {
    employee: PersonId,
    employer: OrganizationId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    manager: Option<PersonId>,
    shift: WorldTime,
    late_by: u64,
    count: u32,
    level: Level,
    absent: bool,
}

impl Event for LateForShift {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("late-for-shift");
    const OWNER: SystemId = EmploymentSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl LateForShift {
    #[allow(clippy::too_many_arguments)]
    pub(crate) const fn new(
        employee: PersonId,
        employer: OrganizationId,
        manager: Option<PersonId>,
        shift: WorldTime,
        late_by: u64,
        count: u32,
        level: Level,
        absent: bool,
    ) -> Self {
        Self {
            employee,
            employer,
            manager,
            shift,
            late_by,
            count,
            level,
            absent,
        }
    }

    /// Who was late.
    pub const fn employee(&self) -> PersonId {
        self.employee
    }

    /// Whose shift it was.
    pub const fn employer(&self) -> OrganizationId {
        self.employer
    }

    /// The employer's manager, told of it; [`None`] when there is none, or the manager was the one late.
    pub const fn manager(&self) -> Option<PersonId> {
        self.manager
    }

    /// The instant the shift began.
    pub const fn shift(&self) -> WorldTime {
        self.shift
    }

    /// Seconds late; the shift's length when absent.
    pub const fn late_by(&self) -> u64 {
        self.late_by
    }

    /// Latenesses within the window, this one included.
    pub const fn count(&self) -> u32 {
        self.count
    }

    /// How serious.
    pub const fn level(&self) -> Level {
        self.level
    }

    /// Whether the employee never came before the shift ended.
    pub const fn absent(&self) -> bool {
        self.absent
    }
}

/// `employee` owes `employer` `amount` minor units for the lateness at `shift` (`ARC-287`): stated by
/// the author's numbers when the employer has no manager, or by a manager's accepted `penalize`. Its
/// causation names the `late-for-shift` or the `penalize` it follows.
///
/// The fact `economy` answers, as it answers `wage-due` (`ARC-28`). Stating it moves no money.
///
/// Schema 2 (FR-1, `ARC-396`, principle 2): `rule` names the provision whose `while:` entry made lateness cost
/// money, when one did; absent for an author's unconditional entry, and absent from the encoding then, so a
/// schema-1-shaped payload decodes with no rule. `late_by` is the lateness's seconds, so the deduction can be
/// stated with its cause (0 when a schema-1-shaped payload is read).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WageDeductionDue {
    employee: PersonId,
    employer: OrganizationId,
    amount: u64,
    shift: WorldTime,
    #[serde(default)]
    late_by: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rule: Option<ProvisionId>,
}

impl Event for WageDeductionDue {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("wage-deduction-due");
    const OWNER: SystemId = EmploymentSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(2);
}

impl WageDeductionDue {
    pub(crate) const fn new(
        employee: PersonId,
        employer: OrganizationId,
        amount: u64,
        (shift, late_by): (WorldTime, u64),
        rule: Option<ProvisionId>,
    ) -> Self {
        Self {
            employee,
            employer,
            amount,
            shift,
            late_by,
            rule,
        }
    }

    /// Seconds late for the shift; 0 when read from a schema-1-shaped payload.
    pub const fn late_by(&self) -> u64 {
        self.late_by
    }

    /// The provision that made this lateness cost money, when one did.
    pub const fn rule(&self) -> Option<&ProvisionId> {
        self.rule.as_ref()
    }

    /// Who owes.
    pub const fn employee(&self) -> PersonId {
        self.employee
    }

    /// Who is owed.
    pub const fn employer(&self) -> OrganizationId {
        self.employer
    }

    /// How much, in integer minor units; never zero.
    pub const fn amount(&self) -> u64 {
        self.amount
    }

    /// The shift whose lateness it is for.
    pub const fn shift(&self) -> WorldTime {
        self.shift
    }
}
