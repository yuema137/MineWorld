//! Conditional parameter entries, `while: <condition>` (`docs/DECISIONS.md` `ARC-380`;
//! `docs/MODULE_SPEC.md` §4.2; `pr-gov-a-provisions.md` §3.2, C2).
//!
//! Sections are decoded from JSON text — the decoder the loader uses for YAML is the same `Deserialize`
//! impl, and `serde_json` reports a refusal at its line and column too — then resolved against classes,
//! and looked up with and without the condition held.
//!
//! ```text
//! held / unheld          a held condition overrides; an unheld one is ignored; nothing held = parameters()
//! opt-in                 a pack that answers no condition refuses `while` at its line and column
//! parameter entries only `while` in a rule, a consequence or a region is refused
//! precedence             specificity first, then condition; a later level takes its fields back
//! ambiguity              equal specificity, overlapping, disagreeing conditional entries are refused
//! bounds                 a conditional entry's values are decoded against the owner's bounds
//! encoding               a section without `while` encodes with no new key
//! ```

use std::collections::BTreeSet;

use mineworld_authoring::{ClassDefinition, ClassName, ConfigurationRefusal, EntityClasses};
use mineworld_contracts::{
    ActionTypeId, ComponentTypeId, EntityKey, EntityType, EventTypeId, SystemId, Tag, Tags,
};
use mineworld_kernel::{System, SystemDeclaration, SystemIdentity, SystemVersion};
use mineworld_sdk::SystemPack;
use mineworld_sdk::interactions::{
    ActionDecl, Audience, Condition, FactDecl, InteractionSection, Position, Resolved, Role,
    RoleSubjects, Section, resolve,
};

mineworld_sdk::parameters! {
    /// The probe's numbers.
    pub struct Numbers, partial NumbersPartial {
        /// Whether something costs.
        enabled: bool = false, false ..= true;
        /// How much.
        rate: u32 = 10, 0 ..= 100;
    }
}

const ACT: ActionTypeId = ActionTypeId::from_static("probe-act");
const FACT: EventTypeId = EventTypeId::from_static("probe-fact");

macro_rules! probe {
    ($Pack:ident, $id:literal, $conditions:expr) => {
        #[derive(Debug, Clone, Default, PartialEq)]
        struct $Pack;

        impl SystemIdentity for $Pack {
            const ID: SystemId = SystemId::from_static($id);
        }

        impl System for $Pack {
            const VERSION: SystemVersion = SystemVersion::new(1);

            fn declaration(&self) -> SystemDeclaration {
                SystemDeclaration::of::<Self>()
            }
        }

        impl SystemPack for $Pack {
            const PACKAGE: mineworld_sdk::Package = mineworld_sdk::package!();
        }

        impl InteractionSection for $Pack {
            type Parameters = Numbers;
            type Knobs = ();
            const CONFIGURED: EventTypeId =
                EventTypeId::from_static(concat!($id, "-interactions-configured"));
            const COMPONENT: ComponentTypeId =
                ComponentTypeId::from_static(concat!($id, "-interactions"));
            const ACTIONS: &'static [ActionDecl] = &[ActionDecl {
                action: ACT,
                roles: &[Role::Actor],
                regional: true,
            }];
            const FACTS: &'static [FactDecl] = &[FactDecl {
                fact: FACT,
                roles: &[(Role::Actor, Position::Subject(0))],
                default_audience: Audience::Public,
                narrowest: Audience::Participants,
                biography_configurable: true,
            }];
            const PARAMETER_ROLES: &'static [Role] = &[Role::Actor, Role::Target, Role::Place];
            const CONDITIONS: bool = $conditions;

            fn encode(resolved: &Resolved<Self>) -> Vec<u8> {
                serde_json::to_vec(resolved).expect("encodes")
            }

            fn decode(payload: &[u8]) -> Result<Resolved<Self>, String> {
                serde_json::from_slice(payload).map_err(|error| error.to_string())
            }
        }
    };
}

