//! Trading in both reference clients (S31-e §8): money in the world's own currency, the sale panel, the
//! stall, price tags and the notice board, driven for real on generated copies of Market Town and checked
//! against the save's facts or the frame the client was given — never against the client's report alone.
//!
//! Every test starts Godot, so every test is `#[ignore]`d (a test not run is not a pass). Run them with
//!
//! ```text
//! cargo test -p mineworld-cli --test client_trade -- --ignored --test-threads=1
//! ```
//!
//! The variants (§5.12) are written into scratch directories by this file; nothing under `worlds/` changes:
//!
//! ```text
//! V-usd    Market Town as it is: US dollar, exponent 2, before
//! V-crown  { crown, cr, 0, after }; Grace holds two flowers and asks 450; Felix keeps the corner store;
//!          notices on, with Hana's news and Carol's prices topics, the visitor subscribed to both
//! V-dinar  { dinar, KD, 3, before }; Ivan holds an umbrella and asks 12 500 for it
//! V-none   Social Café: no economy, no notices
//! ```
//!
//! The steps name ids the test resolves from genesis (`ids`); no client script names an item, a person or
//! a topic, and no selector matches a label's words.

mod godot2d;
mod godot3d;
mod headless;
mod support;

use std::path::{Path, PathBuf};

use godot2d::worlds::{copy_dir, facts, hosted, id, ids, play, step_done};
use godot2d::{MARKET_TOWN, StubWorld, World, offering, record, tagged};
use serde_json::{Value, json};
use support::{Client, SaveDir};

const SOCIAL_CAFE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/social-cafe");

/// The shared catalog's English text of `key`, so expected words are the catalog's, not the client's.
fn english(key: &str) -> String {
    let po = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../clients/shared/settings/locale/en.po"
    ))
    .expect("the shared en.po reads");
    let mut lines = po.lines();
    while let Some(line) = lines.next() {
        if line == format!("msgid \"{key}\"") {
            let text = lines.next().expect("a msgstr");
            return text
                .trim_start_matches("msgstr \"")
                .trim_end_matches('"')
                .to_owned();
        }
    }
    panic!("{key} is not in the shared en.po")
}

/// `text` with `old` replaced by `new`, where `old` occurs exactly once.
fn replaced_once(text: &str, old: &str, new: &str) -> String {
    assert_eq!(text.matches(old).count(), 1, "exactly one {old:?}");
    text.replacen(old, new, 1)
}

fn edit(file: &Path, old: &str, new: &str) {
    let text = std::fs::read_to_string(file).expect("a pack file reads");
    std::fs::write(file, replaced_once(&text, old, new)).expect("written");
}

const USD: &str =
    "currency:\n  name: US dollar\n  symbol: \"$\"\n  exponent: 2\n  symbol_at: before\n";

/// A generated variant of Market Town (§5.12), in its own scratch directory.
struct Variant {
    _scratch: mineworld_test_support::Scratch,
    dir: PathBuf,
}

impl Variant {
    fn path(&self) -> String {
        self.dir.to_str().expect("UTF-8").to_owned()
    }

    fn usd(name: &str) -> Self {
        // `-pack`: a test names its save and its drive after the same variant, and every scratch
        // name in this process must be unique.
        let scratch = mineworld_test_support::scratch!(empty format!("{name}-pack"));
        let dir = scratch.join("market-town");
        copy_dir(Path::new(MARKET_TOWN), &dir);
        Self {
            _scratch: scratch,
            dir,
        }
    }

    /// V-crown: another currency, a person seller, a keeper, and notices on other topic names.
    fn crown(name: &str) -> Self {
        let v = Self::usd(name);
        edit(
            &v.dir.join("configure/economy.yaml"),
            USD,
            "currency:\n  name: crown\n  symbol: cr\n  exponent: 0\n  symbol_at: after\n",
        );
        let grace = v.dir.join("people/grace.yaml");
        edit(
            &grace,
            "holdings: { candle: 1, soap: 1, umbrella: 1 }",
            "holdings: { candle: 1, soap: 1, umbrella: 1, flowers: 2 }",
        );
        edit(
            &grace,
            "economy: { wallet: 2500000 }",
            "economy: { wallet: 2500000, asks: { flowers: 450 } }",
        );
        // Grace waits 1 m north of the visitor in the café, so the drive need not walk; 1 m east
        // would stand her inside the window bench's solid (`bodies-in-solid`).
        edit(
            &grace,
            "  place: workplace\n  position:\n    x: 3000\n    y: -3000",
            "  place: cafe\n  position:\n    x: 1610\n    y: 1600",
        );
        edit(
            &v.dir.join("organizations/corner-store.yaml"),
            "    at: store\n",
            "    at: store\n    keepers: [felix]\n",
        );
        v.notices();
        v
    }

    /// V-dinar: three decimals, another seller and kind.
    fn dinar(name: &str) -> Self {
        let v = Self::usd(name);
        edit(
            &v.dir.join("configure/economy.yaml"),
            USD,
            "currency:\n  name: dinar\n  symbol: KD\n  exponent: 3\n  symbol_at: before\n",
        );
        let ivan = v.dir.join("people/ivan.yaml");
        edit(
            &ivan,
            "holdings: { apple: 1, coffee: 1, mug: 1 }",
            "holdings: { apple: 1, coffee: 1, mug: 1, umbrella: 1 }",
        );
        edit(
            &ivan,
            "economy: { wallet: 1000000 }",
            "economy: { wallet: 1000000, asks: { umbrella: 12500 } }",
        );
        v
    }

