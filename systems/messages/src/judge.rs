//! The one decision `offers` and `validate` both call, so what a person is offered and what a dispatch
//! admits cannot disagree (`pr-messages-pack.md` §3: "one function for offer and dispatch").

use std::collections::BTreeSet;

use mineworld_contracts::{
    EntityId, EntityType, LifecycleState, Location, PersonId, PlaceId, Rejection, RejectionCode,
    SpatialRequirement, WorldTime,
};
use mineworld_home::home_of;
use mineworld_kernel::WorldRead;
use mineworld_presence::Presence;

use crate::MessageId;
use crate::action::{ReadMessage, SendMessage};
use crate::body::{LetterBody, judge_body};
use crate::component::{Correspondence, Mailbox, MailboxLetter};
use crate::configuration::Rules;
use crate::event::Channel;
use crate::post::rules;
use crate::timing::DAY;

/// A refusal of this pack's own, by code.
pub(crate) fn code(code: &'static str) -> Rejection {
    Rejection::System {
        code: RejectionCode::from_static(code),
        detail: None,
    }
}

/// Whether `entity` is a living Person.
pub(crate) fn living_person(world: &WorldRead<'_>, entity: EntityId) -> bool {
    world.entity(entity).is_some_and(|record| {
        record.entity_type() == EntityType::Person
            && record.lifecycle() != LifecycleState::Destroyed
    })
}

/// The actor as a living Person in a world whose messages are configured, with the rules and the
/// postage in minor units — else `NoSupportedInteraction`: there is nothing of this pack to do.
pub(crate) fn judge_actor(
    world: &WorldRead<'_>,
    actor: EntityId,
) -> Result<(PersonId, Rules, u64), Rejection> {
    if !living_person(world, actor) {
        return Err(Rejection::NoSupportedInteraction);
    }
    let person =
        PersonId::new(actor, EntityType::Person).map_err(|_| Rejection::NoSupportedInteraction)?;
    let (rules, postage) = rules(world).ok_or(Rejection::NoSupportedInteraction)?;
    Ok((person, rules, postage))
}

/// Where `person` is now, by presence.
pub(crate) fn location(world: &WorldRead<'_>, person: PersonId) -> Option<Location> {
    world
        .component::<Presence>(person.entity_id())
        .map(Presence::location)
}

/// A send the rules admit: who sends, under what rules and postage, the normalized body, the
/// recipients, and the id the letter gets.
pub(crate) struct Admitted {
    pub(crate) sender: PersonId,
    pub(crate) rules: Rules,
    pub(crate) postage: u64,
    pub(crate) body: LetterBody,
    pub(crate) id: MessageId,
}

/// How many of `held`'s send times fall in the 24 hours ending at `now`.
pub(crate) fn sent_within_day(held: Option<&Correspondence>, now: WorldTime) -> usize {
    let since = now.seconds() - DAY;
    held.map_or(0, |held| {
        held.recent.iter().filter(|at| at.seconds() > since).count()
    })
}

/// Whether `actor` may send `request` now, in §3's order: `NoSupportedInteraction`, `unknown-channel`,
/// `no-recipient`, `too-many-recipients`, `recipient-unknown`, `recipient-unreachable`,
/// `body-too-large`, `body-invalid`, `unknown-reply`, `over-daily-limit`, `cannot-pay`. Two reasons at
/// once always report the first.
///
/// # Errors
///
/// The first rule broken.
pub(crate) fn judge_send(
    world: &WorldRead<'_>,
    actor: EntityId,
    request: &SendMessage,
) -> Result<Admitted, Rejection> {
    let (sender, rules, postage) = judge_actor(world, actor)?;
    channel(request)?;
    if request.to().is_empty() {
        return Err(code("no-recipient"));
    }
    if request.to().len() > usize::from(rules.max_recipients) {
        return Err(code("too-many-recipients"));
    }
    let mut seen = BTreeSet::new();
    for recipient in request.to() {
        if !living_person(world, recipient.entity_id()) || !seen.insert(*recipient) {
            return Err(code("recipient-unknown"));
        }
    }
    if request
        .to()
        .iter()
        .any(|recipient| home_of(world, *recipient).is_none())
    {
        return Err(code("recipient-unreachable"));
    }
    let body = judge_body(request.body(), rules.max_body_bytes)?;
    let held = world.component::<Correspondence>(actor);
    if let Some(answered) = request.reply_to()
        && !held.is_some_and(|held| held.unanswered.contains(&answered))
    {
        return Err(code("unknown-reply"));
    }
    if sent_within_day(held, world.at()) >= usize::from(rules.per_day) {
        return Err(code("over-daily-limit"));
    }
    if postage > 0 && mineworld_economy::balance(world, actor) < postage {
        return Err(code("cannot-pay"));
    }
    let id = MessageId::new(sender, held.map_or(0, |held| held.issued) + 1);
    Ok(Admitted {
        sender,
        rules,
        postage,
        body,
        id,
    })
}

/// The channel the request names, if r1 has it — else `unknown-channel`.
fn channel(request: &SendMessage) -> Result<Channel, Rejection> {
    match request.channel().as_str() {
        "letter" => Ok(Channel::Letter),
        _ => Err(code("unknown-channel")),
    }
}

/// What reading requires of space: being at one's own home (ruling Q4).
pub(crate) const fn read_requirement(home: PlaceId) -> SpatialRequirement {
    SpatialRequirement::at_place(home)
}

/// The letter `reader` may read: one in their home's mailbox, addressed to them and unread by them —
/// else `no-such-letter` (which says nothing about anyone else's letters). Then the reader must be at
/// home: the contract's one evaluation answers `TooFarAway` (or `PreconditionFailed` for a reader with
/// no position).
///
/// # Errors
///
/// The first rule broken.
pub(crate) fn judge_read(
    world: &WorldRead<'_>,
    actor: EntityId,
    request: &ReadMessage,
) -> Result<(PersonId, PlaceId, MailboxLetter), Rejection> {
    let (reader, _, _) = judge_actor(world, actor)?;
    let home = home_of(world, reader).ok_or_else(|| code("no-such-letter"))?;
    let letter = waiting_for(world, home, reader)
        .find(|letter| letter.id == request.id())
        .cloned()
        .ok_or_else(|| code("no-such-letter"))?;
    let here = location(world, reader).ok_or(Rejection::PreconditionFailed)?;
    read_requirement(home).evaluate(&here, None, true)?;
    Ok((reader, home, letter))
}

/// The letters in `home`'s mailbox that `reader` has not read yet, in delivery order.
pub(crate) fn waiting_for<'a>(
    world: &WorldRead<'a>,
    home: PlaceId,
    reader: PersonId,
) -> impl Iterator<Item = &'a MailboxLetter> {
    world
        .component::<Mailbox>(home.entity_id())
        .into_iter()
        .flat_map(|mailbox| mailbox.letters.iter())
        .filter(move |letter| letter.unread_by.contains(&reader))
}
