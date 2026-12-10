//! Postage (`pr-messages-pack.md` §3.3, ruling Q7): `messages` asks with `postage-requested`, and
//! economy — the only mover of money — settles in the same dispatch cascade and answers.
//!
//! ```text
//! hears   postage-requested { letter, payer, payee, amount }   messages' fact, decoded through its
//!                                                              published type (ARC-28), from
//!                                                              mineworld-messages-postage
//! emits   money-transferred  payer → payee                     Entities{payer, payee}, never public:
//!                                                              the amount would reveal a letter
//!         postage-paid { letter }                              Entities{payer}
//!         postage-refused { letter, reason }                   Entities{payer}, when it cannot pay
//! ```
//!
//! A world whose postage is 0 never states `postage-requested`, so nothing here runs in it.

use std::collections::BTreeSet;

use mineworld_contracts::{Event, EventSchemaVersion, EventTypeId, SystemId, Visibility};
use mineworld_kernel::{Emission, SystemIdentity, WorldRead};
use mineworld_messages_postage::{MessageId, PostageRequested};
use serde::{Deserialize, Serialize};

use crate::codec;
use crate::money::{admit_payment, pay};
use crate::system::EconomySystem;

/// Economy paid a letter's postage: the `money-transferred` beside it moved the money.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostagePaid {
    letter: MessageId,
}

impl Event for PostagePaid {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("postage-paid");
    const OWNER: SystemId = EconomySystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl PostagePaid {
    /// The letter whose postage was paid.
    pub const fn letter(&self) -> MessageId {
        self.letter
    }
}

/// Why economy could not pay a postage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PostageRefusal {
    /// The payment is not one economy makes: the payer holds less, or the payee cannot be paid.
    CannotPay,
}

/// Economy could not pay a letter's postage: nothing moved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostageRefused {
    letter: MessageId,
    reason: PostageRefusal,
}

impl Event for PostageRefused {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("postage-refused");
    const OWNER: SystemId = EconomySystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl PostageRefused {
    /// The letter whose postage was refused.
    pub const fn letter(&self) -> MessageId {
        self.letter
    }

    /// Why.
    pub const fn reason(&self) -> PostageRefusal {
        self.reason
    }
}

/// The answer to a `postage-requested`, in the same cascade: the payment and `postage-paid` when
/// economy makes it ([`admit_payment`]), else `postage-refused` and nothing moves.
pub(crate) fn answer(world: &WorldRead<'_>, request: &PostageRequested) -> Vec<Emission> {
    let payer = request.payer().entity_id();
    let payee = request.payee().entity_id();
    let to_payer = || Visibility::Entities(BTreeSet::from([payer]));
    if admit_payment(world, payer, payee, request.amount()).is_ok() {
        let moved = pay(
            world,
            payer,
            payee,
            request.amount(),
            Visibility::Entities(BTreeSet::from([payer, payee])),
        )
        .expect("admitted a moment ago");
        let paid = PostagePaid {
            letter: request.letter(),
        };
        return vec![
            moved,
            Emission::new::<PostagePaid>(codec::encode(&paid), to_payer())
                .about(vec![payer])
                .with_participants(vec![payer]),
        ];
    }
    let refused = PostageRefused {
        letter: request.letter(),
        reason: PostageRefusal::CannotPay,
    };
    vec![
        Emission::new::<PostageRefused>(codec::encode(&refused), to_payer())
            .about(vec![payer])
            .with_participants(vec![payer]),
    ]
}
