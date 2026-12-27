//! A section as authored, and its decoding: the shape every pack shares (`ARC-63` items 1 and 3).
//!
//! Decoding *is* the first half of validation: every refusal that a pack's own declarations decide —
//! an undeclared action, fact or role, a parameter outside its bound, a widened audience, biography on
//! a fact whose owner does not allow it, a region rule for an action that is not regional, a bad
//! `extends` — is raised while the decoder stands at the offending value, so it keeps its line and
//! column (`DEP-10`). What needs the world's classes is checked after (`super::resolve::check`).

use std::collections::BTreeMap;
use std::fmt::Debug;
use std::marker::PhantomData;

use mineworld_contracts::{ActionTypeId, EntityKey, EventTypeId};
use serde::de::{DeserializeOwned, DeserializeSeed, Error as _, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

use super::InteractionSection;
use super::condition::Condition;
use super::decl::{Audience, Effect, Role};
use super::selector::{Selector, Selectors};

/// The longest `extends` chain a section may name (`ARC-63` item 4).
pub const EXTENDS_MAX: usize = 4;

/// A set of optional, typed fields: a parameter block's partial twin, or a pack's consequence knobs.
/// Made by [`parameters!`](crate::parameters) for parameters; `()` has none.
pub trait Fields:
    Default
    + Clone
    + PartialEq
    + Debug
    + Serialize
    + DeserializeOwned
    + schemars::JsonSchema
    + Send
    + Sync
    + 'static
{
    /// The fields' names, as a section writes them.
    const NAMES: &'static [&'static str];

    /// Decodes the value of the field `name` from `map`, checking its bound; `Ok(false)` when there is
    /// no such field.
    ///
    /// # Errors
    ///
    /// The decoder's error, or a value outside the field's bound.
    fn decode_field<'de, A: MapAccess<'de>>(
        &mut self,
        name: &str,
        map: &mut A,
    ) -> Result<bool, A::Error>;

    /// Sets every field `other` sets.
    fn overlay(&mut self, other: &Self);

    /// Unsets every field `other` sets: what a later level's entry with the same selectors takes back
    /// from an earlier conditional entry (`ARC-380`).
    fn clear(&mut self, other: &Self);

    /// The first field both set, to different values.
    fn conflict(&self, other: &Self) -> Option<&'static str>;

    /// The names of the fields this value sets, in declaration order.
    fn set_names(&self) -> Vec<&'static str>;
}

impl Fields for () {
    const NAMES: &'static [&'static str] = &[];

    fn decode_field<'de, A: MapAccess<'de>>(
        &mut self,
        _: &str,
        _: &mut A,
    ) -> Result<bool, A::Error> {
        Ok(false)
    }

    fn overlay(&mut self, _: &Self) {}

    fn clear(&mut self, _: &Self) {}

    fn conflict(&self, _: &Self) -> Option<&'static str> {
        None
    }

    fn set_names(&self) -> Vec<&'static str> {
        Vec::new()
    }
}

/// What a parameter field's value must be, checked while the section decodes (`ARC-63` item 2, note of
/// 2026-10-13): an inclusive range for a number, or a named choice a pack supplies.
pub trait ParameterBound<T> {
    /// Whether `value` is allowed.
    fn admits(&self, value: &T) -> bool;

    /// What is allowed, as a refusal words it after `'<field>' is `.
    fn describe(&self) -> String;

    /// What is allowed, as JSON Schema keywords added to the field's schema, for the generated
    /// reference (`docs/DECISIONS.md` `ARC-90`): a numeric range's `minimum` and `maximum`, a named
    /// choice's `enum`. None by default.
    fn schema(&self) -> serde_json::Map<String, serde_json::Value> {
        serde_json::Map::new()
    }
}

/// The common bound: `low ..= high`, worded `low … high`, as every refusal was before named choices.
impl<T: PartialOrd + core::fmt::Display + Serialize> ParameterBound<T>
    for core::ops::RangeInclusive<T>
{
    fn admits(&self, value: &T) -> bool {
        self.contains(value)
    }

    fn describe(&self) -> String {
        format!("{} … {}", self.start(), self.end())
    }

    /// `minimum` and `maximum` for a number; nothing for any other range (a `bool`'s states none).
    fn schema(&self) -> serde_json::Map<String, serde_json::Value> {
        let value = |value: &T| serde_json::to_value(value).unwrap_or(serde_json::Value::Null);
        let (low, high) = (value(self.start()), value(self.end()));
        let mut keywords = serde_json::Map::new();
        if low.is_number() && high.is_number() {
            keywords.insert("minimum".to_owned(), low);
            keywords.insert("maximum".to_owned(), high);
        }
        keywords
    }
}

