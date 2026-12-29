//! Write mode in a block that elides lines with `...` (`docs/GUIDE_FORMAT.md` §11.2 item 3; issues #741, #867).

use super::rewrite::recorded;
use super::{failures, repo_with, run_repo, write_repo};

/// What `run` printed, shortened from step 7.1.
const RUN: &str = "\
[mineworld] run Corner Shop (corner-shop): seed 1
requests   talk accepted 324
requests   walk-to accepted 98
facts      spoke 324
activity   days 1-3  ana move 150 talk 99  ben move 12 talk 30
faults     0
history    2364 facts, fingerprint 7eee56afeb048ec9
wall       0.2 s
";

#[test]
fn a_stale_line_between_elisions_becomes_the_printed_line_of_its_own_kind() {
    let expected = "...\nrequests   talk accepted 360\n...\nactivity   days 1-3  ana move 1 talk 2  ben move 3 talk 4\n...\n";
    let written = "...\nrequests   talk accepted 324\n...\nactivity   days 1-3  ana move 150 talk 99  ben move 12 talk 30\n...\n";
    assert_eq!(recorded(expected, RUN).as_deref(), Ok(written));
    // Its text after the first number may change too (here a person is new), and a line beside it is kept.
    let expected = "...\nactivity   days 1-3  ana move 1 talk 2\nfaults     0\n...\n";
    let written =
        "...\nactivity   days 1-3  ana move 150 talk 99  ben move 12 talk 30\nfaults     0\n...\n";
    assert_eq!(recorded(expected, RUN).as_deref(), Ok(written));
}

#[test]
fn a_stale_pattern_becomes_the_printed_line_that_holds_most_of_its_text() {
    let printed = "{\"id\":\"1\",\"type\":\"tie\",\"from\":\"close\",\"to\":\"friend\"}\n{\"id\":\"2\",\"type\":\"tie\",\"from\":\"friend\",\"to\":\"known\"}\n{\"id\":\"3\",\"type\":\"day-began\",\"day\":2}\n";
    let expected = "...\n{\"id\":\"[..]\",\"type\":\"tie\",[..]\"from\":\"friend\"[..]\"to\":\"stranger\"}\n...\n";
    let written =
        "...\n{\"id\":\"2\",\"type\":\"tie\",\"from\":\"friend\",\"to\":\"known\"}\n...\n";
    assert_eq!(recorded(expected, printed).as_deref(), Ok(written));
}

/// No line of the kind, or more of them than the block expects: nothing is guessed, and the line is named.
#[test]
fn a_stale_line_no_printed_line_clearly_stands_for_is_left_for_a_person() {
    for stale in [
        "requests   buy accepted 4",
        "{\"id\":\"[..]\",\"type\":\"relationship-changed\"}",
        "corner-shop is a valid World Pack.",
    ] {
        let refused = recorded(&format!("...\n{stale}\n...\n"), RUN).expect_err(stale);
        assert!(refused.contains(stale), "{refused}");
    }
    // Only the opening of the pattern is printed: another kind of fact, though no line is nearer.
    let pattern = "{\"id\":\"[..]\",\"type\":\"tie\",[..]\"from\":\"close\"[..]\"to\":\"friend\"}";
    let fact = "{\"id\":\"3\",\"type\":\"day-began\"}\nend\n";
    assert!(recorded(&format!("...\n{pattern}\n...\n"), fact).is_err());
    let printed = "day 1 07:30 woke\nday 1 08:10 woke\nday 1 09:00 left\n";
    assert!(recorded("...\nday 1 07:15 woke\n...\n", printed).is_err());
    assert_eq!(
        recorded("...\nday 1 07:15 woke\nday 1 08:00 woke\n...\n", printed).as_deref(),
        Ok("...\nday 1 07:30 woke\nday 1 08:10 woke\n...\n"),
        "as many as expected: paired in order"
    );
}

/// A sentence at the block's first or last line has a certain place, so it may change altogether. A line with a
/// number does not become whatever is printed there.
#[test]
fn a_line_with_no_elision_before_or_after_it_is_replaced_by_its_place() {
    assert_eq!(
        recorded(
            "A run is over.\n...\nseaside is not valid.\n",
            "A run began.\na\nb\nseaside is a valid World Pack.\n"
        )
        .as_deref(),
        Ok("A run began.\n...\nseaside is a valid World Pack.\n")
    );
    let printed = "head\nrequests   talk accepted 324\n";
    assert!(recorded("...\nrequests   buy accepted 4\n", printed).is_err());
}

