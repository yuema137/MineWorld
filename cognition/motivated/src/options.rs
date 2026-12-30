//! The choices a consult offers, and what each one submits (`pr-dl-b-motivated.md` §5.2).
//!
//! Every choice is built from something the observation offers: an available affordance, a disclosed
//! doorway, a perceived person the server says may be addressed, the observer's own agenda or activity
//! (I-DLb-3). Nothing here computes a server verdict. The context is read once per consult, from the
//! observation alone (I-DLb-4: every input is optional, and an absent one is neutral).

use mineworld_attributes_model::Disclosed;
use mineworld_contracts::{
    Action, ActionRequest, EntityId, LocalPosition, Location, Observation, PerceivedEntity,
    PersonId, PlaceId, Rejection, SimDuration, Tag,
};
use mineworld_conversation::{EndConversation, Talk, Utterance};
use mineworld_group_activity::{
    ActivityKind, Invite, JoinGroupActivity, LeaveGroupActivity, Participation,
};
use mineworld_movement::{Destination, WalkTo};
use mineworld_relationships::Acquaintances;
use mineworld_rule_controller::commute::{self, Commute, Mode};
use mineworld_rule_controller::fetch;
use mineworld_rule_controller::needs::{self, Felt};
use mineworld_rule_controller::rest::{self, Rest, Seat};
use mineworld_rule_controller::{act, boss, governance, read};
use mineworld_schedule::Agenda;
use mineworld_sleep::{InviteToStay, Sleep, SleepUntil};
use mineworld_weather::{component::WeatherNow, day::Condition};
use serde_json::Value;

use crate::settings::Settings;
use crate::two_process;

/// The kinds an invitation names, in the order a draw picks among them (`rule`'s `KINDS`).
pub const KINDS: [&str; 3] = ["coffee", "chat", "walk"];

/// The largest offset a wander names on each axis, in millimetres (`rule`'s `WANDER_AXIS`).
pub const WANDER_AXIS: i64 = 1_400;

/// Within this distance of somebody, walking to them again is pointless (`rule`'s `CLOSE_ENOUGH`).
pub const CLOSE_ENOUGH: i64 = 1_500;

/// Seconds in an hour.
const HOUR: i64 = 3_600;

/// The offers that may be food, by their slugs: consumption's `eat` and `drink`, and economy's `buy` — named,
/// never linked (`ARC-35` check 2). One is a [`Choice::Eat`] only when its kind nourishes me ([`is_food`]).
const FOOD_OFFERS: [&str; 3] = ["eat", "drink", "buy"];

/// One thing a person could do at this consult.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choice {
    /// Head for the agenda's place.
    Agenda,
    /// Do nothing.
    Stay,
    /// Say hello to somebody I may speak to.
    Greet(PersonId),
    /// Walk to somebody in my place.
    Approach(PersonId),
    /// Invite somebody to an activity.
    Invite(PersonId),
    /// Join somebody's activity.
    Join(PersonId),
    /// Leave my activity.
    Leave,
    /// Walk through the doorway to this place.
    Door(PlaceId),
    /// Attempt the complete affordance at this index of the observation's affordances, when it is not food.
    Offered(usize),
    /// Attempt the complete food offer at this index of the observation's affordances: an `eat`, `drink` or
    /// `buy` ([`FOOD_OFFERS`]) of a kind that nourishes me ([`is_food`]), weighed by `base.eat` and the eating
    /// hour (#600, F-Nc3-1; operator ruling 2026-12-05).
    Eat(usize),
    /// Wander to a point nearby.
    Wander,
    /// Set out for the punctual next part of my day, at this place (`ARC-282`).
    Commute(PlaceId),
    /// Walk to the nearest shop that has food for me, at this place (`fetch::nearest_food`, S35 N-i,
    /// F-600-1): hungry, holding nothing that nourishes me, with no food for me here. Weighed as
    /// [`Choice::Eat`] is — walking to food is how eating happens here — so no weight is added.
    Errand(PlaceId),
    /// Penalize the late member of staff the complete `penalize` at this index of the observation's
    /// affordances names (`ARC-287`).
    Penalize(usize),
    /// Go to sleep here for this many minutes, where the world offers `sleep` (`ARC-286`).
    Sleep(u16),
    /// Sit: attempt the available complete `sit` offer at this index of the observation's affordances
    /// (S34-d1 SD-d-4).
    Sit(usize),
    /// Walk to this free seat of my place, out of reach or out of offer range (S34-d1 SD-d-4).
    SeekSeat(Seat),
    /// Seated where my day keeps me: stay seated; submits nothing (Q-S34d1-2, ruled 2026-11-27).
    StaySeated,
    /// Vote: attempt the complete `vote` at this index of the observation's affordances, the one my stance
    /// picks (`ARC-380`; `rule`'s `governance::chosen`).
    Vote(usize),
}

