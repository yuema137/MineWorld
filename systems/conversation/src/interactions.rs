//! This pack's section of the World's Interaction List (`docs/DECISIONS.md` `ARC-63`, `ARC-65`;
//! `configure/conversation.yaml`).
//!
//! ```yaml
//! rules:
//!   - { action: talk, actor: noble, target: commoner, effect: forbid }
//! parameters:
//!   - { gap: 600, range: 3000, remembered: 32 }   # the world's
//!   - { actor: guard, range: 6000 }               # a class's own
//! consequences:
//!   - { fact: spoke, biography: on }
//!   - { fact: spoke, actor: servant, biography: off }
//!   - { fact: spoke, audience: participants }
//!   - { fact: spoke, target: servant, remember: off }
//! regions:
//!   library: { rules: [ { action: talk, effect: forbid } ] }
//! ```
//!
//! ```text
//! rule         talk          actor = speaker, target = listener, place = the speaker's; regional.
//!                            Asked in validate after the two are known to be people and the speaker
//!                            is located, before space is judged; the offer asks the same
//! parameters   gap           seconds of silence before a new conversation, 1 … 86 400, default 300
//!              range         millimetres a voice reaches, 1 … 100 000, default 3 000
//!              remembered    entries a listener's history keeps, 1 … 64, default 32
//!              forget_after_days   days a listener keeps a line, 0 … 3 650, default 0 (for ever);
//!                            target only, never by place or in a region (ARC-86)
//!              longest_minutes     world minutes until the world closes a conversation, 0 … 1 440,
//!                            default 0 (never); looked up once, when it starts (ARC-390)
//!              part_after_length   whether a length closing parts the pair, default false
//!              words_per_minute    60 … 600, default 193 }  how fast a line is said (ARC-393);
//!              han_per_minute      60 … 900, default 228 }  world-level only: no role, no region
//!              morae_per_minute   120 … 1 200, default 345 }
//! action      end-conversation   not in the section: taking leave is never forbidden
//! facts       spoke                  audience place → participants, biography configurable (off)
//!              conversation-started   audience participants, biography configurable (off)
//!              conversation-ended     audience participants, biography configurable (off)
//! knob         remember      whether the listener's history keeps the line (on when unsaid)
//! ```
//!
//! Every default is today's constant ([`CONVERSATION_GAP`](crate::CONVERSATION_GAP),
//! [`INTERACTION_RANGE`](crate::INTERACTION_RANGE), [`REMEMBERED_AT_MOST`](crate::REMEMBERED_AT_MOST)),
//! so a world that does not configure the section decides exactly as before.

use mineworld_contracts::{
    Action, ComponentTypeId, EntityId, Event, EventTypeId, PlaceId, SimDuration, SystemId,
    Visibility,
};
use mineworld_kernel::WorldRead;
use mineworld_sdk::interactions::{
    self, ActionDecl, Audience, FactDecl, InteractionSection, Position, Resolved, Role, Roles,
    Section,
};

use crate::action::Talk;
use crate::codec;
use crate::event::{ConversationEnded, ConversationStarted, Spoke};
use crate::system::ConversationSystem;
use crate::utterance::SpeakingRates;

mineworld_sdk::parameters! {
    /// What a world may choose about conversation.
    pub struct ConversationParameters, partial ConversationPartial {
        /// Seconds of silence after which the next exchange starts a new conversation.
        gap: u32 = 300, 1 ..= 86_400;
        /// Millimetres a voice reaches: how close a listener must be.
        range: u32 = 3_000, 1 ..= 100_000;
        /// How many exchanges a listener's history keeps.
        remembered: u16 = 32, 1 ..= 64;
        /// Days a listener keeps a line; 0 keeps it until `remembered` pushes it out (`ARC-86`).
        forget_after_days: u16 = 0, 0 ..= 3_650;
        /// World minutes from a conversation's first line until the world closes it; 0 never closes
        /// one by length. An anti-degeneracy backstop, off by default (`ARC-390`).
        longest_minutes: u16 = 0, 0 ..= 1_440;
        /// Whether a length closing parts the pair until the gap has passed; a farewell always does.
        part_after_length: bool = false, false ..= true;
        /// Words a minute a line is said at: conversational, elapsed time (Yuan, Liberman & Cieri
        /// 2006, Table 2, English Fisher). World-level only (`ARC-393`).
        words_per_minute: u16 = 193, 60 ..= 600;
        /// Han characters a minute (the same table, Chinese Fisher); also the rate of a Thai, Lao,
        /// Khmer or Myanmar grapheme cluster. World-level only.
        han_per_minute: u16 = 228, 60 ..= 900;
        /// Kana morae a minute, derived: 228 × 7.84 ÷ 5.18 (Pellegrino, Coupé & Marsico 2011,
        /// Table 1). World-level only.
        morae_per_minute: u16 = 345, 120 ..= 1_200;
    }
}

