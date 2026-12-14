# Handoff — PR LDL (LM people live a normal day)

A continuation aid only. The authority is `pr-lm-daily-life.md` (r4, operator rulings 2026-12-13 in its header); on any
conflict it wins.

- **PROJECT / PR:** research-use — PR LDL, r4: my home, my day now, `sleep-until`'s time, one thinking rhythm
  (`think_every_minutes` 60) plus perceived change; no reminders.
- **PRIMARY DESIGN DOC:** `.structured-coding/plans/research-use/pr-lm-daily-life.md` (r4 header; §14 ledger).
- **RELATED / BINDING DOCS:** CLAUDE.md; `audit-emergence.md` §7.1 (#840; Q-EM-1, Q-EM-2); pr-research-parity §9;
  pr-conversation-closings (CC-b); pr-home-pack §§7–8; daylife.py / extract.py on #770 (SHA-256 checked).
- **Worktree / branch:** `/Users/yuema137/mineworld-worktrees/impl-ldl`, `impl/ldl-daily-life`. Scratch worktree for
  mutants: `/Users/yuema137/mineworld-worktrees/impl-ldl-mut` (detached; delete when done). `target/` kept for the
  coordinator's mutant.
- **Base:** `origin/main @ 3b634a18d` merged (`2ded5cd18`); PR diff is LDL only.
- **State:** r4 implemented and validated locally; Gate 1 run once: **FAIL** (D-1 INVALID, D-3 378 budget refusals /
  394 handbacks, D-4 US$0.039 per seat-day), returned to the operator per Q-LDL-6 (design §14.5). Spend US$0.4733.
- **Untracked, never commit:** `.structured-coding/plans/research-use/evidence/experiments-2/scripts/` (copies of #770's
  scripts for local C3 runs until #770 merges).
- **Next actions:** operator decisions (conversation volume / cap / re-run); C3 in CI needs #770 merged first.
- **Stop conditions:** frozen-scope change without a ruling; spend about to pass US$1.00; hash mismatch.
