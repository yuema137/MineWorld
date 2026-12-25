//! CC-d — the counting rule's golden vectors (`pr-cc-d-speaking-time.md` §4.1, §5 c2; `ARC-393`,
//! `DEP-168`).
//!
//! Each vector's counts are frozen. A crate upgrade that changes the Unicode tables changes one of
//! them and fails here; that upgrade is a save-format event: the conversation pack's `VERSION` is
//! bumped and these counts are re-recorded, with the reason.

use mineworld_contracts::SimDuration;
use mineworld_conversation::{SpeakingRates, UTTERANCE_MAX_BYTES, Units, Utterance, units};

const fn u(words: u32, han: u32, morae: u32, sa: u32) -> Units {
    Units {
        words,
        han,
        morae,
        sa,
    }
}

fn seconds(said: &str) -> i64 {
    SpeakingRates::default()
        .duration(&Utterance::new(said).expect("an utterance"))
        .seconds()
}

/// The tables both crates were pinned at. Changing either is the save-format event above.
#[test]
fn the_unicode_tables_are_the_pinned_ones() {
    assert_eq!(unicode_segmentation::UNICODE_VERSION, (16, 0, 0));
    assert_eq!(unicode_script::UNICODE_VERSION, (16, 0, 0));
}

/// One vector per script class, then the edge cases (§5 c2).
#[test]
fn each_script_class_counts_its_own_unit() {
    let vectors: &[(&str, &str, Units, i64)] = &[
        // English: four words at 193 a minute is 1.24 s, so 2 s.
        ("english", "Hello, how are you?", u(4, 0, 0, 0), 2),
        // Chinese: one unit per ideograph, punctuation none (M-7: never one "word").
        ("chinese", "你好，今天天气很好。", u(0, 8, 0, 0), 3),
        // Hiragana: きょ・う・は・ちょ・っ・と — the small ょ combine, っ is a mora.
        ("hiragana", "きょうはちょっと", u(0, 0, 6, 0), 2),
        // A Katakana run is one UAX #29 segment, counted per mora (M-13), ー included.
        ("katakana", "コーヒー", u(0, 0, 4, 0), 1),
        ("katakana-small", "シャワー", u(0, 0, 3, 0), 1),
        // After Hiragana, ー is its own segment, classified by Script_Extensions (M-13).
        ("sugoi", "すごーい", u(0, 0, 4, 0), 1),
        // The iteration marks: ゝ is a mora; 々 carries Han.
        ("kana-iteration", "こゝろ", u(0, 0, 3, 0), 1),
        ("han-iteration", "人々", u(0, 2, 0, 0), 1),
        // Thai: grapheme clusters holding a letter, marks attached (M-13: not per code point).
        ("thai", "สวัสดีครับ", u(0, 0, 0, 7), 2),
        // A Hangul eojeol is one word.
        ("hangul", "안녕하세요", u(1, 0, 0, 0), 1),
        ("hangul-two", "안녕하세요 여러분", u(2, 0, 0, 0), 1),
        // Digits are one word: "350", although it is said as three.
        ("digits", "It costs 350 yen", u(4, 0, 0, 0), 2),
        ("digits-only", "350", u(1, 0, 0, 0), 1),
        // No letter or digit: the 1 s minimum (M-11).
        ("emoji", "👍🎉", u(0, 0, 0, 0), 1),
        ("emoji-zwj", "👨\u{200D}👩\u{200D}👧", u(0, 0, 0, 0), 1),
        ("punctuation", "...!?", u(0, 0, 0, 0), 1),
        // Mixed scripts.
        ("mixed-latin-han", "OK，我们走吧", u(1, 4, 0, 0), 2),
        ("mixed-japanese", "東京タワーに行こう", u(0, 3, 6, 0), 2),
    ];
    for (name, said, expected, duration) in vectors {
        assert_eq!(units(said), *expected, "{name}: {said}");
        assert_eq!(seconds(said), *duration, "{name}: {said}");
    }
}

/// The 480-byte worst case of each class (§4.1.3): 75 s, 43 s, 28 s and 43 s at the defaults.
#[test]
fn the_longest_line_of_each_class() {
    let words = vec!["a"; 240].join(" ");
    let han = "中".repeat(160);
    let morae = "あ".repeat(160);
    let thai = "ก".repeat(160);
    for (said, expected, duration) in [
        (&words, u(240, 0, 0, 0), 75),
        (&han, u(0, 160, 0, 0), 43),
        (&morae, u(0, 0, 160, 0), 28),
        (&thai, u(0, 0, 0, 160), 43),
    ] {
        assert!(said.len() <= UTTERANCE_MAX_BYTES, "{}", said.len());
        assert_eq!(units(said), expected);
        assert_eq!(seconds(said), duration);
    }
}

/// `max_line_duration` (§5 c2 (x)): 75 s at the defaults, 240 s at the minimum `wpm`, and never below
/// the duration of the line that alternates one-letter words with Han, which is the longest where Han
/// is slow (wpm 90, han 60: 200 s, longer than either class alone, 160 s).
#[test]
fn the_exported_maximum_bounds_every_line() {
    let defaults = SpeakingRates::default();
    assert_eq!(defaults.max_line_duration(), SimDuration::from_seconds(75));
    let slowest_words = SpeakingRates {
        words_per_minute: 60,
        ..defaults
    };
    assert_eq!(
        slowest_words.max_line_duration(),
        SimDuration::from_seconds(240)
    );
    let slow_han = SpeakingRates {
        words_per_minute: 90,
        han_per_minute: 60,
        morae_per_minute: 345,
    };
    let alternating = Utterance::new("a中".repeat(120)).expect("480 bytes");
    assert_eq!(units(alternating.as_str()), u(120, 120, 0, 0));
    assert_eq!(
        slow_han.duration(&alternating),
        SimDuration::from_seconds(200)
    );
    assert_eq!(slow_han.max_line_duration(), SimDuration::from_seconds(200));
    let words = Utterance::new(vec!["a"; 240].join(" ")).expect("479 bytes");
    assert_eq!(slow_han.duration(&words), SimDuration::from_seconds(160));
}
