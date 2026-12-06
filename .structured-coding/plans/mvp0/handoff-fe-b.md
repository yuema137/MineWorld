# Handoff — PR FE-b (Market Town food content), execution session

Continuation aid only; the authority is [`pr-fe-b-market-town-food-content.md`](pr-fe-b-market-town-food-content.md)
(DESIGN FROZEN 2026-11-28) and its contract [`pr-fe-b-contract.md`](pr-fe-b-contract.md).

- **PROJECT / PR:** MineWorld mvp0 — Step FE, PR FE-b.
- **Related / binding:** step-fe-food-energy.md; pr-fe-a-food-energy-engine.md §3; CLAUDE.md; docs/{MODULE_SPEC,
  ENGINEERING_RULES,ENGINEERING_STANDARDS}.md; skill working rules and test rules (read in full).
- **Branch / worktree:** `mvp0/pr-fe-b` in `/Users/yuema137/mineworld-worktrees/impl-fe-b` (the dispatch's names;
  the contract's `fe-b-content` / `feat/fe-b-market-town-food` were superseded by the coordinator's dispatch).
- **Base:** `origin/main` `7cd6c728`. Build cache: `CARGO_TARGET_DIR=/Users/yuema137/mineworld-worktrees/_targets/fe-b`;
  scratch logs `/Users/yuema137/mineworld-worktrees/_scratch/fe-b/`; NE-7 drive scripts `_targets/fe-b/e7/`.
- **Endpoint authority:** implement, validate, commit, push, open PR, repair CI to READY FOR OPERATOR REVIEW
  (operator Q-FEb-8, relayed by the coordinator 2026-11-28); merge: operator only.
- **Frozen invariants:** contract "FROZEN INVARIANTS" (no production Rust; economy sole money mover; kcal and prices
  per §3; chance 0 only via the pack's decisions.yaml; M1 wallets; thresholds fixed; other worlds unchanged).
- **Validation budget:** targeted tests through `cast-slots/with-slot.sh`; no local full-workspace run; CI `fast`
  on the exact head is the gate.
- **Stop conditions:** contract "STOP CONDITIONS".
- **Current checkpoint (2026-11-29):** PR #597 (draft) open, fast green; all evidence in design §10; two gated FAILs (FB-N1 seed 1, S35 AC-Nd-2) returned to the operator. Next: operator rulings, then the red-team review (C4).
