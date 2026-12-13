//! A rule controller that takes initiative, consulted on a fixed pace, and remembers nothing.
//!
//! ```text
//! RuleController         reactive: answers whoever spoke, once — remembers which line it answered
//!                        (a hosted world's --agent; F-13 stays with it)
//! PacedRuleController    consulted every `pace` seconds by a headless run; answers, greets,
//!                        approaches, wanders and uses doorways — and holds no state at all
//! ```
//!
//! `docs/DECISIONS.md` `ARC-27` is the decision this implements. Two things make it what a headless
//! run needs:
//!
//! **It does something.** The real System Packs act only when asked, and a controller that only
//! answers is never asked anything in a world with no players: three hundred simulated days of such
//! a world are five genesis facts, perfectly reproducible and proving nothing (`ARC-23`). This
//! controller speaks first and walks.
//!
//! **It is a function.** [`PacedRuleController::decide`] takes `&self`: what it attempts is a pure
//! function of its seed, its pace, the time since its last consult and the observation, and the compiler
//! says so. Every choice is a mix of `(seed, observer, instant)`. "Answer each line once" is kept without a
//! record of having answered: each consult's window is `[t − elapsed, t)`, the world time since the seat's
//! previous consult, so consecutive windows tile time and a line heard at `h` lies in exactly one of them
//! (`ARC-27` note 2026-11-27: a line stamped at a consult's own instant reaches the listener after that
//! consult, so it is the next window's; `ARC-392`: a host consults an addressed seat one second after the
//! line). A controller rebuilt
//! after a restart therefore decides exactly as the one that died — which is what lets a killed run
//! finish the same world (`AC-6` with controllers in the loop).
//!
//! Like [`RuleController`](crate::RuleController) it reads the server's verdicts and never computes
//! one (`ENGINEERING_RULES.md` §8): a walk it asks for may be refused (`no-route`, `TooFarAway`), and
//! that is the world's answer, not this controller's mistake to pre-empt.
//!
//! **It names destinations; the world walks there.** Every walking band asks movement's `walk-to` —
//! a doorway's place, a person, a point nearby — and movement plans the route, round whatever the
//! world's geometry holds (`DECISIONS.md` `ARC-75`). The strides are asked one at a time through
//! [`PacedRuleController::step`], at the cadence of whoever drives the controller. No route, stride or
//! wall is computed here.
//!
//! # Classes of chance (`ARC-392`)
//!
//! ```text
//! condition    fires when the world says so; no draw, or a draw of which    asleep, commute, vote, eat, bed,
//!              one; cadence changes only its latency                         fetch, boss, price; draws 2–6,
//!                                                                            10–12, 15
//! reactive     a chance per stimulus, never converted: each line and each    1 (answer, 75), 8 (accept, 70)
//!              invitation is considered once
//! initiative   a rate per world hour, converted at each consult to           0 (greet, approach, door,
//!              p = min(1, λ·elapsed) (chance_ppm); the 900 s chances read    wander), 9 (invite, join,
//!              as rates, so at 900 s nothing moves                           leave), 13 (agenda), 14
//!                                                                            (offered), 16 (sit)
//! thinning     a fixed share in front of initiatives, never converted        16 while seated (the hold)
//! ```
//!
//! RP-b2 replaces the social rates (draw 0's greeting, draw 9) by a calibration to ATUS 2025 once lines take
//! speaking time (CC-d); every other rate stays its 900 s chance (`pr-research-parity.md` §5.4).
//!
//! # The draws
//!
//! Every independent choice takes its own draw index, so adding a band never moves another band's
//! draws, and a world in which a band has nothing to do decides exactly as it did before that band
//! existed:
//!
//! ```text
//! 0        the walking roll: greet, approach, doorway, wander, stand        paced.rs
//! 1        answer an in-window line                                          paced.rs
//! 2, 3     greet: whom, and which greeting                                   paced.rs
//! 4        approach: whom                                                    paced.rs
//! 5, 6     wander: the offset on each axis                                   paced.rs
//! 7        free
//! 8 … 12   answer an invitation, initiative, invitee, kind, joined          social.rs
//! 13       follow the agenda                                                 agenda.rs
//! 14, 15   attempt a complete affordance, and which one                      offered.rs
//! 16       sit, or set off for a free seat                                   rest.rs
//! —        a due commute takes no draw                                       commute.rs
//! —        a vote takes no draw (the stance's roll is a mix)                 governance.rs
//! —        asleep, eat, bed and fetch take no draw (the bedtime offset is a mix)  needs.rs
//! ```
//!
//! The order of the hard rungs: asleep (wake or nothing) → a due commute → vote (ARC-380) → eat → an invitation, a
//! reply → the boss policy → a bed spot clear of the doors → bed → fetch food, unless waiting for a
//! punctual part (Q-S35-OP1) → the agenda → the social bands → rest (`rest.rs`) → everything after (`pr-s35-nc-controllers.md` SD-Nc-2, N-c2). Greeting, approaching and inviting skip a person disclosed asleep; with nobody asleep the
//! lists are the same, so the same index is drawn.
//!
//! The doorway choice is not a draw index: it is a separate mix over `(seed, observer, instant ÷ six
//! hours)`, so that a door is kept long enough to arrive at.

