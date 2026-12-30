//! Every type an extension line of the installed set lists is an installed pack, once per line
//! (`DECISIONS.md` `ARC-62` item 5, `ARC-39` item 6; step-11 SD-R8).
//!
//! The compiler already refuses a listed type that does not implement its line's trait. What it cannot
//! see is whether that type is also a pack this build installs: an implementation whose pack is not
//! installed would be registered by every host and asked in every world, while no world could ever
//! enable the pack whose state it reads. And one type listed twice would be refused only when a host
//! first registers. This guard holds both on the real set — whose lines today are presence's arrival
//! resolvers, movement's wayfinders, happenings' generators (empty) and the advance stops (sleep) — and a
//! stub set that lists,
//! twice, a type it does not install
//! is its negative control.
//!
//! The file keeps its name from when the line was spelled `resolution:` (the seam scan lists it).

use std::collections::BTreeSet;

/// What is wrong with an installed set's extension lines: types that are not installed packs, and
/// types listed more than once on one line.
fn faults(
    lines: Vec<(&'static str, Vec<&'static str>)>,
    installed: Vec<&'static str>,
) -> Vec<String> {
    let installed: BTreeSet<&str> = installed.into_iter().collect();
    let mut faults = Vec::new();
    for (_, types) in lines {
        let mut seen = BTreeSet::new();
        for listed in types {
            if !installed.contains(listed) {
                faults.push(format!(
                    "'{listed}' is listed on an extension line but is not an installed pack"
                ));
            }
            if !seen.insert(listed) {
                faults.push(format!("'{listed}' is listed twice on one extension line"));
            }
        }
    }
    faults
}

#[test]
fn every_type_on_an_extension_line_is_an_installed_pack_listed_once() {
    use mineworld_installed_systems::{AVAILABLE, Capability};

    let lines = Capability::extension_types();
    assert_eq!(
        lines.len(),
        9,
        "the real set has presence's line, movement's, bodies', relationships', happenings', the advance \
         stops', governance's, presence's lessons and presence's closed senses"
    );
    let installed = AVAILABLE.into_iter().map(Capability::type_name).collect();
    let faults = faults(lines, installed);
    assert!(faults.is_empty(), "{faults:#?}");
}

/// The negative control: a set that installs one stub pack and lists, on an extension line, a type that
/// is not among its packs — twice.
mod stray {
    use mineworld_contracts::SystemId;
    use mineworld_kernel::{System, SystemDeclaration, SystemIdentity, SystemVersion, WorldRead};
    use mineworld_presence::{ArrivalResolver, Arriving, PerceptionProvider, Resolution};
    use mineworld_sdk::SystemPack;

    #[derive(Default)]
    pub struct Lone;

    impl SystemIdentity for Lone {
        const ID: SystemId = SystemId::from_static("lone");
    }

    impl System for Lone {
        const VERSION: SystemVersion = SystemVersion::new(1);

        fn declaration(&self) -> SystemDeclaration {
            SystemDeclaration::of::<Self>()
        }
    }

    impl PerceptionProvider for Lone {}

    impl SystemPack for Lone {
        const PACKAGE: mineworld_sdk::Package = mineworld_sdk::package!();
    }

    /// An implementation whose pack this set does not install.
    #[derive(Default)]
    pub struct Stray;

    impl ArrivalResolver for Stray {
        fn resolver_of(&self) -> SystemId {
            SystemId::from_static("stray")
        }

        fn resolve(&self, _: &WorldRead<'_>, _: &Arriving, so_far: Resolution) -> Resolution {
            so_far
        }
    }

    mineworld_sdk::installed! {
        perception: mineworld_presence::PerceptionProvider;
        extension mineworld_presence::ArrivalResolver => mineworld_presence::register_resolvers: [Stray, Stray,];
        Lone => Lone,
    }
}

#[test]
fn the_guard_sees_a_type_that_is_not_installed_and_one_listed_twice() {
    let lines = stray::Capability::extension_types();
    let installed = stray::AVAILABLE
        .into_iter()
        .map(stray::Capability::type_name)
        .collect();
    let stray = std::any::type_name::<stray::Stray>();
    assert_eq!(
        faults(lines, installed),
        [
            format!("'{stray}' is listed on an extension line but is not an installed pack"),
            format!("'{stray}' is listed on an extension line but is not an installed pack"),
            format!("'{stray}' is listed twice on one extension line"),
        ]
    );
}

/// Every installed pack whose configuration accepts `while:` answers what a provision would change (`ARC-412`). Without
/// this, a voter could read "No rule in this world is tied to it." of a provision a later pack is tied to.
#[test]
fn every_pack_that_accepts_a_condition_words_what_a_provision_changes() {
    use mineworld_installed_systems::{AVAILABLE, Capability};
    use serde_json::Value;

    fn names_while(schema: &Value) -> bool {
        match schema {
            Value::Object(fields) => {
                fields
                    .get("properties")
                    .and_then(Value::as_object)
                    .is_some_and(|properties| properties.contains_key("while"))
                    || fields.values().any(names_while)
            }
            Value::Array(items) => items.iter().any(names_while),
            _ => false,
        }
    }
    Capability::register_extensions();
    let answering = mineworld_governance::registered_effects().expect("registered");
    let conditional: Vec<_> = {
        let mut ids: Vec<_> = AVAILABLE
            .into_iter()
            .filter(|pack| {
                pack.configuration_schema().is_some_and(|schema| {
                    names_while(&serde_json::to_value(&schema).expect("a schema is JSON"))
                })
            })
            .map(Capability::id)
            .collect();
        ids.sort();
        ids
    };
    assert!(!conditional.is_empty(), "the gate sees conditions at all");
    assert_eq!(answering, conditional);
}

/// The same guard for the occasions line (`ARC-398`): every type the host-only scheduling channel lists
/// is an installed pack, once; and the generated lookup answers `Some` for exactly the listed packs.
#[test]
fn every_type_on_the_occasions_line_is_an_installed_pack_listed_once() {
    use mineworld_installed_systems::{AVAILABLE, Capability};

    let listed = Capability::occasion_types();
    assert!(
        !listed.is_empty(),
        "the real set lists its occasion providers"
    );
    let installed: Vec<&'static str> = AVAILABLE.into_iter().map(Capability::type_name).collect();
    let faults = faults(vec![("occasions", listed.clone())], installed);
    assert!(faults.is_empty(), "{faults:#?}");

    // No composition: what a provider is built with outside a world (the macro's own path to the type).
    let contexts = mineworld_sdk::__private::ProviderContexts::none();
    let answering: Vec<&'static str> = AVAILABLE
        .into_iter()
        .filter(|capability| capability.occasion_provider(&contexts).is_some())
        .map(Capability::type_name)
        .collect();
    let mut expected = listed;
    expected.sort_unstable();
    let mut answering_sorted = answering;
    answering_sorted.sort_unstable();
    assert_eq!(answering_sorted, expected);
}
