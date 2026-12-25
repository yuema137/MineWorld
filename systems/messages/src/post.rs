//! The world's letter rules as state: one never-woken `messages-post` Process, holding what
//! `messages-configured` declared and, where postage is above 0, the postage in economy's minor units.
//!
//! A Process rather than a component because no entity exists to carry world configuration when it is
//! seeded (calendar's precedent, `ARC-67`; notices' board, `ARC-115`). The minor-unit postage needs
//! economy's currency, which economy declares at genesis in an order this pack does not control, so the
//! process is started by whichever of `messages-configured` and economy's `currency-declared` this pack
//! reduces first; the world's messages are configured once the rules are in it.
//!
//! Also the two Process kinds: this one and `delivery`, one per letter in transit (§4, R1).

use mineworld_contracts::ProcessTypeId;
use mineworld_kernel::{Process, ProcessKind, SystemIdentity, WorldRead};
use serde::{Deserialize, Serialize};

use crate::codec;
use crate::configuration::Rules;
use crate::event::Letter;
use crate::system::MessagesSystem;

/// The kind of process the world's letter rules are, owned by [`MessagesSystem`].
pub struct PostProcess;

impl ProcessKind for PostProcess {
    const PROCESS_TYPE: ProcessTypeId = ProcessTypeId::from_static("messages-post");
    type Owner = MessagesSystem;
}

/// One letter in transit: its state is the [`Letter`]; its expected end is `deliver_at`, when
/// [`MessagesSystem`]'s `wake` decides each recipient (R1).
pub struct DeliveryProcess;

impl ProcessKind for DeliveryProcess {
    const PROCESS_TYPE: ProcessTypeId = ProcessTypeId::from_static("delivery");
    type Owner = MessagesSystem;
}

/// The currency economy declared, as far as postage needs it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CurrencySeen {
    /// Its name.
    pub name: String,
    /// Its symbol.
    pub symbol: String,
    /// Its exponent.
    pub exponent: u8,
}

/// The post's state.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostState {
    /// The world's rules; `None` until `messages-configured` is reduced.
    pub rules: Option<Rules>,
    /// Economy's currency, once declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<CurrencySeen>,
    /// The postage in minor units, once both are known; 0 when the world charges none.
    #[serde(default)]
    pub postage: u64,
}

/// The world's post process, if it has one.
pub(crate) fn post_process<'a>(world: &WorldRead<'a>) -> Option<&'a Process> {
    world.processes().find(|process| {
        *process.owner() == MessagesSystem::ID
            && *process.process_type() == PostProcess::PROCESS_TYPE
    })
}

/// The post's state, read back.
pub(crate) fn post_state(world: &WorldRead<'_>) -> Option<PostState> {
    let process = post_process(world)?;
    codec::decode(process.state_for::<PostProcess>().ok()?)
}

/// The world's rules and the postage in minor units, when messages are configured.
pub fn rules(world: &WorldRead<'_>) -> Option<(Rules, u64)> {
    let state = post_state(world)?;
    Some((state.rules?, state.postage))
}

/// The delivery Process of `letter`, with its letter, if it is in transit.
pub(crate) fn delivery_of<'a>(
    world: &WorldRead<'a>,
    letter: crate::MessageId,
) -> Option<(&'a Process, Letter)> {
    world
        .processes()
        .filter(|process| {
            *process.owner() == MessagesSystem::ID
                && *process.process_type() == DeliveryProcess::PROCESS_TYPE
        })
        .find_map(|process| {
            let held: Letter = codec::decode(process.state_for::<DeliveryProcess>().ok()?)?;
            (held.id == letter).then_some((process, held))
        })
}