use mineworld_contracts::{
    Action, ActionRequest, ActionTypeId, Affordance, EntityId, LocalPosition, Millimetres,
    Observation, PerceivedEntity, PersonId, PlaceId, SimDuration,
};
use mineworld_conversation::{EndConversation, Talk, Utterance};
use mineworld_group_activity::{
    AcceptInvitation, DeclineInvitation, Invite, JoinGroupActivity, LeaveGroupActivity,
};
// The seeded draws, moved verbatim to the trait crate every model shares (DL-a SD-DLa-2).
use mineworld_decision::{Draw, PerHour, chance_ppm, mix};
use mineworld_movement::{Destination, Passage, WalkStep, WalkTo};
use mineworld_sleep::SleepUntil;
use serde_json::Value;

use crate::act::{GREETINGS, Walked, head_for, record, reply_to, walk_to};
use crate::boss::Boss;
use crate::commute::{Commute, Precedence};
use crate::governance::{self, GovernancePolicy};
use crate::needs::{NeedsPolicy, is_asleep, sleeping};
use crate::price::{self, Pricing};
use crate::read::{
    disclosed_history, distance, doorways, in_activity, may_talk_to, newest_per_speaker, others,
};
use crate::{agenda, offered, rest, social};

/// Within this distance of somebody, approaching them again is pointless; the controller wanders.
/// A walk to a person ends within movement's `PERSON_APPROACH` (1 200 mm) of them when the way is
/// direct, and at most `PERSON_REACH` (2 100 mm) away across furniture (`ARC-75` amendment 1); a walk
/// that ended across a counter and is asked again ends where the walker already stands.
const CLOSE_ENOUGH: i64 = 1_500;

/// The largest offset a wander names on each axis: a point a stride or two away. The walk there is
/// movement's, which moves a goal that lies in furniture or off the floor to the nearest free point.
const WANDER_AXIS: i64 = 1_400;

/// Out of 100: how often an in-window line is answered at all. Below 100 so that conversations end
/// and people get on with walking — a rule's version of losing interest. *Reactive*: a chance per line,
/// never converted (`ARC-392`).
const ANSWERS: u64 = 75;

/// The walking roll's *initiatives*, sharing draw 0 (`ARC-392`): greet, approach, head for a doorway, wander;
/// the rest is standing still. Each is its 900 s per-consult band read as a rate (20, 30, 12 and 23 in 100),
/// and the bands stay cumulative: `[0, λ_greet·Δt)`, then `+ λ_approach·Δt`, and so on.
pub(crate) const GREETS: PerHour = PerHour::per_consult(20, 900);
pub(crate) const APPROACHES: PerHour = PerHour::per_consult(30, 900);
pub(crate) const LEAVES: PerHour = PerHour::per_consult(12, 900);
pub(crate) const WANDERS: PerHour = PerHour::per_consult(23, 900);

/// In a place with more than one doorway — a street, which every other place opens onto — heading
/// for a door takes the band after greeting, 60 in 100 per 900 s consult read as a rate: people greet whoever
/// they pass, and otherwise mostly walk on. Without it a person on a street of five doors twelve to eighteen
/// metres apart spends most of a day getting to any of them (`step-09-social.md` C3).
pub(crate) const PASSES_THROUGH: PerHour = PerHour::per_consult(60, 900);

