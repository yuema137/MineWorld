# Handoff — S30-h1, the MatrAIx backend pack

Continuation aid only. The design and the live ledger are
[`pr-s30h-matraix-backend.md`](pr-s30h-matraix-backend.md) §§9.1, 13, 16; this file never overrides them.

```text
Worktree:   /Users/yuema137/mineworld-worktrees/impl-s30h1-2 (held by one session)
Branch:     mvp0/pr-s30h1-2, from origin/main @ c373b802
Old WIP:    mvp0/pr-s30h1 @ 2b0217c2 (2026-10-27, unreviewed; reconciled into C1, §16 D-h1-1)
Target dir: /Users/yuema137/mineworld-worktrees/_targets/impl-s30h1-2 (delete after each test cycle)
Heavy jobs: /Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh
```

## State

| Commit | State |
| --- | --- |
| C0 base and ledger | done |
| C1 engine: `keeps`, `mapping`, `map`, upstream provenance | done, validated locally (§16) |
| C2 optional-pack check | done (fast: scan, self-test; run/without wiring with C5/C7, D-h1-3) |
| C3 verbatim import and tool | done |
| C4 overlay, mask, mapping, priors | done (graph not committed; two priors profiles, D-h1-4) |
| C5 fixtures, declared checks, sizes | done; **F-h1-2 material stop: holder block over the §5.16 bounds** |
| C6 specification sync, `DEP-69` | not started |
| C7 close-out | not started |

## Coordination

- S30-k1 (`impl-s30k1-2`) edits `authoring/attributes/src/{context.rs, lib.rs}` and `tools/cli/src/attributes.rs`
  too; this part's edits there are additive. Whichever merges second resolves mechanically.

## Next step

Wait for the operator's ruling on F-h1-2 (§16; recommendation (a)). Then C6 per §9.1 (MODULE_SPEC §§2, 4.1:
`keeps`, `mapping`, `map`, upstream provenance, `mappings/`; `DEP-69`; dated notes under ARC-122, ARC-126, DEP-66,
including D-h1-4 … D-h1-7 and the priors from the graph), then C7 (the nightly `without` job and the graph re-check
job in `.github/workflows/nightly.yml`, CI on the exact head, one nightly dispatch, un-draft). The priors re-check
needs the graph: fetch it read-only at the pin (the sparse partial clone in §16 C4) and run `import.py --check
--graph <file>`; without it `--check` verifies the priors by digest. `backends-core-100-world.txt` prints the
`mineworld` backend's version line: a `person-attributes` version bump (S30-k1) updates that one line.
