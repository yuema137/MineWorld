//! What this pack leaves in a world's records (`docs/DECISIONS.md` `ARC-411`): which provisions are in force, and
//! how each ballot stands.
//!
//! ```text
//! governance.provisions   provision/<id>    "Fines for lateness"            It is in force since {0}, enacted by ballot 1.
//! governance.ballots      ballot/<number>   "Ballot 1: Fines for lateness"  It asked to enact it. It passed, 3 for and 0 against.
//! ```
//!
//! `governance-configured` is stated for the record because no Public fact says which provisions are in force when the
//! world begins. It also holds the author's schedule of ballots and changes, which nobody has been told: only each
//! provision's id, title and state are read here. Whatever is scheduled is on record from the fact that it happened.
//! No person is named: neither who proposed a ballot nor who voted.

use mineworld_archive_filing::{Filer, Filing, FilingKey, Statement, TitlePart, Topic};
use mineworld_contracts::{Event, EventEnvelope, EventTypeId, SystemId, WordingRef};
use mineworld_kernel::{SystemIdentity, WorldRead};

use crate::configuration::Provision;
use crate::event::{
    BallotClosed, BallotOpened, GovernanceConfigured, ProvisionChanged, ProvisionEnacted,
    ProvisionRepealed,
};
use crate::ids::{BallotId, ProvisionId};
use crate::system::GovernanceSystem;
use crate::wording::{by_ballot, change, decode, outcome, title};

/// The provisions, and whether each is in force.
pub const PROVISIONS: Topic = Topic::from_static("governance.provisions");
/// The ballots, and how each ended.
pub const BALLOTS: Topic = Topic::from_static("governance.ballots");

impl Filer for GovernanceSystem {
    fn system(&self) -> SystemId {
        Self::ID
    }

    fn topics(&self) -> Vec<Topic> {
        vec![PROVISIONS, BALLOTS]
    }

    fn kinds(&self) -> Vec<EventTypeId> {
        vec![
            GovernanceConfigured::EVENT_TYPE,
            ProvisionEnacted::EVENT_TYPE,
            ProvisionRepealed::EVENT_TYPE,
            BallotOpened::EVENT_TYPE,
            BallotClosed::EVENT_TYPE,
        ]
    }

    fn for_the_record(&self) -> Vec<EventTypeId> {
        vec![GovernanceConfigured::EVENT_TYPE]
    }

    fn file(&self, fact: &EventEnvelope, world: &WorldRead<'_>) -> Vec<Filing> {
        let (kind, record) = (fact.event_type(), fact.payload());
        let at = || vec![WordingRef::Instant(fact.at())];
        if *kind == GovernanceConfigured::EVENT_TYPE {
            let configured = decode::<GovernanceConfigured>(record);
            let provisions = configured.iter().flat_map(GovernanceConfigured::provisions);
            return provisions.filter_map(at_the_beginning).collect();
        }
        let filing = if *kind == ProvisionEnacted::EVENT_TYPE {
            decode::<ProvisionEnacted>(record)
                .and_then(|enacted| changed(world, &enacted.0, "in force", "enacted", at()))
        } else if *kind == ProvisionRepealed::EVENT_TYPE {
            decode::<ProvisionRepealed>(record)
                .and_then(|repealed| changed(world, &repealed.0, "not in force", "repealed", at()))
        } else if *kind == BallotOpened::EVENT_TYPE {
            decode::<BallotOpened>(record).and_then(|opened| {
                let text = format!(
                    "It asks to {} it. Open until {{0}}.",
                    change(opened.change())
                );
                let closes = vec![WordingRef::Instant(opened.closes_at())];
                ballot(world, opened.ballot(), opened.provision(), text, closes)
            })
        } else if *kind == BallotClosed::EVENT_TYPE {
            decode::<BallotClosed>(record).and_then(|closed| {
                let text = format!(
                    "It asked to {} it. It {}, {} for and {} against.",
                    change(closed.change()),
                    outcome(closed.outcome()),
                    closed.yes(),
                    closed.no()
                );
                ballot(world, closed.ballot(), closed.provision(), text, vec![])
            })
        } else {
            None
        };
        filing.into_iter().collect()
    }
}

fn statement(title: Vec<TitlePart>, text: String, values: Vec<WordingRef>) -> Statement {
    Statement {
        title,
        text,
        values,
        by: None,
    }
}

/// The provision's title, or its id where the world gives none.
fn called(world: &WorldRead<'_>, provision: &ProvisionId) -> TitlePart {
    TitlePart::Quoted(title(world, provision).unwrap_or_else(|| provision.to_string()))
}

fn provision_key(provision: &ProvisionId) -> Option<FilingKey> {
    FilingKey::new(format!("provision/{provision}")).ok()
}

fn at_the_beginning(provision: &Provision) -> Option<Filing> {
    let called = provision.title.clone();
    let title = TitlePart::Quoted(called.unwrap_or_else(|| provision.id.to_string()));
    let force = if provision.in_force {
        "in force"
    } else {
        "not in force"
    };
    let statement = statement(vec![title], format!("It is {force}."), vec![]);
    Some(Filing::current(
        PROVISIONS,
        provision_key(&provision.id)?,
        statement,
    ))
}

fn changed(
    world: &WorldRead<'_>,
    changed: &ProvisionChanged,
    force: &str,
    how: &str,
    at: Vec<WordingRef>,
) -> Option<Filing> {
    let provision = changed.provision();
    let text = format!(
        "It is {force} since {{0}}{}.",
        by_ballot(how, changed.ballot())
    );
    let statement = statement(vec![called(world, provision)], text, at);
    Some(Filing::current(
        PROVISIONS,
        provision_key(provision)?,
        statement,
    ))
}

fn ballot(
    world: &WorldRead<'_>,
    ballot: BallotId,
    provision: &ProvisionId,
    text: String,
    values: Vec<WordingRef>,
) -> Option<Filing> {
    let number = TitlePart::Words(format!("Ballot {}: ", ballot.get()));
    let key = FilingKey::new(format!("ballot/{}", ballot.get())).ok()?;
    let statement = statement(vec![number, called(world, provision)], text, values);
    Some(Filing::current(BALLOTS, key, statement))
}
