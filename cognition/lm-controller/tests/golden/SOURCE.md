# Golden renders of PR S28-a: where `s28a_renders.json` comes from

`s28a_renders.json` is the oracle of `test_home_golden.py` (pr-s28a-memory-home.md §8 AC-a-10, AC-a-13 and C-2 of
step-28). It records what memory rendered **before** the memory home existed, so that the schema-4 code can be
held to it.

## Captured from

- Code: the schema-3 `MemoryStore` (one SQLite store per seat), at commit `817d202b` (C0 of S28-a, on
  `origin/main @ b37733b9`), with C1's test modules (`home_streams.py`, `capture_golden_renders.py`) added and
  nothing under `src/` changed.
- Command, from the repository root, with the `mineworld` binary built by `cargo build -p mineworld-cli`:

  ```sh
  uv run --locked python cognition/lm-controller/tests/capture_golden_renders.py --cafe
  ```

- Date and machine: 2026-10-15, macOS (Darwin 25.2.0), CPython 3.14 through `uv`. Wall time 21.9 s (load
  average 2.8).

## What it holds

| Key | Content |
| --- | --- |
| `seed`, `days`, `people` | the synthetic world's parameters: `home_streams.world(7, 10)`, its twelve seats' entities |
| `ingest` | per seat, one point per day frame of plain `ingest`: the frame's last id and the sha256 of the 200 renders |
| `absorb` | per seat, one point per day frame that ran a pass under the default `consolidate` (its trigger key, its passes and their bound-forced removals), and the end (point 999) |
| `fgc` | Alice on the FG-c cassette's stream (`retention_stream.stream(11, 12)`, `tests/cassettes/lm-summarise.jsonl` replayed), points as `absorb` |
| `samples` | three full renders (Alice, end of `ingest`, queries 0 … 2), read by hand at C1: names, counterparts, places, citations and the four section headers render as P4 specifies |
| `cafe12_schema3` | AC-a-9's baseline: the sum of the twelve plain-`ingest` schema-3 stores' `dump()` lengths on social-cafe, seed 7, 2 days, every person (`home_streams.cafe12`): **11 712 772 bytes** |

A point's 200 queries are `home_streams.queries(7, seat, point, now, cast)`: SplitMix64 of `(seed, seat, point)`, no
clock and no `random`.

## When it may change

Never by re-running the module after C1. At C4 the schema-3 store was deleted, and the module's writer and its
`--cafe` measurement went with it: since then the module only computes what `test_home_golden.py` compares with
this file, on the schema-4 code. A deliberate change to what memory renders is a design change; it re-captures
from the code before that change, and records the commit here.

## Re-captures