/// A pack's typed parameter block, every field with a bound and a default (`ARC-63` item 2). Made by
/// [`parameters!`](crate::parameters).
pub trait Parameters:
    Default
    + Clone
    + PartialEq
    + Debug
    + Serialize
    + DeserializeOwned
    + schemars::JsonSchema
    + Send
    + Sync
    + 'static
{
    /// The all-optional twin a scoped entry is written in.
    type Partial: Fields;

    /// Sets every field `partial` sets.
    fn apply(&mut self, partial: &Self::Partial);
}

/// Declares a pack's parameter block and its partial twin: each field's type, default and bound — a
/// [`ParameterBound`] of the field's type, usually an inclusive range. Used by a pack beside its
/// `InteractionSection` impl; the invoking crate depends on `serde`. A field's type is `Display`, so a
/// refusal can name the value.
///
/// ```text
/// mineworld_sdk::parameters! {
///     /// What a world may choose about this pack.
///     pub struct Tuning, partial TuningPartial {
///         /// Seconds between two steps.
///         interval: u32 = 300, 1 ..= 86_400;
///         /// A named choice: the bound is a value the pack supplies.
///         shape: ShapeName = ShapeName::FLAT, ShapeCatalog;
///         @omitted at default {
///             /// A field added after the pack's configured fact was in saves (`ARC-386`).
///             scale: u32 = 1_000, 0 ..= 2_000;
///         }
///     }
/// }
/// ```
///
/// A field carries doc comments only: the first paragraph is its description in the generated
/// reference, which refuses a field without one (`docs/DECISIONS.md` `ARC-90`). Both structs implement
/// `schemars::JsonSchema` with each field's default and, for a number, its bounds; the invoking crate
/// needs no `schemars` dependency.
///
/// **`omitted at default`** (`ARC-386`): the fields of this optional, final group are written into the full
/// struct's encoding only when they differ from their default, and read back as their default when absent. A
/// field added after a pack's configured fact is in saves goes here, so every configured payload that does not
/// set it keeps its bytes. Every other field is written in full, as always; the schema, the bound check and the
/// partial twin are the same for both kinds. In a block with this group, every absent field is read as its default,
/// an older one too: the pack's version, not the decoder, is what refuses a payload that lacks a field.
#[macro_export]
macro_rules! parameters {
    (
        $(#[$meta:meta])*
        $vis:vis struct $Name:ident, partial $Partial:ident {
            $(
                $(#[doc = $doc:literal])*
                $field:ident : $ty:ty = $default:expr, $bound:expr;
            )+
            $(
                @ $omitted:ident at default {
                    $(
                        $(#[doc = $odoc:literal])*
                        $ofield:ident : $oty:ty = $odefault:expr, $obound:expr;
                    )+
                }
            )?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, ::serde::Deserialize)]
        $( #[cfg_attr(any(), doc = stringify!($omitted))] #[serde(default)] )?
        $vis struct $Name {
            $(
                $(#[doc = $doc])*
                pub $field: $ty,
            )+
            $($(
                $(#[doc = $odoc])*
                pub $ofield: $oty,
            )+)?
        }

        // Written by hand so that an `omitted at default` field is left out at its default; every other field
        // is written as the derive would, in declaration order, so an existing encoding keeps its bytes.
        impl ::serde::Serialize for $Name {
            fn serialize<S: ::serde::Serializer>(
                &self,
                serializer: S,
            ) -> ::core::result::Result<S::Ok, S::Error> {
                use ::serde::ser::SerializeStruct as _;
                #[allow(unused_mut)]
                let mut count = 0usize $( + { let _ = stringify!($field); 1 } )+;
                $($(
                    if self.$ofield != $odefault {
                        count += 1;
                    }
                )+)?
                let mut state = serializer.serialize_struct(stringify!($Name), count)?;
                $(
                    state.serialize_field(stringify!($field), &self.$field)?;
                )+
                $($(
                    if self.$ofield != $odefault {
                        state.serialize_field(stringify!($ofield), &self.$ofield)?;
                    } else {
                        state.skip_field(stringify!($ofield))?;
                    }
                )+)?
                state.end()
            }
        }

        impl $crate::__private::schemars::JsonSchema for $Name {
            fn schema_name() -> ::std::borrow::Cow<'static, str> {
                ::std::borrow::Cow::Borrowed(stringify!($Name))
            }

            fn json_schema(
                generator: &mut $crate::__private::schemars::SchemaGenerator,
            ) -> $crate::__private::schemars::Schema {
                $crate::interactions::schema::block(::std::vec![
                    $(
                        $crate::interactions::schema::field::<$ty, _>(
                            generator,
                            stringify!($field),
                            concat!($($doc, "\n",)* ""),
                            &$default,
                            &$bound,
                        ),
                    )+
                    $($(
                        $crate::interactions::schema::field::<$oty, _>(
                            generator,
                            stringify!($ofield),
                            concat!($($odoc, "\n",)* ""),
                            &$odefault,
                            &$obound,
                        ),
                    )+)?
                ])
            }
        }

        impl $crate::__private::schemars::JsonSchema for $Partial {
            fn schema_name() -> ::std::borrow::Cow<'static, str> {
                ::std::borrow::Cow::Borrowed(stringify!($Partial))
            }

            fn json_schema(
                generator: &mut $crate::__private::schemars::SchemaGenerator,
            ) -> $crate::__private::schemars::Schema {
                <$Name as $crate::__private::schemars::JsonSchema>::json_schema(generator)
            }
        }

        impl ::core::default::Default for $Name {
            fn default() -> Self {
                Self { $( $field: $default, )+ $($( $ofield: $odefault, )+)? }
            }
        }

        #[doc = concat!("The all-optional twin of [`", stringify!($Name), "`]: what a scoped entry sets.")]
        #[derive(Debug, Clone, Default, PartialEq, Eq, ::serde::Serialize, ::serde::Deserialize)]
        $vis struct $Partial {
            $(
                #[allow(missing_docs)]
                #[serde(default, skip_serializing_if = "Option::is_none")]
                pub $field: ::core::option::Option<$ty>,
            )+
            $($(
                #[allow(missing_docs)]
                #[serde(default, skip_serializing_if = "Option::is_none")]
                pub $ofield: ::core::option::Option<$oty>,
            )+)?
        }

        impl $crate::interactions::Fields for $Partial {
            const NAMES: &'static [&'static str] =
                &[ $( stringify!($field), )+ $($( stringify!($ofield), )+)? ];

            fn decode_field<'de, A: $crate::__private::MapAccess<'de>>(
                &mut self,
                name: &str,
                map: &mut A,
            ) -> ::core::result::Result<bool, A::Error> {
                $crate::__parameter_decode!(self, name, map, $( $field: $ty, $bound; )+);
                $($crate::__parameter_decode!(self, name, map, $( $ofield: $oty, $obound; )+);)?
                ::core::result::Result::Ok(false)
            }

            fn overlay(&mut self, other: &Self) {
                $(
                    if other.$field.is_some() {
                        self.$field = other.$field.clone();
                    }
                )+
                $($(
                    if other.$ofield.is_some() {
                        self.$ofield = other.$ofield.clone();
                    }
                )+)?
            }

            fn clear(&mut self, other: &Self) {
                $(
                    if other.$field.is_some() {
                        self.$field = ::core::option::Option::None;
                    }
                )+
                $($(
                    if other.$ofield.is_some() {
                        self.$ofield = ::core::option::Option::None;
                    }
                )+)?
            }

            fn conflict(&self, other: &Self) -> ::core::option::Option<&'static str> {
                $(
                    if let (::core::option::Option::Some(a), ::core::option::Option::Some(b)) =
                        (&self.$field, &other.$field)
                    {
                        if a != b {
                            return ::core::option::Option::Some(stringify!($field));
                        }
                    }
                )+
                $($(
                    if let (::core::option::Option::Some(a), ::core::option::Option::Some(b)) =
                        (&self.$ofield, &other.$ofield)
                    {
                        if a != b {
                            return ::core::option::Option::Some(stringify!($ofield));
                        }
                    }
                )+)?
                ::core::option::Option::None
            }

            fn set_names(&self) -> ::std::vec::Vec<&'static str> {
                let mut names = ::std::vec::Vec::new();
                $(
                    if self.$field.is_some() {
                        names.push(stringify!($field));
                    }
                )+
                $($(
                    if self.$ofield.is_some() {
                        names.push(stringify!($ofield));
                    }
                )+)?
                names
            }
        }

        impl $crate::interactions::Parameters for $Name {
            type Partial = $Partial;

            fn apply(&mut self, partial: &$Partial) {
                $(
                    if let ::core::option::Option::Some(value) = &partial.$field {
                        self.$field = value.clone();
                    }
                )+
                $($(
                    if let ::core::option::Option::Some(value) = &partial.$ofield {
                        self.$ofield = value.clone();
                    }
                )+)?
            }
        }
    };
}