    /// `notices` enabled after `appearance`, two topics, the visitor subscribed to both.
    fn notices(&self) {
        let manifest = self.dir.join("world.yaml");
        let text = std::fs::read_to_string(&manifest).expect("world.yaml");
        let enabled = replaced_once(&text, "  - appearance\n", "  - appearance\n  - notices\n");
        let configured = if enabled.contains("\nconfigure:\n") {
            replaced_once(&enabled, "\nconfigure:\n", "\nconfigure:\n  - notices\n")
        } else {
            format!("{enabled}\nconfigure:\n  - notices\n")
        };
        std::fs::write(&manifest, configured).expect("written");
        std::fs::write(
            self.dir.join("configure/notices.yaml"),
            "topics:\n  news.street:\n    body: text\n    publishers: [hana]\n    valid_for: { min: 1h, max: 7d }\n    per_day: 4\n  prices.street:\n    body: prices\n    publishers: [carol]\n    valid_for: { min: 1h, max: 7d }\n    per_day: 4\n",
        )
        .expect("notices.yaml");
        let visitor = self.dir.join("people/visitor.yaml");
        let text = std::fs::read_to_string(&visitor).expect("visitor.yaml");
        std::fs::write(
            &visitor,
            format!("{text}\nnotices: {{ subscribe: [news.street, prices.street] }}\n"),
        )
        .expect("written");
    }
}

fn owned(arguments: &[String]) -> Vec<&str> {
    arguments.iter().map(String::as_str).collect()
}

