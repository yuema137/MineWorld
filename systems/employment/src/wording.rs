//! How this pack words its facts, its offer and its refusals for one observer (`docs/DECISIONS.md` `ARC-396`; PR
//! FR-1 C4). The employee's own perspective, then anybody else's (a manager, a colleague):
//!
//! ```text
//! hired               I was hired to work at {0}.                              {0} was hired to work at {1}.
//! shift-started       My shift at {0} began; I was there. / I was not there.    {0}'s shift at {1} began.
//!                     … began; I was there but did not work: [why].
//! shift-ended         My shift at {0} ended; I was there for {1} of it.         {0}'s shift at {1} ended.
//!                     … ended; I worked {1} of it. I was there for another {2}, which is not paid, {3} less: [why].
//!                     … ended; I did not work any of it. I was there for {1}, which is not paid, {2} less: [why].
//! wage-due            My employer owes me {0} for my shift.                     {0} is owed {1} for a shift.
//! late-for-shift      I was {0} late for my shift at {1}.                       {0} was {1} late for their shift at {2}.
//!                     I did not work my shift at {1} on {0}.                    {0} did not work their shift at {1} on {2}.
//! wage-deduction-due  My employer deducted {0} from my pay for being {1} late for my shift on {2}.   [rule]
//!                     {0}'s pay was docked {1} for being {2} late for a shift on {3}.               [rule]
//! penalize (offer)    fine {0} for being late for their shift on {1}
//! penalize refusals   worded by why: not their manager, nothing to fine, more than the lateness allows
//! ```
//!
//! "My employer" is this pack's perspective — it knows whom the observer works for — not a name, so it is written
//! into the text; everybody and every place else is a reference the reader names from what the observer learned
//! (I-FR-5). [why] is in the words of the pack that kept the person from taking part (`mineworld_presence::closing_words`,
//! `ARC-413`): this pack does not know what it was. A shift nobody worked is worded without saying why, because a manager
//! is told of it too and may not have seen. A level above a notice adds that it is a warning or a final warning; a deduction names the provision that
//! made lateness cost money (`WageDeductionDue::rule`). Facts only (I-FR-8).

use mineworld_contracts::{
    Affordance, EntityId, EntityRole, EventEnvelope, EventRecord, Rejection, RejectionCode,
    Wording, WordingRef, WordingRule,
};
use mineworld_kernel::WorldRead;
use mineworld_presence::closing_words;
use mineworld_sdk::wording::{RefusedRequest, words};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::action::Penalize;
use crate::component::{Employment, Level};
use crate::event::{Hired, LateForShift, ShiftEnded, ShiftStarted, WageDeductionDue, WageDue};
use crate::lateness::{self, PENALTY_OUT_OF_BOUNDS};

/// The unit a money amount is stated in: the id `economy` gives the world's money in its `units` record
/// (`ARC-396`). Employment's wages and deductions are that money's minor units (`ARC-28`).
pub const MONEY: &str = "money";

/// Reads `record` as `E`, also one an earlier version of this pack wrote: every later schema of these facts only added
/// fields that have a default. A reader of an old save words them; the running system decodes the present schema alone.
fn decode<E: mineworld_contracts::Event + DeserializeOwned>(record: &EventRecord) -> Option<E> {
    (*record.event_type() == E::EVENT_TYPE && record.schema_version() <= E::SCHEMA_VERSION)
        .then(|| serde_json::from_slice(record.payload()).ok())?
}

/// Why somebody at the workplace did not work, as the end of a sentence: ": I was asleep.". A reason no installed pack
/// can word is "for another reason".
fn because<'a>(why: impl IntoIterator<Item = &'a RejectionCode>) -> String {
    let (mut known, mut other) = (Vec::new(), false);
    for reason in why {
        match closing_words(reason) {
            Some(words) => known.push(words),
            None => other = true,
        }
    }
    match (known.is_empty(), other) {
        (true, _) => ", for another reason.".to_owned(),
        (false, true) => format!(": {}, and for another reason.", known.join(" and ")),
        (false, false) => format!(": {}.", known.join(" and ")),
    }
}

