//! T-11: the view holds no instant, so the same state asked about twice is decided alike.

mod support;

use std::path::Path;

use mineworld_drive::{TakesCompany, View};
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
    let view = |scene: &Scene| View::of(&scene.build(), TakesCompany::From(1));
    assert_eq!(view(&now), view(&later));
    assert_eq!(now.chosen(), later.chosen());
}

/// The wish passes the point while an invitation lies there: the view of a sleeper, and of somebody nobody asked, stays equal.
#[test]
fn a_wish_that_grows_changes_the_view_only_of_somebody_awake_who_was_asked() {
    let view = |scene: &Scene, wish| {
        let mut scene = scene.clone();
        scene.urges.push(("company", 0, wish));
        View::of(&scene.build(), TakesCompany::From(200))
    };
    let alone = Scene::at(STREET);
    let asked = Scene::at(STREET).offer("accept-invitation", Some(BO));
    let asleep = asked.clone().record(
        "asleep",
        1,
        serde_json::json!({ "asleep": true, "since": 80_000 }),
    );
    assert_eq!(view(&alone, 199), view(&alone, 200));
    assert_eq!(view(&asleep, 199), view(&asleep, 200));
    assert_ne!(view(&asked, 199), view(&asked, 200));
    assert_eq!(
        view(&asked, 200),
        view(&asked, 299),
        "never the wish itself"
    );
}

/// I-MT2-3, M-2, M-17, M-N4: the source names nothing it must not read. The strength of a wish is read by one line of the
/// view, for `takes_company_from`.
#[test]
fn the_source_reads_no_clock_no_intensity_no_remote_stock_and_no_need() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let (mut read, mut instants, mut strength) = (0, 0, 0);
    for file in std::fs::read_dir(source).expect("src") {
        let path = file.expect("an entry").path();
        let text = std::fs::read_to_string(&path).expect("readable");
        read += 1;
        let code = text
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"));
        instants += text.matches("observation.at()").count();
        strength += text.matches("\"intensity\"").count();
        // One function reads the instant, for the signs that have come true since a look (`ARC-424`).
        let shelf = path.ends_with("shelf.rs");
        for (number, line) in code.enumerate() {
            if shelf && line.trim() == "let now = observation.at().seconds();" {
                continue;
            }
            assert!(
                !line.contains("intensity") || line.contains("rename"),
                "{}: {line}",
                path.display()
            );
            for word in [
                ".elapsed",
                ".period",
                "stride",
                "calendar",
                "observation.at()",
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
    assert_eq!(strength, 1, "the strength of a wish is read in one place");
}
