# Handoff — RP-a (walking speed is a world rule)

Continuation aid only. The authority is `pr-research-parity.md` (§4, §13); this file never overrides it.

| Field | Value |
| --- | --- |
| PROJECT / PR | MineWorld, RP-a: walking speed as a world rule (commits a1 … a6) |
| PRIMARY DESIGN DOC | `.structured-coding/plans/research-use/pr-research-parity.md` (DESIGN FROZEN r2, RP-a and RP-b1, 2026-12-13) |
| RELATED / BINDING DOCS | `CLAUDE.md`; `docs/CORE_CONCEPTS.md` §10, §17; `docs/ENGINEERING_RULES.md` §§5–6; `docs/ENGINEERING_STANDARDS.md`; ARC-26, ARC-61, ARC-67, ARC-75, ARC-281, ARC-333, ARC-341; step-19 §4; `pr-lm-daily-life.md` D-LDL-7 |
| Worktree / branch | `/Users/yuema137/mineworld-worktrees/impl-rp-a`, `impl/rp-a-walking-speed` |
| Implementation base | `origin/main @ ce6b9dec0` (#828 merged) |
| Current HEAD | see `git log -1` (updated at each milestone below) |
| Approved scope | §4 (a1–a6), with Q-RP-1 (B) `time_scale` 12 → 1 in a6 |
| Frozen invariants | INV-RP-1 … INV-RP-5, INV-RP-8 (§2) |
| Validation budget | crate-scoped local tests; heavy runs (Godot, 30-day measurements) through `cast-slots/with-slot.sh`; no local full-workspace run; spend $0 |
| Stop conditions | §13 "Stop and escalate" row |

## Endpoint authority

| Endpoint | Decision | Source |
| --- | --- | --- |
| implementation + local validation | authorized | §13 execution contract; coordinator kickoff 2026-12-13 |
| semantic commits | authorized | §13 |
| branch push, PR creation/update | authorized (never force-push, never push `main`) | CLAUDE.md §3.4 operator grants 2026-11-27; kickoff |
| CI repair | authorized; GitHub CI no longer blocks merging (operator 2026-12-13, relayed) | kickoff |
| merge | primary coordinator only (local relevant tests + red team + primary's mutant) | operator 2026-12-13, relayed in kickoff |

## Coordination

- LDL runs on `impl/ldl-daily-life`; RP-b1 on `impl/rp-b1-cadence`. Touch only RP-a's paths; record shared-file conflicts.

## Checkpoint (2026-12-13, head 99b4d1a6a + this handoff)

- [x] a1 `1f4fad955` · [x] a2 `91930dd2d` · [x] a3 `75429dee4` · [~] a4 `8e7dcc640`, `a8e9c5d77` · [~] a5 `70a59ee29`
  · [~] a6 `99b4d1a6a`
- Open before READY: (1) a4 `test_lockstep_closings` polite-loop relation FAIL (6 encounters, 5 suppressed repeats);
  (2) a5 stub-driven 2D client tests (`client_2d.rs` + `godot2d/mod.rs` stub still answers walk-step), client_2d_bodies,
  client_2d_sit, client_3d_market, ac13, request_rate_2d, protocol evidence (`clients/protocol/run.sh`), drawn-speed
  probe + M-a6; (3) a6 golden re-recordings (§4.10) and the behavioural CLI tests that read them (lateness,
  punctuality, motivated_town, lakeside_bodies, posture_life, sleep_until, food_energy, decision summaries),
  trial-a free checks; (4) full `mineworld-cli` package run by package through with-slot.
- `target/` kept for the primary's mutant. Base build: `/Users/yuema137/mineworld-worktrees/impl-rp-a-base` (detached
  ce6b9dec0) — remove after RP-a.

## Coordination

- RP-b1 shares `tools/cli/src/run.rs` and `tools/cli/src/hosted.rs`: whichever merges second rebases.
- LDL edits `lockstep.py`/`seat.py`; RP-a removed `_stride`, the pacer and `_walking` there (D-LDL-7 note).

## Coordinator directives (2026-12-13, after the draft PR #845)

- Merge order: RP-b1 (#852) lands first; then rebase/merge RP-a onto main. On the exact head re-run (red-team C3 on
  #852): reply_consults, run_restart, hosted_replies, cadence_invariance, the golden binaries, walk_parity.
  Re-record goldens once, naming both reasons (RP-b1 and RP-a).
- LT-a (#851) also bumps `MovementSystem` to 4 and touches `systems/movement/src/system.rs`; whichever lands
  second takes VERSION 5. LT-a made `turned_away` `pub(crate)` so `clock::stride` can call it.
- Remaining RP-a items, in order: `test_lockstep_closings` diagnosis; 2D stub migration (`tools/cli/tests/client_2d.rs`,
  `godot2d/mod.rs`); Godot client tests; protocol evidence (`clients/protocol/run.sh`) and M-a6; goldens (§4.10);
  trial-a free checks 1–9, 11.
- Status at this note: #852 and #851 both OPEN; RP-a head `0d2be8bde` not yet rebased.

## Resume session (2026-12-13 → 14)

- Items 1–4 and 6 done; #852 (RP-b1) and #850 (LDL) merged into the branch (`74a1ff9ad`); goldens re-recorded once,
  naming both reasons (`848fee662`); protocol evidence regenerated (`1acd64d99`). Details and evidence: the design's
  §4.11 a4/a5/a6 and §4.12.
- LT-a (#851) still open: `movement` stays VERSION 4 here; whichever lands second takes 5.
- **Two failures reproduced identically on `origin/main @ ed429d7a5` (base worktree, no RP-a), so not RP-a's:**
  `tools/cli/tests/interaction_runs.rs` `a_longer_gap_and_a_shorter_lifetime_change_the_world_as_configured` (with
  reply consults one second after an invitation, a 60 s lifetime no longer lapses any invitation) and
  `cognition/lm-controller/tests/test_lockstep_run.py::test_record_then_replay_…` (iv) (nobody speaks to Alice in the
  two days, so the scripted model never acts). Brought to the coordinator; RP-b1's / LDL's scope.
- Base worktree `/Users/yuema137/mineworld-worktrees/impl-rp-a-base` now sits on detached `ed429d7a5` (main) with a
  debug build; remove after RP-a.

## Red-team conditions on #845 (`_reviews/845-20261214.md`), 2026-12-14

- C1: merged origin/main again (PS-1 #848, 3D-UP-1 #854, MC-0 #855, MT-1 #860): `52c3fc6ad`; #854's layout recorder
  ported off `walk-step`.
- C2: `test_lockstep_closings` attributes each one-line encounter to its own opening line's superseded trigger; at most
  one for seed 7.
- C3: captures under `~/mineworld-demos/progress/visual/evidence-20261214/rp-a/` (see the design's a5 ledger).
- **C4 (LT-a #851, still open): whichever of RP-a and LT-a lands second wires LT-a's `turned_away` (made
  `pub(crate)` for this) into `clock::stride`'s door crossing — a walker refused at a full place's door ends the walk
  the way LT-a's `walk-step` path did — with a test in `systems/movement/tests/clock.rs` (a walk into a full place
  stops at the door, by the stride clock), and takes `movement` VERSION 5.**
- N2: the Q-RP-2 (C) follow-up is issue #864.
- N3: the MVP-0B checklist (`mvp-trial-checklist.md` and its mirror) says to use the fast-forward for every check that
  waits on the world clock, and check 14 says walking speeds up on screen with the day length.

## Checkpoint 2026-12-22 (operator restart) — LT-a landed first; RP-a carries the door into the clock

Head `ecf0f43a5` + this handoff commit; **not pushed** (goldens still red).

Done:
- Merged origin/main with LT-a #851 (`ecf0f43a5`). `clock::stride` asks `turned_away` after `reachable`, before
  `arrived` (a refused crossing ends `turned-away`, nobody moves); bodies' admission reads `Walking::legs`, so §3.3a's
  passing-through holds on the clock. `MovementSystem` v5.
- LT-a's walk-step tests migrated to world seconds: `systems/movement/tests/admission.rs` (M-a6 named test
  `of_two_entrants_at_one_instant_the_higher_ranked_takes_the_last_place`), `systems/bodies/tests/passing_through.rs`,
  `systems/consumption/tests/needs_world/mod.rs` (+ `needs_overcome.rs` walks to the other place),
  `tools/cli/tests/client_2d_occupancy.rs`, worldgen `test_town_real.py`/`test_tile.py` (no `--stride`).
- Crates PASS: movement (10 suites), bodies (19), presence (5), consumption (7 after the overcome fix).
- Mutants on the clock (movement `admission` + `clock`): M-a1 (no admission in `stride`) killed by the turned-away and
  M-a6 tests; M-a2 (refusal keeps `Walking`) killed by the turned-away test; M-a6 (lowest rank first) killed by the
  higher-ranked test. Source restored each time.
- Clippy `-D warnings` clean for movement, bodies, consumption, cli. CLI set: everything PASS except the three goldens
  below (expected, DEV-a-6).

Next (in order):
1. Re-record the goldens once, naming RP-a + LT-a (DEV-a-6): `tools/cli/tests/fixtures/decisions/social-cafe-seed-7-30-days.txt`
   (from `target/debug/mineworld run worlds/social-cafe --headless --seed 7 --days 30`, minus the `wall` line; add a
   reason paragraph in `decisions.rs`'s doc), `fixtures/lakeside/doorways-only-30d-seed7.txt` (temporary local patch in
   `lakeside_bodies.rs` writing `printed` to a scratch file, keep the `#` lines, add a `# reason` line, revert the patch),
   `fixtures/posture_life/*` (`MINEWORLD_WRITE_NO_POSTURE=1 cargo test -p mineworld-cli --test posture_life
   a_world_without_posture_decides_as_before`, note in its SOURCE.md). Check `sleep_until` too.
2. Re-run: `cargo test --no-fail-fast -p mineworld-cli --test decisions --test lakeside_bodies --test posture_life
   --test sleep_until` (through `cast-slots/with-slot.sh`).
3. Larkfield with bodies, zero stranded: `uv run --locked pytest -q tools/worldgen/tests/test_town_real.py -rA`
   (was killed mid-run by the restart; not yet measured).
4. 3D shell probes: `cargo test -p mineworld-cli --test client_3d_undrawn -- --ignored --test-threads=1` (the
   visitor-in-flats saves are movement v4: re-record them by their SOURCE.md steps with `--time-scale 12` if refused).
5. Ledger (§4.12) and this handoff; push once; report the head. The coordinator plants a mutant and merges.

Exact next command:
`cd /Users/yuema137/mineworld-worktrees/impl-rp-a && /Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh target/debug/mineworld run worlds/social-cafe --headless --seed 7 --days 30`

## Checkpoint 2026-12-22 (second session) — merged main again; everything that needs no golden is run

- Second merge of `origin/main` today: `8eeb325a1` (#865, #866; no conflict). Not pushed.
- PASS on `8eeb325a1`: worldgen `test_town_real.py` + `test_tile.py` 22/22, **Larkfield with bodies and
  `occupancy: ibc`: stranded 0 at 30 and at 100 residents** (landing turn-aways 0, residents turned away 0; not home at
  the day's end 8 and 30, reported only); `mineworld-movement` and `mineworld-bodies` whole crates.
- 3D shell probes (`client_3d_undrawn -- --ignored`): the two committed saves are refused (`movement` v4 -> v5, expected);
  3/3 PASS with saves re-recorded on this head by the SOURCE.md steps. Those saves are **not committed**: #862 makes
  `conversation` v8, which refuses them again. Re-record once, after #862.
- Helper scripts in `/Users/yuema137/mineworld-worktrees/_scratch/rp-a/`: `goldens.sh` (all summaries), `flats.sh <new dir>`
  (the 3D saves), `c1.sh`, `c1b.sh`, `worldgen.sh`, `poll.sh` (waits for #862 and #859).
- Next, once #862 and #859 are merged: merge main (known #862 conflicts: lm-controller `consult_inputs`, `lockstep`,
  `seat`, `situation`; `hosted.rs`, `main.rs`, `inspect.rs`, `social_composition.rs`; ARC-67; `cli.md`; the goldens. RP-a
  removes every stride/pacer line and keeps CC-d's `holding`); `goldens.sh`; `flats.sh`; `scripts/baselines.txt` from
  `uv run --locked python scripts/ci_parity.py record --binary target/debug/mineworld --profile long --out <record>` then
  `baseline write`; C1 and golden binaries; push once.
- The two untracked `.gd.uid` files are Godot's, for scripts other PRs added (#831, ARC-363); not RP-a's, left alone.
- C1 set on `8eeb325a1`, golden binaries excluded, all PASS: cli bin units, `cadence_invariance`, `give_way_restart`,
  `hosted_replies`, `inspect`, `layout_coverage`, `lockstep_run` (3; its 10 `#[ignore]`d not run), `occupancy`,
  `reply_consults`, `routines`, `run`, `run_restart`, `social_composition`, `traits_mbti_only`, `walk_parity`,
  `walking_pace`; `test_lockstep_closings` 4/4 (C2). NOT RUN: `decisions`, `lakeside_bodies`, `posture_life`,
  `sleep_until` (goldens). All of it is re-run after the #862 merge, which changes the code under test.

## Checkpoint 2026-12-22 (evening) — first push

- Merged #862 (`efd1b15a7`) and main's design documents (`22fcea906`). Goldens and 3D saves re-recorded; the MT-2 lane may
  have merged `4c7ff6cfb`, so nothing at or before it is rewritten. Evidence: the design's a6 ledger.
- Open: (1) re-run alone `test_controller_{resilience,server,unconfirmed_leave}.py`; (2) read CI on the pushed head against
  main's known reds; (3) `scripts/baselines.txt`: the long record was stopped (memory; it saves nothing until the end).
  Record it again one world at a time once the lanes are quiet, as a second push or a follow-up PR.

## Checkpoint 2026-12-23 — merged #859, #876, #878 and #877; everything recorded once

- Goldens, 3D saves and the guide are recorded once, on `042c23dc8` (Rust unchanged since but for one test fix in `motivated`).
- `guide` write mode aligns lines by position: with moved numbers it replaced asserted lines by `wall` and `history` ones. Update the
  asserted lines from a failing check's output instead, and the prose that quotes them, in both languages.
- Open: the naming comparison's floor (ledger, a6); `scripts/baselines.txt` one world at a time, as a follow-up.