fn person(id: EntityId) -> WordingRef {
    WordingRef::Entity {
        id,
        role: EntityRole::Person,
    }
}

fn place(world: &WorldRead<'_>, employee: EntityId) -> Option<WordingRef> {
    let workplace = world.component::<Employment>(employee)?.job().workplace();
    Some(WordingRef::Entity {
        id: workplace.entity_id(),
        role: EntityRole::Place,
    })
}

fn money(amount: u64) -> WordingRef {
    WordingRef::Amount {
        value: i64::try_from(amount).unwrap_or(i64::MAX),
        unit: MONEY.to_owned(),
    }
}

/// The rule a deduction names: the provision's id and governance's title for it.
fn rule(world: &WorldRead<'_>, provision: &mineworld_governance::ProvisionId) -> WordingRule {
    WordingRule {
        provision: provision.as_str().to_owned(),
        title: mineworld_governance::title(world, provision)
            .unwrap_or_else(|| provision.as_str().to_owned()),
    }
}

const fn level(level: Level) -> &'static str {
    match level {
        Level::Notice => "",
        Level::Warning => " It is a warning.",
        Level::Final => " It is a final warning.",
    }
}

/// This pack's wording of `fact` for `observer`, or `None` for a kind it does not word.
pub(crate) fn fact(
    fact: &EventEnvelope,
    observer: EntityId,
    world: &WorldRead<'_>,
) -> Option<Wording> {
    let record = fact.payload();
    match fact.event_type().as_str() {
        "hired" => {
            let hired: Hired = decode(record)?;
            let employee = hired.employee().entity_id();
            let at = WordingRef::Entity {
                id: hired.job().workplace().entity_id(),
                role: EntityRole::Place,
            };
            if employee == observer {
                words("I was hired to work at {0}.", vec![at])
            } else {
                words("{0} was hired to work at {1}.", vec![person(employee), at])
            }
        }
        "shift-started" => {
            let started: ShiftStarted = decode(record)?;
            let employee = started.employee().entity_id();
            let mut said = Sentence::default();
            if employee == observer {
                said.say("My shift");
                said.at(place(world, employee));
                if started.present() {
                    said.say(" began; I was there.");
                } else if started.why().is_empty() {
                    said.say(" began; I was not there.");
                } else {
                    said.say(" began; I was there but did not work");
                    said.say(&because(started.why()));
                }
            } else {
                said.of(person(employee));
                said.say("'s shift");
                said.at(place(world, employee));
                said.say(" began.");
            }
            said.done()
        }
        "shift-ended" => {
            let ended: ShiftEnded = decode(record)?;
            let employee = ended.employee().entity_id();
            let mut said = Sentence::default();
            if employee == observer {
                said.say("My shift");
                said.at(place(world, employee));
                match (ended.worked(), ended.unpaid()) {
                    (0, 0) => said.say(" ended; I was not there."),
                    (worked, 0) => {
                        said.say(" ended; I was there for ");
                        said.of(WordingRef::Duration(worked));
                        said.say(" of it.");
                    }
                    (0, unpaid) => {
                        said.say(" ended; I did not work any of it. I was there for ");
                        said.unpaid(unpaid, &ended);
                    }
                    (worked, unpaid) => {
                        said.say(" ended; I worked ");
                        said.of(WordingRef::Duration(worked));
                        said.say(" of it. I was there for another ");
                        said.unpaid(unpaid, &ended);
                    }
                }
            } else {
                said.of(person(employee));
                said.say("'s shift");
                said.at(place(world, employee));
                said.say(" ended.");
            }
            said.done()
        }
        "wage-due" => {
            let due: WageDue = decode(record)?;
            let employee = due.employee().entity_id();
            if employee == observer {
                words(
                    "My employer owes me {0} for my shift.",
                    vec![money(due.amount())],
                )
            } else {
                words(
                    "{0} is owed {1} for a shift.",
                    vec![person(employee), money(due.amount())],
                )
            }
        }
        "late-for-shift" => late(&decode::<LateForShift>(record)?, observer, world),
        "wage-deduction-due" => {
            let due: WageDeductionDue = decode(record)?;
            let employee = due.employee().entity_id();
            let by = WordingRef::Duration(due.late_by());
            let shift = WordingRef::Instant(due.shift());
            let wording = if employee == observer {
                words(
                    "My employer deducted {0} from my pay for being {1} late for my shift on {2}.",
                    vec![money(due.amount()), by, shift],
                )
            } else {
                words(
                    "{0}'s pay was docked {1} for being {2} late for a shift on {3}.",
                    vec![person(employee), money(due.amount()), by, shift],
                )
            }?;
            match due.rule() {
                Some(provision) => wording.with_rule(rule(world, provision)).ok(),
                None => Some(wording),
            }
        }
        _ => None,
    }
}