/// A punctual next part of my day I am not at yet, and how urgent setting out for it is (§0.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pending {
    /// Where it is.
    pub place: PlaceId,
    /// Per mille: 0 while waiting two more paces could not make me late, 1 000 from the instant I
    /// should have set out, linear between.
    pub urgency: u32,
}

impl Pending {
    /// The pending commute of `observation` by `commute`, at a host consulting every `pace`; nothing with
    /// no punctual next part ahead of me. In `at-boundary` mode the urgency
    /// stays 0: the person sets out when the part begins, by the agenda.
    pub fn of(
        observation: &Observation<Value>,
        commute: &Commute,
        pace: SimDuration,
    ) -> Option<Self> {
        let next = commute::pending(observation)?;
        if commute.mode == Mode::AtBoundary {
            return Some(Self {
                place: next.place,
                urgency: 0,
            });
        }
        let leave_by = commute.leave_by(observation, &next);
        let now = observation.at().seconds();
        let window = 2 * pace.seconds().max(1);
        let urgency = if now + window <= leave_by {
            0
        } else if now >= leave_by {
            1_000
        } else {
            1_000 * (now + window - leave_by) / window
        };
        Some(Self {
            place: next.place,
            urgency: u32::try_from(urgency.clamp(0, 1_000)).unwrap_or(1_000),
        })
    }

    /// Whether setting out has begun to matter.
    pub const fn pressing(&self) -> bool {
        self.urgency > 0
    }
}

/// A doorway this place discloses, and the tags of the place it leads to (the `to_tags` disclosure, ARC-82).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Door {
    /// The place the doorway leads to.
    pub to: PlaceId,
    /// The tags of that place, as the observation discloses them.
    pub tags: Vec<Tag>,
}

/// Everything a consult reads, gathered once from the observation.
pub struct Context<'a> {
    /// The observation the consult is decided from.
    pub observation: &'a Observation<Value>,
    /// The settings the consult is decided with.
    pub settings: &'a Settings,
    /// The observer.
    pub me: EntityId,
    /// The instant, in whole seconds.
    pub now: i64,
    /// The hour of the day, 0 … 23 (no calendar is read; see F-DLb-3).
    pub hour: i64,
    /// Where the observer stands, if perception discloses it.
    pub here: Option<Location>,
    /// The tags of the place the observer stands in.
    pub here_tags: Vec<Tag>,
    /// The observer's agenda, if disclosed.
    pub agenda: Option<Agenda>,
    /// Whether the observer stands at the agenda's place.
    pub at_agenda: bool,
    /// The observer's activity, if they are part of one.
    pub activity: Option<Participation>,
    /// The weather at the observer's place, if disclosed.
    pub weather: Option<Condition>,
    /// The observer's acquaintances, if disclosed.
    pub acquaintances: Option<Acquaintances>,
    /// Hours since the observer's newest contact with anybody, if any is known.
    pub last_contact_hours: Option<i64>,
    /// The doorways of the place the observer stands in.
    pub doors: Vec<Door>,
    /// A punctual next part I am not at yet, set by the consult from its host context (`Pending::of`);
    /// [`None`] when there is none.
    pub commute: Option<Pending>,
    /// The `penalize` offers I may take as a manager: each one's affordance index and the lateness
    /// count it is for (`ARC-287`). Empty for everybody else.
    pub penalties: Vec<(usize, u32)>,
    /// My own needs, if `needs` discloses them (`ARC-286`); [`None`] keeps every score as before.
    pub felt: Option<Felt>,
    /// How long I would sleep, when I have needs and the world offers `sleep` here (SD-Nc-4).
    pub sleep_for: Option<u16>,
    /// My own disclosed attributes (S30-f §5.7); empty where the world discloses none.
    pub attributes: Disclosed,
    /// The nearest shop with food for me, when I would go for food (`errand`, S35 N-i); the host context
    /// keeps it only while the errand fits before a punctual next part ([`Self::hosted`]).
    pub errand: Option<PlaceId>,
    /// Hungry past my fetch line with no food held, food reachable, and no obligation in force: the agenda
    /// does not call me away while eating weighs enough to be chosen over staying (S35 N-i §2.1 rule 2).
    pub needs_first: bool,
    /// The host's pace, once [`Self::hosted`]; never defaulted.
    pub host: Option<SimDuration>,
    /// The `vote` my stance casts at this consult, by affordance index, set by the consult with its seed
    /// (`ARC-380`); [`None`] with no open ballot to vote on.
    pub vote: Option<usize>,
}