/// A changed sentence, and a new line that takes its place in the same run: the new line begins with another word.
#[test]
fn a_changed_sentence_does_not_become_the_new_line_in_its_place() {
    let printed = "head\nThe shop has closed.\nwall       0.2 s\n";
    assert!(recorded("...\nThe shop closed.\n", printed).is_err());
    let expected = "town\n  people     ana, ben\n  seats      ana, ben\n...\nend\n";
    let printed = "town\n  items      bread\n  people     ana, cai\n  seats      ana, cai\n  settlement none\nend\n";
    assert!(recorded(expected, printed).is_err());
}

/// A number the writer left standing beside a `[..]` says which line is meant (chapter 08's weather at the start).
#[test]
fn a_pattern_is_compared_with_its_numbers() {
    let expected = "...\n{\"id\":\"[..]\",\"at\":0,\"type\":\"weather\",[..]\"condition\":\"clear\"[..]\n...\n";
    let rain =
        "{\"id\":\"4\",\"at\":0,\"type\":\"weather\",\"place\":\"town\",\"condition\":\"rain\"}\n";
    let clear = "{\"id\":\"9\",\"at\":21600,\"type\":\"weather\",\"place\":\"town\",\"condition\":\"clear\"}\n";
    assert!(recorded(expected, &format!("{rain}{clear}end\n")).is_err());
    assert_eq!(
        recorded(expected, &format!("{rain}end\n")).as_deref(),
        Ok(format!("...\n{rain}...\n").as_str())
    );
}

/// Three of five literal parts are more than half, and still another change (chapter 10's pattern).
#[test]
fn a_pattern_may_miss_one_of_its_parts_and_no_more() {
    let expected = "...\n{\"id\":\"[..]\",\"at\":[..],\"type\":\"tie\",[..]\"from\":\"close\"[..]\"to\":\"friend\"}[..]\n...\n";
    let other = "{\"id\":\"3\",\"at\":5,\"type\":\"tie\",\"a\":{\"from\":\"stranger\",\"to\":\"known\"}}\nend\n";
    assert!(recorded(expected, other).is_err());
    let one_of_two = recorded("...\nshop [..] opened\n...\n", "shop 3 closed\nend\n");
    assert!(one_of_two.is_err(), "one of two parts is not enough");
}

/// The whole path, on the page and on its mirror: a real run's changed lines are recorded, a block whose line the
/// run does not print is left as it was in both and fails by name.
#[test]
fn write_mode_records_the_right_line_between_elisions_in_the_page_and_its_mirror() {
    const PINNED: &str = "...\nrequests   talk accepted 1\n...\nactivity   days 1-1  first move 1 talk 1  second move 1 talk 1\n...\n";
    const GONE: &str = "...\nrequests   sing accepted 7\n...\n";
    let run = "$ mineworld run seaside --headless --seed 1 --days 1";
    let page = format!(
        "### Step 1 — Run\n\nProse.\n\n```console\n$ mineworld create seaside\n...\n{run}\n{PINNED}```\n\n### Step 2 — Again\n\n```console\n{run}\n{GONE}```\n"
    );
    let mirror = page.replace("Prose.", "说明。");
    let repo = repo_with(
        "guide-write-elided",
        vec![
            ("docs/guide/a.md".to_owned(), page),
            ("docs/guide/a.zh-CN.md".to_owned(), mirror),
        ],
    );
    let summary = write_repo("guide-write-elided-run", &repo);
    assert_eq!(summary.rewritten.len(), 1, "{}", summary.render());
    let found = failures(&summary);
    assert!(found.contains("step Step 2 — Again"), "{found}");
    assert!(found.contains("requests   sing accepted 7"), "{found}");

    let read = |file: &str| {
        std::fs::read_to_string(repo.join("docs/guide").join(file)).expect("the page is read")
    };
    let page = read("a.md");
    let block = page.split("```").nth(1).expect("the first block");
    let kinds: Vec<&str> = block
        .lines()
        .skip(4)
        .map(|line| line.split(" accepted ").next().unwrap_or(line))
        .map(|line| line.split(" first move ").next().unwrap_or(line))
        .collect();
    assert_eq!(
        kinds,
        [
            "...",
            "requests   talk",
            "...",
            "activity   days 1-1 ",
            "..."
        ],
        "{page}"
    );
    assert!(!block.contains("talk accepted 1\n"), "{page}");
    assert!(page.contains(&format!("{run}\n{GONE}")), "{page}");
    assert_eq!(read("a.zh-CN.md"), page.replace("Prose.", "说明。"));

    let after = failures(&run_repo("guide-write-elided-after", &repo));
    assert!(!after.contains("Step 1 — Run"), "{after}");
}
