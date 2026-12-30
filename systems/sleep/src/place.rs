//! Where one may sleep (SD-Na-3): the world's list decides when it says something; otherwise this
//! pack's tag rule, narrowed to one's own home where the world says so (LT-s). The one place
//! [`SLEEPING_TAG`] is read, and the one place a refusal for the place is made.

use mineworld_contracts::{
    Action, EntityId, EntityType, PersonId, PlaceId, Rejection, RejectionCode, Tag,
};
use mineworld_kernel::WorldRead;
use mineworld_sdk::interactions::{self, Ruling};

use crate::action::Sleep;
use crate::interactions::{sleeper, terms};
use crate::stay::invited;
use crate::system::SleepSystem;

/// What a home is called in this pack's vocabulary: a place carrying this tag is one where people may
/// sleep when the world's list says nothing about it — as `consumption`'s `food` is what is eaten.
pub const SLEEPING_TAG: &str = "residential";

/// The refusal of a bed in somebody else's home, where `own_home_only` holds: the person is told why (`ARC-416`).
/// Every other refusal for the place is `PermissionDenied`. It is the same whether anybody lives there or not, so it
/// tells nobody whose home a place is.
pub const NOT_MY_HOME: RejectionCode = RejectionCode::from_static("not-my-home");

/// Whether `person` may sleep at `place`, or why not. Dispatch and both offers ask this one function,
/// so what is refused and what is said about it cannot differ.
///
/// ```text
/// a rule matches             what the rule says          the author wrote it
/// no rule, default: forbid   no                          the author forbade by default
/// no rule, default unsaid    place tagged residential,   nothing said
///                            and theirs to sleep in
/// nothing configured         place tagged residential    no configure/sleep.yaml
/// ```
///
/// *Theirs to sleep in*: anybody's, unless `own_home_only` holds for this person here; then their own
/// home, or one whose resident asked them to stay, while the invitation lasts. A person with no home and
/// no invitation sleeps, in such a world, where a rule permits it and nowhere else. Refused for this alone, the answer
/// is [`NOT_MY_HOME`]; every other no is `PermissionDenied`.
pub(crate) fn may_sleep_at(
    read: &WorldRead<'_>,
    person: EntityId,
    place: PlaceId,
) -> Result<(), Rejection> {
    match bed(read, person, place) {
        None => Err(Rejection::PermissionDenied),
        Some(Bed::Ruled) => Ok(()),
        Some(Bed::Home)
            if !terms(read, person, place).own_home_only
                || lives_at(read, person, place)
                || invited(read, person, place) =>
        {
            Ok(())
        }
        Some(Bed::Home) => Err(Rejection::System {
            code: NOT_MY_HOME,
            detail: None,
        }),
    }
}

/// What makes a place one to sleep at for a person, before asking whose home it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Bed {
    /// A rule of the world's list permits it to them.
    Ruled,
    /// The list says nothing, and the place is `residential`.
    Home,
}

/// Whether `person` could sleep at `place` if it were theirs to sleep in; [`None`] when a rule, the list's
/// default or the missing tag says no, whoever asks them to stay.
pub(crate) fn bed(read: &WorldRead<'_>, person: EntityId, place: PlaceId) -> Option<Bed> {
    match interactions::ruling::<SleepSystem>(read, place, &Sleep::ACTION_TYPE, &sleeper(person)) {
        Ruling::Rule(permitted) => permitted.then_some(Bed::Ruled),
        Ruling::Default(false) => None,
        Ruling::Default(true) | Ruling::Unconfigured => {
            residential(read, place).then_some(Bed::Home)
        }
    }
}

/// Whether `place` is `person`'s own home, as `home` recorded it; not theirs where none is recorded.
pub(crate) fn lives_at(read: &WorldRead<'_>, person: EntityId, place: PlaceId) -> bool {
    PersonId::new(person, EntityType::Person)
        .is_ok_and(|person| mineworld_home::home_of(read, person) == Some(place))
}

/// Whether `place` carries [`SLEEPING_TAG`].
fn residential(read: &WorldRead<'_>, place: PlaceId) -> bool {
    let tag = Tag::new(SLEEPING_TAG).expect("a legal tag");
    read.entity(place.entity_id())
        .is_some_and(|record| record.tags().contains(&tag))
}