probe!(Answers, "answers", true);
probe!(Silent, "silent", false);

fn classes() -> EntityClasses {
    EntityClasses::try_from(vec![ClassDefinition {
        class: ClassName::from_static("exempt"),
        of: EntityType::Person,
        tag: Tag::new("exempt").expect("a tag"),
    }])
    .expect("valid")
}

fn decoded<S: InteractionSection>(json: &str) -> Result<Section<S>, String> {
    serde_json::from_str::<Section<S>>(json).map_err(|error| error.to_string())
}

fn resolved(json: &str) -> Result<Resolved<Answers>, ConfigurationRefusal> {
    resolve(&decoded::<Answers>(json).expect("decodes"), &classes())
}

fn held(ids: &[&str]) -> BTreeSet<Condition> {
    ids.iter()
        .map(|id| Condition::new(*id).expect("an id"))
        .collect()
}

/// The parameters for a person with `tags`, at the base, while `ids` hold.
fn lookup(resolved: &Resolved<Answers>, tags: &Tags, ids: &[&str]) -> Numbers {
    let subjects = RoleSubjects::none().with(Role::Actor, EntityType::Person, tags);
    resolved
        .base
        .parameters_while(&classes(), &subjects, &held(ids))
}

fn person(values: &[&str]) -> Tags {
    Tags::new(values.iter().map(|value| Tag::new(*value).expect("a tag")))
}

const ON: Numbers = Numbers {
    enabled: true,
    rate: 5,
};
const OFF: Numbers = Numbers {
    enabled: false,
    rate: 10,
};

/// The design's example: off by default, on with rate 5 while `fines` holds; anything else held is
/// ignored, and with nothing held the lookup is exactly `parameters()`.
#[test]
fn a_held_condition_overrides_and_an_unheld_one_is_ignored() {
    let resolved = resolved(
        r#"{ "parameters": [
              { "enabled": false },
              { "while": "fines", "enabled": true, "rate": 5 } ] }"#,
    )
    .expect("resolves");
    let anyone = person(&[]);
    assert_eq!(lookup(&resolved, &anyone, &[]), OFF);
    assert_eq!(lookup(&resolved, &anyone, &["other"]), OFF);
    assert_eq!(lookup(&resolved, &anyone, &["fines"]), ON);
    let subjects = RoleSubjects::none().with(Role::Actor, EntityType::Person, &anyone);
    assert_eq!(resolved.base.parameters(&classes(), &subjects), OFF);
    assert_eq!(resolved.conditions(), held(&["fines"]));
}

/// A pack that answers no condition refuses `while` while the decoder stands at it.
#[test]
fn a_pack_that_answers_no_condition_refuses_while_at_its_line_and_column() {
    let refusal =
        decoded::<Silent>("{ \"parameters\": [\n  { \"while\": \"fines\", \"rate\": 5 } ] }")
            .expect_err("refused");
    assert!(
        refusal.contains("'while' is not a key of the parameters of 'silent'")
            && refusal.contains("line 2"),
        "{refusal}"
    );
    // And the same section without it decodes.
    decoded::<Silent>("{ \"parameters\": [ { \"rate\": 5 } ] }").expect("decodes");
}

/// `while` belongs to the world's parameter entries and a region's rules (`ARC-384`): a world-level rule, a
/// consequence and a region's parameter entry are refused.
#[test]
fn while_in_a_world_rule_a_consequence_or_a_region_parameter_is_refused() {
    for json in [
        r#"{ "rules": [ { "action": "probe-act", "effect": "forbid", "while": "fines" } ] }"#,
        r#"{ "consequences": [ { "fact": "probe-fact", "while": "fines", "biography": "on" } ] }"#,
        r#"{ "regions": { "cafe": { "parameters": [ { "while": "fines", "rate": 5 } ] } } }"#,
    ] {
        let refusal = decoded::<Answers>(json).expect_err(json);
        assert!(
            refusal.contains("'while' is a key of parameter entries and of a region's rules only")
                && refusal.contains("line 1"),
            "{refusal}"
        );
    }
}