/// How long a person keeps heading for the same door, in simulated seconds: six hours. Which door is a
/// draw over `(seed, observer, instant ÷ this)`, so it is still a pure function of the observation —
/// and it keeps a person from changing their mind about where they are going at every consult.
const DOOR_WINDOW: i64 = 21_600;

/// The busiest of this rule's draws, as a rate (`ARC-392`): the agenda's 90 in 100 per 900 s consult (draw 13), above
/// the walking roll's 85 (draw 0), the social roll's 18 (draw 9), the rest band's 50 (16) and the offered band's 20
/// (14). A host refuses a consult period longer than its inverse, 1 000 s.
pub(crate) const BUSIEST_DRAW: PerHour = agenda::FOLLOWS_AGENDA;

/// The walking roll's busiest sum, which `BUSIEST_DRAW` must cover (checked in `paced_tests.rs`).
pub(crate) const WALKING_ROLL: PerHour = GREETS.plus(APPROACHES).plus(LEAVES).plus(WANDERS);

/// Every action type this rule builds a request for by name: its own bands decide them, so the generic
/// offered band leaves them out of its draw (`offered.rs`, `DECISIONS.md` `ARC-151`). A band that comes to
/// decide another action by name adds its type here.
pub(crate) const DECIDED_BY_NAME: [ActionTypeId; 14] = [
    Talk::ACTION_TYPE,
    // conversation's farewell, offered complete in every running conversation: this rule has no
    // farewell policy, so nobody takes leave by chance (`pr-conversation-closings.md` D-CC-7).
    EndConversation::ACTION_TYPE,
    WalkTo::ACTION_TYPE,
    WalkStep::ACTION_TYPE,
    Invite::ACTION_TYPE,
    AcceptInvitation::ACTION_TYPE,
    DeclineInvitation::ACTION_TYPE,
    JoinGroupActivity::ACTION_TYPE,
    LeaveGroupActivity::ACTION_TYPE,
    // The hands of `item-transfer`, by slug: only the fetch band puts down or picks up (S35 N-h R4).
    ActionTypeId::from_static(crate::fetch::PUT_DOWN),
    ActionTypeId::from_static(crate::fetch::PICK_UP),
    // Offered complete with the next morning (pr-nightlife N2-I1b, F1): residents sleep by `sleep` in the needs
    // band, never fourteen hours until 07:00 by chance.
    SleepUntil::ACTION_TYPE,
    // posture's, by slug: only the rest band sits, and nobody stands by chance (S34-d1 SD-d-3, F-d-2).
    ActionTypeId::from_static(crate::rest::SIT),
    ActionTypeId::from_static(crate::rest::STAND),
];

/// A Person whose actions are a seeded rule, consulted on a lattice of `pace` simulated seconds and, when
/// addressed, one second after the line (`ARC-392`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PacedRuleController {
    seed: u64,
    /// The host's lattice period: the look-ahead of the condition rungs (`Consult::period`).
    pace: SimDuration,
    /// The world time since the previous consult: the answer window and every initiative's exposure
    /// (`Consult::elapsed`, `ARC-392`).
    elapsed: SimDuration,
    /// The commute policy and the host's stride cadence; [`None`] plans no commute (`commute.rs`).
    commute: Option<(Commute, SimDuration)>,
    /// The boss policy, for a manager offered `penalize`; [`None`] penalizes nobody (`boss.rs`).
    boss: Option<Boss>,
    /// The needs policy; [`None`] eats, sleeps and wakes by no band (`needs.rs`).
    needs: Option<NeedsPolicy>,
    /// The pricing block; the default holds every price and buys what the draw chose (`price/`).
    pricing: Pricing,
    /// The governance block; the default has no stance, so it never votes (`governance.rs`).
    governance: GovernancePolicy,
}

