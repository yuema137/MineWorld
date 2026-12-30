//! What ballots teach (`docs/DECISIONS.md` `ARC-405`): how I voted, how a ballot closed, what is in force.
//!
//! ```text
//! governance.my-vote             (ballot, on its provision) = yes | no      from voted, to the voter alone;
//!                                lasting
//! governance.ballot-result       (ballot, on its provision) = outcome, change, yes, no      from ballot-closed
//! governance.provision-in-force  (provision) = true | false     from provision-enacted, provision-repealed;
//!                                lasting
//! ```
//!
//! The last two come from `Public` facts and say so, because what a town decided reaches everybody in it. A
//! ballot that opens teaches nothing here: it is on the ballot record while it can still be acted on.

use mineworld_contracts::{EntityId, Event, EventEnvelope, EventTypeId, SystemId, Wording};
use mineworld_kernel::{SystemIdentity, WorldRead};
use mineworld_presence::lesson::{
    Lesson, LessonProvider, LessonSource, LessonValue, Referent, SlotDeclaration, SlotId,
};
use mineworld_sdk::wording::words;

use crate::event::{BallotClosed, ProvisionEnacted, ProvisionRepealed, Voted};
use crate::ids::{BallotId, Change, Choice, Outcome, ProvisionId};
use crate::rules;
use crate::system::GovernanceSystem;
use crate::wording::{capitalised, change, choice, decode, named, outcome};

/// How I voted.
pub const MY_VOTE: SlotId = SlotId::from_static("governance.my-vote");
/// How a ballot closed.
pub const BALLOT_RESULT: SlotId = SlotId::from_static("governance.ballot-result");
/// Whether a provision is in force.
pub const PROVISION_IN_FORCE: SlotId = SlotId::from_static("governance.provision-in-force");

/// A closed ballot: how, what it asked, yes votes, no votes. A tuple, to stay far under the size bound.
type Tally = (Outcome, Change, u32, u32);

fn ballot(id: BallotId) -> Referent {
    Referent::named("ballot", id.get().to_string())
}

fn provision(id: &ProvisionId) -> Referent {
    Referent::named("provision", id.as_str())
}

/// The provision a referent of this pack names.
fn read_provision(referent: Option<&Referent>) -> Option<ProvisionId> {
    match referent {
        Some(Referent::Named { kind, id }) if kind == "provision" => {
            ProvisionId::new(id.clone()).ok()
        }
        _ => None,
    }
}

impl LessonProvider for GovernanceSystem {
    fn lessons_of(&self) -> SystemId {
        Self::ID
    }

    fn slots(&self) -> Vec<SlotDeclaration> {
        vec![
            SlotDeclaration::ordinary(MY_VOTE).lasting(),
            SlotDeclaration::ordinary(BALLOT_RESULT).from_public_facts(),
            SlotDeclaration::ordinary(PROVISION_IN_FORCE)
                .from_public_facts()
                .lasting(),
        ]
    }

    fn taught_by(&self) -> Vec<EventTypeId> {
        vec![
            Voted::EVENT_TYPE,
            BallotClosed::EVENT_TYPE,
            ProvisionEnacted::EVENT_TYPE,
            ProvisionRepealed::EVENT_TYPE,
        ]
    }

    fn teaches(
        &self,
        world: &WorldRead<'_>,
        fact: &EventEnvelope,
        learner: EntityId,
    ) -> Vec<Lesson> {
        let kind = fact.event_type();
        let record = fact.payload();
        let lesson = if *kind == Voted::EVENT_TYPE {
            decode::<Voted>(record)
                .filter(|voted| voted.voter().entity_id() == learner)
                .map(|voted| Lesson {
                    subject: ballot(voted.ballot()),
                    slot: MY_VOTE,
                    // The ballot is open while a vote on it is reduced, so it says what it is on.
                    key: rules::ballot(world, voted.ballot())
                        .map(|(_, open)| provision(open.provision())),
                    value: LessonValue::of(&voted.choice()),
                    source: LessonSource::Mine,
                })
        } else if *kind == BallotClosed::EVENT_TYPE {
            decode::<BallotClosed>(record).map(|closed| {
                let result: Tally = (closed.outcome(), closed.change(), closed.yes(), closed.no());
                Lesson {
                    subject: ballot(closed.ballot()),
                    slot: BALLOT_RESULT,
                    key: Some(provision(closed.provision())),
                    value: LessonValue::of(&result),
                    source: LessonSource::Witnessed,
                }
            })
        } else if *kind == ProvisionEnacted::EVENT_TYPE {
            decode::<ProvisionEnacted>(record).map(|enacted| force(enacted.0.provision(), true))
        } else if *kind == ProvisionRepealed::EVENT_TYPE {
            decode::<ProvisionRepealed>(record).map(|repealed| force(repealed.0.provision(), false))
        } else {
            None
        };
        lesson.into_iter().collect()
    }

    /// ```text
    /// my-vote             I voted yes on ballot 1, on the provision "Fines for lateness".
    /// ballot-result       Ballot 1 to enact the provision "…" passed, 3 for, 0 against.
    /// provision-in-force  The provision "…" came into force.  /  … was repealed.
    /// ```
    fn words_lesson(
        &self,
        world: &WorldRead<'_>,
        _holder: EntityId,
        lesson: &Lesson,
    ) -> Option<Wording> {
        let number = match &lesson.subject {
            Referent::Named { kind, id } if kind == "ballot" => id.as_str(),
            _ => "",
        };
        let text = match lesson.slot.as_str() {
            "governance.my-vote" => {
                let voted = choice(lesson.value.read::<Choice>()?);
                match read_provision(lesson.key.as_ref()) {
                    Some(on) => format!(
                        "I voted {voted} on ballot {number}, on {}.",
                        named(world, &on)
                    ),
                    None => format!("I voted {voted} on ballot {number}."),
                }
            }
            "governance.ballot-result" => {
                let (how, asked, yes, no): Tally = lesson.value.read()?;
                let on = read_provision(lesson.key.as_ref())?;
                format!(
                    "Ballot {number} to {} {} {}, {yes} for, {no} against.",
                    change(asked),
                    named(world, &on),
                    outcome(how)
                )
            }
            "governance.provision-in-force" => {
                let on = read_provision(Some(&lesson.subject))?;
                let happened = if lesson.value.read::<bool>()? {
                    "came into force"
                } else {
                    "was repealed"
                };
                format!("{} {happened}.", capitalised(&named(world, &on)))
            }
            _ => return None,
        };
        words(text, vec![])
    }
}

fn force(id: &ProvisionId, in_force: bool) -> Lesson {
    Lesson {
        subject: provision(id),
        slot: PROVISION_IN_FORCE,
        key: None,
        value: LessonValue::of(&in_force),
        source: LessonSource::Witnessed,
    }
}
