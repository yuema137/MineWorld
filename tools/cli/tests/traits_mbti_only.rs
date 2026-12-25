//! traits-mbti as a world's only attribute pack, through the real binary.
//!
//! `tests/worlds/traits-mbti-only` requires traits-mbti from `<repo>/entities` and samples two people from
//! `us-adults-mbti-pooled` alone. On 2026-12-14 such a world was refused twice: the pack loader refused the pack's
//! `tools/` directory ("not a directory this pack may have"), and the labels check refused its `labels/zh_Hans.yaml`
//! for lacking the locale's joining words (`BadLabelFile`). Both are pack data, so only a world that requires the
//! shipped pack can catch them.
//!
//! ```text
//! validate    mineworld validate traits-mbti-only --packs <repo>/entities
//! run         mineworld run traits-mbti-only --headless --seed 7 --days 1 --packs <repo>/entities --save S
//! ```

mod headless;

use headless::{Tables, fresh, mineworld, stderr, stdout};
use mineworld_contracts::EventEnvelope;
use mineworld_persistence::format;

const WORLD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds/traits-mbti-only");
const ENTITIES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../entities");

#[test]
fn a_world_whose_only_attribute_pack_is_traits_mbti_validates_and_runs_a_day() {
    let validated = mineworld(&["validate", WORLD, "--packs", ENTITIES]);
    assert!(
        validated.status.success(),
        "validate refused the world:\n{}{}",
        stdout(&validated),
        stderr(&validated)
    );

    let scratch = fresh("traits-mbti-only");
    std::fs::create_dir_all(&scratch).expect("writable");
    let save = scratch.join("save");
    let save_text = save.to_str().expect("a printable path");
    let ran = mineworld(&[
        "run",
        WORLD,
        "--headless",
        "--seed",
        "7",
        "--days",
        "1",
        "--packs",
        ENTITIES,
        "--save",
        save_text,
    ]);
    assert!(
        ran.status.success(),
        "run refused the world:\n{}{}",
        stdout(&ran),
        stderr(&ran)
    );

    // Each person's traits were drawn from the pack's profile: one `traits-stated` per person, each naming the
    // four axes it declares.
    let tables = Tables::read(&save);
    let stated: Vec<Vec<u8>> = tables
        .facts
        .iter()
        .map(|(_, bytes)| format::decode::<EventEnvelope>(bytes, "fact").expect("a fact"))
        .filter(|fact| fact.event_type().as_str() == "traits-stated")
        .map(|fact| fact.payload().payload().to_vec())
        .collect();
    assert_eq!(stated.len(), 2, "one traits-stated per person");
    for payload in &stated {
        let text = String::from_utf8_lossy(payload);
        for axis in ["ei", "sn", "tf", "jp"] {
            assert!(
                text.contains(&format!("traits-mbti.{axis}")),
                "traits-mbti.{axis} not drawn: {text}"
            );
        }
    }
}