impl PacedRuleController {
    /// A controller with this seed, consulted every `pace` seconds by whoever drives it, planning no
    /// commute: it sets out for every part of its day when the part begins.
    ///
    /// The pace is the look-ahead of its condition rungs, and the answer window and initiative exposure of a
    /// consult one pace after the last; a consult sooner says so with [`Self::since`].
    pub const fn new(seed: u64, pace: SimDuration) -> Self {
        Self {
            seed,
            pace,
            elapsed: pace,
            commute: None,
            boss: None,
            needs: None,
            pricing: Pricing::DEFAULT,
            governance: GovernancePolicy {
                stances: Vec::new(),
            },
        }
    }

    /// The same controller, consulted `elapsed` after its previous consult rather than one pace (`ARC-392`): a
    /// host's reply consult, or a lattice consult after one.
    #[must_use]
    pub const fn since(mut self, elapsed: SimDuration) -> Self {
        self.elapsed = elapsed;
        self
    }

    /// The same controller, voting by `governance`'s stances where a ballot is open (`ARC-380`).
    #[must_use]
    pub fn voting(mut self, governance: GovernancePolicy) -> Self {
        self.governance = governance;
        self
    }

    /// The same controller, pricing what it sells and choosing what it buys by `pricing` (`ARC-117`).
    #[must_use]
    pub fn pricing(mut self, pricing: Pricing) -> Self {
        self.pricing = pricing;
        self
    }

    /// The same controller, setting out for a punctual part of its day by `commute`, with the host
    /// asking for a stride every `stride` world seconds (`ARC-282`).
    #[must_use]
    pub const fn commuting(mut self, commute: Commute, stride: SimDuration) -> Self {
        self.commute = Some((commute, stride));
        self
    }

    /// The same controller, eating, going to bed and waking for work by `needs` in a world that
    /// discloses needs and sleep (`ARC-286`).
    #[must_use]
    pub fn needing(mut self, needs: NeedsPolicy) -> Self {
        self.needs = Some(needs);
        self
    }

    /// The same controller, penalizing late staff by `boss` when it manages any (`ARC-287`).
    #[must_use]
    pub const fn bossing(mut self, boss: Boss) -> Self {
        self.boss = Some(boss);
        self
    }

    /// The place a due commute heads for at this consult, if any (`commute.rs`).
    fn due(&self, observation: &Observation<Value>) -> Option<PlaceId> {
        let (commute, stride) = self.commute?;
        commute.due(observation, self.pace, stride)
    }

    /// The precedence of a due commute among the hard rungs.
    fn precedence(&self) -> Precedence {
        self.commute
            .map_or(Precedence::First, |(commute, _)| commute.precedence)
    }

    /// A due commute's request: a `walk-to` its place, asked with no draw; when my walk already goes
    /// there, only an in-window line may be answered between strides, and nothing redirects the walk.
    fn commute(
        &self,
        observation: &Observation<Value>,
        draw: &Draw,
        place: PlaceId,
    ) -> Option<Option<ActionRequest>> {
        match head_for(observation, place)? {
            Walked::Ask(request) => Some(Some(request)),
            Walked::Continue => Some(self.answer(observation, draw)),
        }
    }

    /// The pace this controller expects to be consulted at.
    pub const fn pace(&self) -> SimDuration {
        self.pace
    }

