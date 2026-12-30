//! `mineworld validate --residents TAG --first-food FILE` (`pr-day-one-residents.md` §4.2, D1-a C1), on Saltmarsh: a
//! town made up here and shipped nowhere, whose residents are tagged `villager`, whose one shop is a chandlery that
//! sells hardtack, dried fish and cider, and whose people use 1 800 kcal a day, but its rowers 2 400.
//!
//! ```text
//! least        1 800 x 0.66 x 0.5 days = 594 kcal, a rower 792: from the world and Saltmarsh's own file
//! a day's food two hardtack at 300 for 1 800 kcal: 600; a rower three, 900
//! ```

use std::path::Path;
use std::process::Command;

use mineworld_test_support::Scratch;

const FIRST_FOOD: &str = "first_food:
  at_home: { value: 0.66 }
  days_least: { value: 0.5, note: what the check does not read is left alone }
  items_most: { value: 3 }
";

const WORLD: &str = r#"
world: { id: saltmarsh, name: Saltmarsh, version: 0.1.0, license: MIT }
mineworld: "^0.1"
systems: [presence, movement, item, inventory, economy, consumption, sleep, needs, home]
configure: [economy, needs, classes]
places: [quay, chandlery, loft, lightship]
population: [ada, bo]
items: [hardtack, dried-fish, cider, rope]
organizations: [chandler]
settlement: { kind: none }
"#;

const NEEDS: &str = "
parameters:
  - { hunger_model: food-energy, energy_kcal_per_day: 1800 }
  - { actor: rower, energy_kcal_per_day: 2400 }
";

const MONEY: &str = "currency: { name: crown, symbol: cr, exponent: 0, symbol_at: after }\n";

fn write(root: &Path, file: &str, text: &str) {
    let path = root.join(file);
    std::fs::create_dir_all(path.parent().expect("a directory")).expect("created");
    std::fs::write(path, text).expect("written");
}

fn person(at: &str, tags: &str, more: &str) -> String {
    format!(
        "tags: [{tags}]\nlocation: {{ place: {at} }}\nneeds: {{ food_energy: {{ initial_kcal: 900 }}, tiredness: 0 }}\n{more}\n"
    )
}

/// Saltmarsh with these two people. The lightship is joined to nothing.
fn saltmarsh(name: &str, ada: &str, bo: &str) -> Scratch {
    let scratch = mineworld_test_support::scratch!(name);
    let root = scratch.join("saltmarsh");
    write(&root, "world.yaml", WORLD);
    write(&root, "configure/needs.yaml", NEEDS);
    write(&root, "configure/economy.yaml", MONEY);
    let rower = "- { class: rower, of: person, tag: rower }\n";
    write(&root, "configure/classes.yaml", rower);
    let ways = "tags: [outdoor]\npassages: [{ to: chandlery }, { to: loft }]\n";
    write(&root, "places/quay.yaml", ways);
    write(&root, "places/chandlery.yaml", "tags: [provisions]\n");
    write(&root, "places/loft.yaml", "tags: [home]\n");
    write(&root, "places/lightship.yaml", "tags: [home]\n");
    for (kind, kcal) in [("hardtack", 900), ("dried-fish", 250), ("cider", 180)] {
        let text = format!(
            "item: {{ category: food, name: {kind} }}\nneeds: {{ nourishment: {{ energy_kcal: {kcal}, serving: {{ \
             label: one, quantity: {{ unit: g, amount: 100 }} }} }} }}\n"
        );
        write(&root, &format!("items/{kind}.yaml"), &text);
    }
    write(
        &root,
        "items/rope.yaml",
        "item: { category: goods, name: Rope }\n",
    );
    write(
        &root,
        "organizations/chandler.yaml",
        "economy: { wallet: 0, shop: { at: chandlery, prices: { hardtack: 300, dried-fish: 200, cider: 150, rope: 1 } } }\n",
    );
    write(&root, "people/ada.yaml", ada);
    write(&root, "people/bo.yaml", bo);
    write(&scratch, "first-food.yaml", FIRST_FOOD);
    scratch
}

