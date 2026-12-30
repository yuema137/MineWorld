//! The World's Interaction List: one section shape for every pack, typed and enforced by its owner
//! (`docs/DECISIONS.md` `ARC-63`, `ARC-64`, `ARC-65`, `DEP-28`; `docs/MODULE_SPEC.md` §4.2).
//!
//! ```text
//! decl        what a pack declares its section may say: roles, actions, facts, effects, audiences
//! selector    `*` or a class, one per role; specificity, overlap, matching
//! condition   the opaque id a conditional parameter entry is written under (`while:`, ARC-380)
//! section     the authored section and its decoding (refusals at their line and column); parameters!
//! resolve     levels, then specificity, then condition, then forbid; ambiguity refused at load
//! lookup      the configured fact, the per-Place component, and permits / parameters / consequence
//! biography   the selection the biography projection asks
//! ```
//!
//! The SDK supplies the shape; the pack supplies the meaning. Nothing here names a pack.

pub mod biography;
mod condition;
mod decl;
mod lookup;
mod resolve;
pub mod schema;
mod section;

use std::sync::Arc;

use mineworld_authoring::{
    AuthoredConfiguration, ConfigurationContext, ConfigurationRefusal, Reference, Seeding,
};
use mineworld_contracts::{
    ComponentSchemaVersion, ComponentTypeId, EntityType, EventSchemaVersion, EventTypeId,
    Rejection, RejectionCode, SystemId, Visibility,
};
use mineworld_kernel::{Emission, SystemIdentity};
use serde::{Deserialize, Deserializer};

pub use biography::{Configured, ConsequenceTable, Known, consequences, selected};
pub use condition::{CONDITION_MAX_BYTES, Condition};
pub use decl::{ActionDecl, Audience, Effect, FactDecl, Position, Role, SectionDecl};
pub use lookup::{
    Consequence, Interactions, Ruling, SectionConfigured, conditions, consequence, declare,
    install, parameters, parameters_unplaced, parameters_unplaced_while, parameters_while, permits,
    permits_unplaced, permits_while, reduce, ruling, ruling_while,
};
pub use resolve::{Chosen, Resolution, Resolved, resolve};
pub use schema::Declarations;
pub use section::{
    ConsEntry, EXTENDS_MAX, Entries, Fields, ParamEntry, ParameterBound, Parameters, Partial,
    RuleEntry, Section,
};
pub use selector::{RoleSubjects, Roles, Selector, Selectors};

mod selector;

