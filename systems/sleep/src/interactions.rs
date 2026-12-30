//! This pack's section of the World's Interaction List (`docs/DECISIONS.md` `ARC-63`, `ARC-65`;
//! `configure/sleep.yaml`).
//!
//! ```yaml
//! rules:
//!   - { action: sleep, place: bench, effect: permit }      # `bench` defined in configure/classes.yaml
//!   - { action: sleep, actor: guest, effect: forbid }
//! parameters:
//!   - { woken_by_talk: false, longest_minutes: 600 }
//!   - { own_home_only: true }
//! consequences:
//!   - { fact: fell-asleep, audience: participants }
//! ```
//!
//! ```text
//! rule         sleep         actor = the sleeper, place = where they are; regional. When no rule
//!                            matches and the list does not say `default: forbid`, the pack's own rule
//!                            decides: a place tagged `residential` (src/place.rs). `wake` is not a
//!                            section action: getting up is never forbidden. `sleep-until` is not one
//!                            either: it is `sleep` with an exact alarm, so every `sleep` rule governs
//!                            it (pr-nightlife N2-I1, F8)
//! parameters   woken_by_talk      whether being spoken to wakes a sleeper, default true
//!              longest_minutes    the most `for` may be, 60 … 840, default 840; also the furthest
//!                                 `sleep-until`'s `at` may lie ahead, in minutes
//!              shortest_minutes   the fewest `for` may be, 15 … 120, default 15; also the nearest
//!                                 `sleep-until`'s `at` may lie ahead, in minutes
//!              morning_minute     the morning `sleep-until` is offered for, as a minute of the day,
//!                                 0 … 1439, default 420 (07:00)
//!              own_home_only      whether a `residential` place no rule decides is slept in only by
//!                                 those whose home it is, default false. True anywhere needs `home`
//!                                 enabled ([`requires`](InteractionSection::requires)). It narrows
//!                                 the tag rule, never a rule of the list, and never a person
//!                                 overcome by sleep, who falls asleep where they are (Q-PS-6)
//!              perceives_while_asleep   whether a sleeper learns what goes on around them, default false
//!                                 (`ARC-408`, src/closes.rs). Decided once, when they fall asleep
//!              gets_up_by         the kinds of act that a sleeper by choice may make and that get them up, default
//!                                 [walk-to, move, talk] (`ARC-414`, src/restraint.rs). A written list replaces it
//! facts        fell-asleep   audience place → participants, biography configurable (off)
//!              woke          audience place → participants, biography configurable (off)
//!              invited-to-stay   audience participants alone, biography configurable (off); its
//!                            actor is the host, its target the guest. `invite-to-stay` is not a
//!                            section action: who may ask is whose home it is (src/stay.rs)
//! ```

use mineworld_contracts::{
    Action, ComponentSchemaVersion, ComponentTypeId, EntityId, Event, EventSchemaVersion,
    EventTypeId, PlaceId, SystemId, Visibility,
};
use mineworld_home::HomeSystem;
use mineworld_kernel::{SystemIdentity, WorldRead};
use mineworld_sdk::interactions::{
    self, ActionDecl, Audience, FactDecl, InteractionSection, Position, Resolved, Role, Roles,
    Section,
};

use crate::action::Sleep;
use crate::codec;
use crate::event::{FellAsleep, InvitedToStay, Woke};
use crate::gets_up_by::{EachOnce, GetsUpBy};
use crate::system::SleepSystem;

mineworld_sdk::parameters! {
    /// What a world may choose about sleep.
    pub struct SleepParameters, partial SleepPartial {
        /// Whether being spoken to wakes a sleeper.
        woken_by_talk: bool = true, false ..= true;
        /// The most minutes one may ask to sleep: an upper bound, not a norm.
        longest_minutes: u16 = 840, 60 ..= 840;
        /// The fewest minutes one may ask to sleep: a nap.
        shortest_minutes: u16 = 15, 15 ..= 120;
        /// The morning a sleeper is offered to sleep until, as a minute of the day (0 is midnight, 420 is
        /// 07:00): the first such instant more than `shortest_minutes` ahead.
        morning_minute: u16 = 420, 0 ..= 1439;
        /// Whether a residential place may be slept in only by the people whose home it is. A rule about
        /// `sleep` decides before this does.
        own_home_only: bool = false, false ..= true;
        /// Whether a sleeper goes on learning what happens around them, as somebody awake there would. Decided when
        /// they fall asleep, for that whole sleep. What happens to them or is addressed to them they always learn.
        perceives_while_asleep: bool = false, false ..= true;
        /// The kinds of act that somebody asleep by choice may make, and that get them up; every other act waits until
        /// they wake. A list written here replaces the default. A sleeper wakes when they set out, speak or are somewhere
        /// else, so an act that says nothing and moves nobody would be done asleep: it belongs on no list.
        gets_up_by: GetsUpBy = GetsUpBy::default(), EachOnce;
    }
}

/// The roles a `sleep` rule, a parameter entry and both facts may name.
const ROLES: &[Role] = &[Role::Actor, Role::Place];

/// Where a role is found in either fact's envelope: the sleeper is its one participant.
const FACT_ROLES: &[(Role, Position)] = &[
    (Role::Actor, Position::Participant(0)),
    (Role::Place, Position::Place),
];