impl<'a> Context<'a> {
    /// The context of `observation` under `settings`, or nothing when the observer is not in it.
    pub fn new(observation: &'a Observation<Value>, settings: &'a Settings) -> Option<Self> {
        let me = observation.observer();
        let mine = observation.entity(me)?;
        let at = observation.at();
        let now = at.seconds();
        let hour = now.div_euclid(HOUR).rem_euclid(24);
        let here = observation.self_location().copied();
        let here_entity =
            here.and_then(|location| observation.entity(location.place().entity_id()));
        let here_tags = here_entity
            .map(|entity| entity.tags().iter().cloned().collect())
            .unwrap_or_default();
        let agenda: Option<Agenda> = read::disclosed(mine);
        let at_agenda = match (&agenda, here) {
            (Some(agenda), Some(location)) => location.place() == agenda.place(),
            _ => false,
        };
        let acquaintances: Option<Acquaintances> = read::disclosed(mine);
        let last_contact_hours = last_contact_hours(&acquaintances, mine, now);
        let felt = needs::own(observation);
        let sleep_for = sleep_for(observation, settings, felt.as_ref(), None);
        let line = settings.fetch_from;
        let errand = errand(observation, felt.as_ref(), line);
        // §2.1 rule 2: a need past the fetch line outranks a habit, never an obligation (a punctual part in
        // force, F1), while food is reachable: offered here, or an errand to a shop that stocks it.
        let needs_first = (held_by_food(observation, felt.as_ref(), line) || errand.is_some())
            && commute::obligation_in_force(observation).is_none();
        Some(Self {
            observation,
            settings,
            me,
            now,
            hour,
            here,
            here_tags,
            agenda,
            at_agenda,
            activity: read::disclosed(mine),
            weather: here_entity
                .and_then(read::disclosed::<WeatherNow>)
                .map(|now| now.condition),
            acquaintances,
            last_contact_hours,
            doors: here
                .map(|location| doors(observation, location))
                .unwrap_or_default(),
            commute: None,
            penalties: boss::offered(observation)
                .iter()
                .map(|offered| (offered.index, offered.late.count))
                .collect(),
            felt,
            sleep_for,
            attributes: Disclosed::of(mine),
            errand,
            needs_first,
            host: None,
            vote: None,
        })
    }

    /// The host's commute context: the pending commute, and the sleep length bounded by its leave-by
    /// instant (SD-Nc-4), for a host consulting every `pace`.
    pub fn hosted(&mut self, commute: &Commute, pace: SimDuration) {
        self.commute = Pending::of(self.observation, commute, pace);
        self.sleep_for = sleep_for(
            self.observation,
            self.settings,
            self.felt.as_ref(),
            Some(*commute),
        );
        // An errand is walked only while it still lets me set out in time (`commute::errand_fits`, F-Nh-7).
        let observation = self.observation;
        self.errand = self
            .errand
            .filter(|place| commute::errand_fits(observation, commute, pace, *place));
        self.host = Some(pace);
        // §2.1 rule 4: with the errand gone (it no longer fits) and no food here, the agenda is back.
        if self.errand.is_none()
            && !held_by_food(observation, self.felt.as_ref(), self.settings.fetch_from)
        {
            self.needs_first = false;
        }
    }

    /// The acquaintance record of `person`, if I hold one.
    pub fn knows(&self, person: PersonId) -> Option<&mineworld_relationships::RelationshipValues> {
        self.acquaintances.as_ref()?.of(person)
    }
}

