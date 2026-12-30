//! `mineworld validate` and `mineworld run` on a shop whose sign differs from the shifts that fill it (`ARC-424`;
//! `pr-drive-remembers-shops.md` §4.3, T-10), in a copy of the one bundled world that has shops.
//!
//! The ends of the shifts are Market Town's, read off `people/` by hand: Alice 14:00 at the café, Felix 13:00 at the store,
//! Ivan 12:00 at the newsstand.

mod headless;
mod market;

use std::path::Path;

use headless::{mineworld, stderr, stdout};
use market::MarketCopy;

const TRUE: [(&str, &str); 3] = [
    ("cafe-company", "goods_at: [\"14:00\"]"),
    ("corner-store", "goods_at: [\"13:00\"]"),
    ("station-news", "goods_at: [\"12:00\"]"),
];

/// Market Town with signs, `organization`'s written as `says` in place of the true one.
fn town(name: &str, organization: &str, says: &str) -> MarketCopy {
    let town = MarketCopy::with_motivation(name);
    let edit = |file: &str, from: &str, to: &str| {
        let path = Path::new(town.path()).join(file);
        let text = std::fs::read_to_string(&path).expect("readable");
        assert_eq!(text.matches(from).count(), 1, "{file}: {from}");
        std::fs::write(&path, text.replace(from, to)).expect("writable");
    };
    edit(
        "world.yaml",
        "\n  - motivation\n",
        "\n  - motivation\n  - recollection\n",
    );
    edit(
        "configure/economy.yaml",
        "\nprice_modifiers:",
        "\ngoods_seen: on\nprice_modifiers:",
    );
    for (stem, written) in TRUE {
        let written = if stem == organization { says } else { written };
        edit(
            &format!("organizations/{stem}.yaml"),
            "\n    hours: ",
            &format!("\n    {written}\n    hours: "),
        );
    }
    town
}

#[test]
fn validate_takes_a_true_sign_and_refuses_every_other() {
    let shop = "cafe-company";
    for (name, says, refused) in [
        ("signs-true", TRUE[0].1, None),
        (
            "signs-invented",
            "goods_at: [\"09:15\", \"14:00\"]",
            Some("announces goods at 09:15"),
        ),
        (
            "signs-none",
            "goods_at: []",
            Some("leaves out the goods a shift brings at 14:00"),
        ),
        (
            "signs-silent",
            "sign_may_be_wrong: false",
            Some("leaves out the goods a shift brings at 14:00"),
        ),
        (
            "signs-meant",
            "goods_at: [\"09:15\"]\n    sign_may_be_wrong: true",
            None,
        ),
    ] {
        let town = town(name, shop, says);
        let output = mineworld(&["validate", town.path()]);
        let said = stderr(&output);
        assert_eq!(output.status.success(), refused.is_none(), "{name}: {said}");
        if let Some(refused) = refused {
            assert!(
                said.contains("the sign of 'cafe'") && said.contains(refused),
                "{name}: {said}"
            );
            assert!(!said.contains("'store'"), "{name}: {said}");
        }
    }
}

/// `run` does not judge: it prints the difference, meant or not, and nothing of a true sign.
#[test]
fn run_prints_every_sign_that_differs() {
    for (name, says, printed) in [
        ("signs-run-true", TRUE[0].1, None),
        ("signs-run-none", "goods_at: []", Some("")),
        (
            "signs-run-meant",
            "goods_at: []\n    sign_may_be_wrong: true",
            Some(" (meant)"),
        ),
    ] {
        let town = town(name, "cafe-company", says);
        let output = mineworld(&[
            "run",
            town.path(),
            "--headless",
            "--seed",
            "3",
            "--days",
            "1",
        ]);
        assert!(output.status.success(), "{name}: {}", stderr(&output));
        let output = stdout(&output);
        let signs = headless::lines(&output, "sign ");
        let expected: Vec<String> = printed
            .iter()
            .map(|meant| {
                format!(
                    "sign       the sign of 'cafe' leaves out the goods a shift brings at 14:00{meant}"
                )
            })
            .collect();
        assert_eq!(signs, expected, "{name}");
    }
}
