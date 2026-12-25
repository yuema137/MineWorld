//! A letter's journey: when it arrives (§3.2), and what its `delivery` Process decides at its wake (§4,
//! R1). Nothing here is decided at dispatch except `deliver_at`.

use std::collections::BTreeMap;

use mineworld_contracts::{PersonId, PlaceId, WorldTime};
use mineworld_home::home_of;
use mineworld_kernel::{Emission, KernelError, Process, WorldRead, WorldView};

use crate::codec;
use crate::component::{Mailbox, MailboxLetter};
use crate::configuration::Rules;
use crate::event::{Letter, LetterDelivered, MessageUndeliverable, Undeliverable};
use crate::judge::{living_person, location};
use crate::post::DeliveryProcess;
use crate::system::MessagesSystem;
use crate::timing::{far_arrival, local_arrival};

/// Where a letter is posted from: the sender's home, or — for a sender with none — the Place they post
/// it from, like a postmark (r6 Q10). `None` for a homeless sender with no position.
pub(crate) fn origin(world: &WorldRead<'_>, sender: PersonId) -> Option<PlaceId> {
    home_of(world, sender).or_else(|| location(world, sender).map(|at| at.place()))
}

/// When a letter from `sender` to `to`, with id `letter`, posted at `sent_at`, is put in the mailboxes:
/// local when every recipient's home is in the origin's postal area, far otherwise (§3.2).
pub(crate) fn deliver_at(
    world: &WorldRead<'_>,
    rules: &Rules,
    letter: crate::MessageId,
    to: &[PersonId],
    sent_at: WorldTime,
) -> WorldTime {
    let origin = origin(world, letter.sender());
    let local = origin.is_some_and(|origin| {
        let area = rules.area_of(origin);
        to.iter().all(|recipient| {
            home_of(world, *recipient).is_some_and(|home| rules.area_of(home) == area)
        })
    });
    if local {
        local_arrival(rules.post_hours, rules.local, sent_at)
    } else {
        far_arrival(rules.post_hours, rules.far, rules.seed, letter, sent_at)
    }
}

/// The wake at `deliver_at`: for each recipient, in the letter's order, the letter goes into their
/// home's mailbox — one entry and one `letter-delivered` per home, naming that home's recipients — or
/// back to the sender as `message-undeliverable`: `died`, `no-home`, or `mailbox-full`. `left` is
/// reserved (N6). Then the Process ends.
pub(crate) fn wake(
    world: &mut WorldView<'_, MessagesSystem>,
    process: &Process,
    rules: &Rules,
) -> Result<Vec<Emission>, KernelError> {
    let letter: Letter = codec::decode(process.state_for::<DeliveryProcess>()?).ok_or(
        KernelError::ProcessNotRunning {
            process: process.id(),
        },
    )?;
    let mut returned = Vec::new();
    let mut homes: BTreeMap<PlaceId, Vec<PersonId>> = BTreeMap::new();
    {
        let read = world.read();
        for recipient in &letter.to {
            if !living_person(&read, recipient.entity_id()) {
                returned.push((*recipient, Undeliverable::Died));
            } else if let Some(home) = home_of(&read, *recipient) {
                homes.entry(home).or_default().push(*recipient);
            } else {
                returned.push((*recipient, Undeliverable::NoHome));
            }
        }
    }
    let mut emissions = Vec::new();
    for (home, mut residents) in homes {
        let mut mailbox = world
            .read()
            .component::<Mailbox>(home.entity_id())
            .cloned()
            .unwrap_or_default();
        if mailbox.letters.len() >= usize::from(rules.mailbox_max) {
            returned.extend(residents.iter().map(|r| (*r, Undeliverable::MailboxFull)));
            continue;
        }
        residents.sort();
        mailbox.letters.push(MailboxLetter {
            id: letter.id,
            from: letter.from,
            to: letter.to.clone(),
            sent_at: letter.sent_at,
            body: letter.body.clone(),
            reply_to: letter.reply_to,
            unread_by: residents.clone(),
        });
        world.insert(home.entity_id(), mailbox)?;
        emissions.push(LetterDelivered::new(letter.id, home, residents).emission());
    }
    returned.sort_by_key(|(recipient, _)| {
        letter
            .to
            .iter()
            .position(|listed| listed == recipient)
            .unwrap_or(usize::MAX)
    });
    emissions.extend(returned.into_iter().map(|(recipient, reason)| {
        MessageUndeliverable::new(letter.id, recipient, reason).emission()
    }));
    world.end_process::<DeliveryProcess>(process.id())?;
    Ok(emissions)
}