/// Status 0, and what was printed; the refusal instead when it is not 0.
fn check(scratch: &Scratch, more: &[&str]) -> (bool, String) {
    let done = Command::new(env!("CARGO_BIN_EXE_mineworld"))
        .arg("validate")
        .arg(scratch.join("saltmarsh"))
        .args(more)
        .output()
        .expect("runs");
    let text = if done.status.success() {
        done.stdout.clone()
    } else {
        [done.stdout.as_slice(), done.stderr.as_slice()].concat()
    };
    (
        done.status.success(),
        String::from_utf8(text).expect("text"),
    )
}

fn residents(scratch: &Scratch, tag: &str) -> (bool, String) {
    let file = scratch.join("first-food.yaml");
    let file = file.to_str().expect("a path");
    check(scratch, &["--residents", tag, "--first-food", file])
}

/// `person`'s row, its spaces drawn together.
fn row(report: &str, person: &str) -> String {
    let line = report
        .lines()
        .find(|line| line.trim_start().starts_with(&format!("{person} ")));
    let line = line.unwrap_or_else(|| panic!("no row for {person} in {report}"));
    line.split_whitespace().collect::<Vec<_>>().join(" ")
}

const FED: &str = "holdings: { hardtack: 1 }\neconomy: { wallet: 600 }\nhome: { place: loft }";

#[test]
fn a_town_whose_residents_are_fed_passes_and_one_unfed_resident_is_named() {
    let fed = person("loft", "villager", FED);
    let (ok, report) = residents(&saltmarsh("fed", &fed, &fed), "villager");
    assert!(ok, "{report}");
    assert_eq!(
        row(&report, "ada"),
        "ada 900 of 594 kcal PASS 600 of 600 PASS"
    );

    let hungry = person(
        "loft",
        "villager",
        "holdings: { rope: 2, cider: 3 }\neconomy: { wallet: 600 }",
    );
    let (ok, report) = residents(&saltmarsh("unfed", &fed, &hungry), "villager");
    assert!(!ok);
    assert_eq!(
        row(&report, "bo"),
        "bo 540 of 594 kcal FAIL 600 of 600 PASS"
    );
    assert!(report.contains("1 of the residents start"), "{report}");
    assert!(report.trim_end().ends_with(": bo"), "{report}");
}

/// The least is the world's energy times the file's two numbers, to the kilocalorie.
#[test]
fn just_enough_passes_and_one_kilocalorie_less_does_not() {
    let fed = person("loft", "villager", FED);
    let one = person(
        "loft",
        "villager",
        "holdings: { dried-fish: 1 }\neconomy: { wallet: 600 }",
    );
    for (kcal, passes) in [(594, true), (593, false)] {
        let scratch = saltmarsh("edge", &fed, &one);
        let fish = scratch.join("saltmarsh/items/dried-fish.yaml");
        let text = std::fs::read_to_string(&fish).expect("read");
        std::fs::write(&fish, text.replace("250", &kcal.to_string())).expect("written");
        let (ok, report) = residents(&scratch, "villager");
        assert_eq!(ok, passes, "{kcal}: {report}");
    }
}

#[test]
fn each_is_judged_by_their_own_energy_a_day() {
    let fed = person("loft", "villager", FED);
    let rower = person(
        "loft",
        "villager, rower",
        "holdings: { hardtack: 1 }\neconomy: { wallet: 899 }",
    );
    let (ok, report) = residents(&saltmarsh("rower", &fed, &rower), "villager");
    assert!(!ok);
    assert_eq!(
        row(&report, "bo"),
        "bo 900 of 792 kcal PASS 899 of 900 FAIL"
    );
}

#[test]
fn money_counts_only_at_a_shop_within_reach() {
    let fed = person("loft", "villager", FED);
    let aboard = person("lightship", "villager", FED);
    let penniless = person("loft", "villager", "holdings: { hardtack: 1 }");
    let (ok, report) = residents(&saltmarsh("aboard", &aboard, &penniless), "villager");
    assert!(!ok);
    assert_eq!(
        row(&report, "ada"),
        "ada 900 of 594 kcal PASS no shop with food within reach FAIL"
    );
    assert_eq!(row(&report, "bo"), "bo 900 of 594 kcal PASS 0 of 600 FAIL");
    assert!(residents(&saltmarsh("ashore", &fed, &fed), "villager").0);
}

