//! The paced rule's social initiative: answering invitations, inviting, joining and leaving
//! (`step-09-social.md` SD-15, §4.2.2).
//!
//! Without this a headless run never invites anybody, and "zero group activities" would be the clean,
//! confident, wrong number `ARC-23` warns about: the systems act only when somebody acts, and headless,
//! only this controller acts.
//!
//! Everything here reads the observation and nothing else (`ARC-27`, I-3):
//!
//! ```text
//! my own Invitations       disclosed to me by group-activity: who invited me, to what, and when
//! my own Participation     disclosed to me: whether I am part of an activity
//! the affordances          the server's verdict for invite / accept / decline / join / leave
//! ```
//!
//! Whether a person may be invited or joined is never worked out here — the affordance says so
//! (`ENGINEERING_RULES.md` §8). The one thing the controller judges for itself is whether an
//! invitation is still open (`step-09-social.md` C2, D-B4): it reads the instant the invitation itself
//! says it lapses (`Invitation::until`, the world's lifetime since S17's PR IL-b), never a lifetime of
//! its own. Perception applies the same bound to the answers it offers (S27-b, D-b-1), so the offer
//! and this check agree; the controller keeps its own check so it does not depend on what is listed.

use mineworld_contracts::{ActionRequest, EntityId, Observation, SimDuration};
use mineworld_decision::{Draw, PerHour, chance_ppm};
use mineworld_group_activity::{
    AcceptInvitation, ActivityKind, DeclineInvitation, Invitations, Invite, JoinGroupActivity,
    LeaveGroupActivity,
};
use serde_json::Value;

use crate::act::request;
use crate::needs::sleeping;
use crate::read::{available, disclosed, people_offering};

/// Out of 100: how often an invitation the controller may accept is accepted; otherwise declined. *Reactive*:
/// a chance per invitation, never converted (`ARC-392`).
const ACCEPTS: u64 = 70;
/// While part of an activity: how often the person leaves it, an *initiative* (`ARC-392`): 10 in 100 per 900 s
/// consult, read as a rate.
pub(crate) const LEAVES_ACTIVITY: PerHour = PerHour::per_consult(10, 900);
/// While part of nothing: how often the person invites somebody, and joins somebody, *initiatives* sharing one
/// draw (`ARC-392`): 10 and 8 in 100 per 900 s consult, read as rates. The rest falls through to the
/// walking-and-talking scheme. RP-b2 replaces these social rates by a calibration to ATUS 2025, after CC-d.
pub(crate) const INVITES: PerHour = PerHour::per_consult(10, 900);
pub(crate) const JOINS: PerHour = PerHour::per_consult(8, 900);
/// What a rule proposes doing. A fixed set, because a rule does not invent pastimes.
const KINDS: [&str; 3] = ["coffee", "chat", "walk"];

/// The draw indices this module uses: new ones, independent of the walking scheme's 0–6, so an
/// observation with no group-activity in it decides exactly what it decided before.
const ANSWER_DRAW: u64 = 8;
const INITIATIVE_DRAW: u64 = 9;
const INVITEE_DRAW: u64 = 10;
const KIND_DRAW: u64 = 11;
const JOINED_DRAW: u64 = 12;

/// The answer to the oldest-by-inviter open invitation the server says I may accept, if any.
pub(crate) fn answer_invitation(
    observation: &Observation<Value>,
    draw: &Draw,
) -> Option<ActionRequest> {
    let me = observation.observer();
    let held: Invitations = disclosed(observation.entity(me)?)?;
    let now = observation.at();
    let invitation = held.pending().iter().find(|invitation| {
        let inviter = invitation.from().entity_id();
        // The invitation states when it lapses — the world's lifetime, not a number this controller
        // was compiled with (S17's PR IL-b, F-IB-3).
        invitation.is_open_at(now) && available::<AcceptInvitation>(observation, Some(inviter))
    })?;
    let inviter = invitation.from().entity_id();
    if draw.below(100, ANSWER_DRAW) < ACCEPTS {
        Some(request(me, &AcceptInvitation {}).with_target(inviter))
    } else if available::<DeclineInvitation>(observation, Some(inviter)) {
        Some(request(me, &DeclineInvitation {}).with_target(inviter))
    } else {
        None
    }
}

/// Leaving one's activity, sometimes — or nothing, and the walking scheme carries on.
pub(crate) fn maybe_leave(
    observation: &Observation<Value>,
    draw: &Draw,
    elapsed: SimDuration,
) -> Option<ActionRequest> {
    (draw.ppm(INITIATIVE_DRAW) < chance_ppm(LEAVES_ACTIVITY, elapsed)
        && available::<LeaveGroupActivity>(observation, None))
    .then(|| request(observation.observer(), &LeaveGroupActivity {}))
}

/// Inviting somebody, or joining what somebody here is doing — or nothing.
pub(crate) fn initiative(
    observation: &Observation<Value>,
    draw: &Draw,
    elapsed: SimDuration,
) -> Option<ActionRequest> {
    let me = observation.observer();
    let roll = draw.ppm(INITIATIVE_DRAW);
    if roll < chance_ppm(INVITES, elapsed) {
        // Nobody invites a sleeper; with nobody asleep the list is unchanged (SD-Nc-6).
        let invitable: Vec<EntityId> = people_offering::<Invite>(observation)
            .into_iter()
            .filter(|person| !sleeping(observation, *person))
            .collect();
        let invitee = *pick(&invitable, draw, INVITEE_DRAW)?;
        let kind = KINDS[usize::try_from(draw.below(KINDS.len() as u64, KIND_DRAW)).ok()?];
        let kind = ActivityKind::new(kind).ok()?;
        return Some(request(me, &Invite::new(kind)).with_target(invitee));
    }
    if roll < chance_ppm(INVITES.plus(JOINS), elapsed) {
        let joinable = people_offering::<JoinGroupActivity>(observation);
        let member = *pick(&joinable, draw, JOINED_DRAW)?;
        return Some(request(me, &JoinGroupActivity {}).with_target(member));
    }
    None
}

fn pick<'a>(choices: &'a [EntityId], draw: &Draw, n: u64) -> Option<&'a EntityId> {
    if choices.is_empty() {
        return None;
    }
    choices.get(usize::try_from(draw.below(choices.len() as u64, n)).ok()?)
}
