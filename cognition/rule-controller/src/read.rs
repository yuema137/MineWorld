//! Observation readers shared by the decision models: what an observation discloses, decoded once
//! (`pr-dl-b-motivated.md` SD-DLb-1, F-DLb-1).
//!
//! Every function here reads a disclosed shape and takes no draw, so a model that reads a record decodes it
//! through exactly one implementation and two models cannot disagree about what a record means. They moved
//! here from the modules that first needed them, with their bodies unchanged; the draw-taking code that
//! decides with them stays where it was.

use std::collections::BTreeMap;

use mineworld_contracts::{
    Action, Component, EntityId, EntityType, EventEnvelope, LocalPosition, Location, Observation,
    PerceivedEntity, PlaceId, SimDuration, Tag, WorldTime,
};
use mineworld_conversation::{ConversationHistory, DisclosedHistory, Heard, Running, Spoke, Talk};
use mineworld_decision::answerable_from;
use mineworld_group_activity::{Invited, Participation};
use mineworld_movement::{Destination, Passages, Walking};
use mineworld_naming::DisplayName;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

/// The part of movement's disclosed `walking` record this controller reads: where the walk goes.
///
/// A private copy of movement's wire shape (`{ destination, next }`), because movement does not
/// export its disclosed type. Finding F-12n2-1 (step-11 §21.15): movement should export a typed
/// disclosed walk, and this copy should go.
#[derive(Deserialize)]
struct DisclosedWalk {
    destination: Destination,
}

/// The observer's own conversation history, as the observation disclosed it.
///
/// Through [`ComponentRecord::payload_for`](mineworld_contracts::ComponentRecord::payload_for), so a
/// record labelled with a different component type is not read as this one — the same check every
/// other reader of a record gets. An observation that disclosed nothing yields [`None`], which is
/// *this person has been told nothing they may know about*, not an error: a controller cannot ask
/// again, because there is nothing to ask (`INV-13`).
pub fn disclosed_history(me: &PerceivedEntity<Value>) -> Option<ConversationHistory> {
    let record = me
        .components()
        .iter()
        .find(|record| *record.component_type() == ConversationHistory::COMPONENT_TYPE)?;
    serde_json::from_value(record.payload_for::<ConversationHistory>().ok()?.clone()).ok()
}

/// The newest thing each person has said to this observer, by speaker.
///
/// Oldest first in the history, so a later entry overwrites an earlier one and the map holds the
/// newest. The observer's own entry is dropped if one ever appears: answering oneself is not a
/// conversation, and the conversation pack refuses it anyway.
pub fn newest_per_speaker(
    history: &ConversationHistory,
    me: EntityId,
) -> BTreeMap<EntityId, &Heard> {
    let mut newest = BTreeMap::new();
    for heard in history.heard() {
        let speaker = heard.speaker().entity_id();
        if speaker == me {
            continue;
        }
        newest.insert(speaker, heard);
    }
    newest
}

/// My conversations that still run, as the observation disclosed them with my history (`ARC-429`).
fn running_conversations(me: &PerceivedEntity<Value>) -> Vec<Running> {
    me.components()
        .iter()
        .find(|record| *record.component_type() == ConversationHistory::COMPONENT_TYPE)
        .and_then(|record| record.payload_for::<ConversationHistory>().ok())
        .and_then(|told| serde_json::from_value::<DisclosedHistory>(told.clone()).ok())
        .map(|told| told.conversations)
        .unwrap_or_default()
}