/// Where a role is found in `invited-to-stay`'s envelope: the host asks, the guest is asked.
const INVITED_ROLES: &[(Role, Position)] = &[
    (Role::Actor, Position::Participant(0)),
    (Role::Target, Position::Participant(1)),
    (Role::Place, Position::Place),
];

impl InteractionSection for SleepSystem {
    type Parameters = SleepParameters;
    type Knobs = ();
    const CONFIGURED: EventTypeId = EventTypeId::from_static("sleep-interactions-configured");
    const COMPONENT: ComponentTypeId = ComponentTypeId::from_static("sleep-interactions");
    // 2 since `morning_minute` (pr-nightlife N2-I2): the encoding of the resolved section gained a field,
    // so a save configured before it is refused at resume by name (N2-I14, `ARC-370`'s precedent).
    // 3 since `own_home_only` (LT-s), for the same reason.
    // 4 since `perceives_while_asleep` and `gets_up_by` (G-29), for the same reason.
    const CONFIGURED_SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(4);
    const COMPONENT_SCHEMA_VERSION: ComponentSchemaVersion = ComponentSchemaVersion::new(4);
    const ACTIONS: &'static [ActionDecl] = &[ActionDecl {
        action: Sleep::ACTION_TYPE,
        roles: ROLES,
        regional: true,
    }];
    const FACTS: &'static [FactDecl] = &[
        FactDecl {
            fact: FellAsleep::EVENT_TYPE,
            roles: FACT_ROLES,
            default_audience: Audience::Place,
            narrowest: Audience::Participants,
            biography_configurable: true,
        },
        FactDecl {
            fact: Woke::EVENT_TYPE,
            roles: FACT_ROLES,
            default_audience: Audience::Place,
            narrowest: Audience::Participants,
            biography_configurable: true,
        },
        FactDecl {
            fact: InvitedToStay::EVENT_TYPE,
            roles: INVITED_ROLES,
            default_audience: Audience::Participants,
            narrowest: Audience::Participants,
            biography_configurable: true,
        },
    ];
    const PARAMETER_ROLES: &'static [Role] = ROLES;

    /// `home` when `own_home_only: true` is written anywhere, a region included: without it nobody has a
    /// home, and the parameter would forbid every bed in silence. The loader refuses the world by name.
    fn requires(section: &Section<Self>) -> Vec<SystemId> {
        let own_home_only = std::iter::once(&section.entries)
            .chain(section.regions.values())
            .flat_map(|entries| &entries.parameters)
            .any(|entry| entry.fields.own_home_only == Some(true));
        if own_home_only {
            vec![HomeSystem::ID]
        } else {
            Vec::new()
        }
    }

    fn encode(resolved: &Resolved<Self>) -> Vec<u8> {
        codec::encode(resolved)
    }

    fn decode(payload: &[u8]) -> Result<Resolved<Self>, String> {
        serde_json::from_slice(payload).map_err(|error| error.to_string())
    }
}

/// The roles of a sleeper's request or fact: the sleeper acts.
pub(crate) fn sleeper(person: EntityId) -> Roles {
    Roles::new().with(Role::Actor, person)
}

/// The roles of an invitation to stay: the host acts, the guest is the target.
pub(crate) fn guest_and_host(host: EntityId, guest: EntityId) -> Roles {
    Roles::new()
        .with(Role::Actor, host)
        .with(Role::Target, guest)
}

/// The parameters in force for `person` at `place`.
pub(crate) fn terms(read: &WorldRead<'_>, person: EntityId, place: PlaceId) -> SleepParameters {
    interactions::parameters::<SleepSystem>(read, place, &sleeper(person))
}

/// The audience `fact` about `person` is stated with at `place`: the place unless the world's list
/// narrows it.
pub(crate) fn audience(
    read: &WorldRead<'_>,
    fact: &EventTypeId,
    person: EntityId,
    place: PlaceId,
) -> Visibility {
    interactions::consequence::<SleepSystem>(
        read,
        Some(place),
        fact,
        &sleeper(person),
        Visibility::Place(place),
    )
    .visibility
}

#[cfg(test)]
mod tests {
    use mineworld_kernel::System;

    use super::*;

    /// The section's defaults are fixed before any run (`ARC-23`, I-Na-8) and pinned to the version.
    #[test]
    fn the_default_section_is_pinned_to_the_version() {
        assert_eq!(SleepSystem::VERSION.get(), 5);
        assert_eq!(
            <SleepSystem as InteractionSection>::CONFIGURED_SCHEMA_VERSION,
            EventSchemaVersion::new(4)
        );
        let defaults = SleepParameters::default();
        assert!(defaults.woken_by_talk);
        assert_eq!(defaults.shortest_minutes, 15);
        assert_eq!(defaults.longest_minutes, 840);
        assert_eq!(defaults.morning_minute, 420, "07:00");
        assert!(!defaults.own_home_only, "off unless the world says so");
        assert!(
            !defaults.perceives_while_asleep,
            "a sleeper learns nothing around them unless the world says so"
        );
        assert_eq!(defaults.gets_up_by.to_string(), "[walk-to, move, talk]");
    }
}