/// Waits until the server has seen every client connection close, so the next client finds the seat
/// free; panics after ten seconds.
async fn seat_released(world: &World) {
    for _ in 0..200 {
        if world.status().await["clients"] == json!(0) {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!(
        "a client connection is still open: {}",
        world.status().await
    );
}

/// The last `HUD` report.
fn hud(lines: &[String]) -> Value {
    tagged(lines, "HUD ")
        .pop()
        .unwrap_or_else(|| panic!("no HUD report:\n{}", lines.join("\n")))
}

/// The last `TRADE` report.
fn trade(lines: &[String]) -> Value {
    tagged(lines, "TRADE ")
        .pop()
        .unwrap_or_else(|| panic!("no TRADE report:\n{}", lines.join("\n")))
}

/// The row of `kind` about `item` in a `TRADE` report.
fn row<'a>(report: &'a Value, kind: &str, item: &str) -> &'a Value {
    report["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .find(|r| r["kind"] == kind && r["item"] == item)
        .unwrap_or_else(|| panic!("no {kind} row about {item}: {report}"))
}

/// Every `sold` fact of the save, as (buyer, item, price).
fn sold(save: &SaveDir) -> Vec<(String, String, u64)> {
    facts(save)
        .into_iter()
        .filter(|(t, _)| t == "sold")
        .map(|(_, p)| {
            (
                id(&p["buyer"]),
                id(&p["item"]),
                p["price"].as_u64().expect("a price"),
            )
        })
        .collect()
}

// ── AC-e-2: the currency renames with zero client code ────────────────────────────────────────────────

/// Gives the visitor 1,234,567 minor units, whatever the world authors: the amount shows the decimals of every
/// currency below and the thousands separators.
fn fund_the_visitor(variant: &Variant) {
    let file = variant.dir.join("people/visitor.yaml");
    let text = std::fs::read_to_string(&file).expect("visitor.yaml");
    let (before, rest) = text.split_once("wallet: ").expect("the visitor's wallet");
    let after = rest.trim_start_matches(|c: char| c.is_ascii_digit());
    std::fs::write(&file, format!("{before}wallet: 1234567{after}")).expect("written");
}

/// What the money line says is held, without the worth it may add (`hud.money.wealth`).
fn held(line: &str) -> &str {
    line.split("  ·  ").next().unwrap_or(line)
}

#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_trade -- --ignored"]
async fn the_money_line_is_in_the_worlds_own_currency() {
    for (variant, expected) in [
        (Variant::usd("trade-e2-usd"), "Money: $12,345.67"),
        (Variant::crown("trade-e2-crown"), "Money: 1,234,567 cr"),
        (Variant::dinar("trade-e2-dinar"), "Money: KD1,234.567"),
    ] {
        fund_the_visitor(&variant);
        let save = SaveDir::new("trade-e2");
        // Both clients take the visitor's seat in turn, under the server's default 30 s hold: the 2D
        // drive's exit sends `leave`, so the seat is free at once and the 3D join right after it is
        // welcomed rather than refused `seat_occupied` (#543's regression).
        let arguments = hosted(&variant.path(), &save);
        let mut world = World::start(&owned(&arguments), None).await;
        let steps = json!([{ "sleep": 1 }, { "hud": true }]);
        let (status, lines) = play(world.address, "visitor", "trade-e2-2d", &steps, &[]).await;
        assert!(status.success(), "the 2D drive ends cleanly");
        let money = hud(&lines)["money"].as_str().expect("money").to_owned();
        assert_eq!(held(&money), expected, "2D: {money}");
        seat_released(&world).await;
        let (status, lines) = godot3d::play(world.address, "visitor", "trade-e2-3d", &steps, &[]);
        world.kill();
        assert!(
            status.success() && godot3d::passed(&lines),
            "the 3D probe passes"
        );
        let money = hud(&lines)["money"].as_str().expect("money").to_owned();
        assert_eq!(held(&money), expected, "3D: {money}");
    }
}

// ── AC-e-3: buy at a shop ────────────────────────────────────────────────────────────────────────────

#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_trade -- --ignored"]
async fn buying_at_the_shop_costs_the_rows_price() {
    let town = ids(MARKET_TOWN);
    let visitor = town["visitor"].clone();
    for (variant, name) in [
        (Variant::usd("trade-e3-usd"), "usd"),
        (Variant::dinar("trade-e3-dinar"), "dinar"),
    ] {
        let save = SaveDir::new(&format!("trade-e3-{name}"));
        let mut world = World::start(&owned(&hosted(&variant.path(), &save)), None).await;
        let steps = json!([
            { "trade": "open", "of": "self" },
            { "trade": "press", "row": { "kind": "sale", "item": town["coffee"] }, "button": 0 },
            { "hud": true }
        ]);
        let (status, lines) = play(world.address, "visitor", "trade-e3-2d", &steps, &[]).await;
        world.kill();
        assert!(status.success(), "the drive ends cleanly");
        let shown = tagged(&lines, "TRADE ");
        let coffee = row(&shown[0], "sale", &town["coffee"]);
        assert_eq!(step_done(&lines, 1)["sent"], 1, "Buy sent the offer");
        let sales = sold(&save);
        assert_eq!(sales.len(), 1, "one sale: {sales:?}");
        assert_eq!(sales[0].0, visitor);
        assert_eq!(
            Some(sales[0].2),
            coffee["amount"].as_u64(),
            "the row's amount is the price paid"
        );
    }
}

// ── AC-e-4: buy from a person; a refused row stays pressable ─────────────────────────────────────────

#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_trade -- --ignored"]
async fn buying_from_grace_and_a_refused_row_is_still_sent() {
    let town = ids(MARKET_TOWN);
    let grace = town["grace"].clone();
    let flowers = town["flowers"].clone();
    let variant = Variant::crown("trade-e4");
    let save = SaveDir::new("trade-e4");
    let mut world = World::start(&owned(&hosted(&variant.path(), &save)), None).await;
    let steps = json!([
        { "sleep": 1 }, { "hud": true },
        { "trade": "open", "of": grace },
        { "trade": "press", "row": { "kind": "sale", "item": flowers }, "button": 0 }
    ]);
    let (status, lines) = play(world.address, "visitor", "trade-e4-2d", &steps, &[]).await;
    world.kill();
    assert!(status.success(), "the drive ends cleanly");
    let tags = hud(&lines)["tags"].clone();
    assert!(
        tags.as_array()
            .expect("tags")
            .iter()
            .any(|t| t["subject"] == grace.as_str()
                && t["text"].as_str().is_some_and(|s| s.contains("450 cr"))),
        "Grace's tag shows her price: {tags}"
    );
    assert_eq!(
        sold(&save),
        vec![(town["visitor"].clone(), flowers.clone(), 450)],
        "one sale at her price"
    );

    // The poor visitor: the row is shown with the refusal's words, Buy still sends, nothing moves.
    let poor = Variant::crown("trade-e4-poor");
    edit(
        &poor.dir.join("people/visitor.yaml"),
        "economy: { wallet: 1000000 }",
        "economy: { wallet: 100 }",
    );
    let save = SaveDir::new("trade-e4-poor");
    let mut world = World::start(&owned(&hosted(&poor.path(), &save)), None).await;
    let (status, lines) = play(world.address, "visitor", "trade-e4-poor-2d", &steps, &[]).await;
    world.kill();
    assert!(status.success(), "the drive ends cleanly");
    let shown = trade(&lines);
    let refused = row(&shown, "sale", &flowers);
    assert_eq!(
        refused["available"], false,
        "the server refused it: {refused}"
    );
    assert!(
        refused["text"]
            .as_str()
            .is_some_and(|t| t.contains(&english("reason.insufficient-funds"))),
        "the refusal in words: {refused}"
    );
    assert_eq!(step_done(&lines, 3)["sent"], 1, "Buy was still sent");
    assert!(sold(&save).is_empty(), "nothing was sold");
}

// ── AC-e-5: the stall ────────────────────────────────────────────────────────────────────────────────

#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_trade -- --ignored"]
async fn the_stall_lists_reprices_and_withdraws() {
    let town = ids(MARKET_TOWN);
    let scarf = town["scarf"].clone();
    let variant = Variant::crown("trade-e5");
    let save = SaveDir::new("trade-e5");
    let mut world = World::start(&owned(&hosted(&variant.path(), &save)), None).await;
    let held = json!({ "kind": "held", "item": scarf });
    let asked = json!({ "kind": "ask", "item": scarf });
    let steps = json!([
        { "trade": "open", "of": "self" },
        { "trade": "press", "row": held, "button": 0, "amount": "12" },
        { "trade": "press", "row": asked, "button": 0, "amount": "15" },
        { "trade": "press", "row": asked, "button": 0, "amount": "1.5" },
        { "trade": "press", "row": asked, "button": 0, "amount": "0" },
        { "trade": "press", "row": asked, "button": 1 }
    ]);
    let (status, lines) = play(world.address, "visitor", "trade-e5-2d", &steps, &[]).await;
    world.kill();
    assert!(status.success(), "the drive ends cleanly");
    for (step, sent) in [(1, 1), (2, 1), (3, 0), (4, 1), (5, 1)] {
        assert_eq!(step_done(&lines, step)["sent"], sent, "step {step}");
    }
    assert!(
        !tagged(&lines, "FIELD ").is_empty(),
        "1.5 is not an amount in crowns"
    );
    // The visitor's own stall: genesis also states a `listed` for every shop price and person ask.
    let visitor = town["visitor"].clone();
    let history: Vec<(String, Value)> = facts(&save)
        .into_iter()
        .filter(|(_, p)| id(&p["seller"]) == visitor)
        .collect();
    let types: Vec<&str> = history
        .iter()
        .filter(|(t, _)| ["listed", "price-set", "withdrawn"].contains(&t.as_str()))
        .map(|(t, _)| t.as_str())
        .collect();
    assert_eq!(types, ["listed", "price-set", "withdrawn"], "{types:?}");
    let listed = history.iter().find(|(t, _)| t == "listed").expect("listed");
    assert_eq!(listed.1["price"], 12, "12 crowns are 12 minor units");
}

// ── AC-e-7, AC-e-8 (stub arm): refusals in words, and the record decides what is current ─────────────

#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_trade -- --ignored"]
async fn refusals_have_words_and_a_stale_notice_is_still_shown() {
    let crown = json!({ "name": "crown", "symbol": "cr", "exponent": 0, "symbol_at": "after", "references": [] });
    let codes = [
        "not-for-sale",
        "price-changed",
        "insufficient-funds",
        "out-of-stock",
        "cannot-carry",
    ];
    let offers: Vec<Value> = codes
        .iter()
        .enumerate()
        .map(|(n, code)| {
            json!({ "action_type": "buy", "target": null, "available": false,
                "unavailable_reason": { "system": { "code": code } },
                "payload": { "item": { "entity": format!("{}", 40 + n), "entity_type": "item" }, "price": 3 } })
        })
        .collect();
    let board = json!({ "notices": [{ "id": 1, "topic": "news.street", "publisher": "9",
        "body": { "text": "A notice whose time has passed." }, "issued_at": 0, "valid_until": 0 }] });
    let (address, _log) = offering(StubWorld {
        offers,
        own: vec![
            (record("9", "currency", crown), None),
            (record("9", "wallet", json!({ "balance": 5 })), None),
            (record("9", "notice-board", board), None),
        ],
        ..StubWorld::default()
    })
    .await;
    let steps = json!([{ "trade": "open", "of": "self" }, { "board": "open" }, { "hud": true }]);
    let (status, lines) = play(
        address,
        "visitor",
        "trade-e7",
        &steps,
        &["--world-key=market-town"],
    )
    .await;
    assert!(status.success(), "the drive ends cleanly");
    let shown = trade(&lines);
    for (n, code) in codes.iter().enumerate() {
        let r = row(&shown, "sale", &format!("{}", 40 + n));
        assert!(
            r["text"]
                .as_str()
                .is_some_and(|t| t.contains(&english(&format!("reason.{code}")))),
            "{code} in words: {r}"
        );
    }
    let boards = tagged(&lines, "BOARD ");
    let last = boards.last().expect("a BOARD report");
    assert_eq!(
        last["notices"].as_array().map(Vec::len),
        Some(1),
        "the record is the authority: {last}"
    );
    assert_eq!(
        hud(&lines)["money"],
        "Money: 5 cr",
        "the money line in crowns"
    );
}

// ── #926: a publisher reads the board's limit and their own posts, in both clients ────────────────────

/// Hana posts twelve times on `news.street` (96 notices in any 24 hours), once with the longest text there is,
/// then opens the board in each client. The limit is the configured one and the posts the world's; the
/// board stays inside the view. Vera, who may publish on nothing, is told neither.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_trade -- --ignored"]
async fn a_publisher_reads_the_limit_and_their_own_posts_on_the_board() {
    let variant = Variant::crown("trade-926");
    let notices = variant.dir.join("configure/notices.yaml");
    let text = std::fs::read_to_string(&notices).expect("notices.yaml");
    std::fs::write(&notices, text.replacen("per_day: 4", "per_day: 96", 1)).expect("written");
    let save = SaveDir::new("trade-926");
    let mut world = World::start(&owned(&hosted(&variant.path(), &save)), None).await;
    let mut hana = Client::connect(world.address).await;
    let (me, _) = hana.join("hana").await;
    hana.observation().await;
    for n in 1..=12 {
        let text = if n == 12 {
            "The market opens late. ".repeat(12)
        } else {
            format!("Notice {n}.")
        };
        hana.submit_accepted(json!({
            "actor": me, "action_type": "publish-notice", "target": null,
            "payload": { "action_type": "publish-notice", "payload": {
                "topic": "news.street", "body": { "text": text }, "valid_for": 3600 } },
            "actor_location": null
        }))
        .await;
    }
    hana.leave().await;
    let steps = json!([{ "sleep": 1 }, { "board": "open" }, { "sleep": 1 }]);
    let mut told = Vec::new();
    for seat in ["hana", "visitor"] {
        seat_released(&world).await;
        let (status, lines) = play(
            world.address,
            seat,
            &format!("trade-926-2d-{seat}"),
            &steps,
            &[],
        )
        .await;
        assert!(status.success(), "2D, {seat}: the drive ends cleanly");
        board_fits("2D", &lines);
        told.push((seat, "2D", publishing(&lines)));
        seat_released(&world).await;
        let (status, lines) = godot3d::play(
            world.address,
            seat,
            &format!("trade-926-3d-{seat}"),
            &steps,
            &[],
        );
        assert!(
            status.success() && godot3d::passed(&lines),
            "3D, {seat}: the probe passes"
        );
        board_fits("3D", &lines);
        told.push((seat, "3D", publishing(&lines)));
    }
    world.kill();
    let limit = english("board.publish.limit").replace("{count}", "96");
    let last = english("board.publish.last").replace("{times}", "");
    for (seat, client, said) in &told {
        if *seat == "visitor" {
            assert_eq!(*said, json!([]), "{client}: Vera may publish on nothing");
            continue;
        }
        assert_eq!(said.as_array().map(Vec::len), Some(1), "{client}: {said}");
        assert_eq!(said[0]["topic"], "news.street", "{client}: {said}");
        assert_eq!(said[0]["lines"][0], limit.as_str(), "{client}: {said}");
        let posts = said[0]["lines"][1].as_str().expect("a line");
        assert!(
            posts.starts_with(&last) && posts.split(",  ").count() == 12,
            "{client}: when she posted: {posts}"
        );
    }
    assert_eq!(told[0].2, told[1].2, "both clients say the same");
}

// ── #1021: a publisher writes a text notice from the board, in both clients ───────────────────────────

/// Nearly the longest text the pack takes, so that the board has to wrap it.
fn posted() -> String {
    "Lost: one blue umbrella. ".repeat(11)
}

/// Typed on real keys: it holds walk keys (a, s, d) and letters that open menus (e, n, i).
const ONE_MORE: &str = "found an umbrella inside";

/// Hana, who has posted three of her four notices, writes from the board: too long, too short a time, a good
/// one, and one too many. Each refusal is the server's, in its own words, and leaves her text to edit. Vera,
/// subscribed to the topic, then reads the good one on her own board and has nothing to press.
fn writing() -> Value {
    let write = |text: Option<&str>, minutes: &str| {
        let mut step = json!({ "board": "write", "topic": "news.street", "minutes": minutes });
        if let Some(text) = text {
            step["text"] = json!(text);
        }
        step
    };
    json!([
        { "sleep": 1 },
        { "board": "open" },
        write(Some(&too_long()), "60"),
        write(Some(&posted()), "5"),
        write(None, "60"),
        { "board": "write", "topic": "news.street", "text": ONE_MORE, "minutes": "60", "keys": true },
        write(None, "60"),
        { "board": "open" },
        { "open": "self" },
        { "sleep": 1 },
        { "hud": true }
    ])
}

/// One byte more than the pack takes.
fn too_long() -> String {
    "x".repeat(281)
}

/// A world in which Hana has already posted three notices on `news.street`.
async fn three_posts(variant: &Variant, save: &SaveDir) -> World {
    let world = World::start(&owned(&hosted(&variant.path(), save)), None).await;
    let mut hana = Client::connect(world.address).await;
    let (me, _) = hana.join("hana").await;
    hana.observation().await;
    for n in 0..3 {
        hana.submit_accepted(json!({
            "actor": me, "action_type": "publish-notice", "target": null,
            "payload": { "action_type": "publish-notice", "payload": {
                "topic": "news.street", "body": { "text": format!("Notice {n}.") }, "valid_for": 3600 } },
            "actor_location": null
        }))
        .await;
    }
    hana.leave().await;
    seat_released(&world).await;
    world
}

/// What `writing` must have done, read from the client's reports.
fn wrote(client: &str, lines: &[String]) {
    let held: Vec<String> = tagged(lines, "NOTICE ")
        .iter()
        .map(|n| n["opened_with"].as_str().expect("text").to_owned())
        .collect();
    assert_eq!(
        held,
        ["", &too_long(), &posted(), "", ONE_MORE],
        "{client}: a refused text comes back to be edited, an accepted one does not"
    );
    for step in 2..=6 {
        assert_eq!(
            step_done(lines, step)["sent"],
            1,
            "{client}: step {step} is sent"
        );
    }
    assert_eq!(
        tagged(lines, "TYPED "),
        [json!({ "text": ONE_MORE, "minutes": "60", "moved_mm": 0, "open": false })],
        "{client}: both questions take the keyboard, and typing walks nobody"
    );
    let said: Vec<String> = tagged(lines, "TOAST ")
        .iter()
        .filter_map(|t| t["text"].as_str().map(str::to_owned))
        .collect();
    for (code, times) in [
        ("body-too-large", 1),
        ("validity-out-of-range", 1),
        ("over-daily-limit", 2),
    ] {
        let words = english(&format!("reason.{code}"));
        assert_eq!(
            said.iter().filter(|t| t.contains(&words)).count(),
            times,
            "{client}: {code} in the server's words: {said:?}"
        );
    }
    let menus = tagged(lines, "MENU ");
    let menu = menus.last().expect("her menu opens after the board closed");
    assert!(
        menu["entries"]
            .as_array()
            .expect("entries")
            .iter()
            .any(|e| e["action_type"] == "publish-notice" && e["kind"] == "board"),
        "{client}: her menu points to the board: {menu}"
    );
    // #1082: she may put something up for sale and walk somewhere, both offered before anything is chosen.
    for entry in menu["entries"].as_array().expect("entries") {
        let label = entry["label"].as_str().expect("a label");
        assert!(
            !label.replace("  ·  ", "").contains("  "),
            "{client}: a gap in {label:?}"
        );
    }
    let place = hud(lines)["place"].as_str().expect("a place").to_owned();
    assert!(
        place.contains("Brightwork Studio"),
        "{client}: the place has the name Market Town gave it: {place:?}"
    );
}

/// The reader's board holds the good notice, Hana's newest on the topic, and none of the refused, and offers her
/// no button.
fn read(client: &str, lines: &[String]) {
    let last = tagged(lines, "BOARD ").pop().expect("a BOARD report");
    let texts: Vec<&str> = last["notices"]
        .as_array()
        .expect("notices")
        .iter()
        .filter_map(|n| n["lines"][0].as_str())
        .collect();
    assert_eq!(texts, [posted().as_str()], "{client}: {last}");
    assert_eq!(last["publishing"], json!([]), "{client}: nothing to press");
    board_fits(client, lines);
}

#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_trade -- --ignored"]
async fn a_publisher_writes_a_notice_from_the_2d_board() {
    let variant = Variant::crown("trade-1021-2d");
    let save = SaveDir::new("trade-1021-2d");
    let mut world = three_posts(&variant, &save).await;
    let steps = writing();
    let (status, lines) = play(world.address, "hana", "trade-1021-2d-hana", &steps, &[]).await;
    assert!(status.success(), "the drive ends cleanly");
    wrote("2D", &lines);
    seat_released(&world).await;
    let look = json!([{ "sleep": 1 }, { "board": "open" }, { "sleep": 1 }]);
    let (status, lines) = play(world.address, "visitor", "trade-1021-2d-vera", &look, &[]).await;
    assert!(status.success(), "the drive ends cleanly");
    read("2D", &lines);
    world.kill();
}

#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_trade -- --ignored"]
async fn a_publisher_writes_a_notice_from_the_3d_board() {
    let variant = Variant::crown("trade-1021-3d");
    let save = SaveDir::new("trade-1021-3d");
    let mut world = three_posts(&variant, &save).await;
    let steps = writing();
    let (status, lines) = godot3d::play(world.address, "hana", "trade-1021-3d-hana", &steps, &[]);
    assert!(
        status.success() && godot3d::passed(&lines),
        "the probe passes"
    );
    wrote("3D", &lines);
    seat_released(&world).await;
    let look = json!([{ "sleep": 1 }, { "board": "open" }, { "sleep": 1 }]);
    let (status, lines) = godot3d::play(world.address, "visitor", "trade-1021-3d-vera", &look, &[]);
    assert!(
        status.success() && godot3d::passed(&lines),
        "the probe passes"
    );
    read("3D", &lines);
    world.kill();
}

// ── #1045: somebody who follows nothing sees which topics exist, and follows one ─────────────────────

/// Clicks on the open board: follow `news.street`, then stop.
fn following() -> Value {
    json!([
        { "sleep": 1 },
        { "board": "open" },
        { "board": "follow", "topic": "news.street" },
        { "board": "follow", "topic": "news.street" }
    ])
}

/// The visitor follows nothing; Hana has posted three notices on `news.street`, of which a board shows her newest.
async fn follower_of_nothing(name: &str) -> (Variant, SaveDir, World) {
    let variant = Variant::crown(name);
    edit(
        &variant.dir.join("people/visitor.yaml"),
        "[news.street, prices.street]",
        "[]",
    );
    let save = SaveDir::new(name);
    let world = three_posts(&variant, &save).await;
    (variant, save, world)
}

/// What `following` must have done, read from the client's reports.
fn followed(client: &str, lines: &[String]) {
    let boards = tagged(lines, "BOARD ");
    let seen = |board: &Value| {
        let topics: Vec<(String, bool, usize)> = board["following"]
            .as_array()
            .expect("the topics")
            .iter()
            .map(|t| {
                (
                    t["topic"].as_str().expect("a topic").to_owned(),
                    t["followed"].as_bool().expect("a bool"),
                    t["buttons"].as_array().expect("buttons").len(),
                )
            })
            .collect();
        (topics, board["notices"].as_array().expect("notices").len())
    };
    let state = |news: bool, notices: usize| {
        (
            vec![
                ("news.street".to_owned(), news, 1),
                ("prices.street".to_owned(), false, 1),
            ],
            notices,
        )
    };
    let mut told: Vec<_> = boards.iter().map(seen).collect();
    told.dedup();
    assert_eq!(
        told,
        [state(false, 0), state(true, 1), state(false, 0)],
        "{client}: both topics are named at first, then her newest notice is there, then gone"
    );
    let asked: Vec<Value> = godot3d::interactions(lines)
        .iter()
        .map(|(line, _)| line["request"]["payload"].clone())
        .collect();
    assert_eq!(
        asked,
        [
            json!({ "action_type": "subscribe", "payload": { "topic": "news.street" } }),
            json!({ "action_type": "unsubscribe", "payload": { "topic": "news.street" } }),
        ],
        "{client}: a request holds only the topic"
    );
    for step in 2..=3 {
        assert_eq!(step_done(lines, step)["sent"], 1, "{client}: step {step}");
    }
}

#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_trade -- --ignored"]
async fn a_topic_is_followed_and_left_from_the_2d_board() {
    let (_variant, _save, mut world) = follower_of_nothing("trade-1045-2d").await;
    let steps = following();
    let (status, lines) = play(world.address, "visitor", "trade-1045-2d-vera", &steps, &[]).await;
    assert!(status.success(), "the drive ends cleanly");
    followed("2D", &lines);
    world.kill();
}

#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_trade -- --ignored"]
async fn a_topic_is_followed_and_left_from_the_3d_board() {
    let (_variant, _save, mut world) = follower_of_nothing("trade-1045-3d").await;
    let steps = following();
    let (status, lines) =
        godot3d::play(world.address, "visitor", "trade-1045-3d-vera", &steps, &[]);
    assert!(
        status.success() && godot3d::passed(&lines),
        "the probe passes"
    );
    followed("3D", &lines);
    world.kill();
}

/// The open board lies inside the view, however long it is, and each of its lines and buttons can be reached.
/// Returns whether it had to scroll.
fn board_fits(client: &str, lines: &[String]) -> bool {
    let boxed = tagged(lines, "BOARD_BOX ").pop().expect("the open board");
    let number = |value: &Value| value.as_f64().expect("pixels");
    let within = |from: &str, to: &str, view: usize| {
        number(&boxed[from]) >= 0.0
            && number(&boxed[to]) > number(&boxed[from])
            && number(&boxed[to]) <= number(&boxed["view"][view])
    };
    assert!(
        within("left", "right", 0) && within("top", "bottom", 1),
        "{client}: the board leaves the view: {boxed}"
    );
    assert!(boxed["lines"].as_u64() > Some(1), "{client}: {boxed}");
    assert_eq!(
        boxed["lines"], boxed["reached"],
        "{client}: a line of the board cannot be reached: {boxed}"
    );
    number(&boxed["content"]) > number(&boxed["bottom"]) - number(&boxed["top"])
}

// ── #1048: a board taller than the view scrolls, in both clients ─────────────────────────────────────

/// Twelve topics, each with a long notice of Hana's. Her board holds twelve publishing parts and Vera's twelve
/// notices: both are taller than the view, stay inside it and scroll to each line and button.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_trade -- --ignored"]
async fn a_board_taller_than_the_view_scrolls_to_every_line() {
    let variant = Variant::crown("trade-1048");
    let topics: Vec<String> = ('a'..='l').map(|c| format!("news.{c}")).collect();
    let declared: String = topics
        .iter()
        .map(|t| {
            format!(
                "  {t}:\n    body: text\n    publishers: [hana]\n    \
                 valid_for: {{ min: 1h, max: 7d }}\n    per_day: 4\n"
            )
        })
        .collect();
    std::fs::write(
        variant.dir.join("configure/notices.yaml"),
        format!("topics:\n{declared}"),
    )
    .expect("written");
    edit(
        &variant.dir.join("people/visitor.yaml"),
        "[news.street, prices.street]",
        &format!("[{}]", topics.join(", ")),
    );
    let save = SaveDir::new("trade-1048");
    let mut world = World::start(&owned(&hosted(&variant.path(), &save)), None).await;
    let mut hana = Client::connect(world.address).await;
    let (me, _) = hana.join("hana").await;
    hana.observation().await;
    for topic in &topics {
        hana.submit_accepted(json!({
            "actor": me, "action_type": "publish-notice", "target": null,
            "payload": { "action_type": "publish-notice", "payload": {
                "topic": topic, "body": { "text": posted() }, "valid_for": 3600 } },
            "actor_location": null
        }))
        .await;
    }
    hana.leave().await;
    let steps = json!([{ "sleep": 1 }, { "board": "open" }]);
    for seat in ["hana", "visitor"] {
        seat_released(&world).await;
        let name = format!("trade-1048-2d-{seat}");
        let (status, lines) = play(world.address, seat, &name, &steps, &[]).await;
        assert!(status.success(), "2D, {seat}: the drive ends cleanly");
        assert!(board_fits("2D", &lines), "2D, {seat}: it had to scroll");
        seat_released(&world).await;
        let name = format!("trade-1048-3d-{seat}");
        let (status, lines) = godot3d::play(world.address, seat, &name, &steps, &[]);
        assert!(
            status.success() && godot3d::passed(&lines),
            "3D, {seat}: the probe passes"
        );
        assert!(board_fits("3D", &lines), "3D, {seat}: it had to scroll");
    }
    world.kill();
}

/// What the last `BOARD` report says of the topics the seat may publish on.
fn publishing(lines: &[String]) -> Value {
    tagged(lines, "BOARD ")
        .pop()
        .unwrap_or_else(|| panic!("no BOARD report:\n{}", lines.join("\n")))["publishing"]
        .clone()
}

// ── AC-e-11: no economy, nothing new ─────────────────────────────────────────────────────────────────

#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_trade -- --ignored"]
async fn a_world_without_economy_shows_no_trade() {
    let save = SaveDir::new("trade-e11");
    let mut world = World::start(&owned(&hosted(SOCIAL_CAFE, &save)), None).await;
    let steps = json!([{ "trade": "open", "of": "self", "absent": true }, { "hud": true }]);
    let (status, lines) = play(
        world.address,
        "visitor",
        "trade-e11-2d",
        &steps,
        &["--world-key=social-cafe"],
    )
    .await;
    world.kill();
    assert!(status.success(), "the drive ends cleanly");
    let shown = hud(&lines);
    assert_eq!(shown["money"], "", "no money line: {shown}");
    assert_eq!(shown["tags"], json!([]), "no tag");
    assert!(
        tagged(&lines, "TRADE ")
            .iter()
            .all(|t| t["rows"] == json!([])),
        "no trade rows"
    );
}

// ── a ballot: the entries say what is chosen ─────────────────────────────────────────────────────────

/// Two rules anybody may ask a vote on: one not in force yet, and one in force that has no title.
const RULES: &str = "provisions:
  late-fines:
    title: Fines for being late
    electorate: { tag: commuter }
    proposers: { tag: commuter }
    quorum: 1
    pass_permille: 501
    voting_minutes: 480
  quiet-hours:
    in_force: true
    electorate: { tag: commuter }
    proposers: { tag: commuter }
    quorum: 1
    pass_permille: 501
    voting_minutes: 480
";

/// Market Town with those rules. Hana is a commuter.
fn with_rules(name: &str) -> Variant {
    let variant = Variant::usd(name);
    let world = variant.dir.join("world.yaml");
    edit(&world, "  - home\n\n", "  - home\n  - governance\n\n");
    edit(&world, "  - needs\n\n", "  - needs\n  - governance\n\n");
    std::fs::write(variant.dir.join("configure/governance.yaml"), RULES).expect("written");
    variant
}

/// Hana asks for a vote on both rules, then votes no on the first.
fn voting() -> Value {
    json!([
        { "open": "self" },
        { "choose": { "action_type": "propose", "payload": { "provision": "late-fines" } } },
        { "open": "self" },
        { "choose": { "action_type": "propose", "payload": { "provision": "quiet-hours" } } },
        { "open": "self" },
        { "choose": { "action_type": "vote", "payload": { "ballot": 1, "choice": "no" } } },
        { "sleep": 1 }
    ])
}

/// What `voting` must have shown and sent, read from the client's reports.
fn voted(client: &str, lines: &[String]) {
    let menus = tagged(lines, "MENU ");
    let labels = |menu: &Value, action: &str| -> Vec<String> {
        menu["entries"]
            .as_array()
            .expect("entries")
            .iter()
            .filter(|entry| entry["action_type"] == action)
            .map(|entry| entry["label"].as_str().expect("a label").to_owned())
            .collect()
    };
    assert_eq!(
        labels(&menus[0], "propose"),
        [
            "Propose a vote: \"Fines for being late\" should come into force",
            "Propose a vote: \"quiet hours\" should be repealed",
        ],
        "{client}"
    );
    let both_open = menus
        .iter()
        .map(|menu| labels(menu, "vote"))
        .find(|votes| votes.len() == 4)
        .unwrap_or_else(|| panic!("{client}: no menu lists both ballots"));
    assert_eq!(
        both_open,
        [
            "Vote yes: \"Fines for being late\" should come into force",
            "Vote no: \"Fines for being late\" should not come into force",
            "Vote yes: \"quiet hours\" should be repealed",
            "Vote no: \"quiet hours\" should stay in force",
        ],
        "{client}"
    );
    let sent = godot3d::interactions(lines);
    let (vote, _) = sent.last().expect("a vote");
    let asked = &vote["request"]["payload"]["payload"];
    assert_eq!(
        (asked["ballot"].as_f64(), &asked["choice"]),
        (Some(1.0), &json!("no")),
        "{client}: the entry that reads no sends no"
    );
    let answer = tagged(lines, "RESULT ")
        .into_iter()
        .find(|result| result["token"] == vote["token"])
        .expect("the vote is answered");
    assert!(
        answer["result"].get("accepted").is_some(),
        "{client}: the world takes the vote: {answer}"
    );
}

#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_trade -- --ignored"]
async fn yes_and_no_to_a_ballot_can_be_told_apart_in_2d_and_3d() {
    let variant = with_rules("vote-words");
    let steps = voting();
    let save = SaveDir::new("vote-words-2d");
    let mut world = World::start(&owned(&hosted(&variant.path(), &save)), None).await;
    let (status, lines) = play(world.address, "hana", "vote-words-2d-hana", &steps, &[]).await;
    world.kill();
    assert!(status.success(), "the drive ends cleanly");
    voted("2D", &lines);
    let save = SaveDir::new("vote-words-3d");
    let mut world = World::start(&owned(&hosted(&variant.path(), &save)), None).await;
    let (status, lines) = godot3d::play(world.address, "hana", "vote-words-3d-hana", &steps, &[]);
    world.kill();
    assert!(
        status.success() && godot3d::passed(&lines),
        "the probe passes"
    );
    voted("3D", &lines);
}
