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
- **Current checkpoint:** C3a (c07b0c51e) committed; branch pushed. **Stopped at the look gate**: C4 waits for the
  operator's ruling on Wes's walk/jog stills (`mineworld-demos/progress/visual/evidence-20261212/s26ad/`), relayed by
  the coordinator. Grace's C3 table (not committed) is in `_evidence/s26ad/bake-c3/tables/grace-liu.json`.
- **Next actions (after an approving ruling):** C4: `gait.JUDGED_G9W` += walk, jog; transition rule on blend and
  switch at the 5 mm region bound (Vera's strap arm excluded on the ramp only), switch settle-window check,
  `arm_drawn.transition_identity` and per-clip AC-2/AC-5 wired into `arm_record`; `check_cast` `ARMS_JUDGED` +=
  walk, jog; re-bake all 22 (`cast.py arm-bake --batch 3 --write`, slot); `cast.py ground --write` all 22; delete
  Grace's `arms.blend.Right.limb_mm` finding once stale; mutants per §8.1. Then C5 (2D walk sheets).