/// One field's decoding with its bound, for [`parameters!`](crate::parameters): returns `Ok(true)` from the
/// caller when `name` is one of these fields. Not for direct use.
#[doc(hidden)]
#[macro_export]
macro_rules! __parameter_decode {
    ($self:ident, $name:ident, $map:ident, $( $field:ident : $ty:ty, $bound:expr; )+) => {
        $(
            if $name == stringify!($field) {
                let value: $ty = $map.next_value()?;
                let bound = $bound;
                if !$crate::interactions::ParameterBound::<$ty>::admits(&bound, &value) {
                    return ::core::result::Result::Err(
                        <A::Error as $crate::__private::DeError>::custom(format!(
                            "'{}' is {}, not {}",
                            stringify!($field),
                            $crate::interactions::ParameterBound::<$ty>::describe(&bound),
                            value
                        )),
                    );
                }
                $self.$field = ::core::option::Option::Some(value);
                return ::core::result::Result::Ok(true);
            }
        )+
    };
}

/// A parameter block's partial twin, for a section of `S`.
pub type Partial<S> = <<S as InteractionSection>::Parameters as Parameters>::Partial;

/// A rule: an action, its selectors, what it says, and the condition it applies under.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct RuleEntry {
    /// The action.
    pub action: ActionTypeId,
    /// One selector per role.
    pub selectors: Selectors,
    /// Permit or forbid.
    pub effect: Effect,
    /// `while:` — the condition the rule applies under, or none: it always applies. Only a region's rule of a
    /// pack that answers conditions carries one (`ARC-384`). Absent from the encoding when none, so a section
    /// without it encodes as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<Condition>,
}