/// A conditional entry's values are decoded against the owner's bounds, and its id against the grammar.
#[test]
fn a_conditional_entry_out_of_bounds_or_misnamed_is_refused() {
    let refusal = decoded::<Answers>(r#"{ "parameters": [ { "while": "fines", "rate": 101 } ] }"#)
        .expect_err("refused");
    assert!(refusal.contains("'rate' is 0 … 100, not 101"), "{refusal}");
    let refusal = decoded::<Answers>(r#"{ "parameters": [ { "while": "Fines!", "rate": 1 } ] }"#)
        .expect_err("refused");
    assert!(refusal.contains("is not a condition id"), "{refusal}");
}

/// Specificity first: an actor-scoped unconditional entry keeps its person exempt while the condition
/// holds; an author reaches them with a conditional entry naming the same role.
#[test]
fn an_entry_naming_more_roles_beats_a_held_unscoped_conditional() {
    let resolved = resolved(
        r#"{ "parameters": [
              { "enabled": false },
              { "actor": "exempt", "enabled": false },
              { "while": "fines", "enabled": true, "rate": 5 } ] }"#,
    )
    .expect("resolves");
    let (exempt, plain) = (person(&["exempt"]), person(&[]));
    assert_eq!(lookup(&resolved, &plain, &["fines"]), ON);
    // The exempt person keeps `enabled: false`; the rate, which the exempt entry does not set, is the
    // conditional entry's.
    assert_eq!(
        lookup(&resolved, &exempt, &["fines"]),
        Numbers {
            enabled: false,
            rate: 5
        }
    );
    let reached = self::resolved(
        r#"{ "parameters": [
              { "actor": "exempt", "enabled": false },
              { "while": "fines", "actor": "exempt", "enabled": true } ] }"#,
    )
    .expect("resolves");
    assert!(lookup(&reached, &exempt, &["fines"]).enabled);
    assert!(!lookup(&reached, &exempt, &[]).enabled);
}

/// Then condition: between entries of equal specificity, the held conditional one wins, whichever is
/// written first.
#[test]
fn a_held_conditional_beats_an_unconditional_entry_of_equal_specificity() {
    for json in [
        r#"{ "parameters": [ { "actor": "exempt", "rate": 1 },
                             { "while": "fines", "actor": "exempt", "rate": 50 } ] }"#,
        r#"{ "parameters": [ { "while": "fines", "actor": "exempt", "rate": 50 },
                             { "actor": "exempt", "rate": 1 } ] }"#,
    ] {
        let resolved = resolved(json).expect("resolves");
        let exempt = person(&["exempt"]);
        assert_eq!(lookup(&resolved, &exempt, &["fines"]).rate, 50, "{json}");
        assert_eq!(lookup(&resolved, &exempt, &[]).rate, 1, "{json}");
    }
}

/// Levels still come first: a region's unconditional entry with the same selectors takes back the
/// fields it sets from the world's conditional entry, at its place only.
#[test]
fn a_regions_unconditional_entry_takes_its_fields_back_from_a_conditional_one() {
    let section = decoded::<Answers>(
        r#"{ "parameters": [ { "while": "fines", "enabled": true, "rate": 5 } ],
             "regions": { "cafe": { "parameters": [ { "enabled": false } ] } } }"#,
    )
    .expect("decodes");
    let resolved = resolve(&section, &classes()).expect("resolves");
    let anyone = person(&[]);
    let subjects = RoleSubjects::none().with(Role::Actor, EntityType::Person, &anyone);
    let at_cafe = resolved
        .at(Some(&EntityKey::new("cafe").expect("a key")))
        .parameters_while(&classes(), &subjects, &held(&["fines"]));
    assert_eq!(
        at_cafe,
        Numbers {
            enabled: false,
            rate: 5
        }
    );
    assert_eq!(lookup(&resolved, &anyone, &["fines"]), ON);
}

