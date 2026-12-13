# Handoff — PR CC-d (a line takes speaking time)

Continuation aid only. The authority is [`pr-cc-d-speaking-time.md`](pr-cc-d-speaking-time.md) (DESIGN FROZEN r3).

| Field | Value |
| --- | --- |
| Worktree / branch | `/Users/yuema137/mineworld-worktrees/impl-cc-d`, `impl/cc-d-speaking-time` |
| Base | `origin/main @ aae810f1e` (CC-d design merge, #834). RP-b1 not yet merged: c3 waits for `impl/rp-b1-cadence` (operator speed instruction: start the independent commits first) |
| Session | Fresh implementation session (Claude Opus 5.5 subagent of the primary), 2026-12-13 |
| Validation | Local, crate-scoped, through `cast-slots/with-slot.sh`; GitHub CI does not gate merging (operator, 2026-12-13) |
| Keep | `target/` in this worktree, for the primary's mutant |

## State

- c1 records: ARC-393, DEP-168, ARC-67 note, Q-CC-1 and action-duration §3.3 notes — written.
- c2 conversation pack + sleep: written; see the PR design §12 ledger for evidence.
- c3: pending RP-b1.
- c4, c5: pending.
- c6: pending.

## Cross-design notes

- LT-s (#836, `pr-lt-s-sleep-home.md` §7.1): in sleep's validate and offers, the place permission
  (`PermissionDenied`) is checked before CC-d's speaking `Busy`. `home` is a hard read-only dependency of sleep,
  `conversation` optional. Whichever lands second keeps the order and adds the order test. CC-d: the check is step 7 in
  `may_sleep` after the place (6), and in `offer.rs` after the place; `systems/sleep/tests/without_conversation.rs`
  `the_place_is_refused_before_the_floor` is the order test.

## Next action

See the design §12 ledger.
