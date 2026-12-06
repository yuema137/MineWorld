# Handoff — S30-h1, the MatrAIx backend pack

Continuation aid only. The design and the live ledger are
[`pr-s30h-matraix-backend.md`](pr-s30h-matraix-backend.md) §§9.1, 13, 16; this file never overrides them.

```text
Worktree:   /Users/yuema137/mineworld-worktrees/impl-s30h1-2 (held by one session)
Branch:     mvp0/pr-s30h1-2; origin/main @ d5074152 (after S30-k1, #580) merged in at 5821b18d
Old WIP:    mvp0/pr-s30h1 @ 2b0217c2 (2026-10-27, unreviewed; reconciled into C1, §16 D-h1-1)
Target dir: /Users/yuema137/mineworld-worktrees/_targets/impl-s30h1-2 (delete after each test cycle)
Heavy jobs: /Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh
```

## State

| Commit | State |
| --- | --- |
| C0 base and ledger | done |
| C1 engine: `keeps`, `mapping`, `map`, upstream provenance | done |
| C2 optional-pack check | done |
| C3 verbatim import and tool | done |
| C4 overlay, mask, mapping, priors | done (graph not committed; two priors profiles, D-h1-4) |
| C5 fixtures, declared checks, sizes | done; F-h1-2 ruled ("2 按 1"): default mask cut to 38, holder ≤ 16 KiB (C5b) |
| C6 specification sync, `DEP-69` | done |
| C7 close-out | main merged, pushed; CI on the exact head; nightly `optional-linux` evidence after merge (F-13c-8) |

## Next step

Watch CI on the head, then report MERGE-READY. After merge: the first night's `optional-linux` verdict is
AC-h1-8's evidence (or push `scratch/s30h1-optional-nightly` before). `backends-core-100-world.txt` prints the
`mineworld` backend's version line: a `person-attributes` version bump updates that one line.
