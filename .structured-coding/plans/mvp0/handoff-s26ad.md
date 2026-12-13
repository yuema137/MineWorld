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
- **Current checkpoint:** C1–C5 committed (head after C5: 52ae0d55d) and the PR opened; awaiting CI on the exact head,
  the red-team review and the coordinator's review. The look gate closed 2026-12-12 ("接受，做全部 22 人").
- **Next actions:** watch CI on the PR head; repair routine failures; report READY FOR OPERATOR REVIEW. Never merge.
  Evidence: `_evidence/s26ad/` (bake22, ground22 with poses, c4-report.txt, bench/cost.out, walk-sheets.log).
