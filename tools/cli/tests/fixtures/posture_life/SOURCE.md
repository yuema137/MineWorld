# The no-posture summaries: where they come from

`tools/cli/tests/posture_life.rs` `a_world_without_posture_decides_as_before` (AC-d-6, I-S34-6) runs every posture
world with posture and its sit points removed, seed 7, 3 days, and compares its run summary with the file here.
The files are written by that test's own writer, `MINEWORLD_WRITE_NO_POSTURE=1`, on the commit named below, and
never edited by hand.

| File | Recorded |
| --- | --- |
| `lakeside-seed-7-3-days.txt`, `social-cafe-seed-7-3-days.txt` | S34-d1 (`pr-s34d1-*.md` §13), unchanged since |
| `market-town-seed-7-3-days.txt` | 2026-12-01, `fix/wake-spread-goldens` on `origin/main @ 4dd0fdd9` |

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

**AD-a, 2026-12-05 (`mvp0/pr-ad-a-conversation` on main `90fba8b0`).** The conversation pack ends every conversation
with a `conversation-ended` fact (action-duration D-AD-1), so all three files move: each day's revision and fact counts,
a new `facts conversation-ended` line (Lakeside 585, Social Café 630, Market Town 300, here as many as
`conversation-started`; not a rule: a run may end with a conversation open) and the `history` fingerprint; every consult, request and activity line is unchanged. Re-written
by the test's writer (`MINEWORLD_WRITE_NO_POSTURE=1`). Independence check repeated on this head: with the posture System
Pack withheld (`systems/installed/src/lib.rs` without its `Posture` entry and with `register_anchorings: []`, never
committed, reverted; confirmed by `validate worlds/market-town` refusing because the world enables 'posture', which the
build does not provide), the test **PASSES byte-for-byte** against the committed files.