/// Implemented by a System Pack that has a section of the World's Interaction List (`ARC-63` item 2).
/// The SDK decodes, resolves and looks up; the pack declares what its section may say, enforces the
/// answers, and writes `mineworld_sdk::interactions!();` in its `impl SystemPack`.
///
/// A pack is a unit struct with no state (`INV-7`), so deriving `Debug`, `Clone` and `PartialEq` on it
/// costs nothing; the section's types are generic over it.
pub trait InteractionSection:
    crate::SystemPack + Clone + core::fmt::Debug + PartialEq + Send + Sync + 'static
{
    /// The pack's typed parameter block, made by [`parameters!`](crate::parameters).
    type Parameters: Parameters;

    /// Pack-specific consequence knobs; `()` for none.
    type Knobs: Fields;

    /// Its configured fact: `<pack id>-interactions-configured`.
    const CONFIGURED: EventTypeId;

    /// Its per-Place component: `<pack id>-interactions`.
    const COMPONENT: ComponentTypeId;

    /// The schema version its configured fact is recorded at: 1 unless the pack's encoding of
    /// [`Resolved`] changed (`ARC-370`).
    const CONFIGURED_SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);

    /// The schema version of its per-Place component: 1 unless the pack's encoding of [`Resolved`]
    /// changed (`ARC-370`).
    const COMPONENT_SCHEMA_VERSION: ComponentSchemaVersion = ComponentSchemaVersion::new(1);

    /// Each action a rule may name.
    const ACTIONS: &'static [ActionDecl] = &[];

    /// Each of its facts a consequence may name.
    const FACTS: &'static [FactDecl] = &[];

    /// The roles a parameter entry may scope by.
    const PARAMETER_ROLES: &'static [Role] = &[];

    /// Per parameter field, the subset of [`PARAMETER_ROLES`](Self::PARAMETER_ROLES) that may scope an
    /// entry setting it (`ARC-63` note of 2026-10-13). A field not listed may be scoped by every
    /// parameter role. An entry setting a listed field under another role, or a region entry setting
    /// a listed field whose roles exclude `place`, is refused at its line and column. A field no place
    /// may scope is looked up with [`parameters_unplaced`].
    const FIELD_ROLES: &'static [(&'static str, &'static [Role])] = &[];

    /// Whether the pack answers conditions (`ARC-380`): a parameter entry of its section may then carry
    /// `while: <condition>`, an opaque [`Condition`] id that applies the entry only while the condition
    /// holds. Which facts make a condition hold is the pack's to say; it passes the set that holds to
    /// [`parameters_while`]. Off by default: a `while` in the section of a pack that does not answer
    /// conditions is refused at its line and column. A region's rule entry may carry one too (`ARC-384`),
    /// looked up with [`permits_while`] and [`ruling_while`]; world-level rules, consequences and a region's
    /// parameter entries never do.
    const CONDITIONS: bool = false;

    /// Its compiled reference lists (`ARC-63` item 4): always `default`, today's behaviour.
    fn reference_lists() -> Vec<(&'static str, Section<Self>)> {
        vec![("default", Section::empty())]
    }

    /// The systems a section, as written, requires the world to enable — the packs whose code it
    /// selects by name. The loader refuses, by name, a section requiring a system the world does not
    /// enable (`ARC-61`). None by default.
    fn requires(section: &Section<Self>) -> Vec<SystemId> {
        let _ = section;
        Vec::new()
    }

    /// The owner's own refusal of a section whose fields, each within its bound, contradict one another
    /// (`ARC-370`): called exactly once by [`resolve`], after the class and ambiguity checks, with the
    /// section as written — which fields each entry, region and `extends` list sets
    /// ([`Fields::set_names`], [`Section::chain`]) — and what it resolved to, so the load check and the
    /// seed cannot disagree. Accepts everything by default.
    ///
    /// # Errors
    ///
    /// [`ConfigurationRefusal::Owner`], naming the entry when one is to blame.
    fn validate_authored(
        section: &Section<Self>,
        resolved: &Resolved<Self>,
    ) -> Result<(), ConfigurationRefusal> {
        let _ = (section, resolved);
        Ok(())
    }

    /// Its configured fact's payload, with the pack's own codec.
    fn encode(resolved: &Resolved<Self>) -> Vec<u8>;

    /// The payload read back.
    ///
    /// # Errors
    ///
    /// The codec's refusal, worded.
    fn decode(payload: &[u8]) -> Result<Resolved<Self>, String>;
}

impl SectionDecl {
    /// What the installed set says about `S`'s section. Used by [`interactions!`](crate::interactions).
    pub const fn of<S: InteractionSection>() -> Self {
        Self {
            configured: S::CONFIGURED,
            actions: S::ACTIONS,
            facts: S::FACTS,
            biographical: <S as crate::SystemPack>::BIOGRAPHICAL,
            consequences: consequences::<S>,
            requires_default: requires_default::<S>,
        }
    }
}

/// What `S`'s section requires when nothing is written: its requirements of the empty section.
fn requires_default<S: InteractionSection>() -> Vec<SystemId> {
    S::requires(&Section::empty())
}

/// A section, held by the loader as a configuration (`ARC-61`): what `interactions!()` decodes into.
#[derive(Debug)]
struct HeldSection<S: InteractionSection>(Section<S>);

/// The code a seed refusal carries; unreachable after the loader's own check.
const REFUSED: RejectionCode = RejectionCode::from_static("interaction-section-refused");

