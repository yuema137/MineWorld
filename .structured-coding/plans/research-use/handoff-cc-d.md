# Handoff — PR CC-d (a line takes speaking time)

Continuation aid only. The authority is [`pr-cc-d-speaking-time.md`](pr-cc-d-speaking-time.md) (DESIGN FROZEN r3).

| Field | Value |
| --- | --- |
| Worktree / branch | `/Users/yuema137/mineworld-worktrees/impl-cc-d`, `impl/cc-d-speaking-time` |
| Base | `origin/main @ aae810f1e` (CC-d design merge, #834). RP-b1 not yet merged: c3 waits for `impl/rp-b1-cadence` (operator speed instruction: start the independent commits first) |
| Session | Fresh implementation session (Claude Opus 5.5 subagent of the primary), 2026-12-13 |
| Validation | Local, crate-scoped, through `cast-slots/with-slot.sh`; GitHub CI does not gate merging (operator, 2026-12-13) |
| Keep | `target/` in this worktree, for the primary's mutant |

## State (2026-12-13, afternoon)

- c1 records: committed `695c46200`.
- c2 pack + sleep: committed `d3e5772a9`; mutants M-1…M-3, M-7…M-11, M-13…M-16 caught (ledger §12.1);
  MODULE_SPEC `b3fdd550e`; reference regenerated `71cba82dc` (`cargo test -p mineworld-cli --test reference` 9/9 PASS).
- c4 LM controller: lane merged (`df518f64d`), M-5 caught.
- c5a Godot clients: lane merged (`9259ea273`, `9d6ff5157`), M-6(c) caught.
- c5b `clients/agent`: lane `impl/cc-d-agent` (worktree `impl-cc-d-agent`) still running.
- Server crate tests: PASS (`_evidence/cc-d/server.log`). `ac13_semantic_parity`: PASS.
- Known c6 work: guide run outputs (`tools/cli/tests/guide.rs`: 07, 09, 10, compare/*), `sleep_until.rs`
  `residents_decide_exactly_as_before_sleep_until` (a pre-N2 decision comparison CC-d changes by design; see how RP-b1
  treats it after rebase), decision summaries and other run goldens — all after c3, on RP-b1.
- c3: waits for RP-b1 (`impl/rp-b1-cadence`): change `DecisionModel::addressed` → `Option<WorldTime>` (until),
  `reply_instant` returns it, `reply_lookback` → `max_line_duration` of the world.

## Next action

When the agent lane hands back: merge it, ledger. When RP-b1 merges: rebase/merge origin/main, c3, c6, then PR.

## Cross-design notes

- LT-s (#836, `pr-lt-s-sleep-home.md` §7.1): in sleep's validate and offers, the place permission
  (`PermissionDenied`) is checked before CC-d's speaking `Busy`. `home` is a hard read-only dependency of sleep,
  `conversation` optional. Whichever lands second keeps the order and adds the order test. CC-d: the check is step 7 in
  `may_sleep` after the place (6), and in `offer.rs` after the place; `systems/sleep/tests/without_conversation.rs`
  `the_place_is_refused_before_the_floor` is the order test.


## Update 2026-12-14

- c1–c6 committed; RP-b1 and main `f1b9fb7a0` merged in. All lanes merged; lane worktrees removed.
- Branch pushed and PR opened (see the PR for the head). `target/` kept in this worktree for the primary's mutant.
- Open: `shop_hours` N1-I7 (ledger §12.1, "Open item"), for the coordinator; main's pre-existing failures listed there.
- Next: red team, the primary's mutant, merge by the primary; then the after-merge updates of §11.

## Checkpoint 2026-12-22 (operator restart)

- Done: merged origin/main `bf0ec80c5` (LT-a #851) into the branch (`4b9dd8bd4`; conflicts in `inspect.rs`,
  `social_composition.rs`: main's movement v4 / bodies v13 with conversation v8). Exact-head run on `4b9dd8bd4`
  (`_evidence/cc-d/exact2/`): crates 508 PASS, LM 1 081 PASS, clippy/fmt clean; CLI 149 PASS, 4 FAIL —
  `reference.rs` examples (main's MT-1 `traits-mbti/tools`, not CC-d's) and three goldens LT-a moved.
- WIP commit (local, not pushed): the decisions 30-day golden and lakeside doorways-only re-recorded after the LT-a
  merge (only the history fingerprint lines move). Still to do before pushing:
  1. add a dated re-capture note to the doc comment above `with_no_decision_list_run_prints_what_the_base_printed`
     in `tools/cli/tests/decisions.rs` (LT-a merge: only the fingerprint moved, 137 680 facts);
  2. re-write posture_life with its writer:
     `MINEWORLD_WRITE_NO_POSTURE=1 /Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh cargo test -q -p mineworld-cli --test posture_life a_world_without_posture_decides_as_before`
     then add a dated line to `tools/cli/tests/fixtures/posture_life/SOURCE.md`;
  3. re-run the exact set: `/Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh /Users/yuema137/mineworld-worktrees/_evidence/cc-d/scripts/final.sh /Users/yuema137/mineworld-worktrees/_evidence/cc-d/exact3`
     (expected: only `reference.rs` examples failing, main's);
  4. squash nothing; commit, push once, report the head to the coordinator (who merges at once). RP-a (#845) is
     rebasing in parallel; whichever lands second re-records the goldens.
- Scripts now live in `_evidence/cc-d/scripts/` (the scratchpad was cleared by the earlier restart).

## Update 2026-12-22 (ready to merge)

All four steps of the checkpoint above are done: main `cc136fb04` merged, goldens and notes committed (`39800500f`),
exact set green on that head (`_evidence/cc-d/exact3/`, ledger §12.1), pushed. Next: the coordinator merges; then §11's
after-merge updates.
