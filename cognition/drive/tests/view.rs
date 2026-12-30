//! T-11: the view holds no instant, so the same state asked about twice is decided alike.

mod support;

use std::path::Path;

use mineworld_drive::View;
use support::{BO, CAFE, STREET, Scene};

fn scene() -> Scene {
    Scene::at(STREET)
        .urge("food", 2)
        .urge("company", 1)
        .door(CAFE, &["cafe"])
        .shop(CAFE, true, &[])
        .open_offer("invite", Some(BO))
}

#[test]
fn an_hour_later_with_nothing_changed_the_view_is_equal() {
    let now = scene();
    let mut later = scene();
    later.at += 3_600;
    // Time moves on within a band, and the morning `sleep-until` is offered for is an instant.
    for urge in &mut later.urges {
        urge.2 += 90;
    }
    let at = |scene: Scene, instant: i64| {
        let mut scene = scene;
        let payload = serde_json::json!({ "at": instant });
        scene
            .offers
            .push(("sleep-until", None, Some(payload), None));
        scene
    };
    let (now, later) = (at(now, 110_000), at(later, 196_400));
    assert_eq!(View::of(&now.build()), View::of(&later.build()));
    assert_eq!(now.chosen(), later.chosen());
}

/// I-MT2-3, M-2, M-17, M-N4: the source names nothing it must not read.
#[test]
fn the_source_reads_no_clock_no_intensity_no_remote_stock_and_no_need() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let (mut read, mut instants) = (0, 0);
    for file in std::fs::read_dir(source).expect("src") {
        let path = file.expect("an entry").path();
        let text = std::fs::read_to_string(&path).expect("readable");
        read += 1;
        let code = text
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"));
        instants += text.matches("observation.at()").count();
        // One function reads the instant, for the signs that have come true since a look (`ARC-424`).
        let shelf = path.ends_with("shelf.rs");
        for (number, line) in code.enumerate() {
            if shelf && line.trim() == "let now = observation.at().seconds();" {
                continue;
            }
            for word in [
                ".elapsed",
                ".period",
                "stride",
                "calendar",
                "observation.at()",
                "intensity",
                "stocked",
                "tiredness",
                "energy_kcal",
                "3600",
                "3_600",
                "chance",
                "Draw",
            ] {
                assert!(
                    !line.contains(word),
                    "{}: code line {number} names `{word}`: {line}",
                    path.display()
                );
            }
        }
    }
    assert!(read >= 8, "read {read} files");
    assert_eq!(instants, 1, "the instant is read in one place");
}