/// How long I would sleep: only with needs disclosed and `sleep` offered available here. The length is the
/// two-process model's (`pr-s35-nc3` SD-Nc3-3): until my tiredness, falling at my disclosed rate, meets
/// `wake_at`; bounded by the world's sleep bounds and, when a commute policy is given, by a punctual part's
/// leave-by (`needs::sleep_minutes_until`, SD-Nc-4).
fn sleep_for(
    observation: &Observation<Value>,
    settings: &Settings,
    felt: Option<&Felt>,
    commute: Option<Commute>,
) -> Option<u16> {
    let felt = felt?;
    if !read::available::<Sleep>(observation, None) {
        return None;
    }
    let minute = observation.at().seconds().rem_euclid(86_400) / 60;
    let until = two_process::minutes_to_wake(
        felt.tiredness,
        felt.rates.rest_per_hour,
        minute,
        &settings.curves.wake_at,
        two_process::DAY_MINUTES,
    );
    needs::sleep_minutes_until(observation, felt, true, commute, Some(until))
}

/// Where I would go for food (S35 N-i): with `needs` disclosed, holding nothing that nourishes me and no
/// food for me offered here, the nearest shop that has some ([`fetch::nearest_food`], `rule`'s row 7
/// fallback). A food offer here refused `insufficient-funds` or `cannot-carry` counts as food here: a walk
/// would not mend either (F-Nh-3). Nothing without `needs`, `shop-stock` or `ways` (I-Nc-1).
fn errand(observation: &Observation<Value>, felt: Option<&Felt>, line: u16) -> Option<PlaceId> {
    let felt = felt?;
    if !goes_hungry(Some(felt), line) {
        return None;
    }
    let food_here = observation.affordances().iter().any(|affordance| {
        is_food(affordance, Some(felt))
            && (affordance.is_available()
                || matches!(
                    affordance.unavailable_reason(),
                    Some(Rejection::System { code, .. })
                        if WALK_WONT_MEND.contains(&code.as_str())
                ))
    });
    if food_here {
        return None;
    }
    fetch::nearest_food(observation).map(|way| way.place)
}

/// Hungry past my `fetch_from` line with nothing nourishing held (S35 N-i §2.1).
fn goes_hungry(felt: Option<&Felt>, line: u16) -> bool {
    felt.is_some_and(|felt| {
        felt.hunger >= line && !felt.nourishment.iter().any(|food| food.hunger > 0)
    })
}

/// Hungry past the fetch line, holding none, and food for me offered available here.
fn held_by_food(observation: &Observation<Value>, felt: Option<&Felt>, line: u16) -> bool {
    goes_hungry(felt, line)
        && observation
            .affordances()
            .iter()
            .any(|affordance| affordance.is_available() && is_food(affordance, felt))
}

/// The refusals of a food offer here that a walk to another shop would not mend: too poor, hands full.
const WALK_WONT_MEND: [&str; 2] = ["insufficient-funds", "cannot-carry"];

/// Hours since the newest contact: the newest `last_contact` over my acquaintances, else the newest line
/// I heard (`social.rs`'s pseudo-need), else nothing.
fn last_contact_hours(
    acquaintances: &Option<Acquaintances>,
    mine: &PerceivedEntity<Value>,
    now: i64,
) -> Option<i64> {
    let from_relationships = acquaintances.as_ref().and_then(|held| {
        held.known()
            .iter()
            .map(|entry| entry.values().last_contact().seconds())
            .max()
    });
    let newest = from_relationships.or_else(|| {
        read::disclosed_history(mine)?
            .heard()
            .iter()
            .map(|heard| heard.at().seconds())
            .max()
    })?;
    Some((now - newest).max(0).div_euclid(HOUR))
}

/// The doorways of the place `here`, each with the tags of the place it leads to.
fn doors(observation: &Observation<Value>, here: Location) -> Vec<Door> {
    let Some(passages) = read::doorways(observation, here) else {
        return Vec::new();
    };
    let tags = read::destination_tags(observation, here);
    passages
        .iter()
        .map(|passage| Door {
            to: passage.to(),
            tags: tags.get(&passage.to()).cloned().unwrap_or_default(),
        })
        .collect()
}

