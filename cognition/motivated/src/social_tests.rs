//! Each input of a social choice moves its score (`pr-dl-b-motivated.md` §5.4; F-DLb-5, F-DLb-6; operator
//! rulings of 2026-12-06, "熟悉度和感情要分开"). `greet`, `approach` and `invite` read `sociable`, `lonely`,
//! `familiarity` and `regard`; `join` reads `sociable`, `familiarity` and `regard`. Each test varies one
//! input between two people (or two moments) with every other input equal, so dropping that input from the
//! choice's list makes the two scores equal and the test red.

use mineworld_contracts::{
    Action, ActionTypeId, Affordance, ComponentRecord, EntityId, EntityType, EventId,
    LocalPosition, Location, Millimetres, Observation, PerceivedEntity, PersonId, PlaceId,
    SpatialRequirement, WorldTime,
};
use mineworld_conversation::{EndConversation, Talk, talk_requirement};
use mineworld_group_activity::{Invite, JoinGroupActivity};
use mineworld_movement::{WalkTo, move_offer_requirement};
use mineworld_relationships::{Acquaintances, RelationshipValues};
use mineworld_sleep::InviteToStay;
use serde_json::{Value, json};

use crate::options::Choice;
use crate::score::Scored;
use crate::settings::Settings;

const ME: u64 = 2;
const CAFE: u64 = 1;
const ONE: u64 = 5;
const OTHER: u64 = 6;

/// 18:00, when ATUS sociability is at its top (1 000).
const EVENING: i64 = 18 * 3_600;

fn id(raw: u64) -> EntityId {
    EntityId::from_raw(raw)
}

fn person(raw: u64) -> PersonId {
    PersonId::new(id(raw), EntityType::Person).expect("a person")
}

fn at(x: i32) -> Location {
    let place = PlaceId::new(id(CAFE), EntityType::Place).expect("a place");
    Location::in_place(place).with_local(LocalPosition::on_ground(
        Millimetres::new(x),
        Millimetres::new(2_400),
    ))
}

/// What I hold about `counterpart`: familiarity and regard as given, last contact at `contact` seconds.
fn known(counterpart: u64, familiarity: i32, regard: i32, contact: i64) -> Value {
    let met = RelationshipValues::met(WorldTime::from_seconds(contact), EventId::from_raw(1));
    let mut values = serde_json::to_value(met).expect("values encode");
    values["familiarity"] = familiarity.into();
    values["regard"] = regard.into();
    json!({ "counterpart": person(counterpart), "values": values })
}

/// Me by the door and everybody in `others` across the cafe, all at one spot, at `now`, holding `known`
/// about them; each may be greeted, approached, invited and joined.
fn scored(now: i64, others: &[u64], known: Vec<Value>) -> Vec<Scored> {
    let acquaintances = ComponentRecord::new::<Acquaintances>(id(ME), json!({ "known": known }));
    let mut perceived = vec![
        PerceivedEntity::new(id(ME), EntityType::Person)
            .at(at(1_200))
            .with_components(vec![acquaintances]),
    ];
    let mut offers = vec![Affordance::available(
        WalkTo::ACTION_TYPE,
        None,
        move_offer_requirement(),
    )];
    for other in others {
        perceived.push(PerceivedEntity::new(id(*other), EntityType::Person).at(at(6_200)));
        offers.push(Affordance::available(
            Talk::ACTION_TYPE,
            Some(id(*other)),
            talk_requirement(),
        ));
        for action in [Invite::ACTION_TYPE, JoinGroupActivity::ACTION_TYPE] {
            offers.push(Affordance::available(
                action,
                Some(id(*other)),
                SpatialRequirement::NONE,
            ));
        }
    }
    let observation = Observation::new(id(ME), WorldTime::from_seconds(now))
        .at_location(at(1_200))
        .perceiving(perceived)
        .offering(offers);
    crate::explain(&Settings::defaults(), &observation).expect("I am in it")
}

fn score(scored: &[Scored], choice: &Choice) -> u32 {
    scored
        .iter()
        .find(|entry| entry.choice == *choice)
        .map(|entry| entry.score)
        .unwrap_or_else(|| panic!("{choice:?} is offered: {scored:?}"))
}

/// The four person-directed social choices towards `raw`.
fn social(raw: u64) -> [Choice; 4] {
    let who = person(raw);
    [
        Choice::Greet(who),
        Choice::Approach(who),
        Choice::Invite(who),
        Choice::Join(who),
    ]
}