/// A parameter entry: its selectors, the condition it applies under, and the fields it sets.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(bound = "P: Fields")]
pub struct ParamEntry<P> {
    /// One selector per role; all `*` is the section's base.
    pub selectors: Selectors,
    /// `while:` — the condition the entry applies under, or none: it always applies (`ARC-380`).
    /// Absent from the encoding when none, so a section without `while` encodes as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<Condition>,
    /// The fields it sets.
    pub fields: P,
}

/// A consequence entry: a fact, its selectors, and what it sets (`ARC-65`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(bound = "K: Fields")]
pub struct ConsEntry<K> {
    /// The fact type.
    pub fact: EventTypeId,
    /// One selector per role.
    pub selectors: Selectors,
    /// The audience, narrowed.
    pub audience: Option<Audience>,
    /// Whether it is biographical.
    pub biography: Option<bool>,
    /// The pack's knobs.
    pub knobs: K,
}

/// One level's entries: a section's own, a region's, or a reference list's.
#[derive(Debug, Clone, PartialEq)]
pub struct Entries<S: InteractionSection> {
    /// Its rules, in authoring order.
    pub rules: Vec<RuleEntry>,
    /// Its parameter entries, in authoring order.
    pub parameters: Vec<ParamEntry<Partial<S>>>,
    /// Its consequence entries, in authoring order.
    pub consequences: Vec<ConsEntry<S::Knobs>>,
}

impl<S: InteractionSection> Default for Entries<S> {
    fn default() -> Self {
        Self {
            rules: Vec::new(),
            parameters: Vec::new(),
            consequences: Vec::new(),
        }
    }
}

/// A section, decoded: what `configure/<pack>.yaml` says, or one of a pack's reference lists.
#[derive(Debug, Clone, PartialEq)]
pub struct Section<S: InteractionSection> {
    /// The reference list it extends.
    pub extends: Option<&'static str>,
    /// What an action no rule matches gets; `permit` when unsaid.
    pub default: Option<Effect>,
    /// Its own entries.
    pub entries: Entries<S>,
    /// Each region's entries, by place key.
    pub regions: BTreeMap<EntityKey, Entries<S>>,
}

impl<S: InteractionSection> Default for Section<S> {
    fn default() -> Self {
        Self {
            extends: None,
            default: None,
            entries: Entries::default(),
            regions: BTreeMap::new(),
        }
    }
}

impl<S: InteractionSection> Section<S> {
    /// The empty section: a pack's `default` reference list when today's behaviour is its parameters'
    /// defaults.
    pub fn empty() -> Self {
        Self::default()
    }

    /// The reference list a world's `extends` names, its chain followed: the lists from the root-most
    /// first, `default` excluded. Refused when the name is no list of the pack, the chain cycles, or it
    /// is longer than [`EXTENDS_MAX`].
    ///
    /// # Errors
    ///
    /// The refusal, worded for the author.
    pub fn chain(name: &str) -> Result<Vec<(&'static str, Self)>, String> {
        let lists = S::reference_lists();
        let mut chain: Vec<(&'static str, Self)> = Vec::new();
        let mut next = Some(name.to_owned());
        while let Some(name) = next {
            if chain.iter().any(|(seen, _)| *seen == name) {
                return Err(format!(
                    "extends '{name}' of '{}' cycles: a reference list extends itself",
                    S::ID.as_str()
                ));
            }
            if chain.len() == EXTENDS_MAX {
                return Err(format!(
                    "the extends chain of '{}' is longer than {EXTENDS_MAX} lists",
                    S::ID.as_str()
                ));
            }
            let Some((found, list)) = lists.iter().find(|(list, _)| *list == name) else {
                let known: Vec<&str> = lists.iter().map(|(list, _)| *list).collect();
                return Err(format!(
                    "extends '{name}' names no reference list of '{}' (it has: {})",
                    S::ID.as_str(),
                    known.join(", ")
                ));
            };
            next = list.extends.map(str::to_owned);
            chain.push((found, list.clone()));
        }
        chain.reverse();
        chain.retain(|(name, _)| *name != "default");
        Ok(chain)
    }
}

// ---- decoding -----------------------------------------------------------------------------------

impl<'de, S: InteractionSection> Deserialize<'de> for Section<S> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(SectionVisitor::<S>(PhantomData))
    }
}

