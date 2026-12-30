//! `configure/archive.yaml`: every refusal, by name.

mod lighthouse;

use lighthouse::{LOGBOOKS, configuration};
use mineworld_contracts::EntityKey;

/// One collection with `fields` beside its title, Place and headings.
fn collection(fields: &str) -> String {
    format!(
        r#"{{ "collections": {{ "sea-log": {{ "title": "Sea log", "kept_at": ["pier"], {fields}
            "headings": {{ "waters": {{ "title": "Waters", "files": ["office.tides"] }} }} }} }} }}"#
    )
}

fn refused(section: &str) -> String {
    configuration(section).expect_err("refused")
}

#[test]
fn a_section_names_its_places_and_needs_the_packs_it_lists() {
    let held = configuration(LOGBOOKS).expect("decodes");
    let keys: Vec<&EntityKey> = held
        .references()
        .iter()
        .map(|reference| reference.key)
        .collect();
    let keys: Vec<&str> = keys.into_iter().map(EntityKey::as_str).collect();
    assert_eq!(keys, ["pier", "loft", "cave"]);
    let systems: Vec<String> = held.requires().iter().map(ToString::to_string).collect();
    assert_eq!(systems, ["office"]);
}

#[test]
fn an_unknown_topic_is_refused_with_the_nearest_known_one() {
    let said = refused(&LOGBOOKS.replacen("office.tides", "office.tide", 1));
    assert!(
        said.contains("collections.sea-log.headings.waters.files"),
        "{said}"
    );
    assert!(
        said.contains("'office.tide'") && said.contains("nearest is 'office.tides'"),
        "{said}"
    );
}

#[test]
fn a_number_out_of_its_bounds_is_refused_by_name() {
    for (field, low, high) in [
        ("search_minutes", 0, 60),
        ("reading_words_per_minute", 50, 1_000),
        ("results", 1, 10),
        ("keep_entries", 1, 5_000),
        ("keep_versions", 1, 8),
    ] {
        for allowed in [low, high] {
            configuration(&collection(&format!("\"{field}\": {allowed},"))).expect("within bounds");
        }
        for outside in [low - 1, high + 1] {
            let said = refused(&collection(&format!("\"{field}\": {outside},")));
            // Below zero the type itself refuses, at the value's line and column.
            assert!(
                outside < 0 || said.contains(&format!("collections.sea-log.{field} is")),
                "{said}"
            );
        }
    }
}

#[test]
fn what_nobody_could_tell_apart_or_find_is_refused() {
    let heading = r#"{ "title": "Waters", "files": ["office.tides"] }"#;
    let of = |title: &str, places: &str, headings: &str| {
        format!(r#"{{ "title": "{title}", "kept_at": [{places}], "headings": {{ {headings} }} }}"#)
    };
    let world = |collections: &[(&str, String)]| {
        let inner: Vec<String> = collections
            .iter()
            .map(|(id, held)| format!("\"{id}\": {held}"))
            .collect();
        format!(r#"{{ "collections": {{ {} }} }}"#, inner.join(", "))
    };
    let waters = format!("\"waters\": {heading}");
    let one = |held: String| world(&[("sea-log", held)]);
    let many: Vec<(String, String)> = (0..17)
        .map(|n| {
            (
                format!("log-{n}"),
                of(&format!("Log {n}"), "\"pier\"", &waters),
            )
        })
        .collect();
    let many: Vec<(&str, String)> = many
        .iter()
        .map(|(id, held)| (id.as_str(), held.clone()))
        .collect();
    let cases = [
        (one(of("Log", "", &waters)), "kept_at lists 1 to 8, not 0"),
        (
            one(of("Log", "\"pier\", \"pier\"", &waters)),
            "kept_at names 'pier' twice",
        ),
        (
            one(of("Log", "\"pier\"", "")),
            "headings lists 1 to 8, not 0",
        ),
        (one(of("  ", "\"pier\"", &waters)), "title is 1 to 40 bytes"),
        (one(of("A {0} log", "\"pier\"", &waters)), "without braces"),
        (
            one(of(&"l".repeat(41), "\"pier\"", &waters)),
            "title is 1 to 40 bytes",
        ),
        (
            one(of(
                "Log",
                "\"pier\"",
                r#""waters": { "title": "Waters", "files": [] }"#,
            )),
            "headings.waters.files is empty",
        ),
        (
            one(of(
                "Log",
                "\"pier\"",
                &format!("{waters}, \"seas\": {heading}"),
            )),
            "as another heading's",
        ),
        (
            one(of(
                "Log",
                "\"pier\"",
                &format!(r#"{waters}, "seas": {{ "title": "Seas", "files": ["office.tides"] }}"#),
            )),
            "lists 'office.tides' twice",
        ),
        (
            world(&[
                ("a", of("Log", "\"pier\", \"loft\"", &waters)),
                ("b", of("Log", "\"loft\"", &waters)),
            ]),
            "as collections.a's at the same place",
        ),
        (world(&[]), "collections lists 1 to 16, not 0"),
        (world(&many), "collections lists 1 to 16, not 17"),
        (
            world(&[("Sea Log", of("Log", "\"pier\"", &waters))]),
            "is not a collection's id",
        ),
    ];
    for (section, rule) in cases {
        let said = refused(&section);
        assert!(said.contains(rule), "{said} for {rule}");
    }
    configuration(&world(&[
        ("a", of("Log", "\"pier\"", &waters)),
        ("b", of("Log", "\"loft\"", &waters)),
    ]))
    .expect("one title at two places is no confusion");
}
