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
list), and only Market Town's moved.

**What Market Town's file is (corrected 2026-12-01, red-team review of #661).** Re-recorded by the test's own writer,
it is a **regression baseline from `4dd0fdd9` onward**, not evidence by itself that removing posture leaves Market
Town as it was before posture: reading back what the same code wrote proves determinism only. Its independence
evidence is S34-d1's original recording plus the two files that came out unchanged, and the check below.

**Independence check, 2026-12-01 (#648-style; `fix/posture-baseline` on `40353474`, i.e. #661's head).** A local,
uncommitted build with the posture System Pack withheld — `systems/installed/src/lib.rs` without its `Posture =>
mineworld_posture::PostureSystem` entry and with `register_anchorings: []` — was confirmed to lack it (`mineworld
validate worlds/market-town` refuses: "enables the system 'posture', which this build does not provide"). With
that build, `cargo test -p mineworld-cli --test posture_life a_world_without_posture_decides_as_before` ran the
no-posture variants of all three worlds and compared each summary with the committed file: **PASS, byte-for-byte**
(the test asserts equality of the whole summary). So no-posture Market Town decides the same with the posture code
absent from the build as with it present and unenabled: the baseline does not depend on posture.
