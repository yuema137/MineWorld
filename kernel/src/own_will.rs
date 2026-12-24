//! The acts that count only because they are the actor's own choice (`DECISIONS.md` `ARC-407`).
//!
//! A statement of what the person wants, for example. The System that provides such an act says so through
//! [`System::own_will`](crate::System::own_will); a host then lets nobody make it for a person. The kernel keeps the answer and acts on
//! nothing in it.
//!
//! It is kept **beside** the [`SystemDeclaration`](crate::SystemDeclaration), never in it: a declaration is written
//! into every save and compared when one is opened, and who may choose an act says nothing about the state a save holds.

use mineworld_contracts::{Action, ActionTypeId};

/// The acts one System declares as the actor's own will, each read off its Rust type.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OwnWillActs {
    acts: Vec<ActionTypeId>,
}

impl OwnWillActs {
    /// No such act: what a System that says nothing declares.
    pub const fn none() -> Self {
        Self { acts: Vec::new() }
    }

    /// These acts, and `A`.
    #[must_use]
    pub fn with<A: Action>(mut self) -> Self {
        self.acts.push(A::ACTION_TYPE);
        self
    }

    /// The acts, in declaration order.
    pub fn acts(&self) -> &[ActionTypeId] {
        &self.acts
    }
}
