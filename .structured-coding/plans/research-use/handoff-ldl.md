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
- **State (r5):** merges on its own acceptance (operator ruling 4). Gate 1 recorded INVALID, blocked by conversation
  volume; re-run after CC-d merges. r5 adds `agenda` and makes the rhythm interim (0 = off). Isolation session done
  (both arms INVALID; arm B rhythm off US$0.0164/seat-day). Spend US$1.3366 (Gate 1 0.4733 + isolation 0.8633).
  `daylife.py`/`extract.py` committed at #770's path, byte-identical (design §14.6).
- **Next actions:** red team (#850 PASS on r4) re-read of r5; merge by the operator; Gate 1 re-run after CC-d.
- **Stop conditions:** frozen-scope change without a ruling; spend about to pass US$1.00; hash mismatch.