/// `late-for-shift`, from the employee's side or another's.
fn late(late: &LateForShift, observer: EntityId, world: &WorldRead<'_>) -> Option<Wording> {
    let employee = late.employee().entity_id();
    let at = place(world, employee);
    let mut said = Sentence::default();
    let mine = employee == observer;
    if mine {
        said.say("I");
    } else {
        said.of(person(employee));
    }
    if late.absent() {
        said.say(if mine {
            " did not work my shift"
        } else {
            " did not work their shift"
        });
        said.at(at);
        said.say(" on ");
        said.of(WordingRef::Instant(late.shift()));
    } else {
        said.say(" was ");
        said.of(WordingRef::Duration(late.late_by()));
        said.say(if mine {
            " late for my shift"
        } else {
            " late for their shift"
        });
        said.at(at);
    }
    said.say(".");
    said.say(level(late.level()));
    said.done()
}

/// A sentence built in order: text, and `{n}` for each reference as it is added.
#[derive(Default)]
struct Sentence {
    text: String,
    refs: Vec<WordingRef>,
}

impl Sentence {
    fn say(&mut self, text: &str) {
        self.text.push_str(text);
    }

    fn of(&mut self, reference: WordingRef) {
        self.text.push_str(&format!("{{{}}}", self.refs.len()));
        self.refs.push(reference);
    }

    /// ` at {n}` for a known workplace; nothing when the employee's workplace cannot be read.
    fn at(&mut self, place: Option<WordingRef>) {
        if let Some(place) = place {
            self.say(" at ");
            self.of(place);
        }
    }

    /// `{n}, which is not paid, {m} less: why.`; without a wage no money is worded.
    fn unpaid(&mut self, seconds: u64, ended: &ShiftEnded) {
        self.of(WordingRef::Duration(seconds));
        self.say(", which is not paid");
        if ended.unpaid_amount() > 0 {
            self.say(", ");
            self.of(money(ended.unpaid_amount()));
            self.say(" less");
        }
        self.say(&because(ended.why()));
    }

    fn done(self) -> Option<Wording> {
        words(self.text, self.refs)
    }
}

/// The `penalize` offer: whom, and for which shift's lateness.
pub(crate) fn offer(
    offer: &Affordance<Value>,
    observer: EntityId,
    world: &WorldRead<'_>,
) -> Option<Wording> {
    if offer.action_type().as_str() != "penalize" {
        return None;
    }
    let penalize: Penalize = serde_json::from_value(offer.payload()?.clone()).ok()?;
    let employee = penalize.employee();
    let late = lateness::late_staff(world, observer)
        .into_iter()
        .find(|late| late.employee() == employee)?;
    words(
        "fine {0} for being late for their shift on {1}",
        vec![
            person(employee.entity_id()),
            WordingRef::Instant(late.lateness().shift()),
        ],
    )
}

