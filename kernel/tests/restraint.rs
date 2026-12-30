//! A System may refuse a person's act, whoever provides it (`ARC-414`; `pr-asleep-acts.md` AC-AA-10), from outside the
//! kernel: a shop's bell, an oath of silence, a guard at the bell. None of them knows another.
//!
//! ```text
//! refused      the named person, the named act, the restraining System's own reason; nothing recorded
//! not refused  other people, other acts; and everything while that System is disabled
//! two          the first in registration order answers, for dispatch and for whoever asks beforehand
//! before       the provider is not asked about a restrained request; a request nobody provides is unavailable as ever
//! told         which Systems restrain, a disabled one included; a save holds none of it
//! ```

use mineworld_contracts::{
    Action, ActionId, ActionIntent, ActionRecord, ActionResult, ActionTypeId, EntityId, EntityKey,
    EntityType, Rejection, RejectionCode, SystemId, WorldTime,
};
use mineworld_kernel::{
    Emission, KernelError, Restrains, System, SystemDeclaration, SystemIdentity, SystemVersion,
    World, WorldRead, WorldView,
};
use serde::{Deserialize, Serialize};

const NOW: WorldTime = WorldTime::from_seconds(4_321);

/// Provides `ring` and `polish`, and refuses `polish` to everybody itself.
struct Bell;

impl SystemIdentity for Bell {
    const ID: SystemId = SystemId::from_static("bell");
}

#[derive(Serialize, Deserialize)]
struct Ring;

impl Action for Ring {
    const ACTION_TYPE: ActionTypeId = ActionTypeId::from_static("ring");
    const OWNER: SystemId = Bell::ID;
}

#[derive(Serialize, Deserialize)]
struct Polish;

impl Action for Polish {
    const ACTION_TYPE: ActionTypeId = ActionTypeId::from_static("polish");
    const OWNER: SystemId = Bell::ID;
}

impl System for Bell {
    const VERSION: SystemVersion = SystemVersion::new(1);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .providing::<Ring>()
            .providing::<Polish>()
    }

    fn validate(&self, _: &WorldRead<'_>, intent: &ActionIntent) -> Result<(), Rejection> {
        if *intent.action_type() == Polish::ACTION_TYPE {
            return Err(Rejection::Busy);
        }
        Ok(())
    }

    fn resolve(
        &self,
        _: &mut WorldView<'_, Self>,
        _: &ActionIntent,
    ) -> Result<Vec<Emission>, KernelError> {
        Ok(Vec::new())
    }
}

/// Refuses one person the acts it lists, for `WHY`.
struct Vow<const GUARD: bool> {
    who: EntityId,
    acts: Vec<ActionTypeId>,
}

impl<const GUARD: bool> Vow<GUARD> {
    const WHY: &'static str = if GUARD { "guarded" } else { "sworn-to-silence" };

    fn reason() -> Rejection {
        Rejection::System {
            code: RejectionCode::from_static(Self::WHY),
            detail: None,
        }
    }
}

impl<const GUARD: bool> SystemIdentity for Vow<GUARD> {
    const ID: SystemId = SystemId::from_static(if GUARD { "guard" } else { "vow" });
}

impl<const GUARD: bool> System for Vow<GUARD> {
    const VERSION: SystemVersion = SystemVersion::new(1);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
    }

    fn restraint(&self) -> Option<&dyn Restrains> {
        Some(self)
    }
}

impl<const GUARD: bool> Restrains for Vow<GUARD> {
    fn restrains(
        &self,
        _: &WorldRead<'_>,
        actor: EntityId,
        action: &ActionTypeId,
    ) -> Result<(), Rejection> {
        if actor == self.who && self.acts.contains(action) {
            return Err(Self::reason());
        }
        Ok(())
    }
}

fn act<A: Action>(world: &mut World, actor: EntityId) -> ActionResult {
    let intent = ActionIntent::new(
        ActionId::from_raw(1),
        actor,
        ActionRecord::new::<A>(Vec::new()),
        NOW,
    );
    let done = world.dispatch(&intent, NOW).expect("answers");
    assert!(done.events().is_empty());
    done.result().clone()
}