/// Somebody with a home and without the tag is listed, so that a forgotten tag is seen; a tag nobody carries is
/// refused, never passed.
#[test]
fn who_is_a_resident_is_the_towns_own_word() {
    let fed = person("loft", "villager", FED);
    let lodger = person("loft", "sailor", "home: { place: loft }");
    let scratch = saltmarsh("tags", &fed, &lodger);
    let (ok, report) = residents(&scratch, "villager");
    assert!(ok, "{report}");
    assert_eq!(row(&report, "bo"), "bo not a resident");
    let (ok, report) = residents(&scratch, "resident");
    assert!(!ok);
    assert!(
        report.contains("nobody carries the tag 'resident'"),
        "{report}"
    );
}

#[test]
fn a_world_without_hunger_or_money_says_so_and_is_no_pass() {
    let nobody = person("loft", "villager", "").replace(
        "needs: { food_energy: { initial_kcal: 900 }, tiredness: 0 }",
        "",
    );
    let scratch = saltmarsh("without", &nobody, &nobody);
    let root = scratch.join("saltmarsh");
    let world = WORLD
        .replace(", inventory, economy, consumption, sleep, needs, home", "")
        .replace("[economy, needs, classes]", "[classes]")
        .replace("[chandler]", "[]");
    write(&root, "world.yaml", &world);
    for file in ["needs", "economy"] {
        std::fs::remove_file(root.join(format!("configure/{file}.yaml"))).expect("removed");
    }
    std::fs::remove_dir_all(root.join("organizations")).expect("removed");
    for kind in ["hardtack", "dried-fish", "cider"] {
        let text = format!("item: {{ category: food, name: {kind} }}\n");
        write(&root, &format!("items/{kind}.yaml"), &text);
    }
    let (ok, report) = residents(&scratch, "villager");
    assert!(!ok && report.contains("nothing was judged"), "{report}");
    assert_eq!(
        row(&report, "ada"),
        "ada not in this world not in this world"
    );
}

#[test]
fn the_tag_and_the_file_are_asked_for_together_and_plain_validate_is_unchanged() {
    let hungry = person("loft", "villager", "");
    let scratch = saltmarsh("plain", &hungry, &hungry);
    let (ok, plain) = check(&scratch, &[]);
    assert!(ok, "a world without food is a valid world: {plain}");
    assert!(!plain.contains("kcal"), "{plain}");
    let (ok, refused) = check(&scratch, &["--residents", "villager"]);
    assert!(!ok && refused.contains("--first-food"), "{refused}");
    for (wrong, named) in [
        (
            "first_food: { at_home: { value: 1.5 }, days_least: { value: 1 } }",
            "at_home 1.5",
        ),
        (
            "first_food: { at_home: { value: 0.5 }, days_least: { value: 0 } }",
            "days_least 0",
        ),
        ("first_food: { at_home: { value: 0.5 } }", "days_least"),
    ] {
        write(&scratch, "first-food.yaml", wrong);
        let (ok, refused) = residents(&scratch, "villager");
        assert!(!ok && refused.contains(named), "{wrong}: {refused}");
    }
}

/// A town's own numbers win over the table's, one by one, as in the generator; a file that states none changes none.
#[test]
fn a_later_file_wins_where_it_states_a_number() {
    let fed = person("loft", "villager", FED);
    let one = person(
        "loft",
        "villager",
        "holdings: { dried-fish: 1 }\neconomy: { wallet: 600 }",
    );
    let scratch = saltmarsh("own-numbers", &fed, &one);
    let own = "population: 3\nfirst_food: { shops: [chandlery], days_least: { value: 0.2 } }\n";
    write(&scratch, "spec.yaml", own);
    write(&scratch, "silent.yaml", "population: 3\n");
    let path = |file: &str| scratch.join(file).to_str().expect("a path").to_owned();
    let with = |files: &[&str]| {
        let mut asked = vec!["--residents".to_owned(), "villager".to_owned()];
        for file in files {
            asked.extend(["--first-food".to_owned(), path(file)]);
        }
        check(
            &scratch,
            &asked.iter().map(String::as_str).collect::<Vec<_>>(),
        )
    };
    assert!(!with(&["first-food.yaml"]).0, "250 of 594");
    let (ok, report) = with(&["first-food.yaml", "silent.yaml", "spec.yaml"]);
    assert!(ok, "{report}");
    assert_eq!(
        row(&report, "bo"),
        "bo 250 of 238 kcal PASS 600 of 600 PASS"
    );
    let (ok, refused) = with(&["spec.yaml"]);
    assert!(
        !ok && refused.contains("no first_food.at_home is stated"),
        "{refused}"
    );
}
