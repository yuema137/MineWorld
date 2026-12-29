//! What differs between two compositions at one position, in words: for the person whose save is refused.
//!
//! A save is opened only by a world whose systems declare exactly what they declared when it was written
//! (`replay::check_composition`). The system's name alone does not say what moved, because it is the same on
//! both sides whenever a declaration gained or lost something.

use std::fmt::Display;

use mineworld_kernel::{InstalledSystemRecord, SystemDeclaration};

/// The first thing that differs between what the save has at a position and what the running world has there.
pub(crate) fn between(
    saved: Option<&InstalledSystemRecord>,
    running: Option<&InstalledSystemRecord>,
) -> String {
    let (saved, running) = match (saved, running) {
        (Some(saved), Some(running)) => (saved, running),
        (Some(saved), None) => return format!("only the save has '{}'", system(saved)),
        (None, Some(running)) => return format!("only this world has '{}'", system(running)),
        (None, None) => return "nothing".to_owned(),
    };
    if system(saved) != system(running) {
        return format!(
            "the save has '{}' there, this world '{}'",
            system(saved),
            system(running)
        );
    }
    let name = system(running);
    match declared(&saved.declaration, &running.declaration) {
        Some(difference) => format!("'{name}': {difference}"),
        None if saved.enabled != running.enabled => {
            let said = |enabled| if enabled { "enabled" } else { "disabled" };
            format!(
                "'{name}' is {} in the save and {} in this world",
                said(saved.enabled),
                said(running.enabled)
            )
        }
        None => format!("'{name}' declares the same things otherwise"),
    }
}

fn system(record: &InstalledSystemRecord) -> &mineworld_contracts::SystemId {
    record.declaration.system()
}

fn declared(saved: &SystemDeclaration, running: &SystemDeclaration) -> Option<String> {
    let components = |of: &SystemDeclaration| -> Vec<String> {
        of.owns()
            .iter()
            .map(|owned| {
                let version = owned.schema_version().value();
                format!("{} (schema {version})", owned.component_type())
            })
            .collect()
    };
    let borrowed = |of: &SystemDeclaration| -> Vec<String> {
        of.emits_owned_by_others()
            .iter()
            .map(|(event, owner)| format!("{event} of {owner}"))
            .collect()
    };
    listed("component", &components(saved), &components(running))
        .or_else(|| listed("action", saved.provides(), running.provides()))
        .or_else(|| listed("stated fact", saved.emits(), running.emits()))
        .or_else(|| listed("internal fact", saved.internal(), running.internal()))
        .or_else(|| listed("borrowed fact", &borrowed(saved), &borrowed(running)))
        .or_else(|| listed("fact listened to", saved.subscribes(), running.subscribes()))
        .or_else(|| listed("dependency", saved.depends_on(), running.depends_on()))
}

/// How the lists `saved` and `running` of `kind` differ: what one has and the other lacks, else their order.
fn listed<T: Display + PartialEq>(kind: &str, saved: &[T], running: &[T]) -> Option<String> {
    if saved == running {
        return None;
    }
    let lacking = |of: &[T], other: &[T]| -> Vec<String> {
        of.iter()
            .filter(|each| !other.contains(each))
            .map(|each| format!("`{each}`"))
            .collect()
    };
    let (new, gone) = (lacking(running, saved), lacking(saved, running));
    let mut said = Vec::new();
    if !new.is_empty() {
        said.push(format!("the save is without {kind} {}", new.join(", ")));
    }
    if !gone.is_empty() {
        said.push(format!("this world is without {kind} {}", gone.join(", ")));
    }
    if said.is_empty() {
        said.push(format!("each {kind} is there, in another order or number"));
    }
    Some(said.join("; "))
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{InstalledSystemRecord, between};

    /// `presence` as a save holds it, with `changes` made to its declaration.
    fn record(changes: Value) -> InstalledSystemRecord {
        let mut record = json!({ "enabled": true, "declaration": {
            "system": "presence", "version": 3, "depends_on": [],
            "owns": [{ "component_type": "presence", "owner": "presence", "schema_version": 1 }],
            "provides": [], "emits": ["arrived", "person-entered-place"],
            "emits_owned_by_others": [], "subscribes": ["arrived"] } });
        for (field, value) in changes.as_object().expect("fields") {
            record["declaration"][field] = value.clone();
        }
        serde_json::from_value(record).expect("a record")
    }

    #[test]
    fn the_part_that_differs_is_named() {
        let plain = record(json!({}));
        let own = |name: &str, schema: u32| json!({ "component_type": name, "owner": "presence", "schema_version": schema });
        let more = record(json!({ "owns": [own("presence", 1), own("place-uses", 1)] }));
        let said = |saved: &InstalledSystemRecord, running: &InstalledSystemRecord| {
            between(Some(saved), Some(running))
        };
        // #1067: every save from before #980, and then every save from between the two.
        assert_eq!(
            said(&plain, &more),
            "'presence': the save is without component `place-uses (schema 1)`"
        );
        assert_eq!(
            said(&more, &plain),
            "'presence': this world is without component `place-uses (schema 1)`"
        );
        assert_eq!(
            said(&plain, &record(json!({ "owns": [own("presence", 2)] }))),
            "'presence': the save is without component `presence (schema 2)`; \
             this world is without component `presence (schema 1)`"
        );
        assert_eq!(
            said(
                &plain,
                &record(json!({ "emits": ["person-entered-place", "arrived"] }))
            ),
            "'presence': each stated fact is there, in another order or number"
        );
        assert_eq!(
            said(&plain, &record(json!({ "internal": ["arrived"] }))),
            "'presence': the save is without internal fact `arrived`"
        );
        let mut off = plain.clone();
        off.enabled = false;
        assert_eq!(
            said(&off, &plain),
            "'presence' is disabled in the save and enabled in this world"
        );
        assert_eq!(
            said(&record(json!({ "system": "home" })), &plain),
            "the save has 'home' there, this world 'presence'"
        );
        assert_eq!(
            between(None, Some(&plain)),
            "only this world has 'presence'"
        );
        assert_eq!(between(Some(&plain), None), "only the save has 'presence'");
    }
}