/// A refused `penalize`, worded by why (`lateness::admit`'s order).
pub(crate) fn refusal(
    rejection: &Rejection,
    request: RefusedRequest<'_>,
    observer: EntityId,
    world: &WorldRead<'_>,
) -> Option<Wording> {
    if request.action_type.as_str() != "penalize" {
        return None;
    }
    let penalize: Penalize = serde_json::from_value(request.payload?.clone()).ok()?;
    let employee = penalize.employee().entity_id();
    match rejection {
        Rejection::PermissionDenied => words(
            "I cannot fine {0}: I do not manage the staff they work with.",
            vec![person(employee)],
        ),
        Rejection::NoSupportedInteraction => words(
            "{0} has no lateness I may still fine.",
            vec![person(employee)],
        ),
        Rejection::System { code, .. } if *code == PENALTY_OUT_OF_BOUNDS => {
            let employment = world.component::<Employment>(employee)?;
            let open = employment.open()?;
            let wording = words(
                "I may fine {0} at most {1} for that lateness.",
                vec![person(employee), money(open.bound())],
            )?;
            let provision = lateness::rule_for(world, employee, employment.job(), open.late_by())
                .ok()
                .flatten();
            let _ = observer;
            match provision {
                Some(provision) => wording.with_rule(rule(world, &provision)).ok(),
                None => Some(wording),
            }
        }
        _ => None,
    }
}

/// One sample per worded kind, for the installed set's wording gate (I-FR-6): Ada (the employee, the actor) and
/// Ben (another perceiver — a manager), an employer and a workplace, in a world with no state, so the workplace is
/// left out of the sentences that read it.
pub(crate) fn samples() -> Vec<mineworld_sdk::wording::WordingSample> {
    use mineworld_governance::ProvisionId;
    use mineworld_schedule::TimeOfDay;

    use crate::component::Job;

    let shift = mineworld_contracts::WorldTime::from_seconds(11 * 3_600);
    let late = 1_921;
    let job = |employer, hall| {
        Job::new(
            employer,
            hall,
            TimeOfDay::new(11, 0).expect("a time"),
            TimeOfDay::new(17, 0).expect("a time"),
            1_200,
            Vec::new(),
        )
    };
    vec![
        sample(|ada, employer, hall| Hired::new(ada, job(employer, hall))),
        sample(|ada, _, _| ShiftStarted::new(ada, false, Vec::new())),
        sample(|ada, _, _| ShiftEnded::new(ada, 3_600)),
        sample(|ada, employer, _| WageDue::new(ada, employer, 1_200)),
        sample(|ada, employer, _| {
            LateForShift::new(ada, employer, None, shift, late, 1, Level::Notice, false)
        }),
        sample(|ada, employer, _| {
            let rule = ProvisionId::new("lateness-fines").ok();
            WageDeductionDue::new(ada, employer, 165, (shift, late), rule)
        }),
    ]
}

/// A world with Ada, Ben, an employer and a workplace; the fact `make(ada, employer, workplace)`, to its
/// participants, Ada and Ben.
fn sample<E: mineworld_contracts::Event + serde::Serialize>(
    make: impl FnOnce(
        mineworld_contracts::PersonId,
        mineworld_contracts::OrganizationId,
        mineworld_contracts::PlaceId,
    ) -> E,
) -> mineworld_sdk::wording::WordingSample {
    use mineworld_contracts::{
        EntityKey, EntityType, OrganizationId, PersonId, PlaceId, Visibility, WorldTime,
    };

    let mut world = mineworld_kernel::World::new();
    let mut entity = |key: &str, kind: EntityType| {
        world
            .create_entity(EntityKey::new(key).expect("a key"), kind)
            .expect("an entity")
    };
    let (ada, ben) = (
        entity("ada", EntityType::Person),
        entity("ben", EntityType::Person),
    );
    let employer = entity("station-news", EntityType::Organization);
    let hall = entity("station-hall", EntityType::Place);
    let event = make(
        PersonId::new(ada, EntityType::Person).expect("a person"),
        OrganizationId::new(employer, EntityType::Organization).expect("an organization"),
        PlaceId::new(hall, EntityType::Place).expect("a place"),
    );
    let fact = mineworld_sdk::wording::sample_fact::<E>(
        crate::codec::encode(&event),
        WorldTime::from_seconds(11 * 3_600 + 1_921),
        Visibility::Participants,
        vec![ada, ben],
        vec![ada, ben],
    );
    mineworld_sdk::wording::WordingSample {
        world,
        fact,
        actor: ada,
        other: ben,
        perspectives_differ: true,
    }
}
