//! The reductions: the only writes of [`Correspondence`], of the post, and — with the wake — of
//! [`Mailbox`] (`pr-messages-pack.md` §4, §8). Each is called from [`MessagesSystem`]'s `react`.

use mineworld_contracts::{EntityType, Event, EventTypeId, Rejection, SystemId};
use mineworld_home::home_of;
use mineworld_kernel::{KernelError, Process, ProcessStart, WorldRead, WorldView};

use crate::MessageId;
use crate::codec;
use crate::component::{Correspondence, Mailbox, UNANSWERED_MAX};
use crate::configuration::Rules;
use crate::event::{Letter, MessageRead, MessagesConfigured};
use crate::judge::code;
use crate::post::{PostProcess, PostState, post_process, post_state};
use crate::system::{MessagesSystem, refused, refused_with};
use crate::timing::DAY;

/// The economy system, whose declared components tell whether it is in the world.
const ECONOMY: SystemId = SystemId::from_static("economy");

/// Whether the economy system is in this world: it declares the components it owns.
fn economy_installed(read: &WorldRead<'_>) -> bool {
    read.component_declarations()
        .any(|declaration| *declaration.owner() == ECONOMY)
}

/// `messages-configured`: the rules into the post, once, after the composition checks for postage
/// (`postage-needs-economy`, `postage-payee-missing`).
pub(crate) fn configure(
    world: &mut WorldView<'_, MessagesSystem>,
    rules: Rules,
) -> Result<(), KernelError> {
    let kind = MessagesConfigured::EVENT_TYPE;
    let read = world.read();
    if post_state(&read).is_some_and(|state| state.rules.is_some()) {
        return Err(refused(kind, code("messages-configured-twice")));
    }
    if !rules.postage.amount.is_zero() {
        if !economy_installed(&read) {
            return Err(refused_with(
                kind,
                "postage-needs-economy",
                "a postage above 0 is paid through economy, which this world does not enable"
                    .to_owned(),
            ));
        }
        let payee_is_organization = rules.payee.is_some_and(|payee| {
            read.entity(payee.entity_id())
                .is_some_and(|record| record.entity_type() == EntityType::Organization)
        });
        if !payee_is_organization {
            return Err(refused_with(
                kind,
                "postage-payee-missing",
                "a postage above 0 needs postage_payee, an Organization of this world".to_owned(),
            ));
        }
    }
    update_post(world, &kind, |state| state.rules = Some(rules))
}

/// Starts the post with `change` applied, or applies `change` to it; then, once both the rules and the
/// currency are known, the postage in minor units (`postage-currency-mismatch` when the currency is not
/// the one economy declared, or the amount has more decimals than it).
pub(crate) fn update_post(
    world: &mut WorldView<'_, MessagesSystem>,
    kind: &EventTypeId,
    change: impl FnOnce(&mut PostState),
) -> Result<(), KernelError> {
    let (process, mut state) = {
        let read = world.read();
        (
            post_process(&read).map(Process::id),
            post_state(&read).unwrap_or_default(),
        )
    };
    change(&mut state);
    if let (Some(rules), Some(currency)) = (&state.rules, &state.currency)
        && !rules.postage.amount.is_zero()
    {
        let named = rules.postage.currency.as_deref();
        let matches =
            named == Some(currency.name.as_str()) || named == Some(currency.symbol.as_str());
        state.postage = rules
            .postage
            .amount
            .in_minor_units(currency.exponent)
            .filter(|_| matches)
            .ok_or_else(|| {
                refused_with(
                    kind.clone(),
                    "postage-currency-mismatch",
                    format!(
                        "letter.postage names {named:?}; economy declares {} ({}) with {} decimals",
                        currency.name, currency.symbol, currency.exponent
                    ),
                )
            })?;
    }
    match process {
        Some(id) => world.set_process_state::<PostProcess>(id, codec::encode(&state)),
        None => world
            .start_process(
                ProcessStart::<PostProcess>::new(codec::encode(&state)).uninterruptible(),
            )
            .map(|_| ()),
    }
}

/// The first fact naming `letter` advances its sender's `issued` to it; any other id is refused, so no
/// `(sender, n)` is ever reused (F2).
pub(crate) fn issue(
    world: &mut WorldView<'_, MessagesSystem>,
    kind: &EventTypeId,
    letter: MessageId,
) -> Result<(), KernelError> {
    let sender = letter.sender().entity_id();
    let mut held = world
        .read()
        .component::<Correspondence>(sender)
        .cloned()
        .unwrap_or_default();
    if letter.n() != held.issued + 1 {
        return Err(refused(kind.clone(), Rejection::PreconditionFailed));
    }
    held.issued = letter.n();
    world.insert(sender, held)?;
    Ok(())
}

/// `message-sent` into the sender's [`Correspondence`]: its id must be issued, its send time is counted
/// (times older than a day dropped), and the letter it answers leaves `unanswered`.
pub(crate) fn sent(
    world: &mut WorldView<'_, MessagesSystem>,
    kind: &EventTypeId,
    letter: &Letter,
) -> Result<(), KernelError> {
    let sender = letter.from.entity_id();
    let mut held = world
        .read()
        .component::<Correspondence>(sender)
        .cloned()
        .unwrap_or_default();
    if letter.id.sender() != letter.from || letter.id.n() != held.issued {
        return Err(refused(kind.clone(), Rejection::PreconditionFailed));
    }
    let since = letter.sent_at.seconds() - DAY;
    held.recent.retain(|at| at.seconds() > since);
    held.recent.push(letter.sent_at);
    if let Some(answered) = letter.reply_to {
        held.unanswered.retain(|id| *id != answered);
    }
    world.insert(sender, held)?;
    Ok(())
}

/// `message-read`: the reader leaves the letter's `unread_by` in their home's mailbox (the letter leaves
/// with the last of them), and the letter joins the reader's `unanswered`, the oldest dropped past
/// [`UNANSWERED_MAX`].
pub(crate) fn read(
    world: &mut WorldView<'_, MessagesSystem>,
    kind: &EventTypeId,
    read: &MessageRead,
) -> Result<(), KernelError> {
    let reader = read.reader;
    let (home, mut mailbox, mut held) = {
        let view = world.read();
        let home =
            home_of(&view, reader).ok_or_else(|| refused(kind.clone(), code("no-such-letter")))?;
        (
            home,
            view.component::<Mailbox>(home.entity_id())
                .cloned()
                .unwrap_or_default(),
            view.component::<Correspondence>(reader.entity_id())
                .cloned()
                .unwrap_or_default(),
        )
    };
    let index = mailbox
        .letters
        .iter()
        .position(|letter| letter.id == read.id && letter.unread_by.contains(&reader))
        .ok_or_else(|| refused(kind.clone(), code("no-such-letter")))?;
    mailbox.letters[index]
        .unread_by
        .retain(|who| *who != reader);
    if mailbox.letters[index].unread_by.is_empty() {
        mailbox.letters.remove(index);
    }
    world.insert(home.entity_id(), mailbox)?;
    if !held.unanswered.contains(&read.id) {
        held.unanswered.push(read.id);
    }
    if held.unanswered.len() > UNANSWERED_MAX {
        let excess = held.unanswered.len() - UNANSWERED_MAX;
        held.unanswered.drain(..excess);
    }
    world.insert(reader.entity_id(), held)?;
    Ok(())
}
