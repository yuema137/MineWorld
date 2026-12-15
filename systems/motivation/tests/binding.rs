//! T-6 (`pr-mt1-traits-social.md` D-MT1-4, I-MT1-7; M-2, M-9): the same pair with Ed's sociability as
//! `traits-mbti.ei` (a quantity), as `core.extraversion` (a level) and as
//! `attributes-matraix.big5_gregariousness` (a level), and with no trait: intensities follow the declared
//! maps, with no code difference; no trait identifier appears in the pack's source.

mod support;

use mineworld_attributes_model::{AttributeValue, LevelValue, ValueSlug};
use support::{Cafe, HOUR, Scratch, Setup, score, t};

fn level(slug: &str, rank: u16) -> AttributeValue {
    AttributeValue::Level(LevelValue {
        slug: ValueSlug::new(slug).expect("a slug"),
        rank,
    })
}

/// A level binding on `attribute`: very-high halves the alone half-life and doubles the contact one.
fn level_binding(attribute: &str, top: &str) -> String {
    format!(
        r#"{{ "parameters": [ {{ "traits": [
        {{ "parameter": "alone_half_life", "attribute": "{attribute}", "table": {{ "{top}": -1000 }} }},
        {{ "parameter": "contact_half_life", "attribute": "{attribute}", "table": {{ "{top}": 1000 }} }}
    ] }} ] }}"#
    )
}

/// Ed's company and solitude after 4 h alone and then 1 h of talk with Ivy.
fn ed(setup: Setup, name: &str) -> (u64, u64) {
    let scratch = Scratch::new(format!("motivation-t6-{name}"));
    let mut cafe = Cafe::begin(&scratch, setup);
    cafe.advance(t(4 * HOUR));
    let company = cafe.intensity("ed", "company");
    let mut at = 4 * HOUR;
    while at <= 5 * HOUR {
        cafe.talk("ed", "ivy", t(at));
        at += 240;
    }
    cafe.advance(t(5 * HOUR));
    (company, cafe.intensity("ed", "company"))
}

#[test]
fn every_trait_set_modulates_through_the_binding_alone() {
    let mbti = Setup {
        traits: vec![("ed", "traits-mbti.ei", score(1_000))],
        ..Setup::pair()
    };
    let core = Setup {
        section: Some(level_binding("core.extraversion", "very-high")),
        traits: vec![("ed", "core.extraversion", level("very-high", 4))],
        governance: None,
        needs: None,
    };
    let matraix = Setup {
        section: Some(level_binding(
            "attributes-matraix.big5_gregariousness",
            "very-high",
        )),
        traits: vec![(
            "ed",
            "attributes-matraix.big5_gregariousness",
            level("very-high", 4),
        )],
        governance: None,
        needs: None,
    };
    let none = Setup {
        traits: Vec::new(),
        ..Setup::pair()
    };
    let (mbti, core, matraix, none) = (
        ed(mbti, "mbti"),
        ed(core, "core"),
        ed(matraix, "matraix"),
        ed(none, "none"),
    );
    assert_eq!(
        mbti, core,
        "a +1 score and a very-high level are bound alike"
    );
    assert_eq!(mbti, matraix);
    // Alone half-life 11 340 s vs 22 680 s: 1 000 (1 − 2^(−14 400/h)) = 585.3 and 356.0 (bc -l).
    assert!(mbti.0.abs_diff(585) <= 1, "{mbti:?}");
    assert!(none.0.abs_diff(356) <= 1, "{none:?}");
}

#[test]
fn the_pack_names_no_trait() {
    let src = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
    for entry in std::fs::read_dir(src).expect("listed") {
        let path = entry.expect("an entry").path();
        let text = std::fs::read_to_string(&path)
            .expect("readable")
            .to_lowercase();
        for name in [
            "mbti",
            "big5",
            "big five",
            "extraversion",
            "matraix",
            "gregarious",
        ] {
            assert!(!text.contains(name), "{} names '{name}'", path.display());
        }
    }
}
