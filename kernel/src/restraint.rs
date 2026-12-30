//! A System may refuse a person's act, whoever provides the act (`DECISIONS.md` `ARC-414`).
//!
//! What somebody may do depends on more than the pack that provides the act: whoever lies unconscious can do nothing, and
//! no shop knows of it. The System that owns such a state says so once, through [`System::restraint`]
//! (crate::System::restraint), and it holds for every act, also one of a pack that has never heard of it.
//!
//! ```text
//! dispatch     asks after it has found the provider and before the provider's `validate`
//! an offer     whoever lists offers asks World::restrained, so an offer and a request cannot disagree
//! ```
//!
//! The kernel learns *that* a System refuses and passes on its reason. Why is the System's own.

use mineworld_contracts::{ActionTypeId, EntityId, Rejection};

use crate::view::WorldRead;

/// A System that may refuse a person's act.
///
/// It can only refuse. It sees the actor and the type of the act, not the payload and not the target: what may be done
/// *to* somebody is the question of the pack that provides the act.
///
/// **What it must keep to**, because the kernel cannot check it:
///
/// - Whatever it refuses ends without an act of that person: by a process with an end, or by a fact that somebody else can
///   cause. Each restraining pack tests this with every act refused, also across a restart.
/// - Its reason is a code of its own ([`Rejection::System`]), never a bare `Unavailable`; it words it too
///   (`SystemPack::word_refusal`).
/// - It raises its [`VERSION`](crate::System::VERSION) when it begins, stops or changes what it restrains: no save shows it.
pub trait Restrains {
    /// Whether `actor` may make an act of this type now. Pure: the answer depends on the arguments alone.
    ///
    /// # Errors
    ///
    /// The refusal, with this System's own code.
    fn restrains(
        &self,
        world: &WorldRead<'_>,
        actor: EntityId,
        action: &ActionTypeId,
    ) -> Result<(), Rejection>;
}
