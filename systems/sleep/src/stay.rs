//! Being asked to stay the night (LT-s §3.2, `ARC-416`): who may ask whom, until when, and what guest and
//! host then hold (r4: each sees that it stands, and nobody else does).
//!
//! Only where `own_home_only` is in force for the host: anywhere else a guest needs nobody's word. The
//! host asks at home, face to face; the invitation is for that place and lasts until the next morning.
//! Nothing is time-driven: whether one still holds is a comparison with now.

use mineworld_contracts::{
    ActionIntent, EntityId, EntityType, Event, PersonId, PlaceId, Rejection, SpatialRequirement,
};
use mineworld_kernel::{Emission, WorldRead};
use mineworld_presence::Offer;
use mineworld_sdk::interactions;

use crate::action::InviteToStay;
use crate::codec;
use crate::component::{Asleep, SentStay, SentStays, StayInvitation, StayInvitations};
use crate::event::InvitedToStay;
use crate::interactions::{guest_and_host, terms};
use crate::offer::morning_after;
use crate::place::{bed, lives_at};
use crate::system::{SleepSystem, living_person, located};

/// What asking a guest to stay needs of space: that they are here.
pub(crate) const REQUIREMENT: SpatialRequirement = SpatialRequirement::same_place();

/// Whether `host` may ask `guest` to stay where the host stands, checked in this order after decoding; the
/// fact to state when they may.
///
/// ```text
/// 2 host and guest are two living Persons                       NoSupportedInteraction
/// - the host is awake                                          Busy
/// 3 the host is somewhere, and own_home_only holds for them     NoSupportedInteraction
/// 4 the host lives there                                        PermissionDenied
/// 5 the guest is there too                                      TooFarAway
/// - the guest is awake: asked here, so only who is in the same place learns it   Busy
/// 6 the guest does not live there                               NoSupportedInteraction
/// - an invitation would give the guest a bed there               NoSupportedInteraction
/// ```
pub(crate) fn may_invite(
    read: &WorldRead<'_>,
    host: EntityId,
    guest: Option<EntityId>,
) -> Result<InvitedToStay, Rejection> {
    let guest = guest
        .filter(|guest| *guest != host)
        .ok_or(Rejection::NoSupportedInteraction)?;
    if !living_person(read, host) || !living_person(read, guest) {
        return Err(Rejection::NoSupportedInteraction);
    }
    if read.has_component::<Asleep>(host) {
        return Err(Rejection::Busy);
    }
    let here = located(read, host).ok_or(Rejection::NoSupportedInteraction)?;
    let terms = terms(read, host, here);
    if !terms.own_home_only {
        return Err(Rejection::NoSupportedInteraction);
    }
    if !lives_at(read, host, here) {
        return Err(Rejection::PermissionDenied);
    }
    if located(read, guest) != Some(here) {
        return Err(Rejection::TooFarAway);
    }
    if read.has_component::<Asleep>(guest) {
        return Err(Rejection::Busy);
    }
    if lives_at(read, guest, here) || bed(read, guest, here).is_none() {
        return Err(Rejection::NoSupportedInteraction);
    }
    let person = |entity| {
        PersonId::new(entity, EntityType::Person).map_err(|_| Rejection::NoSupportedInteraction)
    };
    Ok(InvitedToStay::new(
        person(host)?,
        person(guest)?,
        here,
        morning_after(read.at(), &terms),
    ))
}

/// `invite-to-stay`, checked as [`may_invite`] checks it.
pub(crate) fn asked(
    read: &WorldRead<'_>,
    intent: &ActionIntent,
) -> Result<InvitedToStay, Rejection> {
    let _: InviteToStay =
        codec::action_payload(intent.payload()).map_err(|_| Rejection::PreconditionFailed)?;
    may_invite(read, intent.actor(), intent.target())
}

/// `invited` as a fact, to host and guest alone; a world's list may make it biographical and nothing else.
pub(crate) fn emission(read: &WorldRead<'_>, invited: &InvitedToStay) -> Emission {
    let (host, guest) = (invited.host().entity_id(), invited.guest().entity_id());
    let audience = interactions::consequence::<SleepSystem>(
        read,
        Some(invited.place()),
        &InvitedToStay::EVENT_TYPE,
        &guest_and_host(host, guest),
        mineworld_contracts::Visibility::Participants,
    )
    .visibility;
    Emission::new::<InvitedToStay>(codec::encode(invited), audience)
        .about(vec![guest])
        .with_participants(vec![host, guest])
        .at_place(invited.place())
}

/// The offer to ask `guest` to stay: complete exactly when [`may_invite`] would accept it, and otherwise
/// not listed at all. A refused one would be on every person in every room.
pub(crate) fn offer(read: &WorldRead<'_>, host: EntityId, guest: EntityId) -> Vec<Offer> {
    may_invite(read, host, Some(guest))
        .map(|_| Offer::complete(&InviteToStay {}, REQUIREMENT).expect("invite-to-stay encodes"))
        .into_iter()
        .collect()
}

/// The guest's invitations after `invited`: one for each host and place, the newest, and none that has ended.
pub(crate) fn received(
    held: Option<&StayInvitations>,
    invited: &InvitedToStay,
    now: mineworld_contracts::WorldTime,
) -> StayInvitations {
    let mut stays: Vec<StayInvitation> = held
        .into_iter()
        .flat_map(|held| held.in_force(now))
        .filter(|stay| (stay.host(), stay.place()) != (invited.host(), invited.place()))
        .copied()
        .collect();
    stays.push(StayInvitation::new(
        invited.place(),
        invited.host(),
        invited.until(),
    ));
    StayInvitations::new(stays)
}

/// The host's invitations after `invited`: one for each guest and place, the newest, and none that has ended.
pub(crate) fn sent(
    held: Option<&SentStays>,
    invited: &InvitedToStay,
    now: mineworld_contracts::WorldTime,
) -> SentStays {
    let mut sent: Vec<SentStay> = held
        .into_iter()
        .flat_map(|held| held.in_force(now))
        .filter(|stay| (stay.guest(), stay.place()) != (invited.guest(), invited.place()))
        .copied()
        .collect();
    sent.push(SentStay::new(
        invited.guest(),
        invited.place(),
        invited.until(),
    ));
    SentStays::new(sent)
}

/// Whether an invitation to stay at `place` stands for `person` now.
pub(crate) fn invited(read: &WorldRead<'_>, person: EntityId, place: PlaceId) -> bool {
    read.component::<StayInvitations>(person)
        .is_some_and(|held| held.in_force(read.at()).any(|stay| stay.place() == place))
}