/// `regard`: two people I know equally well (familiarity 500), one liked (regard 500), one disliked
/// (regard −500). Greeting, approaching, inviting and joining the liked one each score higher.
#[test]
fn every_social_choice_prefers_the_liked_of_two_equally_familiar_people() {
    let entries = scored(
        EVENING,
        &[ONE, OTHER],
        vec![known(ONE, 500, 500, 0), known(OTHER, 500, -500, 0)],
    );
    for (liked, disliked) in social(ONE).iter().zip(social(OTHER).iter()) {
        assert!(
            score(&entries, liked) > score(&entries, disliked),
            "{liked:?} {} vs {disliked:?} {}",
            score(&entries, liked),
            score(&entries, disliked)
        );
    }
}

/// `familiarity`: two people I feel the same about (regard 0, neutral), one well known (familiarity 1 000),
/// one barely (familiarity 10, a single line). Each social choice towards the well-known one scores higher.
#[test]
fn every_social_choice_prefers_the_better_known_of_two_equally_regarded_people() {
    let entries = scored(
        EVENING,
        &[ONE, OTHER],
        vec![known(ONE, 1_000, 0, 0), known(OTHER, 10, 0, 0)],
    );
    for (close, barely) in social(ONE).iter().zip(social(OTHER).iter()) {
        assert!(
            score(&entries, close) > score(&entries, barely),
            "{close:?} {} vs {barely:?} {}",
            score(&entries, close),
            score(&entries, barely)
        );
    }
}

/// `lonely`: the same friend (familiarity 500, regard 500) at 18:00, last spoken to ten minutes ago or ten
/// hours ago. Greeting, approaching and inviting score higher after ten hours alone; joining does not read
/// loneliness and scores the same.
#[test]
fn greeting_approaching_and_inviting_rise_with_time_since_contact() {
    let recent = scored(EVENING, &[ONE], vec![known(ONE, 500, 500, EVENING - 600)]);
    let lonely = scored(
        EVENING,
        &[ONE],
        vec![known(ONE, 500, 500, EVENING - 36_000)],
    );
    let [greet, approach, invite, join] = social(ONE);
    for choice in [greet, approach, invite] {
        assert!(
            score(&lonely, &choice) > score(&recent, &choice),
            "{choice:?} {} after ten hours vs {} after ten minutes",
            score(&lonely, &choice),
            score(&recent, &choice)
        );
    }
    assert_eq!(score(&lonely, &join), score(&recent, &join));
}

/// Of two complete offers about one person, `action` first and another kind beside it: the ones this model
/// scores as an `Offered` choice.
fn offered_beside_another(action: ActionTypeId) -> Vec<usize> {
    let me = PerceivedEntity::new(id(ME), EntityType::Person).at(at(1_200));
    let one = PerceivedEntity::new(id(ONE), EntityType::Person).at(at(2_000));
    let complete = |action| {
        Affordance::available(action, Some(id(ONE)), talk_requirement())
            .with_payload(json!({ "utterance": null }))
    };
    let observation = Observation::new(id(ME), WorldTime::from_seconds(EVENING))
        .at_location(at(1_200))
        .perceiving(vec![me, one])
        .offering(vec![
            Affordance::available(Talk::ACTION_TYPE, Some(id(ONE)), talk_requirement()),
            complete(action),
            complete(ActionTypeId::from_static("wave")),
        ]);
    let entries = crate::explain(&Settings::defaults(), &observation).expect("I am in it");
    entries
        .iter()
        .filter_map(|entry| match entry.choice {
            Choice::Offered(index) => Some(index),
            _ => None,
        })
        .collect()
}

/// CC-a (`pr-conversation-closings.md` D-CC-7, M6): `conversation` offers the farewell complete in every
/// running conversation, and this model has no farewell policy, so the offer never becomes a scored
/// `Offered` choice — nobody takes leave by chance. A complete offer of another kind, beside it, does.
#[test]
fn a_complete_farewell_is_never_a_choice() {
    assert_eq!(offered_beside_another(EndConversation::ACTION_TYPE), [2]);
}

/// LT-s (`pr-lt-s-sleep-home.md` I-s-5, M-s6b): the same for asking a guest to stay, which `sleep` offers
/// complete for every guest. A run cannot show it: a stray offer scores by the shopping hours, so next to
/// nothing in the evening, when there are guests.
#[test]
fn a_complete_offer_to_stay_is_never_a_choice() {
    assert_eq!(offered_beside_another(InviteToStay::ACTION_TYPE), [2]);
}