- **P6c + FG-d (pr-p6c-fgd-memory-coherence.md §9, D-P6c-3), 2026-10-18.** P6c changes what retrieval renders (the
  `with` section, L0's budget 2 000 → 1 000 bytes) and FG-d what `consolidate` keeps (keepsakes), both written on
  the schema-3 store before S28-a merged. Re-captured from that schema-3 code, PR #249's head `0d57aa09`, with this
  directory's C1 modules from `e2e5dab9` (`capture_golden_renders.py`, `home_streams.py`) added and nothing under
  `src/` changed, by `uv run --locked python cognition/lm-controller/tests/capture_golden_renders.py` (no `--cafe`:
  `cafe12_schema3` is plain `ingest`'s store bytes, which neither change moves, and the writer keeps it) on scratch
  CI, ubuntu-24.04, CPython 3.12 (run 39125660610). sha256 of the file:
  `af651392247ad7a47f0ff3e9b5e56187884601c34e49bbe05b34710e16578c77`. Only `sections` hashes and the samples'
  texts moved; the seeds, points, triggers, passes and forced removals are unchanged.
- **F-FGd-2's host protection (pr-p6c-fgd §9, D-P6c-5), 2026-10-18.** The retention host overrides an assisted
  answer that would drop a direct conversation, which changes what `lm-summarise` keeps on the `fgc` arm's stream.
  Re-captured as above from `0d57aa09` with the same `host.py` guard applied (diffed line for line against the
  merged code's) on scratch CI run 39186636448, ubuntu-24.04, CPython 3.12. sha256:
  `ebc96872efa01da81c560233117e5ab6eebf4d96fe4f3fcc49db74b489443a27`. Seven `fgc` points' `sections` moved;
  `ingest`, `absorb` (plain `consolidate`), the samples and `cafe12_schema3` did not.
- **FR-1 N2: the memory line budget 160 → 320 bytes (`pr-fr-worded-facts.md` §15.11; red-team N2 of
  `_reviews/861-20261214.md`; the coordinator's ruling of 2026-12-22), 2026-12-22.** An owner's wording may be 280
  bytes, and at 160 the memory section cut every longer remembered line — FR-1's staff notice lost its cap. The
  ruling keeps the wordings as gated and removes only the truncation, which changes what memory renders: a
  deliberate design change. The schema-3 code this oracle first came from no longer exists, so, as for QS28e-5's
  `s28b_parity.json` re-capture, the arms were computed by this change's own code (branch
  `impl/fr1-worded-facts`, `retrieve.LINE_BYTES = 320`), by a scratch writer that loads this file, replaces
  `ingest`, `absorb`, `fgc` and `samples` with `capture_golden_renders.compute()` and keeps `seed`, `days`,
  `people` and `cafe12_schema3`; macOS, CPython 3.14 through `uv`. sha256:
  `567c9780031fec56c3fb5ac59dd2d7131d13b25f86b24d44f0294a4930955279`. Only the 227 `sections` digests and the
  three samples' texts moved (longer lines are no longer cut); every point, `through`, trigger, pass and forced
  removal is unchanged.
- **`arrived` is a position and not a coming, 2026-12-29.** My own `arrived` reads "I was at X", no longer "I arrived
  at X", and only the one from the world's beginning is notable. Every `arrived` of these streams is caused by the
  beginning, so here only the sentence moves. Computed by this change's own code with the scratch writer described
  above; macOS, CPython 3.14 through `uv`. sha256:
  `448eec5a941bba83439cf6130310d281c2d257a0edf252210e0cc5840772a223`. Only `sections` digests and the three samples'
  texts moved; every point, trigger, pass and forced removal is unchanged.
- **Whoever I know no name of has no line, 2026-12-29 (#995).** `People I know` leaves out a counterpart without a known
  name; these streams have some on purpose (`STRANGERS`). Computed by this change's own code with the scratch writer
  described above; macOS, CPython 3.14 through `uv`. sha256:
  `193287cc8a3e7613dff29d206da7fdf4ddb9c47b52310f2d2e68481e07b6f07d`. Of the 227 `sections` digests 212 moved, and the
  three samples' texts; every point, trigger, pass and forced removal is unchanged. All 45 600 sections behind the
  digests were compared with those of the code before: 3 000 are the same, 19 000 lose their nameless lines and nothing
  else, and 26 600 also gain lines of named people, who take the free places. No other line differs.

# Parity evidence of PR S28-b: where `s28b_parity.json` comes from

`s28b_parity.json` is the oracle of AC-b-2 (`test_retention_forgotten.py::test_attribution_never_changes_what_is_forgotten`;
`pr-s28b-retention-on-seat-views.md` §8.2, I-b-2): what each seat view held at the end of a shared-home run
**before** S28-b added forgotten-range attribution, so that schema 5 can be held to it with its new columns removed.

## Captured from

- Code: S28-a's merged schema-4 home, `origin/main @ b85f2804` (S28-a merged as `9884c64c`), with only
  `tests/capture_s28b_parity.py` added: `git diff --stat -- cognition/lm-controller/src` was empty at the capture.
- Command, from the repository root, under the machine's slot wrapper (R-LOAD-1):

  ```sh
  uv run --locked python cognition/lm-controller/tests/capture_s28b_parity.py --write
  ```

- Date and machine: 2026-10-18, macOS (Darwin 25.2.0), CPython 3.14 through `uv`; 11.3 s of CPU (the wall time
  was spent waiting for a slot; load average 18 at the end).

- **Second capture, at C2 (ledger D-b-2).** The pass log's `bytes_before` and `bytes_after` measure the dump, and
  attribution lengthens every `forgotten` line, so a schema-5 dump cannot equal a schema-4 one with only the new
  columns removed. `views` was therefore captured from the same unchanged code, in a detached worktree of commit
  `65936053` (C0: `src/` is `b85f2804`'s) with the C2 version of `capture_s28b_parity.py` (which adds
  `parity_view`, test-only) copied in, by the same command; 10.9 s CPU, 13.1 s wall, not under the slot wrapper.
  Before it, every one of the 36 seat views of both codes was compared line by line with the parity view's rule
  applied to both (a scratch comparison): identical, so nothing but those cells differs.

## What it holds

| Key | Content |
| --- | --- |
| `seed`, `days`, `frame`, `interleaving` | `home_streams.world(7, 30)`, every seat in one shared home, frames of 256 interleaved by seed 1 |
| `policies` | AC-b-1's three: `consolidate` (defaults), `decay` (`threshold` 1 000), `importance-recency-cap` (every `k` 0) |
| `dumps` | C0's capture: per policy and seat, the sha256 of the whole seat-view `dump()` at the end of the run |
| `views` | C2's capture, AC-b-2's oracle: the same, of `capture_s28b_parity.parity_view(dump)` |

## When it may change

Never by running the module's `--write` again after C0: from C2 on the tests use it only to compute. A deliberate change to what retention
keeps is a design change; it re-captures from the code before that change and records the commit here.

- **Third capture, after the merge of main with FG-d (ledger D-b-8), 2026-10-19.** FG-d's keepsakes (F-FGd-1) and
  the host's protection (F-FGd-2) change what `consolidate` keeps, so its 12 `views` were re-captured from main's
  unchanged schema-4 code (`5b576413`, the main side of merge `2c13d9c9`) in the detached scratch worktree, with
  this `capture_s28b_parity.py` and the JSON copied in, by the same command: 14.0 s CPU, 34 s wall. `decay` and
  `importance-recency-cap` came out unchanged. The new `consolidate` digests equal what the schema-5 code gives.
- **Re-capture for QS28e-5 (`ARC-59`'s note of this date), 2026-10-19.** Memory now reads `episode_who` `ORDER BY
  entity` and breaks a chapter's tied counterpart counts by entity id, a deliberate change to what `consolidate`'s
  chapters say when counts tie. The 12 `consolidate` `views` were re-captured from this change's own code (branch
  `fix/s28-episode-who-order`, from `origin/main @ c0eeb8b1`), because the schema-4 code the earlier captures used
  no longer exists, by the same command (`--write`, which rewrites only `views`): 9.8 s CPU, 11.0 s wall, macOS,
  CPython 3.14. `decay` and `importance-recency-cap` came out unchanged. `dumps` (C0's schema-4 capture, not
  compared by any test) was left as it was. `s28a_renders.json` did not move: `test_home_golden.py` passes
  unchanged, as do `test_lm_summarise_replay.py` (its `DIGEST`, cassette replayed with no `CassetteMiss`).
- **`arrived` is a position and not a coming, 2026-12-29.** The same change of sentence as in `s28a_renders.json` above;
  17 `views` moved, by `--write` on this change's own code. With only the old sentence put back, that code gives the
  file from before it, byte for byte, and the old `DIGEST` of `test_lm_summarise_replay.py`.
- **The summary cassette was recorded again, 2026-12-29** (`LMS_RECORD=1`, a scripted answerer, no model). The older
  code already missed 4 of the 10 passes' recordings, and the change of sentence above missed all 10: each fell back to
  `consolidate`, quietly. The `fgc` arm of `s28a_renders.json` and `DIGEST` are captured from the new recording.
- **How the world stood when it began is no moment, 2026-12-29.** Names stated at genesis are `ambient`, so the
  `sections` of `s28a_renders.json`, all 36 `views` and `DIGEST` moved, and the summary cassette was recorded again, each
  from this change's own code. With names left out of the rule, that code gave the `s28a_renders.json` from before.
  The test facts of play also stopped claiming genesis as their cause, and a held record carries its fact's
  fingerprint, so `views` and `DIGEST` move for that alone: with the fingerprints aside, the older code gives the same
  summary dump for the old and the new facts.
- **Only an act is a moment without words, 2026-12-29.** The test facts of play now state an action as their cause, so
  the 36 `views` and `DIGEST` moved by the facts' fingerprints alone: the code from before this change gives the same
  new values from the new facts. `s28a_renders.json` and the summary cassette did not move.
- **Where I am comes from my own movement, 2026-12-29 (#1090).** The test worlds now state each move of a person to a
  new place, and an episode's place follows those facts alone. All three arms and the samples of `s28a_renders.json`, the
  36 `views` and `DIGEST` moved, and the summary cassette was recorded again (162 summaries, before 153), each from this
  change's own code.
  Joined with #995 (whoever I know no name of has no line), the arms and samples of `s28a_renders.json` were computed
  once more from the joined code: 212 of the 227 `sections` digests and the three samples' texts moved against this
  change alone, and nothing else. sha256: `421a34b75cb3927135175ae71b211238e89fccd8d7f156f17c67b6a3b9cba4fe`.
