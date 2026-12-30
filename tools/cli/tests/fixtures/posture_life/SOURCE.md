# The no-posture summaries: where they come from

`tools/cli/tests/posture_life.rs` `a_world_without_posture_decides_as_before` (AC-d-6, I-S34-6) runs every posture
world with posture and its sit points removed, seed 7, 3 days, and compares its run summary with the file here.
The files are written by that test's own writer, `MINEWORLD_WRITE_NO_POSTURE=1`, on the commit named below, and
never edited by hand.

| File | Recorded |
| --- | --- |
| `lakeside-seed-7-3-days.txt`, `social-cafe-seed-7-3-days.txt` | S34-d1 (`pr-s34d1-*.md` §13); re-written as noted below, last for HOME-b 2026-12-09 |
| `market-town-seed-7-3-days.txt` | 2026-12-01, `fix/wake-spread-goldens` on `origin/main @ 4dd0fdd9`; re-written for FE-d (#620) and FE-b (#597), for AD-b 2026-12-05 (Lakeside too), and Lakeside for S33-h 2026-12-06, and all three for HOME-b 2026-12-09, below |

**Re-recorded 2026-12-01 (Market Town only).** #656 (operator ruling 2026-11-30) gave Market Town a `decisions.yaml`
whose `needs.wake_spread_minutes: 180` makes residents wake at seeded times across 06:00–09:00, so the no-posture
Market Town decides differently by design and the record failed; #656 was merged with this red, by mistake. The
writer re-ran all three worlds: Lakeside's and Social Café's files came out byte-identical (they have no decision
list), and only Market Town's moved.

**What Market Town's file is (corrected 2026-12-01, red-team review of #661).** Re-recorded by the test's own writer,
it is a **regression baseline from `4dd0fdd9` onward**, not evidence by itself that removing posture leaves Market
Town as it was before posture: reading back what the same code wrote proves determinism only. Its independence
evidence is S34-d1's original recording plus the two files that came out unchanged, and the checks below.

**Independence check, 2026-12-01 (#648-style; `fix/posture-baseline` on `40353474`, i.e. #661's head).** A local,
uncommitted build with the posture System Pack withheld — `systems/installed/src/lib.rs` without its `Posture =>
mineworld_posture::PostureSystem` entry and with `register_anchorings: []` — was confirmed to lack it (`mineworld
validate worlds/market-town` refuses: "enables the system 'posture', which this build does not provide"). With
that build, `cargo test -p mineworld-cli --test posture_life a_world_without_posture_decides_as_before` ran the
no-posture variants of all three worlds and compared each summary with the committed file: **PASS, byte-for-byte**
(the test asserts equality of the whole summary). So no-posture Market Town decides the same with the posture code
absent from the build as with it present and unenabled: the baseline does not depend on posture.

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

**S33-h (#601), 2026-12-06 (`mvp0/pr-s33h` head `1e5b327a`, on main `31d71760` after AD-b).** Lakeside's ten places
gain `zh_Hans` name forms (`ARC-363`), which the genesis `place-named` facts carry, so no-posture Lakeside's `history`
fingerprint line moves (8 670 facts, fingerprint `0da2d26212331058` → `46e2aa8427ea9f7e`); every other line, the fact
count included, is unchanged, so no decision moved. Market Town and Social Café came out byte-identical. Re-written by
the test's writer (`MINEWORLD_WRITE_NO_POSTURE=1`). The posture-withheld independence check was not repeated: only the
fingerprint of genesis payload moved.

**AD-a (#683), 2026-12-07 (`mvp0/pr-ad-a-conversation` at `d4bf64fa`, a merge with main after #601).** The conversation
pack ends every conversation with a `conversation-ended` fact (action-duration D-AD-1). Lakeside's and Market Town's files
move: each day's revision and fact counts, a new `facts conversation-ended` line (Lakeside 585, Market Town 300; here as
many as `conversation-started`, which is not a rule: a run may end with a conversation open) and the `history`
fingerprint; every consult, request and activity line is unchanged. Social Café's file already carries this line from
AD-a's first recording and came out byte-identical. Re-written by the test's writer (`MINEWORLD_WRITE_NO_POSTURE=1`).
Independence check repeated on this head: with the posture System Pack withheld (`systems/installed/src/lib.rs` without
its `Posture` entry and with `register_anchorings: []`, never committed, reverted; confirmed by `validate
worlds/market-town` refusing because the world enables 'posture', which the build does not provide), the test **PASSES
byte-for-byte** against the committed files.


**HOME-b, 2026-12-09 (`mvp1/pr-home-b-worlds` on main `672c2003`, after HOME-a #808; `ARC-388`).** All three worlds
enable `home` and their residents (and Social Café's and Market Town's visitor) have a `home:` section, which the
no-posture variants keep, so genesis gains system-internal `housed` facts: each file gains one `facts housed N` line
(Lakeside 10, Market Town 11, Social Café 11), every day line's fact count rises by exactly N, and the `history` line
moves; every consult, request, fact-type and activity line is unchanged, so no decision moved. Re-written by the
test's writer (`MINEWORLD_WRITE_NO_POSTURE=1`). Independence check repeated on this head: with the posture System
Pack withheld (`systems/installed/src/lib.rs` without its `Posture` entry and with `register_anchorings: []`, never
committed, reverted; confirmed by `validate worlds/market-town` refusing because the world enables 'posture', which
the build does not provide), the test **PASSES byte-for-byte** against the committed files.

**CC-a #815, 2026-12-11 (on main `3066650a`, after HOME-b; `pr-conversation-closings.md`, ARC-390).** Conversation v7:
`conversation-ended` gains its `how`, so all three files' `history` fingerprint line moved (Lakeside 9 265 facts
`99ac2b6f…` → `cb6e4324…`; Market Town 10 770 facts `7d9457df…` → `895f3ae1…`; Social Café 12 217 facts
`3df4a1bf…` → `163a331f…`); every other line, facts and counts included, is unchanged. Re-written by the test's
writer. Nothing posture-related changed, so the posture-withheld independence check was not repeated.

**Re-written 2026-12-13 (PR RP-b1, `ARC-392`, `impl/rp-b1-cadence` at `a3012f456`).** Rule's initiatives are world-time
rates on one joint roll (operator ruling A), and replies come at reply consults one world second after the line. Every
resident's day moves in all three worlds. The files were re-written by the test's writer. Nothing posture-related
changed, so the posture-withheld independence check was not repeated.

**Re-written 2026-12-13 (PR CC-d, `ARC-393`, `impl/cc-d-speaking-time` merged with main `8131701a0`).** A line takes
speaking time, its speaker holds the floor, silence counts from its end, and an addressed seat replies at the line's
end. Every resident's day moves in all three worlds; no `talk` is refused `Busy`. The files were re-written by the
test's writer (`MINEWORLD_WRITE_NO_POSTURE=1`). Nothing posture-related changed, so the posture-withheld independence
check was not repeated.
After merging main `f1b9fb7a0` (PS-1's sleep pressure, #848) into the CC-d branch, the Market Town file was re-written
again by the writer: only its history fingerprint line moved (11 279 facts, `92205647…` → `5c3a2712…`).

**Re-written 2026-12-22 (PR CC-d, after merging main `bf0ec80c5`, LT-a #851, and `cc136fb04`, #866).** LT-a's
movement v4 raises `walk-ended` to schema 2 (`ARC-394`), and the version is part of every such fact's stored bytes, so
all three files' `history` fingerprint line moved (Lakeside 10 393 facts `86eaa583…` → `ffa0e016…`; Market Town
11 279 facts `5c3a2712…` → `012274f2…`; Social Café 13 423 facts `a52f1a10…` → `68bdc3b9…`); every other line, facts
and counts included, is unchanged, so no decision moved. Re-written by the test's writer
(`MINEWORLD_WRITE_NO_POSTURE=1`). Nothing posture-related changed, so the posture-withheld independence check was not
repeated.

**Re-written 2026-12-22 (PR RP-a, `ARC-391`, its merge with main after CC-d, `efd1b15a7`).** A walk is movement's
world-time Process (a stride a world second at 1.34 m/s) and `walk-step` is gone, so the stride consults leave and every
resident's day moves: consults Lakeside 7 440 → 4 214, Market Town 9 611 → 3 925, Social Café 9 876 → 4 588; walks
1 189 → 1 177, 885 → 912, 1 384 → 1 400; `stopped-short` 140 → 68, 92 → 39, 154 → 80. Re-written by the test's writer
(`MINEWORLD_WRITE_NO_POSTURE=1`). Nothing posture-related changed, so the posture-withheld independence check was not
repeated.

**Re-recorded 2026-12-23 (all three; PR RP-a after merging main `3402ec52d` and #877, #873's fix; at `042c23dc8`).** A line is answerable from the instant it ends, so `rule` answers lines it used to miss.
Written by the test's own writer.

**Re-written 2026-12-24 (all three; PR MT-2 #871, `ARC-398`).** A run now prints one `occasions` line for each seat: ten in
Lakeside, eleven in Market Town and Social Café. Every other line, the history fingerprint among them, is unchanged.
Written by the test's own writer (`MINEWORLD_WRITE_NO_POSTURE=1`). Nothing posture-related changed, so the
posture-withheld independence check was not repeated.

**Re-written 2026-12-26 (Market Town only; PR FN-1 #915, `ARC-401`).** The `needs` section gains fields, so the genesis fact
`needs-interactions-configured` is schema 5 and Market Town, the one of the three worlds that configures `needs`, has another
`history` fingerprint (11 414 facts, `e0c3da59…` → `7b3dd9cc…`). Every other line is unchanged, so no decision moved, and Lakeside and Social
Café came out byte-identical. Written by the test's own writer (`MINEWORLD_WRITE_NO_POSTURE=1`). Nothing posture-related changed, so
the posture-withheld independence check was not repeated.

**Re-written 2026-12-26 (Market Town only; PR LT-s #977, `ARC-416`, on its merge with main `eaeb8ba07`, after FN-1).** `sleep`'s section has a new
parameter, `own_home_only`, off here, so the genesis fact that states the section has other bytes. Only the `history`
line moved (11 414 facts, fingerprint `7b3dd9cc37c6e04e` → `e0305cab454432a9`); every other line is unchanged, so no
decision moved. Lakeside's and Social Café's files came out byte-identical. Written by the test's own writer
(`MINEWORLD_WRITE_NO_POSTURE=1`). Nothing posture-related changed, so the posture-withheld independence check was not repeated.

**Re-written 2026-12-29 (all three; PR #1105, `ARC-75` amendment 3; bodies v14).** A route goes round a person as the round
body they are and no longer round a square, so people take other ways and their days move: consults Market Town 3 942 → 3 920
and Social Café 4 693 → 4 585; Lakeside keeps its 4 319 and gains five facts (10 187 → 10 192); `stopped-short` 43 → 49 in Market Town
and 101 → 89 in Social Café. Written by the test's own writer (`MINEWORLD_WRITE_NO_POSTURE=1`) on Linux x86-64, on the merge with main
`df6277eb3` (#977 included). Nothing posture-related changed, so the posture-withheld independence check was not repeated.

**Re-written 2026-12-29 (Market Town and Social Café; PR #1187 with #1204, #1169; world data only).** The café's stools face
its drinks ledge and the ledge is 250 mm deep, no longer 340, so people take other ways round them: facts Market Town 11 517 → 11 496, Social Café
13 563 → 13 850; consults 3 920 → 3 873 and 4 585 → 4 740; `stopped-short` 49 → 52 and 89 → 90. Lakeside's file came out
byte-identical. With the two `places/cafe.yaml` taken back and nothing else, the test passes against the files before. Written by
the test's own writer (`MINEWORLD_WRITE_NO_POSTURE=1`) on Linux x86-64. No code of posture changed, so the
posture-withheld independence check was not repeated.