    /// What this Person attempts at the instant of `observation`, or nothing.
    ///
    /// A due commute (`commute.rs`) comes first, or after the two answers when the policy says
    /// `after-replies`: it asks `walk-to` the next part's place, or, when my walk already goes there,
    /// at most answers a line between strides. Otherwise,
    /// in order: answer the newest line somebody said to me since my last consult, if the server
    /// says I may speak to them; then the agenda and the social initiative; then, sometimes, a
    /// complete affordance the world offers; otherwise, by the seeded draw, greet somebody I may
    /// speak to, walk to somebody, walk through a doorway, wander to a point nearby, or do nothing.
    /// In a place with several doorways the draw favours walking on through one of them. A walk my own
    /// disclosed walk already makes is not asked again: that consult asks for nothing.
    pub fn decide(&self, observation: &Observation<Value>) -> Option<ActionRequest> {
        let draw = Draw::new(self.seed, observation);
        // Asleep: `wake` when a punctual part's commute is due, else nothing at all (`needs.rs`). Not
        // asleep — and nobody is in a world without `sleep` — nothing here changes.
        if let Some(needs) = self.needs.as_ref()
            && let Some(decided) = needs.asleep(observation, self.commute, self.pace)
        {
            return decided;
        }
        // A due commute, by the policy's precedence: first, or after being addressed (`commute.rs`).
        // Not due — no punctual next part, or not yet — nothing here changes and no draw is taken.
        let due = self.due(observation);
        if let Some(place) = due.filter(|_| self.precedence() == Precedence::First)
            && let Some(decided) = self.commute(observation, &draw, place)
        {
            return decided;
        }
        // An open ballot I have a stance on and have not voted on: vote by the stance, with no draw
        // (`governance.rs`, `ARC-380`). No ballot disclosed, nothing here changes.
        if let Some(cast) = governance::vote(&self.governance, self.seed, observation) {
            return Some(cast);
        }
        // Hungry with something nourishing in hand: eat it, with no draw (`needs.rs`). No `needs`
        // disclosed, nothing here changes.
        if let Some(meal) = self.needs.as_ref().and_then(|needs| needs.eat(observation)) {
            return Some(meal);
        }
        // An invitation waiting for an answer first, then a line waiting for a reply: being addressed
        // comes before taking initiative (`social.rs`).
        if let Some(answer) = social::answer_invitation(observation, &draw) {
            return Some(answer);
        }
        if let Some(reply) = self.answer(observation, &draw) {
            return Some(reply);
        }
        if let Some(place) = due
            && let Some(decided) = self.commute(observation, &draw, place)
        {
            return decided;
        }
        // A manager offered `penalize` decides by the boss policy, with no draw (`boss.rs`). Nobody
        // else is offered one, so for everybody else nothing here changes.
        if let Some(penalty) = self.boss.and_then(|boss| boss.decide(observation)) {
            return Some(penalty);
        }
        // A seller prices one ask per slot of its pricing period, with no draw (`price/`, `ARC-117`). The
        // default block holds every price, so nothing here changes.
        // Slot windows tile time like answer windows, so they are the time since the last consult.
        if let Some(priced) = price::seller_band(observation, self.elapsed, &self.pricing) {
            return Some(priced);
        }
        // Tired where the world lets me sleep: go to bed, with the alarm set for work, no draw
        // (`needs.rs`). No `needs` disclosed, nothing here changes.
        // Bedtime by a doorway: first to my own spot clear of the doors (`needs.rs`, D-Nc2-4).
        if let Some(decided) = self
            .needs
            .as_ref()
            .and_then(|needs| needs.to_bed(observation, self.seed))
        {
            return decided;
        }
        if let Some(bed) = self
            .needs
            .as_ref()
            .and_then(|needs| needs.bed(observation, self.seed, self.commute))
        {
            return Some(bed);
        }
        // Then the day: away from where my agenda says, usually head there; at it, stay — no doorway
        // (`agenda.rs`). No agenda disclosed, nothing here changes and no draw is taken.
        let mine = agenda::own(observation);
        // Arrived early at a punctual next part's place, I wait there: it counts as being where my day
        // says (`commute.rs`).
        let waiting = self.commute.is_some_and(|(commute, stride)| {
            crate::commute::holds(observation, &commute, self.pace, stride)
        });
        // Hungry with nothing nourishing held: buy food here, or walk toward a disclosed shop, no draw
        // (`needs.rs`, Q-S35-OP1 (b)) — while waiting at a punctual part's place for it to begin, only a
        // purchase here, never a walk away (D-Nc2-5, F-Nd-8), so that an errand does not make me late.
        // No `needs` disclosed, nothing here changes.
        if let Some(decided) = self.needs.as_ref().and_then(|needs| {
            needs.fetch_within(observation, waiting, |to| {
                self.commute.is_none_or(|(commute, stride)| {
                    crate::commute::errand_fits(observation, &commute, self.pace, stride, to)
                })
            })
        }) {
            return decided;
        }
        let at_agenda = waiting
            || mine
                .as_ref()
                .is_some_and(|agenda| agenda::is_there(observation, agenda));
        if let Some(agenda) = mine.as_ref().filter(|_| !at_agenda)
            && agenda::follows(&draw, self.elapsed)
            && let Some(walked) = head_for(observation, agenda.place())
        {
            return walked.request();
        }
        // Part of an activity: sometimes leave it, and never head for a door — walking into another
        // place would leave it anyway. Part of nothing: sometimes invite somebody, or join somebody.
        let member = in_activity(observation);
        let social = if member {
            social::maybe_leave(observation, &draw, self.elapsed)
        } else {
            social::initiative(observation, &draw, self.elapsed)
        };
        if social.is_some() {
            return social;
        }
        // Staying where my day keeps me: sit where the world lets me, or walk to a free seat
        // (`rest.rs`, S34-d1). No sit point disclosed and no `sit` offered, no draw is taken. Never while
        // part of an activity, as no doorway is then (below): a member's consult stays with the
        // activity's talk and walks, so the band neither takes its draw nor sends it to a seat
        // (AC-FAD-1; bounded correction D-d1-4).
        let staying = !member && (mine.is_none() || at_agenda);
        if let Some(decided) = rest::band(observation, &draw, staying, self.elapsed) {
            return decided;
        }
        // What the world offers complete — an action of a pack this controller was never compiled
        // against — sometimes (`offered.rs`, `ARC-34`). Nothing complete offered, nothing changes; what
        // the bands above decide by name is not drawn a second time (`ARC-151`).
        // Q-FEd-7 (a), `ARC-375`: with a food-energy bar, food that nourishes me is the eat band's alone.
        let beyond = |affordance: &Affordance<Value>| {
            self.needs.as_ref().is_some_and(|needs| {
                needs.beyond_chance_budget(observation, affordance)
                    || NeedsPolicy::nourishes_by_chance(observation, affordance)
            })
        };
        if let Some(offered) = offered::attempt(
            observation,
            &draw,
            &DECIDED_BY_NAME,
            &beyond,
            &self.pricing,
            self.elapsed,
        ) {
            return Some(offered);
        }
        // Heading for a door: never while part of an activity, never away from the agenda's place, and
        // — with an agenda elsewhere — only ever toward it, so a person on their way takes no detour
        // through somebody else's door. With no agenda, the seeded door, as before.
        let leave = |observation| match &mine {
            _ if member || at_agenda => None,
            Some(agenda) => head_for(observation, agenda.place()),
            None => self.leave(observation),
        };
        let roll = draw.ppm(0);
        let band = |rate| chance_ppm(rate, self.elapsed);
        let passing_through = observation
            .self_location()
            .and_then(|here| doorways(observation, *here))
            .is_some_and(|doors| doors.iter().count() > 1);
        if roll < band(GREETS) {
            greet(observation, &draw)
        } else if passing_through && roll < band(GREETS.plus(PASSES_THROUGH)) {
            leave(observation)
                .or_else(|| wander(observation, &draw))
                .and_then(Walked::request)
        } else if roll < band(GREETS.plus(APPROACHES)) {
            approach(observation, &draw)
                .or_else(|| wander(observation, &draw))
                .and_then(Walked::request)
        } else if roll < band(GREETS.plus(APPROACHES).plus(LEAVES)) {
            leave(observation).and_then(Walked::request)
        } else if roll < band(WALKING_ROLL) {
            wander(observation, &draw).and_then(Walked::request)
        } else {
            None
        }
    }