/// Two conditional entries of equal specificity that overlap and disagree are refused, naming both —
/// with different conditions (the loader cannot prove they never hold together) or the same.
#[test]
fn equal_specificity_disagreeing_conditional_entries_are_ambiguous() {
    for json in [
        r#"{ "parameters": [ { "while": "fines", "rate": 5 },
                             { "while": "levy", "rate": 6 } ] }"#,
        r#"{ "parameters": [ { "while": "fines", "actor": "exempt", "rate": 5 },
                             { "while": "levy", "actor": "person", "rate": 6 } ] }"#,
        r#"{ "parameters": [ { "while": "fines", "rate": 5 },
                             { "while": "fines", "rate": 6 } ] }"#,
    ] {
        match resolved(json) {
            Err(ConfigurationRefusal::Ambiguous { field, .. }) => assert_eq!(field, "rate"),
            other => panic!("{json}: expected Ambiguous, got {other:?}"),
        }
    }
    // Agreeing, or of different specificity, they are not.
    resolved(
        r#"{ "parameters": [ { "while": "fines", "rate": 5 },
                             { "while": "levy", "rate": 5 },
                             { "while": "levy", "actor": "exempt", "rate": 7 } ] }"#,
    )
    .expect("resolves");
}

/// A section without `while` encodes with no key it did not have before: what keeps every existing
/// world's configured fact and component byte-identical (I-GA-2).
#[test]
fn a_section_without_while_encodes_no_new_key() {
    let plain =
        resolved(r#"{ "parameters": [ { "rate": 5 }, { "actor": "exempt", "rate": 1 } ] }"#)
            .expect("resolves");
    let bytes = String::from_utf8(Answers::encode(&plain)).expect("utf-8");
    assert!(
        !bytes.contains("conditional") && !bytes.contains("condition"),
        "{bytes}"
    );
    let with =
        resolved(r#"{ "parameters": [ { "while": "fines", "rate": 5 } ] }"#).expect("resolves");
    let encoded = Answers::encode(&with);
    assert_eq!(Answers::decode(&encoded).expect("decodes"), with);
}

// ---- `while:` on a region's rule entries (`ARC-384`; `pr-g20-a1-region-while.md`) -----------------------------

/// The effect of `probe-act` at the café, for a person with `tags`, while `ids` hold.
fn at_cafe(json: &str, tags: &Tags, ids: &[&str]) -> Option<mineworld_sdk::interactions::Effect> {
    let resolved = resolved(json).expect("resolves");
    let subjects = RoleSubjects::none().with(Role::Actor, EntityType::Person, tags);
    resolved
        .at(Some(&EntityKey::new("cafe").expect("a key")))
        .rule_effect_while(&classes(), &ACT, &subjects, &held(ids))
}

/// A region's rule may carry `while`; a world-level rule may not, nor any rule of a pack that answers no
/// condition — each refused at its line and column.
#[test]
fn while_on_a_region_rule_is_accepted_only_for_a_pack_that_answers_conditions() {
    let region = r#"{ "regions": { "cafe": { "rules": [
        { "action": "probe-act", "effect": "forbid", "while": "quiet" } ] } } }"#;
    let resolved = resolved(region).expect("accepted");
    assert_eq!(resolved.conditions(), held(&["quiet"]));
    let refusal = decoded::<Silent>(region).expect_err("refused");
    assert!(
        refusal.contains("'while' is not a key of the rules of 'silent'")
            && refusal.contains("line 2"),
        "{refusal}"
    );
    let world = decoded::<Answers>(
        r#"{ "rules": [ { "action": "probe-act", "effect": "forbid", "while": "quiet" } ] }"#,
    )
    .expect_err("refused");
    assert!(
        world.contains("region's rules only") && world.contains("line 1"),
        "{world}"
    );
}