fn accepted() -> ActionResult {
    ActionResult::Accepted { events: Vec::new() }
}

/// Two people, and the bell installed first: a restraint reaches acts of a System that joined before it.
fn hall() -> (World, EntityId, EntityId) {
    let mut world = World::new();
    world.install(Bell).expect("installs");
    let [one, other] = ["one", "other"].map(|name| {
        world
            .create_entity(EntityKey::new(name).expect("a key"), EntityType::Person)
            .expect("created")
    });
    (world, one, other)
}

#[test]
fn one_person_is_refused_one_act_of_another_system_and_nothing_else_changes() {
    let (mut world, sworn, other) = hall();
    world
        .install(Vow::<false> {
            who: sworn,
            acts: vec![Ring::ACTION_TYPE],
        })
        .expect("installs");
    let reason = Vow::<false>::reason();
    assert_eq!(
        world.restrained(sworn, &Ring::ACTION_TYPE),
        Some((Vow::<false>::ID, reason.clone()))
    );
    assert_eq!(
        act::<Ring>(&mut world, sworn),
        ActionResult::Rejected(reason)
    );
    assert_eq!(act::<Ring>(&mut world, other), accepted());
    assert_eq!(world.restrained(other, &Ring::ACTION_TYPE), None);
    assert_eq!(
        act::<Polish>(&mut world, sworn),
        ActionResult::Rejected(Rejection::Busy),
        "an act that is not restrained is the provider's to judge"
    );

    world.disable(&Vow::<false>::ID).expect("disables");
    assert_eq!(world.restrained(sworn, &Ring::ACTION_TYPE), None);
    assert_eq!(
        act::<Ring>(&mut world, sworn),
        accepted(),
        "a disabled System is not asked"
    );
    world.enable(&Vow::<false>::ID).expect("enables");
    assert!(world.restrained(sworn, &Ring::ACTION_TYPE).is_some());
}

/// The second is asked when the first lets the act pass; where both refuse, the first installed answers.
#[test]
fn every_restraining_system_is_asked_and_the_first_refusal_stands() {
    let (mut world, person, _) = hall();
    world
        .install(Vow::<true> {
            who: person,
            acts: vec![Polish::ACTION_TYPE],
        })
        .expect("installs");
    world
        .install(Vow::<false> {
            who: person,
            acts: vec![Polish::ACTION_TYPE, Ring::ACTION_TYPE],
        })
        .expect("installs");
    for (action, by, reason) in [
        (Polish::ACTION_TYPE, Vow::<true>::ID, Vow::<true>::reason()),
        (Ring::ACTION_TYPE, Vow::<false>::ID, Vow::<false>::reason()),
    ] {
        assert_eq!(
            world.restrained(person, &action),
            Some((by, reason)),
            "{action:?}"
        );
    }
    assert_eq!(
        act::<Polish>(&mut world, person),
        ActionResult::Rejected(Vow::<true>::reason()),
        "before the provider's own `Busy`"
    );
    assert_eq!(
        act::<Ring>(&mut world, person),
        ActionResult::Rejected(Vow::<false>::reason())
    );
}

/// An act that no enabled System provides is unavailable as in a world where nobody restrains (`INV-10`).
#[test]
fn a_request_nobody_provides_is_unavailable_whoever_restrains() {
    let (mut world, person, _) = hall();
    world
        .install(Vow::<false> {
            who: person,
            acts: vec![Ring::ACTION_TYPE],
        })
        .expect("installs");
    world.disable(&Bell::ID).expect("disables");
    assert_eq!(act::<Ring>(&mut world, person), ActionResult::Unavailable);
}

#[test]
fn which_systems_restrain_is_told_and_kept_out_of_the_composition() {
    let (mut world, person, _) = hall();
    world
        .install(Vow::<true> {
            who: person,
            acts: Vec::new(),
        })
        .expect("installs");
    world.disable(&Vow::<true>::ID).expect("disables");
    let told: Vec<&SystemId> = world.systems().restraining().collect();
    assert_eq!(told, [&Vow::<true>::ID]);
    let composition = serde_json::to_string(&world.composition()).expect("encodes");
    assert!(!composition.contains("restrain"), "{composition}");
}