/// The lines to consider at this consult, `elapsed` after my last one: open, answerable now, and from somebody the
/// server says I may speak to. The one whose line ended first comes first, then the lower id (`ARC-429`).
///
/// ```text
/// open        the newest line I heard from somebody, when our conversation still runs and that line is its latest:
///             nobody has said anything after it. The world ends a conversation after its own gap of silence
/// considered  at the consult in whose window `(now − elapsed, now]` lies one of its instants:
///             - [`answerable_from`], when it was complete
///             - one second after a line of my own may have ended, if that is later: I could not answer while I spoke
/// not yet     at the very instant my own line ends: whoever I spoke to is asked then, and has the first turn; once they
///             have begun to answer me they have had it
/// ```
///
/// What I said is not disclosed, so the end of my own line is derived from my running conversations. The latest line of
/// one is mine when it is not the newest I heard from the other. When it is theirs, a line of mine to that same person
/// had ended when theirs began, for two lines of one pair never overlap. Their beginning may be later than that end:
/// until they began, the latest line was mine and showed the end itself, so the open lines were considered there, and
/// this is one more look at them. A line I heard and do not keep (`remember: off`) is taken for mine.
///
/// So a line can come up at more than one consult. A model therefore draws by the line
/// ([`mineworld_decision::Draw::of_stimulus`]), and not by the instant.
pub fn lines_to_consider<'a>(
    observation: &Observation<Value>,
    newest: &BTreeMap<EntityId, &'a Heard>,
    elapsed: SimDuration,
) -> Vec<&'a Heard> {
    let now = observation.at();
    let Some(last) = now.seconds().checked_sub(elapsed.seconds()) else {
        return Vec::new();
    };
    let in_window = |at: WorldTime| last < at.seconds() && at <= now;
    let mut open = Vec::new();
    let mut my_turns = Vec::new();
    for conversation in observation
        .entity(observation.observer())
        .map(running_conversations)
        .unwrap_or_default()
    {
        let theirs = newest
            .get(&conversation.with.entity_id())
            .copied()
            .filter(|heard| heard.until() == conversation.until);
        let mine_over = match theirs {
            Some(heard) => {
                open.push(heard);
                heard.at()
            }
            None if conversation.until == now => return Vec::new(),
            None => conversation.until,
        };
        my_turns.push(one_second_after(mine_over));
    }
    open.retain(|heard| {
        let complete = answerable_from(heard.at(), heard.until());
        (in_window(complete)
            || my_turns
                .iter()
                .any(|turn| *turn > complete && in_window(*turn)))
            && may_talk_to(observation, heard.speaker().entity_id())
    });
    open.sort_by_key(|heard| (heard.until(), heard.speaker().entity_id()));
    open
}

const fn one_second_after(at: WorldTime) -> WorldTime {
    WorldTime::from_seconds(at.seconds().saturating_add(1))
}

/// Whether the **server** says this observer may speak to that person right now.
///
/// Read, never computed. A controller that worked out for itself whether somebody was in reach would
/// be the duplicated rule `ENGINEERING_RULES.md` §9 calls an architectural failure, and it would
/// disagree with dispatch the first time either changed.
pub fn may_talk_to(observation: &Observation<Value>, person: EntityId) -> bool {
    observation.affordances().iter().any(|affordance| {
        *affordance.action_type() == Talk::ACTION_TYPE
            && affordance.target() == Some(person)
            && affordance.is_available()
    })
}

/// The display name an observation discloses about `person`, decoded with `naming`'s own type.
pub fn disclosed_name(observation: &Observation<Value>, person: EntityId) -> Option<String> {
    let record = observation
        .entity(person)?
        .components()
        .iter()
        .find(|record| *record.component_type() == DisplayName::COMPONENT_TYPE)?;
    let name: DisplayName =
        serde_json::from_value(record.payload_for::<DisplayName>().ok()?.clone()).ok()?;
    Some(name.name().as_str().to_owned())
}

/// Whether this observer is part of an activity, by its own disclosed `Participation`.
pub fn in_activity(observation: &Observation<Value>) -> bool {
    observation
        .entity(observation.observer())
        .and_then(disclosed::<Participation>)
        .is_some()
}

/// Everybody the server says `A` is available against right now, in the order the observation lists.
pub fn people_offering<A: Action>(observation: &Observation<Value>) -> Vec<EntityId> {
    observation
        .entities()
        .iter()
        .map(PerceivedEntity::id)
        .filter(|entity| *entity != observation.observer())
        .filter(|entity| available::<A>(observation, Some(*entity)))
        .collect()
}

/// Whether the server offers `A` against `target` and says it is possible now.
pub fn available<A: Action>(observation: &Observation<Value>, target: Option<EntityId>) -> bool {
    observation.affordances().iter().any(|affordance| {
        *affordance.action_type() == A::ACTION_TYPE
            && affordance.target() == target
            && affordance.is_available()
    })
}

/// A component this entity's record discloses, decoded with its owner's type.
pub fn disclosed<C: Component + DeserializeOwned>(entity: &PerceivedEntity<Value>) -> Option<C> {
    let record = entity
        .components()
        .iter()
        .find(|record| *record.component_type() == C::COMPONENT_TYPE)?;
    serde_json::from_value(record.payload_for::<C>().ok()?.clone()).ok()
}

/// Everybody the observation lists as a person, except the observer, in the order it lists them.
pub fn others(observation: &Observation<Value>) -> impl Iterator<Item = &PerceivedEntity<Value>> {
    let me = observation.observer();
    observation
        .entities()
        .iter()
        .filter(move |entity| entity.entity_type() == EntityType::Person && entity.id() != me)
}

/// The doorways the place I stand in discloses, as the observation carries them.
pub fn doorways(observation: &Observation<Value>, here: Location) -> Option<Passages> {
    let place = observation.entity(here.place().entity_id())?;
    let record = place
        .components()
        .iter()
        .find(|record| *record.component_type() == Passages::COMPONENT_TYPE)?;
    serde_json::from_value(record.payload_for::<Passages>().ok()?.clone()).ok()
}