struct SectionVisitor<S>(PhantomData<fn() -> S>);

impl<'de, S: InteractionSection> Visitor<'de> for SectionVisitor<S> {
    type Value = Section<S>;

    fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "the section of '{}'", S::ID.as_str())
    }

    fn visit_unit<E: serde::de::Error>(self) -> Result<Self::Value, E> {
        Ok(Section::default())
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut section = Section::<S>::default();
        while let Some(SectionKey(key)) = map.next_key::<SectionKey>()? {
            match key {
                "extends" => {
                    section.extends = Some(map.next_value_seed(Extends::<S>(PhantomData))?);
                }
                "default" => section.default = Some(map.next_value()?),
                "rules" => section.entries.rules = map.next_value_seed(Rules::<S>::new(false))?,
                "parameters" => {
                    section.entries.parameters = map.next_value_seed(ParamList::<S>::new())?;
                }
                "consequences" => {
                    section.entries.consequences = map.next_value_seed(ConsList::<S>::new())?;
                }
                _ => section.regions = map.next_value_seed(Regions::<S>::new())?,
            }
        }
        Ok(section)
    }
}

/// One of a section's six keys, refused inside its own decoding (so at its position) otherwise.
struct SectionKey(&'static str);

impl<'de> Deserialize<'de> for SectionKey {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        const KEYS: [&str; 6] = [
            "extends",
            "default",
            "rules",
            "parameters",
            "consequences",
            "regions",
        ];
        let key = String::deserialize(d)?;
        KEYS.into_iter()
            .find(|known| *known == key)
            .map(SectionKey)
            .ok_or_else(|| {
                D::Error::custom(format!(
                    "'{key}' is not a key of a section ({})",
                    KEYS.join(", ")
                ))
            })
    }
}

/// An `extends` value: the name of one of the pack's reference lists whose chain is acyclic and short
/// enough, refused inside its own decoding so the refusal keeps its position.
struct Extends<S>(PhantomData<fn() -> S>);

impl<'de, S: InteractionSection> DeserializeSeed<'de> for Extends<S> {
    type Value = &'static str;

    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
        let name = String::deserialize(d)?;
        Section::<S>::chain(&name).map_err(D::Error::custom)?;
        Ok(S::reference_lists()
            .into_iter()
            .map(|(list, _)| list)
            .find(|list| *list == name)
            .expect("the chain found it"))
    }
}

/// The selector a role key names, if `role` may be named here.
fn role_selector<'de, A: MapAccess<'de>>(
    map: &mut A,
    role: Role,
    allowed: &[Role],
    what: &dyn core::fmt::Display,
) -> Result<Selector, A::Error> {
    if !allowed.contains(&role) {
        let names: Vec<&str> = allowed.iter().map(|role| role.name()).collect();
        return Err(A::Error::custom(format!(
            "the role '{}' is not declared for {what} (its roles: {})",
            role.name(),
            names.join(", ")
        )));
    }
    map.next_value()
}

macro_rules! seq_seed {
    ($Seed:ident, $Item:ty, $entry:ident) => {
        struct $Seed<S> {
            in_region: bool,
            _pack: PhantomData<fn() -> S>,
        }

        impl<S> $Seed<S> {
            #[allow(dead_code)]
            const fn new_in(in_region: bool) -> Self {
                Self {
                    in_region,
                    _pack: PhantomData,
                }
            }
        }

        impl<'de, S: InteractionSection> DeserializeSeed<'de> for $Seed<S> {
            type Value = Vec<$Item>;

            fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
                d.deserialize_seq(self)
            }
        }

        impl<'de, S: InteractionSection> Visitor<'de> for $Seed<S> {
            type Value = Vec<$Item>;

            fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str("a list of entries")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut entries = Vec::new();
                while let Some(entry) = seq.next_element_seed(EntrySeed::<S> {
                    in_region: self.in_region,
                    kind: EntryKind::$entry,
                    _pack: PhantomData,
                })? {
                    entries.push(entry.into());
                }
                Ok(entries)
            }
        }
    };
}

/// What an entry map decodes into before it is typed by its list.
enum Decoded<S: InteractionSection> {
    Rule(RuleEntry),
    Param(ParamEntry<Partial<S>>),
    Cons(ConsEntry<S::Knobs>),
}

impl<S: InteractionSection> From<Decoded<S>> for RuleEntry {
    fn from(decoded: Decoded<S>) -> Self {
        match decoded {
            Decoded::Rule(rule) => rule,
            _ => unreachable!("a rules list decodes rules"),
        }
    }
}