/// Whether the server offers `walk-to` to me at all.
fn walk_offered(observation: &Observation<Value>) -> bool {
    observation.affordances().iter().any(|affordance| {
        *affordance.action_type() == WalkTo::ACTION_TYPE && affordance.is_available()
    })
}

/// Every choice the observation offers, in a fixed order: the agenda, stay, then the people and the activity
/// options in listed order, the doorways, the complete affordances and the wander.
pub fn choices(context: &Context<'_>) -> Vec<Choice> {
    let observation = context.observation;
    let mut choices = Vec::new();
    // Heading back to the part in force would undo a commute that has begun to matter, so the agenda is
    // not offered while one is pressing (`ARC-282`). Whether a need keeps me from it is the scores' to say
    // (`score::score_all`, S35 N-i §2.1 rule 2).
    let pressing = context.commute.is_some_and(|pending| pending.pressing());
    if context.agenda.is_some() && !context.at_agenda && !pressing {
        choices.push(Choice::Agenda);
    }
    if let Some(pending) = context.commute {
        choices.push(Choice::Commute(pending.place));
    }
    if let Some(place) = context.errand {
        choices.push(Choice::Errand(place));
    }
    choices.push(Choice::Stay);
    // Only with needs disclosed and `sleep` offered here (`ARC-286`): absent, nothing is added.
    if let Some(minutes) = context.sleep_for {
        choices.push(Choice::Sleep(minutes));
    }
    let walk = walk_offered(observation);
    // Nobody greets, approaches or invites a sleeper; with nobody asleep every list is unchanged.
    let others: Vec<&PerceivedEntity<Value>> = read::others(observation)
        .filter(|entity| !needs::is_asleep(entity))
        .collect();
    for entity in &others {
        let Some(person) = PersonId::new(entity.id(), entity.entity_type()).ok() else {
            continue;
        };
        if read::may_talk_to(observation, entity.id()) {
            choices.push(Choice::Greet(person));
        }
        if let (true, Some(here), Some(at)) = (walk, context.here, entity.location())
            && at.place() == here.place()
            && let (Some(from), Some(to)) = (here.local(), at.local())
            && read::distance(from, to) > CLOSE_ENOUGH
        {
            choices.push(Choice::Approach(person));
        }
    }
    for person in read::people_offering::<Invite>(observation)
        .into_iter()
        .filter(|person| !needs::sleeping(observation, *person))
    {
        if let Some(person) = person_of(observation, person) {
            choices.push(Choice::Invite(person));
        }
    }
    for person in read::people_offering::<JoinGroupActivity>(observation) {
        if let Some(person) = person_of(observation, person) {
            choices.push(Choice::Join(person));
        }
    }
    if read::available::<LeaveGroupActivity>(observation, None) {
        choices.push(Choice::Leave);
    }
    let in_activity = context.activity.is_some();
    let away_from_agenda = context.agenda.is_some() && !context.at_agenda;
    if !in_activity && !away_from_agenda && !pressing {
        for door in &context.doors {
            choices.push(Choice::Door(door.to));
        }
    }
    for (index, affordance) in observation.affordances().iter().enumerate() {
        if affordance.is_available()
            && affordance.payload().is_some()
            && !boss::is_penalty(affordance)
            // The hands are the rule's fetch band's; nobody puts down or picks up by chance (S35 N-h R4).
            && ![fetch::PUT_DOWN, fetch::PICK_UP].contains(&affordance.action_type().as_str())
            // Offered complete with the next morning (pr-nightlife N2-I1b, F1): this model sleeps by
            // `Choice::Sleep`, never until 07:00 by chance.
            && *affordance.action_type() != SleepUntil::ACTION_TYPE
            // Offered complete at home for every visitor where `own_home_only` holds: this model has no
            // policy for guests, so nobody is asked to stay by chance (LT-s, I-s-5).
            && *affordance.action_type() != InviteToStay::ACTION_TYPE
            // conversation's farewell, offered complete in every running conversation: this model has
            // no farewell policy, so nobody takes leave by chance (`pr-conversation-closings.md` D-CC-7).
            && *affordance.action_type() != EndConversation::ACTION_TYPE
            // Sitting is its own two options below, and nobody stands by chance (S34-d1 SD-d-4, F-d-7).
            && ![rest::SIT, rest::STAND].contains(&affordance.action_type().as_str())
            // A vote is the stance's, a proposal nobody's here (`ARC-380`).
            && !governance::is_governance(affordance)
        {
            if is_food(affordance, context.felt.as_ref()) {
                choices.push(Choice::Eat(index));
            } else {
                choices.push(Choice::Offered(index));
            }
        }
    }
    // Where my day keeps me, `rule`'s rest rule says which seat, if any: one available here, else the
    // nearest free one to walk to; never while a commute presses. No seat disclosed and no `sit` offered,
    // nothing is added.
    if !away_from_agenda && !pressing && rest::seated(observation) {
        choices.push(Choice::StaySeated);
    }
    if !away_from_agenda && !pressing {
        match rest::choose(observation) {
            Some(Rest::Sit(index)) => choices.push(Choice::Sit(index)),
            Some(Rest::SeekSeat(seat)) => choices.push(Choice::SeekSeat(seat)),
            None => {}
        }
    }
    for (index, _) in &context.penalties {
        choices.push(Choice::Penalize(*index));
    }
    if let Some(index) = context.vote {
        choices.push(Choice::Vote(index));
    }
    if walk && context.here.and_then(|here| here.local()).is_some() {
        choices.push(Choice::Wander);
    }
    choices
}