impl<S: InteractionSection> AuthoredConfiguration for HeldSection<S> {
    fn owner(&self) -> SystemId {
        <S as SystemIdentity>::ID
    }

    fn references(&self) -> Vec<Reference<'_>> {
        self.0
            .regions
            .keys()
            .map(|key| Reference {
                key,
                entity_type: EntityType::Place,
            })
            .collect()
    }

    fn requires(&self) -> Vec<SystemId> {
        S::requires(&self.0)
    }

    fn facts(&self) -> &'static [EventTypeId] {
        <S as crate::SystemPack>::CONFIGURATION_FACTS
    }

    fn attachments(&self) -> Vec<&mineworld_authoring::Attachment> {
        Vec::new()
    }

    fn check(&self, context: &ConfigurationContext<'_>) -> Result<(), ConfigurationRefusal> {
        resolve(&self.0, context.classes()).map(|_| ())
    }

    fn seed(
        &self,
        _: &Seeding<'_, '_>,
        context: &ConfigurationContext<'_>,
    ) -> Result<Vec<Emission>, Rejection> {
        let resolved =
            resolve(&self.0, context.classes()).map_err(|refusal| Rejection::System {
                code: REFUSED,
                detail: Some(format!("{refusal:?}")),
            })?;
        Ok(vec![Emission::new::<SectionConfigured<S>>(
            S::encode(&resolved),
            Visibility::SystemInternal,
        )])
    }
}

/// Decodes `configure/<pack>.yaml` as `S`'s section, straight from the stream. Used by
/// [`interactions!`](crate::interactions).
///
/// # Errors
///
/// The decoder's error, at its line and column.
pub fn decode<'de, S: InteractionSection, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Arc<dyn AuthoredConfiguration>, D::Error> {
    let section = Section::<S>::deserialize(deserializer)?;
    Ok(Arc::new(HeldSection(section)))
}

/// Declares, inside an `impl SystemPack`, that the pack's configuration is its section of the World's
/// Interaction List (`ARC-63`): defines `CONFIGURATION`, `CONFIGURATION_FACTS`, `INTERACTIONS` and
/// `decode_configuration` from its [`InteractionSection`] impl, so a pack with a section has no other
/// configuration.
///
/// ```text
/// impl SystemPack for ExampleSystem {
///     const PACKAGE: mineworld_sdk::Package = mineworld_sdk::package!();
///     mineworld_sdk::interactions!();
/// }
/// ```
#[macro_export]
macro_rules! interactions {
    () => {
        const CONFIGURATION: ::core::option::Option<$crate::__private::SystemId> =
            ::core::option::Option::Some(<Self as $crate::__private::SystemIdentity>::ID);

        const CONFIGURATION_FACTS: &'static [$crate::__private::EventTypeId] =
            &[<Self as $crate::interactions::InteractionSection>::CONFIGURED];

        const INTERACTIONS: ::core::option::Option<$crate::interactions::SectionDecl> =
            ::core::option::Option::Some($crate::interactions::SectionDecl::of::<Self>());

        fn decode_configuration<'de, D: $crate::__private::Deserializer<'de>>(
            deserializer: D,
        ) -> ::core::result::Result<
            $crate::__private::Arc<dyn $crate::__private::AuthoredConfiguration>,
            D::Error,
        > {
            $crate::interactions::decode::<Self, D>(deserializer)
        }

        fn configuration_schema() -> ::core::option::Option<$crate::__private::schemars::Schema> {
            ::core::option::Option::Some(
                $crate::__private::schemars::SchemaGenerator::default()
                    .into_root_schema_for::<$crate::interactions::Section<Self>>(),
            )
        }

        fn interaction_declarations() -> ::core::option::Option<$crate::interactions::Declarations>
        {
            ::core::option::Option::Some($crate::interactions::Declarations::of::<Self>())
        }
    };
}

#[cfg(test)]
mod tests;