    /// The next stride of my own walk, or nothing: what a host asks between two consults of `decide`
    /// while my walk is disclosed (`step-11-bodies.md` SD-N16).
    ///
    /// A separate function, not a band of [`Self::decide`], because `decide` must be asked exactly one
    /// pace apart for "answer each line once" to hold. `step` answers nothing, greets nobody and takes
    /// no draw, so asking it at any instant changes nothing `decide` relies on.
    pub fn step(&self, observation: &Observation<Value>) -> Option<ActionRequest> {
        crate::act::step(observation)
    }

    /// The reply to the lowest-id speaker whose newest line was heard in this consult's window and
    /// whom the server says I may answer — sometimes.
    fn answer(&self, observation: &Observation<Value>, draw: &Draw) -> Option<ActionRequest> {
        let me = observation.observer();
        let history = disclosed_history(observation.entity(me)?)?;
        let newest = newest_per_speaker(&history, me);
        let now = observation.at().seconds();
        let opened = now.checked_sub(self.elapsed.seconds())?;
        let (speaker, heard) = newest.iter().find(|(speaker, heard)| {
            let at = heard.at().seconds();
            // `[now − elapsed, now)`: a line stamped at a consult instant is applied after that consult
            // (a hosted player's line, ARC-27 note 2026-11-27), so it belongs to the next window.
            opened <= at && at < now && may_talk_to(observation, **speaker)
        })?;
        if draw.below(100, 1) >= ANSWERS {
            return None;
        }
        let said = reply_to(heard, &newest, *speaker, observation)?;
        Some(ActionRequest::new(me, record(&Talk::new(said))).with_target(*speaker))
    }

