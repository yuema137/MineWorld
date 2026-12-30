//! MC-1, T-4: who is ignored or walked out on wants company more, by the world's numbers, on the shore of
//! `conversation`'s tests (`pr-mc1-conversation-world.md` D-MC1-4).

#[path = "../../conversation/tests/shore/mod.rs"]
mod shore;

use mineworld_contracts::{EntityId, Visibility};
use mineworld_kernel::{Emission, World};
use mineworld_motivation::{Motivation, MotivationSystem};
use mineworld_sdk::interactions::{self, InteractionSection, Section, SectionConfigured};
use serde::Deserialize;
use shore::{GAP, LONG, SHORT, Shore, t};

fn install(world: &mut World) {
    world.install(MotivationSystem).expect("motivation");
}

/// `configure/motivation.yaml` with one unconditional entry, as the loader states it.
fn configured(entry: &str) -> Emission {
    let json = format!(r#"{{ "parameters": [ {{ {entry} }} ] }}"#);
    let section: Section<MotivationSystem> =
        Section::deserialize(&mut serde_json::Deserializer::from_str(&json)).expect("decodes");
    let classes = serde_json::from_str("[]").expect("classes");
    let resolved = interactions::resolve(&section, &classes).expect("resolves");
    Emission::new::<SectionConfigured<MotivationSystem>>(
        <MotivationSystem as InteractionSection>::encode(&resolved),
        Visibility::SystemInternal,
    )
}

fn balance(shore: &Shore, who: EntityId, at: i64) -> i32 {
    let read = shore.world.world().read();
    i32::from(
        read.component::<Motivation>(who)
            .expect("a balance")
            .level(t(at)),
    )
}

/// Ida's, Jon's and Kit's balance at the instant Jon has ignored Ida's line, and at the instant he has walked out on
/// another of hers, each half an hour or more after the world began.
fn endings(name: &str, entry: &str) -> [[i32; 3]; 2] {
    let all =
        |shore: &Shore, at| [shore.ida, shore.jon, shore.kit].map(|who| balance(shore, who, at));
    let ignored = {
        let scratch = mineworld_test_support::scratch!(empty format!("balance-{name}-ignored"));
        let mut shore = Shore::with(&scratch, install, vec![configured(entry)]);
        let (ida, jon) = (shore.ida, shore.jon);
        shore.say(ida, jon, SHORT, 3_600);
        let end = 3_602 + GAP;
        shore.pass(end);
        all(&shore, end)
    };
    let left = {
        let scratch = mineworld_test_support::scratch!(empty format!("balance-{name}-left"));
        let mut shore = Shore::with(&scratch, install, vec![configured(entry)]);
        let (ida, jon, jetty) = (shore.ida, shore.jon, shore.jetty);
        shore.say(jon, ida, SHORT, 1_800);
        shore.say(ida, jon, LONG, 1_805);
        shore.row(jon, jetty, 1_808);
        all(&shore, 1_808)
    };
    [ignored, left]
}

/// By exactly the step at that instant, so it is added after the time before it has been counted; and nobody else's.
#[test]
fn the_one_ignored_or_left_wants_company_more_by_the_numbers_of_the_world() {
    let off = endings("off", r#""unanswered_balance": 0, "departed_balance": 0"#);
    let grown = |ignored, left| {
        [
            [off[0][0] + ignored, off[0][1], off[0][2]],
            [off[1][0] + left, off[1][1], off[1][2]],
        ]
    };
    assert_eq!(
        endings("defaults", r#""start": 0"#),
        grown(100, 60),
        "the defaults"
    );
    let other = r#""unanswered_balance": 333, "departed_balance": 9"#;
    assert_eq!(endings("other", other), grown(333, 9), "the world's");
}

#[test]
fn a_balance_is_never_above_its_scale() {
    let entry = r#""start": 990, "alone_target": 990, "contact_target": 990"#;
    let [ignored, left] = endings("scale", entry);
    assert_eq!((ignored, left), ([1_000, 990, 990], [1_000, 990, 990]));
}

/// In a world where talk is no company, nothing else brings the balance to the end of the conversation: the time
/// before it is still counted first, and the whole step comes after it.
#[test]
fn the_step_is_added_after_the_time_before_it_where_talk_is_no_company() {
    let no_company = r#""contact_from": { "open": [], "close": [] }"#;
    let off = endings(
        "alone-off",
        &format!(r#"{no_company}, "unanswered_balance": 0, "departed_balance": 0"#),
    );
    let on = endings("alone-on", &format!(r#"{no_company}, "start": 0"#));
    assert_eq!(on[0][0], off[0][0] + 100);
    assert_eq!(on[1][0], off[1][0] + 60);
}