/// The `to_tags` of each doorway of the place `here`, from the disclosed passages payload, by the place
/// each leads to. Read from the payload because `to_tags` is a disclosure only: movement never stores
/// it, and no typed record carries it (moved from `motivated`, Q-S35-OP1, so both models read it once).
pub fn destination_tags(
    observation: &Observation<Value>,
    here: Location,
) -> BTreeMap<PlaceId, Vec<Tag>> {
    let mut tags = BTreeMap::new();
    let Some(place) = observation.entity(here.place().entity_id()) else {
        return tags;
    };
    let Some(payload) = place
        .components()
        .iter()
        .find(|record| *record.component_type() == Passages::COMPONENT_TYPE)
        .and_then(|record| record.payload_for::<Passages>().ok())
    else {
        return tags;
    };
    let Some(leads) = payload.get("leads_to").and_then(Value::as_array) else {
        return tags;
    };
    for entry in leads {
        let Some(to) = entry
            .get("to")
            .and_then(|value| serde_json::from_value::<PlaceId>(value.clone()).ok())
        else {
            continue;
        };
        let names: Vec<Tag> = entry
            .get("to_tags")
            .and_then(Value::as_array)
            .map(|list| {
                list.iter()
                    .filter_map(Value::as_str)
                    .filter_map(|name| Tag::new(name).ok())
                    .collect()
            })
            .unwrap_or_default();
        tags.insert(to, names);
    }
    tags
}

/// Straight-line distance on the floor, in whole millimetres, rounded down: only to choose whom to
/// walk to (`CLOSE_ENOUGH`), never to measure a stride.
pub fn distance(a: LocalPosition, b: LocalPosition) -> i64 {
    let (dx, dy) = delta(a, b);
    isqrt(dx * dx + dy * dy)
}

fn delta(a: LocalPosition, b: LocalPosition) -> (i64, i64) {
    (
        i64::from(b.x().value()) - i64::from(a.x().value()),
        i64::from(b.y().value()) - i64::from(a.y().value()),
    )
}

/// The integer square root of a non-negative number, rounded down.
fn isqrt(value: i64) -> i64 {
    value.max(0).cast_unsigned().isqrt().cast_signed()
}

/// Where my own disclosed walk goes, if I am walking and the record reads.
pub fn heading(observation: &Observation<Value>) -> Option<Destination> {
    let me = observation.entity(observation.observer())?;
    let record = me
        .components()
        .iter()
        .find(|record| *record.component_type() == Walking::COMPONENT_TYPE)?;
    let walk: DisclosedWalk =
        serde_json::from_value(record.payload_for::<Walking>().ok()?.clone()).ok()?;
    Some(walk.destination)
}

/// Whether the observation discloses the observer's own walk: what a host reads to keep stepping a
/// seat, so that no host decodes a pack's component itself.
pub fn walks(observation: &Observation<Value>) -> bool {
    observation
        .entity(observation.observer())
        .is_some_and(|me| {
            me.components()
                .iter()
                .any(|record| *record.component_type() == Walking::COMPONENT_TYPE)
        })
}

/// Whether `fact` addresses `observer`: a line said to them (`spoke`, the listener), or an invitation to them
/// (`invited`, the invitee). What a host gives a reply consult for (`DECISIONS.md` `ARC-392`), and the stimuli
/// the reactive rungs answer: [`PacedRuleController`](crate::PacedRuleController)'s reply and invitation
/// answer, and `motivated`'s. A letter, a notice or a line overheard addresses nobody here.
///
/// When it does, the instant the stimulus is complete: a line's end, `spoke.until` (CC-d, `ARC-393`: a line
/// takes speaking time, and its speaker holds the floor until then); an invitation's own instant.
///
/// A line also concerns whoever said it: when it is over they may speak again (`ENGINEERING_RULES.md` §23, E-4), and
/// somebody may be waiting. They are asked one second after its end, so that the person they spoke to is asked first
/// ([`lines_to_consider`], `ARC-429`).
pub fn addresses(observer: EntityId, fact: &EventEnvelope) -> Option<WorldTime> {
    let record = fact.payload();
    if let Ok(bytes) = record.payload_for::<Spoke>() {
        return serde_json::from_slice::<Spoke>(bytes)
            .ok()
            .and_then(|spoke| {
                if spoke.listener().entity_id() == observer {
                    Some(spoke.until())
                } else {
                    (spoke.speaker().entity_id() == observer)
                        .then(|| one_second_after(spoke.until()))
                }
            });
    }
    if let Ok(bytes) = record.payload_for::<Invited>() {
        return serde_json::from_slice::<Invited>(bytes)
            .ok()
            .filter(|invited| invited.invitee().entity_id() == observer)
            .map(|_| fact.at());
    }
    None
}