    /// A walk through a doorway this place discloses, into the place it leads to.
    ///
    /// Which doorway is a draw over `(seed, observer, instant ÷ DOOR_WINDOW)`: the same door for the
    /// whole window, so a person crossing a street keeps walking to one door rather than turning at
    /// every consult, and a different door in the next window, so every place is visited. A place with
    /// one doorway has only one to choose. The passages are disclosed in `PlaceId` order, and before
    /// S8 this always took the first — on a street of five doors that sent everybody into the
    /// lowest-numbered place and never back (`step-09-social.md` F-6).
    fn leave(&self, observation: &Observation<Value>) -> Option<Walked> {
        let here = *observation.self_location()?;
        let doors: Vec<Passage> = doorways(observation, here)?.iter().copied().collect();
        let window = observation
            .at()
            .seconds()
            .div_euclid(DOOR_WINDOW)
            .cast_unsigned();
        let chosen = mix(
            mix(self.seed ^ 0x646f_6f72, observation.observer().raw()),
            window,
        ) % (doors.len() as u64);
        let passage = *doors.get(usize::try_from(chosen).ok()?)?;
        head_for(observation, passage.to())
    }
}

/// Says hello to somebody the server says I may speak to, chosen by the draw.
fn greet(observation: &Observation<Value>, draw: &Draw) -> Option<ActionRequest> {
    let me = observation.observer();
    let reachable: Vec<EntityId> = others(observation)
        .map(PerceivedEntity::id)
        .filter(|person| may_talk_to(observation, *person) && !sleeping(observation, *person))
        .collect();
    let target = *pick(&reachable, draw, 2)?;
    let words = GREETINGS[usize::try_from(draw.below(GREETINGS.len() as u64, 3)).ok()?];
    let said = Utterance::new(words).ok()?;
    Some(ActionRequest::new(me, record(&Talk::new(said))).with_target(target))
}

/// A walk to somebody in the same place, which ends near enough to talk; nothing if already close.
fn approach(observation: &Observation<Value>, draw: &Draw) -> Option<Walked> {
    let here = *observation.self_location()?;
    let from = here.local()?;
    let people: Vec<&PerceivedEntity<Value>> = others(observation)
        .filter(|person| {
            person
                .location()
                .is_some_and(|at| at.place() == here.place())
                && !is_asleep(person)
        })
        .collect();
    let target = pick(&people, draw, 4)?;
    let to = target.location()?.local()?;
    if distance(from, to) <= CLOSE_ENOUGH {
        return None;
    }
    let person = PersonId::new(target.id(), target.entity_type()).ok()?;
    walk_to(observation, Destination::Person(person))
}

/// A walk to a point in a seeded direction nearby, in the same place.
fn wander(observation: &Observation<Value>, draw: &Draw) -> Option<Walked> {
    let here = *observation.self_location()?;
    let from = here.local()?;
    let (dx, dy) = (draw.offset(WANDER_AXIS, 5), draw.offset(WANDER_AXIS, 6));
    if dx == 0 && dy == 0 {
        return None;
    }
    let to = LocalPosition::new(shifted(from.x(), dx)?, shifted(from.y(), dy)?, from.z());
    walk_to(observation, Destination::Place(here.with_local(to)))
}

/// One of `choices`, by the `n`th draw.
fn pick<'a, T>(choices: &'a [T], draw: &Draw, n: u64) -> Option<&'a T> {
    if choices.is_empty() {
        return None;
    }
    choices.get(usize::try_from(draw.below(choices.len() as u64, n)).ok()?)
}

fn shifted(value: Millimetres, by: i64) -> Option<Millimetres> {
    i32::try_from(i64::from(value.value()) + by)
        .ok()
        .map(Millimetres::new)
}
