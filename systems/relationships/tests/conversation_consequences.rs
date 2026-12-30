//! MC-1, T-3: being ignored and being walked out on lower regard, by the world's numbers, on the shore of
//! `conversation`'s tests (`pr-mc1-conversation-world.md` D-MC1-3).

#[path = "../../conversation/tests/shore/mod.rs"]
mod shore;

use mineworld_contracts::{EntityId, Visibility};
use mineworld_conversation::{EndConversation, Utterance};
use mineworld_kernel::{Emission, World};
use mineworld_relationships::{Acquaintances, RelationshipsSystem};
use mineworld_sdk::interactions::{self, InteractionSection, Section, SectionConfigured};
use mineworld_test_support::Scratch;
use serde::Deserialize;
use shore::{GAP, LONG, SHORT, Shore, person};

fn install(world: &mut World) {
    world.install(RelationshipsSystem).expect("relationships");
}

/// `configure/relationships.yaml` as the loader states it.
fn configured(section: &str) -> Emission {
    let section: Section<RelationshipsSystem> =
        Section::deserialize(&mut serde_json::Deserializer::from_str(section)).expect("decodes");
    let classes = r#"[{ "class": "aboard", "of": "place", "tag": "residential" }]"#;
    let classes = serde_json::from_str(classes).expect("classes");
    let resolved = interactions::resolve(&section, &classes).expect("resolves");
    Emission::new::<SectionConfigured<RelationshipsSystem>>(
        <RelationshipsSystem as InteractionSection>::encode(&resolved),
        Visibility::SystemInternal,
    )
}

fn shore(scratch: &Scratch, section: Option<&str>) -> Shore {
    Shore::with(
        scratch,
        install,
        section.map(configured).into_iter().collect(),
    )
}

/// `holder`'s regard for `whom`.
fn regard(shore: &Shore, holder: EntityId, whom: EntityId) -> i32 {
    let read = shore.world.world().read();
    let known = read.component::<Acquaintances>(holder).expect("met");
    known.of(person(whom)).expect("met").regard()
}

/// What the three endings leave: Ida's regard for Jon and his for her, after
/// a line of hers he never answers; after he walks out in the middle of one; after he takes leave of her.
fn endings(section: Option<&str>) -> [(i32, i32); 3] {
    let ignored = {
        let scratch = mineworld_test_support::scratch!(empty "regard-ignored");
        let mut shore = shore(&scratch, section);
        let (ida, jon) = (shore.ida, shore.jon);
        shore.say(ida, jon, SHORT, 0);
        shore.pass(1 + GAP);
        assert_eq!(
            regard(&shore, ida, jon),
            0,
            "not before the silence has lasted"
        );
        shore.pass(2 + GAP);
        (regard(&shore, ida, jon), regard(&shore, jon, ida))
    };
    let left = {
        let scratch = mineworld_test_support::scratch!(empty "regard-left");
        let mut shore = shore(&scratch, section);
        let (ida, jon, jetty) = (shore.ida, shore.jon, shore.jetty);
        shore.say(jon, ida, SHORT, 0);
        shore.say(ida, jon, LONG, 5);
        shore.row(jon, jetty, 8);
        (regard(&shore, ida, jon), regard(&shore, jon, ida))
    };
    let farewell = {
        let scratch = mineworld_test_support::scratch!(empty "regard-farewell");
        let mut shore = shore(&scratch, section);
        let (ida, jon) = (shore.ida, shore.jon);
        shore.say(ida, jon, SHORT, 0);
        let bye = EndConversation::new(Some(Utterance::new(SHORT).expect("a line")));
        assert!(shore.ask(jon, Some(ida), &bye, 5));
        shore.pass(10);
        (regard(&shore, ida, jon), regard(&shore, jon, ida))
    };
    [ignored, left, farewell]
}

#[test]
fn regard_falls_for_whoever_ignored_or_walked_out_by_the_numbers_of_the_world() {
    assert_eq!(endings(None), [(-10, 0), (-15, 0), (0, 0)], "the defaults");
    let other = r#"{ "parameters": [
        { "unanswered_regard": -120, "departed_regard": -7, "farewell_regard": 4 },
        { "place": "aboard", "departed_regard": -31 } ] }"#;
    assert_eq!(
        endings(Some(other)),
        [(-120, 0), (-31, 0), (4, 0)],
        "the world's, and by the place where they talked"
    );
    let none = r#"{ "parameters": [ { "unanswered_regard": 0, "departed_regard": 0 } ] }"#;
    assert_eq!(endings(Some(none)), [(0, 0); 3]);
}

/// Leaving once both have spoken costs nothing, and a line that made somebody wait costs nothing if it was answered.
#[test]
fn an_ordinary_ending_costs_no_regard() {
    let scratch = mineworld_test_support::scratch!(empty "regard-ordinary");
    let mut shore = shore(&scratch, None);
    let (ida, jon, kit, jetty) = (shore.ida, shore.jon, shore.kit, shore.jetty);
    shore.say(ida, jon, SHORT, 0);
    shore.say(jon, ida, SHORT, 5);
    shore.say(ida, kit, SHORT, 10);
    shore.say(kit, ida, SHORT, 15);
    shore.row(jon, jetty, 20);
    shore.pass(30 + GAP);
    for (holder, whom) in [(ida, jon), (jon, ida), (ida, kit), (kit, ida)] {
        assert_eq!(regard(&shore, holder, whom), 0);
    }
}