/// The five precedence cases (A1 acceptance 2), at the café.
#[test]
fn region_rule_precedence_is_specificity_then_held_condition_then_forbid() {
    use mineworld_sdk::interactions::Effect::{Forbid, Permit};
    let (plain, exempt) = (person(&[]), person(&["exempt"]));
    // An unconditional permit against a held conditional forbid of equal specificity: forbid.
    let quiet = r#"{ "regions": { "cafe": { "rules": [
        { "action": "probe-act", "effect": "permit" },
        { "action": "probe-act", "effect": "forbid", "while": "quiet" } ] } } }"#;
    assert_eq!(at_cafe(quiet, &plain, &["quiet"]), Some(Forbid));
    // A conditional rule whose condition does not hold is ignored.
    assert_eq!(at_cafe(quiet, &plain, &[]), Some(Permit));
    assert_eq!(at_cafe(quiet, &plain, &["other"]), Some(Permit));
    // A held conditional permit against an unconditional forbid: permit.
    let open = r#"{ "regions": { "cafe": { "rules": [
        { "action": "probe-act", "effect": "forbid" },
        { "action": "probe-act", "effect": "permit", "while": "open" } ] } } }"#;
    assert_eq!(at_cafe(open, &plain, &["open"]), Some(Permit));
    assert_eq!(at_cafe(open, &plain, &[]), Some(Forbid));
    // Two held conditionals disagreeing: forbid.
    let both = r#"{ "regions": { "cafe": { "rules": [
        { "action": "probe-act", "effect": "permit", "while": "open" },
        { "action": "probe-act", "effect": "forbid", "while": "quiet" } ] } } }"#;
    assert_eq!(at_cafe(both, &plain, &["open", "quiet"]), Some(Forbid));
    assert_eq!(at_cafe(both, &plain, &["open"]), Some(Permit));
    // A more specific unconditional rule beats a less specific held conditional one.
    let specific = r#"{ "regions": { "cafe": { "rules": [
        { "action": "probe-act", "actor": "exempt", "effect": "permit" },
        { "action": "probe-act", "effect": "forbid", "while": "quiet" } ] } } }"#;
    assert_eq!(at_cafe(specific, &exempt, &["quiet"]), Some(Permit));
    assert_eq!(at_cafe(specific, &plain, &["quiet"]), Some(Forbid));
}

/// With nothing held, the lookup is exactly `rule_effect`; a world rule elsewhere is untouched, and a
/// section without `while` on a rule encodes no new key.
#[test]
fn nothing_held_is_the_old_lookup_and_the_old_encoding() {
    let json = r#"{ "rules": [ { "action": "probe-act", "effect": "permit" } ],
        "regions": { "cafe": { "rules": [
        { "action": "probe-act", "effect": "forbid", "while": "quiet" } ] } } }"#;
    let resolved = resolved(json).expect("resolves");
    let tags = person(&[]);
    let subjects = RoleSubjects::none().with(Role::Actor, EntityType::Person, &tags);
    let cafe = resolved.at(Some(&EntityKey::new("cafe").expect("a key")));
    assert_eq!(
        cafe.rule_effect(&classes(), &ACT, &subjects),
        cafe.rule_effect_while(&classes(), &ACT, &subjects, &BTreeSet::new())
    );
    assert_eq!(
        resolved
            .base
            .rule_effect_while(&classes(), &ACT, &subjects, &held(&["quiet"])),
        Some(mineworld_sdk::interactions::Effect::Permit),
        "the condition lives in the café's region only"
    );
    let plain = self::resolved(
        r#"{ "regions": { "cafe": { "rules": [
        { "action": "probe-act", "effect": "forbid" } ] } } }"#,
    )
    .expect("resolves");
    let bytes = String::from_utf8(Answers::encode(&plain)).expect("utf-8");
    assert!(!bytes.contains("condition"), "{bytes}");
}