impl<S: InteractionSection> From<Decoded<S>> for ParamEntry<Partial<S>> {
    fn from(decoded: Decoded<S>) -> Self {
        match decoded {
            Decoded::Param(entry) => entry,
            _ => unreachable!("a parameters list decodes parameter entries"),
        }
    }
}

impl<S: InteractionSection> From<Decoded<S>> for ConsEntry<S::Knobs> {
    fn from(decoded: Decoded<S>) -> Self {
        match decoded {
            Decoded::Cons(entry) => entry,
            _ => unreachable!("a consequences list decodes consequence entries"),
        }
    }
}

seq_seed!(Rules, RuleEntry, Rule);
seq_seed!(ParamList, ParamEntry<Partial<S>>, Param);
seq_seed!(ConsList, ConsEntry<S::Knobs>, Cons);

impl<S> Rules<S> {
    const fn new(in_region: bool) -> Self {
        Self::new_in(in_region)
    }
}

impl<S> ParamList<S> {
    const fn new() -> Self {
        Self::new_in(false)
    }
}

impl<S> ConsList<S> {
    const fn new() -> Self {
        Self::new_in(false)
    }
}

#[derive(Clone, Copy)]
enum EntryKind {
    Rule,
    Param,
    Cons,
}

struct EntrySeed<S> {
    in_region: bool,
    kind: EntryKind,
    _pack: PhantomData<fn() -> S>,
}

impl<'de, S: InteractionSection> DeserializeSeed<'de> for EntrySeed<S> {
    type Value = Decoded<S>;

    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
        d.deserialize_map(self)
    }
}

/// `on`/`off`, or a YAML boolean.
struct OnOff(bool);

impl<'de> Deserialize<'de> for OnOff {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl Visitor<'_> for V {
            type Value = OnOff;
            fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str("on or off")
            }
            fn visit_bool<E: serde::de::Error>(self, v: bool) -> Result<OnOff, E> {
                Ok(OnOff(v))
            }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<OnOff, E> {
                match v {
                    "on" => Ok(OnOff(true)),
                    "off" => Ok(OnOff(false)),
                    other => Err(E::custom(format!("biography is on or off, not '{other}'"))),
                }
            }
        }
        d.deserialize_any(V)
    }
}

impl<'de, S: InteractionSection> Visitor<'de> for EntrySeed<S> {
    type Value = Decoded<S>;

    fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("an entry: a map of roles and fields")
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
        match self.kind {
            EntryKind::Rule => rule::<S, A>(map, self.in_region).map(Decoded::Rule),
            EntryKind::Param => param::<S, A>(map, self.in_region).map(Decoded::Param),
            EntryKind::Cons => cons::<S, A>(map).map(Decoded::Cons),
        }
    }
}

fn rule<'de, S: InteractionSection, A: MapAccess<'de>>(
    mut map: A,
    in_region: bool,
) -> Result<RuleEntry, A::Error> {
    let mut action = None;
    let mut effect = None;
    let mut condition = None;
    let mut selectors = Selectors::any();
    let mut named: Vec<Role> = Vec::new();
    while let Some(key) = map.next_key::<String>()? {
        match key.as_str() {
            "action" => {
                let id: String = map.next_value()?;
                let Some(declared) = S::ACTIONS.iter().find(|a| a.action.as_str() == id) else {
                    let known: Vec<&str> = S::ACTIONS.iter().map(|a| a.action.as_str()).collect();
                    return Err(A::Error::custom(format!(
                        "'{id}' is not an action '{}' declares (it declares: {})",
                        S::ID.as_str(),
                        if known.is_empty() {
                            "none".to_owned()
                        } else {
                            known.join(", ")
                        }
                    )));
                };
                if in_region && !declared.regional {
                    return Err(A::Error::custom(format!(
                        "a region may not carry a rule about '{id}': '{}' does not let a place \
                         scope it",
                        S::ID.as_str()
                    )));
                }
                action = Some(declared);
            }
            "effect" => effect = Some(map.next_value::<Effect>()?),
            "while" => condition = Some(rule_condition::<S, A>(&mut map, in_region)?),
            other => match Role::named(other) {
                Some(role) => {
                    let selector: Selector = map.next_value()?;
                    selectors = selectors.with(role, selector);
                    named.push(role);
                }
                None => {
                    return Err(A::Error::custom(format!(
                        "'{other}' is not a key of a rule (action, effect, or a role)"
                    )));
                }
            },
        }
    }
    let action = action.ok_or_else(|| A::Error::custom("a rule names its action"))?;
    if let Some(role) = named.iter().find(|role| !action.roles.contains(role)) {
        let names: Vec<&str> = action.roles.iter().map(|role| role.name()).collect();
        return Err(A::Error::custom(format!(
            "the role '{}' is not declared for the action '{}' (its roles: {})",
            role.name(),
            action.action.as_str(),
            names.join(", ")
        )));
    }
    let effect =
        effect.ok_or_else(|| A::Error::custom("a rule states its effect: permit or forbid"))?;
    Ok(RuleEntry {
        action: action.action.clone(),
        selectors,
        effect,
        condition,
    })
}

