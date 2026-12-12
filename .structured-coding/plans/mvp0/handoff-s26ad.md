# Handoff: PR S26-ad (walking and jogging arm clearance)

Continuation aid only. The authority is the PR design and ledger,
[`pr-s26ad-gait-arm-clearance.md`](pr-s26ad-gait-arm-clearance.md) (§8 contract, §9 ledger).

- **PROJECT / PR:** MineWorld MVP-0B B-3, S26-ad: per-clip offline arm bake of `Walk` and `Jog_Fwd` (issue #794,
  design #802, DESIGN FROZEN r2 2026-12-09).
- **PRIMARY DESIGN DOC:** `.structured-coding/plans/mvp0/pr-s26ad-gait-arm-clearance.md`.
- **RELATED / BINDING DOCS:** `pr-s26ac-arm-clearance.md` (r5 §9a, rulings 6 and 7, §10 C2-1), `step-26-cast.md`,
  `_reviews/802-20261209.md`, `_reviews/801-20261209.md`, CLAUDE.md, `docs/ENGINEERING_STANDARDS.md`.
- **Branch:** `impl/s26ad-gait-arm-clearance`; worktree `/Users/yuema137/mineworld-worktrees/impl-s26ad`.
- **Implementation base:** `origin/main` `06ae6b3cb68fbd5083b1b6d244a191dd7dd4ed84` (S26-ac #801 merged).
- **Evidence:** `/Users/yuema137/mineworld-worktrees/_evidence/s26ad/`.
- **Approved scope / frozen invariants / sequence / stop conditions:** design §§2–5, §8 (not restated here).
- **Endpoint authority:**
  - implementation, local validation, semantic commits: authorized (design §8; coordinator brief 2026-12-12);
  - branch push and PR creation: authorized (CLAUDE.md §3.4 operator grant 2026-11-27; coordinator brief);
    never force-push, no `milestone` label;
  - C4 start: only after the operator's look ruling at C3a, relayed by the coordinator (design §4, coordinator
    brief);
  - merge: never by this session.
- **Validation budget:** local targeted checks; heavy Godot/bake jobs through `cast-slots/with-slot.sh`, general
  slot only; no local full-workspace run (R-LOAD-1); no paid generation.
- **Current checkpoint:** C1 (78ced2628) and C2 (78c211465) committed. C3 code in the working tree (applier format 2,
  `Human` accessors, `arm_drawn.transition_identity`, PRESENTATION.md). Bake of Wes + Grace running
  (`_evidence/s26ad/bake-c3`, `bake-c3.log`, background, general slot). Do not edit staged client/pipeline files
  while a probe runs.
- **Next actions:** after the bake: C3 two-body probe (tables copied in temporarily, `--keep-dumps`), evaluate with
  `_evidence/s26ad/tools/c3_eval.py`; commit C3; commit Wes table (C3a); stills via
  `_evidence/s26ad/stills/run_stills.sh wes-calloway`; copy to
  `mineworld-demos/progress/visual/evidence-20261212/s26ad/`; push; hand back at the look gate (C4 waits).
