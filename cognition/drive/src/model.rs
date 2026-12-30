//! One consult: the view, the choice, the request.

use mineworld_contracts::{
    ActionRequest, EntityId, EntityType, EventEnvelope, Observation, PersonId, WorldTime,
};
use mineworld_decision::{Consult, DecisionModel, Lattice, Occasions, Outlook, PerHour, Seed};
use mineworld_group_activity::Invite;
use mineworld_movement::{Destination, Move};
use mineworld_rule_controller::act::{head_for, request, walk_to};
use mineworld_rule_controller::read::addresses;
use serde_json::Value;

use crate::choice::{Act, choose, outlook};
use crate::parameters::DriveParameters;
use crate::view::{View, item_named};

/// The `drive` decision model.
#[derive(Debug, Clone, Copy, Default)]
pub struct Drive;

impl DecisionModel for Drive {
    const ID: &'static str = "drive";
    const PACKAGE: mineworld_decision::Package = crate::PACKAGE;
    type Parameters = DriveParameters;

    /// Reads the seed and the Observation, and nothing about when it is asked (I-MT2-3).
    fn decide(&self, parameters: &DriveParameters, consult: &Consult<'_>) -> Option<ActionRequest> {
        decide(parameters, consult.seed, consult.observation)
    }

    /// It takes no initiative by chance.
    fn busiest_draw(&self, _: &DriveParameters) -> PerHour {
        PerHour::ZERO
    }

    fn addressed(
        &self,
        _: &DriveParameters,
        observer: EntityId,
        fact: &EventEnvelope,
    ) -> Option<WorldTime> {
        addresses(observer, fact)
    }

    fn occasions(&self, _: &DriveParameters) -> Occasions {
        Occasions::Perceived
    }

    fn lattice(&self, parameters: &DriveParameters) -> Lattice {
        parameters.consult.lattice
    }

    fn outlook(&self, parameters: &DriveParameters, consult: &Consult<'_>) -> Vec<Outlook> {
        let seen = consult.observation;
        outlook(
            &parameters.choice,
            consult.seed,
            seen.observer(),
            &View::of(seen, parameters.choice.takes_company_from),
        )
        .into_iter()
        .map(|(motive, nowhere)| Outlook {
            want: motive.slug().to_owned(),
            nowhere,
        })
        .collect()
    }
}

/// What the observer of `observation` does under `parameters` in a run seeded `seed`.
pub fn decide(
    parameters: &DriveParameters,
    seed: Seed,
    observation: &Observation<Value>,
) -> Option<ActionRequest> {
    let me = observation.observer();
    let choice = &parameters.choice;
    let view = View::of(observation, choice.takes_company_from);
    match choose(choice, seed, me, &view)? {
        Act::Offered { act, target, item } => {
            let taken = observation.affordances().iter().find(|offer| {
                offer.is_available()
                    && offer.action_type().as_str() == act
                    && offer.target() == target
                    && item_named(offer) == item
            })?;
            taken.request(me, |payload| {
                serde_json::to_vec(payload).expect("a JSON value encodes")
            })
        }
        Act::Invite { to, kind } => Some(request(me, &Invite::new(kind)).with_target(to)),
        Act::Approach(person) => {
            let person = PersonId::new(person, EntityType::Person).ok()?;
            walk_to(observation, Destination::Person(person))?.request()
        }
        Act::WalkTo(place) => head_for(observation, place)?.request(),
        Act::Stop => Some(request(me, &Move::new(*observation.self_location()?))),
    }
}
