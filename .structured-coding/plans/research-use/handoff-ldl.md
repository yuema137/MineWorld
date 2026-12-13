# Handoff — PR LDL (LM people live a normal day)

A continuation aid only. The authority is `pr-lm-daily-life.md` (DESIGN FROZEN r2); on any conflict it wins.

- **PROJECT / PR:** research-use — PR LDL "LM people live a normal day" (G-24, G-25).
- **PRIMARY DESIGN DOC:** `.structured-coding/plans/research-use/pr-lm-daily-life.md` (§13 contract, §14 ledger).
- **RELATED / BINDING DOCS:** CLAUDE.md; docs/CORE_CONCEPTS.md §§14.1, 15; docs/ENGINEERING_RULES.md;
  docs/ENGINEERING_STANDARDS.md; pr-conversation-closings.md (CC-b); pr-home-pack.md §§7–8; pr-le-leave-early.md
  §0.4; research-plan-social-sim.md §5 and evidence/experiments-2/scripts/daylife.py (both on #770);
  pr-research-parity.md §9 (#828, the `reached` re-anchor); red team `_reviews/825-20261212.md`.
- **Worktree / branch:** `/Users/yuema137/mineworld-worktrees/impl-ldl`, `impl/ldl-daily-life` (one session holds it).
- **Implementation base:** `origin/main @ 3b85e933e` (#819 CC-b and #825 merged) + merge of #820's branch
  `fix/812-whitespace-padding @ 2d4b05d39` (commit `21c358959`). #770 not merged: `daylife.py`/`extract.py` are read
  from `research/experiments-2` with the §0 SHA-256 check. Deviation from §13 "do not start before all four merged":
  the coordinator's instruction of 2026-12-13 (start on #819/#820, merge main when they land). Re-base on main once
  #820 lands.
- **Current HEAD:** see `git log -1`; working-tree fingerprint: `git status --short` (C1 in progress).
- **Approved scope:** cognition/lm-controller (situation, prompt, daily.py, lockstep, seat, log, config), its tests and
  scripted cassettes, docs/reference/cognition-toml{.md,.schema.json}, the lm-controller README, the ledger and its
  evidence directory.
- **Frozen invariants:** I-LDL-1 … I-LDL-7 (design §5).
- **Endpoint authority:** implementation + local validation, semantic commits, push (never force), PR create/update,
  CI repair: authorized (operator freeze 2026-12-12; CLAUDE.md §3.4 grant 2026-11-27). Merge: operator only.
  Coordinator 2026-12-13: GitHub CI no longer blocks; a merge rests on local relevant tests run under a slot and
  reported classified, the red team, and the coordinator's mutant — so local validation must be thorough. Keep
  `target/` for the coordinator's mutant.
- **Sequence:** C1 → C2 → C3 → C4 → live check → Gate 1 (§9) → PR ready.
- **Validation budget:** no local full-workspace suite (R-LOAD-1); heavy jobs via `cast-slots/with-slot.sh`; luna only,
  total ≤ US$1.00, live check then ≤ 2 Gate sessions; key via `~/.config/mineworld/secrets.env`, checked with `test -n`.
- **Spend so far:** US$0.
- **Current checkpoint:** C1 implementation drafted (situation.py home/now_part/sleep-until detail; prompt.py MY DAY
  lines); tests not yet written. Milestone D cassette re-recorded on the merge (US$0).
- **Exact next actions:** write `tests/test_daily_render.py`; re-record cassettes whose bytes change; commit C1; C2.
- **Stop conditions:** frozen invariant/scope/System Pack change; Gate D-1/D-3 FAIL after diagnosis; D-4 FAIL (Q-LDL-6);
  spend about to pass US$1.00; daylife.py/extract.py hash mismatch.
- **Background jobs:** none.
