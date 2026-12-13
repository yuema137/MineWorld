# Handoff — PR HB-a (Claude Haiku 5.5 backend changes on main)

Continuation aid only. The authority is the PR design `pr-haiku-backend.md` (DESIGN FROZEN 2026-12-12,
PR #826, head `11d177dee`); this file never overrides it.

| Field | Value |
| --- | --- |
| PROJECT / PR | HB-a: `reasoning`/`effort` for `kind = "anthropic"`, system-prefix caching + `Usage` cache counts, `requests_sent`, the gate's `anthropic` route, then the C4 live Haiku gate |
| PRIMARY DESIGN DOC | `.structured-coding/plans/research-use/pr-haiku-backend.md` (on #826's branch `docs/pr-design-haiku-backend` until #826 merges) |
| RELATED / BINDING | §9 of the design; `docs/decisions/DEP-27.md`, `DEP-33.md`; `pr-playable-dialogue-memory.md` §6 §11.27 §11.28; red-team review `/Users/yuema137/mineworld-worktrees/_reviews/826-20261212.md`; CLAUDE.md §§2–4 |
| Branch | `feat/haiku-backend-hb-a` |
| Worktree | `/Users/yuema137/mineworld-worktrees/impl-hb-a` |
| Implementation base | `origin/main` `e4c93825b` (#826 not merged at start; the coordinator directed a base from origin/main) |
| Approved scope | design §2 HB-a and §6 HB-a C1–C4 + final, with the §0.1 rulings |
| Frozen invariants | design §9 FROZEN INVARIANTS (no prompt reorder, no schema-drop resend for Anthropic, runtime replay unchanged, no model name in code, no new runtime dependency, provider-neutral `Usage` cache counts only) |
| Endpoint authority | implementation + local validation, commits, push, PR create/update, CI repair: authorized (operator freeze 2026-12-12; CLAUDE.md §3.4 grant 2026-11-27). Merge: never by this session |
| Validation budget | unit/static/dry unrestricted; Haiku calls within the US$190 cumulative stop, each ledgered in `../mvp0/spend-ledger.md` Haiku section; C4 is one run (rerun only after a diagnosed INCONCLUSIVE); no local full-workspace suites; heavy jobs via `cast-slots/with-slot.sh` |
| Stop conditions | design §9; a material deviation (public contract beyond Q8, ownership, dependency) goes back to the operator |

## Current checkpoint

Started 2026-12-12. Worktree created; C1 in progress.

## Exact next actions

1. C1 reasoning + effort; C1b caching + Usage; C2 requests_sent; C3 gate route.
2. Push, open PR (C4 pending).
3. After #819 and #820 merge: rebase, run C4 once, ledger it, classify.
