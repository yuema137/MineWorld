//! A world's place names cover the same languages everywhere (S33-h, `ARC-363`).
//!
//! No world declares the languages it supports: a place's `name.forms` (`ARC-363`) is the only record. The
//! rule is therefore read from the world itself: every locale that any named place of a world gives a form
//! in must have a form on every named place of that world. A world whose places have no forms (Bodies Yard)
//! passes, and a form that is dropped from one place (Lakeside's `zh_Hans` in `pier.yaml`, say) is caught
//! here on a pull request rather than only by the nightly baseline. An empty form is already refused by
//! `mineworld validate` ("a name must be 1 to 64 bytes"); this test also refuses it, so the rule holds
//! without the validator. Whether a translation is good is not checked.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use mineworld_authoring::Locale;

/// The repository root.
fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The tracked place files, by world: `worlds/<world>/places/*.yaml`.
fn place_files() -> BTreeMap<String, Vec<String>> {
    let output = Command::new("git")
        .arg("-C")
        .arg(repository())
        .args(["-c", "core.quotepath=off", "ls-files", "-z", "--", "worlds"])
        .output()
        .expect("git runs");
    assert!(output.status.success(), "git ls-files");
    let mut worlds: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for path in String::from_utf8(output.stdout)
        .expect("utf-8 paths")
        .split('\0')
    {
        let parts: Vec<&str> = path.split('/').collect();
        if let ["worlds", world, "places", file] = parts.as_slice()
            && file.ends_with(".yaml")
        {
            worlds
                .entry((*world).to_owned())
                .or_default()
                .push(path.to_owned());
        }
    }
    worlds
}

/// A named place's forms by canonical locale (empty when it has none), or `None` for a place without a
/// `name`. A key is read as the loader reads it, through `Locale::parse`, so `zh-Hans` and `zh_Hans` are the
/// same locale; a key that is no locale is pushed to `refused`.
fn forms_of(
    path: &str,
    value: &serde_json::Value,
    refused: &mut Vec<String>,
) -> Option<BTreeMap<String, String>> {
    let name = value.get("name")?;
    let mut forms = BTreeMap::new();
    if let Some(map) = name.get("forms").and_then(serde_json::Value::as_object) {
        for (key, form) in map {
            match Locale::parse(key) {
                Ok(locale) => {
                    forms.insert(
                        locale.as_str().to_owned(),
                        form.as_str().unwrap_or_default().to_owned(),
                    );
                }
                Err(error) => refused.push(format!("{path}: name.forms key {error}")),
            }
        }
    }
    Some(forms)
}

/// The rule over one world's named places, `(path, forms)`: one finding per place that lacks a locale
/// another place of the world has, or whose form is empty.
fn uncovered(places: &[(String, BTreeMap<String, String>)]) -> Vec<String> {
    let locales: BTreeSet<&String> = places.iter().flat_map(|(_, forms)| forms.keys()).collect();
    let mut findings = Vec::new();
    for (path, forms) in places {
        for locale in &locales {
            match forms.get(*locale) {
                None => findings.push(format!(
                    "{path}: no {locale} form, though another place of this world has one"
                )),
                Some(form) if form.trim().is_empty() => {
                    findings.push(format!("{path}: its {locale} form is empty"))
                }
                Some(_) => {}
            }
        }
    }
    findings
}

#[test]
fn every_named_place_of_a_world_has_a_form_in_each_of_its_worlds_locales() {
    let worlds = place_files();
    assert!(
        worlds.contains_key("lakeside"),
        "the scan finds Lakeside's place files"
    );
    let mut findings = Vec::new();
    let mut covered = 0;
    for (world, paths) in &worlds {
        let mut places = Vec::new();
        for path in paths {
            let text = std::fs::read_to_string(repository().join(path)).expect("readable");
            let value: serde_json::Value = serde_saphyr::from_str(&text).expect("YAML");
            let mut refused = Vec::new();
            if let Some(forms) = forms_of(path, &value, &mut refused) {
                places.push((path.clone(), forms));
            }
            findings.extend(refused);
        }
        if places.iter().any(|(_, forms)| !forms.is_empty()) {
            covered += 1;
        }
        let found = uncovered(&places);
        if !found.is_empty() {
            findings.push(format!("world {world}:\n  {}", found.join("\n  ")));
        }
    }
    assert!(
        covered >= 3,
        "Social Café, Market Town and Lakeside name their places in zh_Hans; found {covered} worlds with forms"
    );
    assert!(
        findings.is_empty(),
        "a world's place names cover the same languages everywhere (ARC-363):\n{}",
        findings.join("\n")
    );
}

#[test]
fn the_rule_finds_a_dropped_or_empty_form_and_passes_a_world_without_forms() {
    let place = |path: &str, forms: &[(&str, &str)]| {
        (
            path.to_owned(),
            forms
                .iter()
                .map(|(l, f)| ((*l).to_owned(), (*f).to_owned()))
                .collect::<BTreeMap<_, _>>(),
        )
    };
    let full = vec![
        place("pier.yaml", &[("zh_Hans", "码头")]),
        place("lane.yaml", &[("zh_Hans", "湖滨小巷")]),
    ];
    assert!(uncovered(&full).is_empty(), "a fully named world passes");
    let dropped = vec![
        place("pier.yaml", &[]),
        place("lane.yaml", &[("zh_Hans", "湖滨小巷")]),
    ];
    assert_eq!(
        uncovered(&dropped),
        ["pier.yaml: no zh_Hans form, though another place of this world has one"],
        "a dropped form is found, naming the place and the locale"
    );
    let empty = vec![
        place("pier.yaml", &[("zh_Hans", " ")]),
        place("lane.yaml", &[("zh_Hans", "湖滨小巷")]),
    ];
    assert_eq!(uncovered(&empty), ["pier.yaml: its zh_Hans form is empty"]);
    let mut refused = Vec::new();
    let spelled: serde_json::Value =
        serde_saphyr::from_str("name:\n  default: The Pier\n  forms:\n    zh-Hans: 码头\n")
            .expect("YAML");
    let hyphen = forms_of("pier.yaml", &spelled, &mut refused).expect("named");
    assert!(refused.is_empty(), "zh-Hans is a locale: {refused:?}");
    let with_hyphen = vec![
        ("pier.yaml".to_owned(), hyphen),
        place("lane.yaml", &[("zh_Hans", "湖滨小巷")]),
    ];
    assert!(
        uncovered(&with_hyphen).is_empty(),
        "zh-Hans and zh_Hans are one locale, as Locale::parse reads them"
    );
    let bad: serde_json::Value =
        serde_saphyr::from_str("name:\n  default: X\n  forms:\n    Chinese: 码头\n").expect("YAML");
    forms_of("x.yaml", &bad, &mut refused);
    assert_eq!(
        refused.len(),
        1,
        "a key that is no locale is its own finding: {refused:?}"
    );
    let none = vec![place("yard.yaml", &[]), place("shed.yaml", &[])];
    assert!(
        uncovered(&none).is_empty(),
        "a world with no forms declares no language and passes"
    );
}
