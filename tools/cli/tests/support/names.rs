//! The names a World Pack's place files author (`DECISIONS.md` `ARC-363`), read from the files themselves,
//! so a test's expected names never come from the code under test.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

/// One place's authored name: the default, and its forms by locale.
pub struct AuthoredName {
    pub default: String,
    pub forms: BTreeMap<String, String>,
}

impl AuthoredName {
    /// The form written for exactly `locale`, else the default.
    pub fn written_in(&self, locale: &str) -> &str {
        self.forms
            .get(locale)
            .map_or(self.default.as_str(), String::as_str)
    }

    /// The default and every form.
    pub fn every_spelling(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.default.as_str()).chain(self.forms.values().map(String::as_str))
    }
}

/// The name `places/<key>.yaml` of `world` authors: the short form or `{ default, forms }`.
///
/// # Panics
///
/// When the file does not read or names no place: every shipped place is named.
pub fn place(world: &Path, key: &str) -> AuthoredName {
    let path = world.join("places").join(format!("{key}.yaml"));
    parse(&std::fs::read_to_string(&path).expect("a place file reads"))
        .unwrap_or_else(|| panic!("{} names no place", path.display()))
}

/// Every place's authored name in `world`, in file-name order.
pub fn places(world: &Path) -> Vec<AuthoredName> {
    let mut files: Vec<_> = std::fs::read_dir(world.join("places"))
        .expect("a places directory")
        .map(|entry| entry.expect("an entry").path())
        .collect();
    files.sort();
    files
        .iter()
        .map(|path| {
            parse(&std::fs::read_to_string(path).expect("a place file reads"))
                .unwrap_or_else(|| panic!("{} names no place", path.display()))
        })
        .collect()
}

fn parse(text: &str) -> Option<AuthoredName> {
    let file: Value = serde_saphyr::from_str(text).expect("a place file");
    match &file["name"] {
        Value::String(name) => Some(AuthoredName {
            default: name.clone(),
            forms: BTreeMap::new(),
        }),
        Value::Object(long) => Some(AuthoredName {
            default: long.get("default")?.as_str()?.to_owned(),
            forms: long
                .get("forms")
                .and_then(Value::as_object)
                .map(|forms| {
                    forms
                        .iter()
                        .filter_map(|(locale, form)| {
                            Some((locale.clone(), form.as_str()?.to_owned()))
                        })
                        .collect()
                })
                .unwrap_or_default(),
        }),
        _ => None,
    }
}