/// The section's speaking rates, which no role and no region may scope: a line's length is not a
/// social rule (`pr-cc-d-speaking-time.md` §4.1.3).
const WORLD_ONLY: &[Role] = &[];

mineworld_sdk::parameters! {
    /// The values of this pack's consequence knobs when a list says nothing.
    pub struct ConversationKnobValues, partial ConversationKnobs {
        /// Whether the listener remembers the line, among the exchanges their history keeps.
        remember: bool = true, false ..= true;
    }
}

/// The roles a `talk` rule, a parameter entry and both facts may name.
const ROLES: &[Role] = &[Role::Actor, Role::Target, Role::Place];

/// Where a role is found in every fact's envelope: speaker and listener are its participants, in that
/// order.
const FACT_ROLES: &[(Role, Position)] = &[
    (Role::Actor, Position::Participant(0)),
    (Role::Target, Position::Participant(1)),
    (Role::Place, Position::Place),
];

impl InteractionSection for ConversationSystem {
    type Parameters = ConversationParameters;
    type Knobs = ConversationKnobs;
    const CONFIGURED: EventTypeId =
        EventTypeId::from_static("conversation-interactions-configured");
    const COMPONENT: ComponentTypeId = ComponentTypeId::from_static("conversation-interactions");
    const ACTIONS: &'static [ActionDecl] = &[ActionDecl {
        action: Talk::ACTION_TYPE,
        roles: ROLES,
        regional: true,
    }];
    const FACTS: &'static [FactDecl] = &[
        FactDecl {
            fact: Spoke::EVENT_TYPE,
            roles: FACT_ROLES,
            default_audience: Audience::Place,
            narrowest: Audience::Participants,
            biography_configurable: true,
        },
        FactDecl {
            fact: ConversationStarted::EVENT_TYPE,
            roles: FACT_ROLES,
            default_audience: Audience::Participants,
            narrowest: Audience::Participants,
            biography_configurable: true,
        },
        FactDecl {
            fact: ConversationEnded::EVENT_TYPE,
            roles: FACT_ROLES,
            default_audience: Audience::Participants,
            narrowest: Audience::Participants,
            biography_configurable: true,
        },
    ];
    const PARAMETER_ROLES: &'static [Role] = ROLES;
    // How long a listener keeps a line is the listener's: not the speaker's, not the place's
    // (`pr-fg-a-relationship-forgetting.md` §4.2).
    const FIELD_ROLES: &'static [(&'static str, &'static [Role])] = &[
        ("forget_after_days", &[Role::Target]),
        ("words_per_minute", WORLD_ONLY),
        ("han_per_minute", WORLD_ONLY),
        ("morae_per_minute", WORLD_ONLY),
    ];
    // A region's `talk` rule, or a parameter entry, may apply only while a Provision is in force
    // (`ARC-384`; `src/provisions.rs`).
    const CONDITIONS: bool = true;

    /// `governance`, when a region's rule or a parameter entry names a provision with `while:`: removing
    /// governance and leaving the entries behind is refused by name, never silently inert (`ARC-384`).
    fn requires(section: &Section<Self>) -> Vec<SystemId> {
        let entries = core::iter::once(&section.entries).chain(section.regions.values());
        let conditional = entries.into_iter().any(|entries| {
            entries.rules.iter().any(|rule| rule.condition.is_some())
                || entries
                    .parameters
                    .iter()
                    .any(|entry| entry.condition.is_some())
        });
        if conditional {
            vec![<mineworld_governance::GovernanceSystem as mineworld_kernel::SystemIdentity>::ID]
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

/// How long `listener` keeps a line, looked up with the listener alone and no place; [`None`] keeps it
/// for ever (the default, 0), so an unconfigured world forgets nothing.
///
/// # Errors
///
/// The in-force set's, when its record cannot be read (`provisions::in_force`).
pub(crate) fn kept_for(
    read: &WorldRead<'_>,
    listener: EntityId,
) -> Result<Option<SimDuration>, mineworld_kernel::KernelError> {
    let roles = Roles::new().with(Role::Target, listener);
    let held = crate::provisions::in_force(read)?;
    let days = interactions::parameters_unplaced_while::<ConversationSystem>(read, &roles, &held)
        .forget_after_days;
    Ok((days > 0).then(|| SimDuration::from_seconds(i64::from(days) * 86_400)))
}

/// How fast people speak in this world: the section's world-level rates (`ARC-393`).
pub fn speaking_rates(read: &WorldRead<'_>) -> SpeakingRates {
    // An unreadable in-force record reads as nothing held: the rates take no `while:` entry that
    // matters to a reader that cannot fail, and `resolve` refuses on the same record first.
    let held = crate::provisions::in_force(read).unwrap_or_default();
    SpeakingRates::of(
        &interactions::parameters_unplaced_while::<ConversationSystem>(read, &Roles::new(), &held),
    )
}

/// The longest any line can take to say in this world ([`SpeakingRates::max_line_duration`]): 75 s
/// at the defaults. Hosts read it for the reply-consult resume window and never use a constant.
pub fn max_line_duration(read: &WorldRead<'_>) -> SimDuration {
    speaking_rates(read).max_line_duration()
}

/// The audience this pack states `fact` with when no list narrows it, from the fact's `FactDecl` — the
/// one place each owner default is written (SD-IE-5).
pub(crate) fn owner_default(fact: &EventTypeId, place: PlaceId) -> Visibility {
    let declared = <ConversationSystem as InteractionSection>::FACTS
        .iter()
        .find(|declared| declared.fact == *fact)
        .expect("conversation states only the facts it declares");
    match declared.default_audience {
        Audience::Public => Visibility::Public,
        Audience::Place => Visibility::Place(place),
        Audience::Participants => Visibility::Participants,
    }
}

#[cfg(test)]
mod tests {
    use mineworld_kernel::System;

    use super::*;
    use crate::{CONVERSATION_GAP, INTERACTION_RANGE, REMEMBERED_AT_MOST};

    /// The section's `default` is pinned to the pack's version (step-18 §4.10 item 3): changing a
    /// compiled default, or the names the section is stored under, is a version change.
    #[test]
    fn the_default_section_is_pinned_to_the_version() {
        assert_eq!(ConversationSystem::VERSION.get(), 8);
        let defaults = ConversationParameters::default();
        // A line's speaking time (ARC-393): the cited conversational rates.
        assert_eq!(
            (
                defaults.words_per_minute,
                defaults.han_per_minute,
                defaults.morae_per_minute
            ),
            (193, 228, 345)
        );
        assert_eq!(defaults.forget_after_days, 0, "a line is kept for ever");
        // The length backstop is off unless a world sets it (D-CC-4, Q-CC-2 option A).
        assert_eq!(defaults.longest_minutes, 0, "no length closing by default");
        assert!(!defaults.part_after_length, "a length closing parts nobody");
        assert_eq!(i64::from(defaults.gap), CONVERSATION_GAP.seconds());
        assert_eq!(CONVERSATION_GAP.seconds(), 300);
        assert_eq!(
            i64::from(defaults.range),
            i64::from(INTERACTION_RANGE.value())
        );
        assert_eq!(INTERACTION_RANGE.value(), 3_000);
        assert_eq!(usize::from(defaults.remembered), REMEMBERED_AT_MOST);
        assert_eq!(REMEMBERED_AT_MOST, 32);
        assert!(ConversationKnobValues::default().remember);
        assert_eq!(
            <ConversationSystem as InteractionSection>::CONFIGURED.as_str(),
            "conversation-interactions-configured"
        );
        assert_eq!(
            <ConversationSystem as InteractionSection>::COMPONENT.as_str(),
            "conversation-interactions"
        );
    }

    /// Unconfigured, each emission's audience is its `FactDecl`'s default, and that default is the
    /// audience the pack stated before it had a section (IL-I1, SD-IE-5): an exchange is heard by the
    /// place, a conversation's beginning only by the two. `tests/conversation_and_presence.rs` pins
    /// the emitted envelopes to the same two values.
    #[test]
    fn each_fact_is_stated_with_its_declared_default_which_is_todays_audience() {
        let place = PlaceId::new(
            mineworld_contracts::EntityId::from_raw(9),
            mineworld_contracts::EntityType::Place,
        )
        .expect("a place");
        assert_eq!(
            owner_default(&Spoke::EVENT_TYPE, place),
            Visibility::Place(place)
        );
        assert_eq!(
            owner_default(&ConversationStarted::EVENT_TYPE, place),
            Visibility::Participants
        );
    }
}