/// Whether `affordance` is food to me: an `eat`, `drink` or `buy` ([`FOOD_OFFERS`]) of a kind that my own
/// disclosed `needs` says nourishes me (`Felt::kind_score`: the world's every-kind list, else what I carry;
/// `rule`'s fetch band reads the same). A candle, a newspaper or a zero-kcal coffee is not, and neither is
/// anything when `needs` discloses nothing: those stay [`Choice::Offered`] (#677 review; FE-b Q-FEb-7).
pub fn is_food(affordance: &mineworld_contracts::Affordance<Value>, felt: Option<&Felt>) -> bool {
    FOOD_OFFERS.contains(&affordance.action_type().as_str())
        && felt.is_some_and(|felt| {
            affordance
                .payload()
                .and_then(|payload| payload.get("item"))
                .and_then(|item| serde_json::from_value(item.clone()).ok())
                .is_some_and(|item| felt.kind_score(item) > 0)
        })
}

/// The person a perceived entity id names, when the observation lists them as a person.
fn person_of(observation: &Observation<Value>, entity: EntityId) -> Option<PersonId> {
    let perceived = observation.entity(entity)?;
    PersonId::new(perceived.id(), perceived.entity_type()).ok()
}

/// The request a chosen `choice` submits, or nothing (`Stay` submits nothing, by design).
///
/// `greeting` and `kind` are the draws the caller has already taken for the wording and the activity kind;
/// `wander` is the offset pair. Each is used by one choice only.
pub fn request(
    choice: &Choice,
    context: &Context<'_>,
    greeting: &str,
    kind: &str,
    wander_offset: (i64, i64),
) -> Option<ActionRequest> {
    let me = context.me;
    let observation = context.observation;
    match choice {
        Choice::Agenda => {
            let agenda = context.agenda.as_ref()?;
            // S35 N-i §2.1 rule 1: an unreached obligation in force, or a punctual part the walk would make me
            // late for, comes first — only where `needs` is disclosed (`commute::agenda_walk`).
            let to = context.host.map_or(agenda.place(), |pace| {
                commute::agenda_walk(observation, &context.settings.commute, pace, agenda.place())
            });
            act::head_for(observation, to)?.request()
        }
        Choice::Stay => None,
        Choice::Greet(person) => {
            let said = Utterance::new(greeting).ok()?;
            Some(
                ActionRequest::new(me, act::record(&Talk::new(said)))
                    .with_target(person.entity_id()),
            )
        }
        Choice::Approach(person) => {
            act::walk_to(observation, Destination::Person(*person))?.request()
        }
        Choice::Invite(person) => {
            let kind = ActivityKind::new(kind).ok()?;
            Some(act::request(me, &Invite::new(kind)).with_target(person.entity_id()))
        }
        Choice::Join(person) => {
            Some(act::request(me, &JoinGroupActivity {}).with_target(person.entity_id()))
        }
        Choice::Leave => Some(act::request(me, &LeaveGroupActivity {})),
        Choice::Door(place) | Choice::Commute(place) | Choice::Errand(place) => {
            act::head_for(observation, *place)?.request()
        }
        // The pricing block's buyer hook: the chosen offer's own request, unless `buy.choose` says to buy
        // the same kind more cheaply (`ARC-117`; no draw).
        Choice::Offered(index) | Choice::Eat(index) => {
            let affordance = observation.affordances().get(*index)?;
            mineworld_rule_controller::price::on_chosen_buy(
                observation,
                &context.settings.pricing,
                affordance,
            )
        }
        Choice::Penalize(index) | Choice::Vote(index) => {
            let affordance = observation.affordances().get(*index)?;
            affordance.request(me, encoded)
        }
        Choice::Sleep(minutes) => Some(act::request(me, &Sleep::new(*minutes))),
        Choice::StaySeated => None,
        Choice::Sit(index) => rest::request(observation, &Rest::Sit(*index))?,
        Choice::SeekSeat(seat) => rest::request(observation, &Rest::SeekSeat(seat.clone()))?,
        Choice::Wander => {
            let here = context.here?;
            let from = here.local()?;
            let (dx, dy) = wander_offset;
            if dx == 0 && dy == 0 {
                return None;
            }
            let to = LocalPosition::new(shifted(from.x(), dx)?, shifted(from.y(), dy)?, from.z());
            act::walk_to(observation, Destination::Place(here.with_local(to)))?.request()
        }
    }
}

