//! Jobs, and work as being there.
//!
//! A **System Pack** (`docs/DECISIONS.md` `ARC-38`). A job names an employer, a workplace, a shift and
//! a wage. Work is **attendance**: a person who is at the workplace during the shift and takes part in what
//! goes on there is working (`ARC-413`), and no controller needs to know that work exists — people already walk to their agenda's place
//! (`ARC-32`), and a human player works by being there.
//!
//! ```text
//! section     job                  a person file's `job: { employer, workplace, from, until, wage,
//!                                  produces, manages }`
//! configure   employment           the Interaction List section: lateness patience and the optional
//!                                  wage deduction (ARC-63, ARC-287)
//! emits       hired                at genesis, from the section; biographical
//!             shift-started        at the shift's start: whether the employee is at work, or why they are there
//!                                  and are not
//!             shift-ended          at its end: the seconds worked, and those at the workplace that did not
//!                                  count, why, and the money they would have earned
//!             wage-due             at its end, when anything was worked — economy pays it (ARC-28)
//!             late-for-shift       at work for the first time past the grace, or never; to the
//!                                  employee and the manager; biographical (ARC-287)
//!             wage-deduction-due   deduction on: at once without a manager, or from an accepted
//!                                  `penalize` — economy answers it
//!             items-produced       inventory's fact, for the employer, through `produce` (ARC-26)
//!             provision-applied    a provision its section names with `while:` is in force (ARC-380)
//!             provision-lifted     … and no longer is; both SystemInternal, caused by governance's fact
//! provides    penalize             a manager's, offered complete per open lateness, up to its bound
//! owns        Employment           on the employee; the `employed-by` edge (Person → Organization);
//!                                  one `shift` Process per job
//! hears       person-entered-place presence's: arriving at or leaving the workplace mid-shift
//!             closing_kinds()      whatever closes or opens somebody's taking part, from presence's catalog
//!             governance's         governance-configured, provision-enacted, provision-repealed:
//!                                  published types only, no system dependency (ARC-380)
//! answers     ProvisionEffects     what a ballot would change about lateness, for governance to show (ARC-412)
//! discloses   Employment           to the employee only; a manager's carries `late_staff`
//! own places  the workplace        with the use `I work there` (`ARC-417`)
//! depends on  inventory, presence
//! ```
//!
//! **It never touches money.** It states that a wage, or a deduction, is due; `economy` alone decides
//! whether it is paid and moves it. This pack has no write token for a wallet (`INV-7`) and does not
//! name economy.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod clause;
mod codec;
mod effects;
mod lateness;
mod section;
mod terms;
mod wording;

pub use mineworld_employment_notice_requests::{NoticeRequested, NoticeWithdrawalRequested};

pub mod provisions;

pub mod action;
pub mod component;
pub mod error;
pub mod event;
pub mod interactions;
pub mod process;
pub mod system;

pub use action::{PENALIZE_REQUIREMENT, Penalize};
pub use component::{
    DisclosedEmployment, Employment, Idle, Job, LATE_KEPT, LateStaff, Level, OnShift, OpenLateness,
    Produces,
};
pub use effects::terms_wordings;
pub use error::EmploymentError;
pub use event::{Hired, LateForShift, ShiftEnded, ShiftStarted, WageDeductionDue, WageDue};
pub use interactions::{Attendance, EmploymentParameters, EmploymentPartial};
pub use lateness::PENALTY_OUT_OF_BOUNDS;
pub use process::{ShiftProcess, ShiftState};
pub use provisions::{ProvisionApplied, ProvisionLifted, ProvisionsProcess, WHILE_UNDECLARED};
pub use section::AuthoredJob;
pub use system::{
    BIOGRAPHICAL, EmploymentSystem, SECOND_MANAGER, employed_by, employed_by_declaration,
};
