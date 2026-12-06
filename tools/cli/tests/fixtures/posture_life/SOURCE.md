# The no-posture summaries: where they come from

`tools/cli/tests/posture_life.rs` `a_world_without_posture_decides_as_before` (AC-d-6, I-S34-6) runs every posture
world with posture and its sit points removed, seed 7, 3 days, and compares its run summary with the file here.
The files are written by that test's own writer, `MINEWORLD_WRITE_NO_POSTURE=1`, on the commit named below, and
never edited by hand.

| File | Recorded |
| --- | --- |
| `lakeside-seed-7-3-days.txt`, `social-cafe-seed-7-3-days.txt` | S34-d1 (`pr-s34d1-*.md` §13), unchanged since |
| `market-town-seed-7-3-days.txt` | 2026-12-01, `fix/wake-spread-goldens` on `origin/main @ 4dd0fdd9`; re-written for AD-b 2026-12-05 (below; Lakeside too) |

**Re-recorded 2026-12-01 (Market Town only).** #656 (operator ruling 2026-11-30) gave Market Town a `decisions.yaml`
whose `needs.wake_spread_minutes: 180` makes residents wake at seeded times across 06:00–09:00, so the no-posture
Market Town decides differently by design and the record failed; #656 was merged with this red, by mistake. The
writer re-ran all three worlds: Lakeside's and Social Café's files came out byte-identical (they have no decision
list), and only Market Town's moved. The property still holds on this commit: the same writer's output is what the
unmodified test then reads, and it passes.

**FE-d (#620), 2026-12-01 (`mvp0/pr-fe-d` on main `da197e76`).** FE-d changes the genesis composition (inventory 2,
consumption 2, needs 3), so no-posture Market Town's `history` fingerprint line moved (13 069 facts, fingerprint
`a3b3af00…` → `68929d4d…`); every other line, facts and counts included, is unchanged, since Market Town is still
unitless here. Re-written by the test's writer; Lakeside and Social Café unchanged. Independence check repeated on
this head: with the posture System Pack withheld (confirmed by `validate`'s refusal), the test **PASSES
byte-for-byte** against the committed files.

**FE-b (#597), 2026-12-01 (`mvp0/pr-fe-b` on FE-d and main `da197e76`, head `2bd31e69`).** FE-b's food content and FE-d's
portions change what no-posture Market Town does, so its file is re-written by the test's writer as this branch's
regression baseline; Lakeside and Social Café unchanged. Independence check repeated on this head: with the posture
System Pack withheld (confirmed by `validate`'s refusal), the test **PASSES byte-for-byte** against the committed
files.

**AD-b (`mvp0/pr-ad-b-meal`), 2026-12-05 (on main `963f0ae5`, head `2c32ba15`).** A meal is now a `meal` Process
(`action-duration` D-AD-2, consumption v3) that states `meal-ended` at its end, so no-posture Market Town and Lakeside
gain one `facts meal-ended` line (108 and 41), their day lines move by exactly those facts and the advance rows that
record them, and the `history` fingerprint moves; every other line is unchanged, so no decision moved. Social Café
(no consumption) is byte-identical. Re-written by the test's writer. Independence check repeated on this head: with
the posture System Pack withheld in a separate, uncommitted build (`systems/installed/src/lib.rs` without `Posture`
and with `register_anchorings: []`; `mineworld validate worlds/market-town` refuses: the world enables 'posture',
which this build does not provide), the test **PASSES byte-for-byte** against the committed files.