/// A rule's `while` value (`ARC-384`): accepted on a region's rule of a pack that answers conditions
/// ([`InteractionSection::CONDITIONS`]); refused, while the decoder stands at it, on a world-level rule and in
/// the section of a pack that answers none.
fn rule_condition<'de, S: InteractionSection, A: MapAccess<'de>>(
    map: &mut A,
    in_region: bool,
) -> Result<Condition, A::Error> {
    if !S::CONDITIONS {
        return Err(A::Error::custom(format!(
            "'while' is not a key of the rules of '{}': it answers no condition",
            S::ID.as_str()
        )));
    }
    if !in_region {
        return Err(A::Error::custom(WHILE_ON_PARAMETERS_ONLY));
    }
    map.next_value()
}

/// The refusal of `while` anywhere but a parameter entry of the world's section (`ARC-380`).
const WHILE_ON_PARAMETERS_ONLY: &str = "'while' is a key of parameter entries and of a region's rules only: \
     a world-level rule, a consequence or a region's parameter entry carries no condition";

fn param<'de, S: InteractionSection, A: MapAccess<'de>>(
    mut map: A,
    in_region: bool,
) -> Result<ParamEntry<Partial<S>>, A::Error> {
    let mut fields = Partial::<S>::default();
    let mut selectors = Selectors::any();
    let mut condition = None;
    let mut named: Vec<Role> = Vec::new();
    let what = format!("the parameters of '{}'", S::ID.as_str());
    while let Some(key) = map.next_key::<String>()? {
        if key == "while" {
            condition = Some(condition_of::<S, A>(&mut map, in_region)?);
        } else if let Some(role) = Role::named(&key) {
            let selector = role_selector(&mut map, role, S::PARAMETER_ROLES, &what)?;
            selectors = selectors.with(role, selector);
            named.push(role);
        } else if !fields.decode_field(&key, &mut map)? {
            return Err(A::Error::custom(format!(
                "'{key}' is neither a role nor a parameter of '{}' (its parameters: {})",
                S::ID.as_str(),
                <Partial<S> as Fields>::NAMES.join(", ")
            )));
        }
    }
    field_roles::<S>(&fields.set_names(), &named, in_region).map_err(A::Error::custom)?;
    Ok(ParamEntry {
        selectors,
        condition,
        fields,
    })
}

/// A parameter entry's `while` value: refused in a region, and in the section of a pack that does not
/// answer conditions ([`InteractionSection::CONDITIONS`]), while the decoder stands at it (`ARC-380`).
fn condition_of<'de, S: InteractionSection, A: MapAccess<'de>>(
    map: &mut A,
    in_region: bool,
) -> Result<Condition, A::Error> {
    if in_region {
        return Err(A::Error::custom(WHILE_ON_PARAMETERS_ONLY));
    }
    if !S::CONDITIONS {
        return Err(A::Error::custom(format!(
            "'while' is not a key of the parameters of '{}': it answers no condition",
            S::ID.as_str()
        )));
    }
    map.next_value()
}

/// Whether a parameter entry that sets `set` and names the roles `named` — in a region when
/// `in_region` — respects its owner's per-field roles ([`InteractionSection::FIELD_ROLES`]); the
/// refusal, worded, otherwise. A field the owner does not list may be scoped by every parameter role.
pub(crate) fn field_roles<S: InteractionSection>(
    set: &[&str],
    named: &[Role],
    in_region: bool,
) -> Result<(), String> {
    for (field, allowed) in S::FIELD_ROLES {
        if !set.contains(field) {
            continue;
        }
        let names = || {
            allowed
                .iter()
                .map(|role| role.name())
                .collect::<Vec<_>>()
                .join(", ")
        };
        if let Some(role) = named.iter().find(|role| !allowed.contains(role)) {
            return Err(format!(
                "'{field}' of '{}' may not be scoped by the role '{}' (its roles: {})",
                S::ID.as_str(),
                role.name(),
                names()
            ));
        }
        if in_region && !allowed.contains(&Role::Place) {
            return Err(format!(
                "a region may not set '{field}': '{}' does not let a place scope it (its roles: {})",
                S::ID.as_str(),
                names()
            ));
        }
    }
    Ok(())
}