/// `value` moved by `by` millimetres, if it stays in range.
fn shifted(
    value: mineworld_contracts::Millimetres,
    by: i64,
) -> Option<mineworld_contracts::Millimetres> {
    i32::try_from(i64::from(value.value()) + by)
        .ok()
        .map(mineworld_contracts::Millimetres::new)
}

/// This controller's payload encoding for an offered affordance, as `rule`'s `offered.rs`.
fn encoded(payload: &Value) -> Vec<u8> {
    serde_json::to_vec(payload).expect("a JSON value is JSON-representable")
}

/// The base weight of a choice, from the settings.
/// The option a choice is one of, as `base` and `attributes` name it.
pub const fn option_name(choice: &Choice) -> &'static str {
    match choice {
        Choice::Agenda => "agenda",
        Choice::Stay => "stay",
        Choice::Greet(_) => "greet",
        Choice::Approach(_) => "approach",
        Choice::Invite(_) => "invite",
        Choice::Join(_) => "join",
        Choice::Leave => "leave",
        Choice::Door(_) => "door",
        Choice::Offered(_) => "offered",
        // An errand is how eating happens away from food: `eat`'s attributes weigh it too.
        Choice::Eat(_) | Choice::Errand(_) => "eat",
        Choice::Wander => "wander",
        Choice::Commute(_) => "commute",
        Choice::Penalize(_) => "penalize",
        Choice::Sleep(_) => "sleep",
        Choice::Sit(_) => "sit",
        Choice::SeekSeat(_) => "seek-seat",
        Choice::StaySeated => "stay-seated",
        Choice::Vote(_) => "vote",
    }
}

pub fn base(choice: &Choice, settings: &Settings) -> u32 {
    let weights = &settings.base;
    match choice {
        Choice::Agenda => weights.agenda,
        Choice::Stay => weights.stay,
        Choice::Greet(_) => weights.greet,
        Choice::Approach(_) => weights.approach,
        Choice::Invite(_) => weights.invite,
        Choice::Join(_) => weights.join,
        Choice::Leave => weights.leave,
        Choice::Door(_) => weights.door,
        Choice::Offered(_) => weights.offered,
        Choice::Eat(_) | Choice::Errand(_) => weights.eat,
        Choice::Wander => weights.wander,
        Choice::Commute(_) => weights.commute,
        Choice::Penalize(_) => weights.penalize,
        Choice::Sleep(_) => weights.sleep,
        Choice::Sit(_) => weights.sit,
        Choice::SeekSeat(_) => weights.seek_seat,
        // Its own weight, by default `sit`'s (Q-S34d1-2 ruling): staying on a seat is the choice of taking one.
        Choice::StaySeated => weights.stay_seated,
        Choice::Vote(_) => weights.vote,
    }
}