fn cons<'de, S: InteractionSection, A: MapAccess<'de>>(
    mut map: A,
) -> Result<ConsEntry<S::Knobs>, A::Error> {
    let mut fact = None;
    let mut audience = None;
    let mut biography = None;
    let mut knobs = S::Knobs::default();
    let mut selectors = Selectors::any();
    let mut named: Vec<Role> = Vec::new();
    while let Some(key) = map.next_key::<String>()? {
        match key.as_str() {
            "fact" => {
                let id: String = map.next_value()?;
                let Some(declared) = S::FACTS.iter().find(|f| f.fact.as_str() == id) else {
                    let known: Vec<&str> = S::FACTS.iter().map(|f| f.fact.as_str()).collect();
                    return Err(A::Error::custom(format!(
                        "'{id}' is not a fact '{}' lets a list govern (it declares: {})",
                        S::ID.as_str(),
                        if known.is_empty() {
                            "none".to_owned()
                        } else {
                            known.join(", ")
                        }
                    )));
                };
                fact = Some(declared);
            }
            "audience" => audience = Some(map.next_value::<Audience>()?),
            "biography" => biography = Some(map.next_value::<OnOff>()?.0),
            "while" => return Err(A::Error::custom(WHILE_ON_PARAMETERS_ONLY)),
            other => match Role::named(other) {
                Some(role) => {
                    let selector: Selector = map.next_value()?;
                    selectors = selectors.with(role, selector);
                    named.push(role);
                }
                None => {
                    if !knobs.decode_field(other, &mut map)? {
                        return Err(A::Error::custom(format!(
                            "'{other}' is not a key of a consequence (fact, audience, biography, a \
                             role, or a knob of '{}')",
                            S::ID.as_str()
                        )));
                    }
                }
            },
        }
    }
    let fact = fact.ok_or_else(|| A::Error::custom("a consequence names its fact"))?;
    if let Some(role) = named
        .iter()
        .find(|role| !fact.roles.iter().any(|(declared, _)| declared == *role))
    {
        return Err(A::Error::custom(format!(
            "the role '{}' is not declared for the fact '{}'",
            role.name(),
            fact.fact.as_str()
        )));
    }
    if let Some(audience) = audience {
        if audience < fact.default_audience {
            return Err(A::Error::custom(format!(
                "the audience of '{}' may only narrow: {audience:?} is wider than its owner's \
                 {:?}",
                fact.fact.as_str(),
                fact.default_audience
            )));
        }
        if audience > fact.narrowest {
            return Err(A::Error::custom(format!(
                "the audience of '{}' may not be narrower than {:?}",
                fact.fact.as_str(),
                fact.narrowest
            )));
        }
    }
    if biography.is_some() && !fact.biography_configurable {
        return Err(A::Error::custom(format!(
            "whether '{}' is biographical is its owner's, and '{}' does not let a list choose",
            fact.fact.as_str(),
            S::ID.as_str()
        )));
    }
    Ok(ConsEntry {
        fact: fact.fact.clone(),
        selectors,
        audience,
        biography,
        knobs,
    })
}

struct Regions<S>(PhantomData<fn() -> S>);

impl<S> Regions<S> {
    const fn new() -> Self {
        Self(PhantomData)
    }
}

impl<'de, S: InteractionSection> DeserializeSeed<'de> for Regions<S> {
    type Value = BTreeMap<EntityKey, Entries<S>>;

    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
        d.deserialize_map(self)
    }
}

impl<'de, S: InteractionSection> Visitor<'de> for Regions<S> {
    type Value = BTreeMap<EntityKey, Entries<S>>;

    fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("regions: a map of place keys to entries")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut regions = BTreeMap::new();
        while let Some(place) = map.next_key::<EntityKey>()? {
            let entries = map.next_value_seed(RegionSeed::<S>(PhantomData))?;
            if regions.insert(place.clone(), entries).is_some() {
                return Err(A::Error::custom(format!(
                    "the region '{place}' is listed twice"
                )));
            }
        }
        Ok(regions)
    }
}

struct RegionSeed<S>(PhantomData<fn() -> S>);

impl<'de, S: InteractionSection> DeserializeSeed<'de> for RegionSeed<S> {
    type Value = Entries<S>;

    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
        d.deserialize_map(self)
    }
}

impl<'de, S: InteractionSection> Visitor<'de> for RegionSeed<S> {
    type Value = Entries<S>;

    fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("a region: rules, parameters and consequences")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut entries = Entries::<S>::default();
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "rules" => entries.rules = map.next_value_seed(Rules::<S>::new(true))?,
                "parameters" => {
                    entries.parameters = map.next_value_seed(ParamList::<S>::new_in(true))?;
                }
                "consequences" => {
                    entries.consequences = map.next_value_seed(ConsList::<S>::new())?;
                }
                other => {
                    return Err(A::Error::custom(format!(
                        "'{other}' is not a key of a region (rules, parameters, consequences)"
                    )));
                }
            }
        }
        Ok(entries)
    }
}
