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

- C1 `d125bf36a` (reasoning + effort), C1b `d2336d7cc` (caching + Usage), C2 `e7f352a4e` (requests_sent): committed.
- C3 `817e0bb31` (gate route; dry run PASS; M9 caught); DEP-33 note `1f2dbad82`.
- PR #829 opened as DRAFT at `1f2dbad82` with C4 pending. Waiting on #819 and #820 (both OPEN at 2026-12-12).

## Ledger (pending transfer into the design's §10 once #826 is on this branch)

The design doc is not on main yet (#826 open), so its live ledger cannot be edited on this branch without
duplicating the whole file into the PR. Decision: keep the entries here and fold them into §10 when HB-a rebases
on a main containing #826 (before C4, which needs a rebase anyway).

| Date | Event | Evidence |
| --- | --- | --- |
| 2026-12-12 | Base `e4c93825b`; branch `feat/haiku-backend-hb-a` | git |
| 2026-12-12 | C1: mapping per D-H-3; `unset`/`unset` byte golden verified against the base adapter (test run with the base `anthropic_messages.py` stashed: PASS). Mutants M1, M2, M3, M10, M15 caught (5, 5, 5, 1, 2 failing tests). `Effort` and `PromptCache` literals live in `backend/providers.py` beside `Reasoning` | targeted pytest 70 passed; ruff, pyright clean |
| 2026-12-12 | C1b: `Usage` fields + validator; `_parse` total. Bounded deviation: the design names `tests/fixtures/` for cassettes, but the committed cassettes are `tests/cassettes/*.jsonl` (fixtures holds only a decisions file); the golden covers `tests/cassettes/` (4) + 32 evidence cassettes, sha256 frozen at `e4c93825b`. A completeness check was dropped (it would make every evidence-adding PR edit this test); instead any later cassette must round-trip too. Mutants M11, M12, M14 caught (2, 3, 35). Adapter test helpers moved to `tests/anthropic_support.py` | targeted pytest 151 passed |
| 2026-12-12 | C1b review: the only runtime reader of `Usage` is `gateway.py` (charges input+output, now the total: intended). `record.py` serializes it (golden). Follow-ups out of scope: `research-use/evidence/experiments-1/lm/spend.py` prices raw `input_tokens` (with caching, over-reports; HB-b replaces it); `cli_bridge.py` reports the Claude CLI's own `input_tokens` (pre-existing, not touched) | source audit |
| 2026-12-12 | C2: `SENT_EVENT` moved to `backend/model.py`. Mutants M4 (answered path), M4b (no trace hook), M4c (no once-guard) caught | 4 new tests; 41 adapter/fallback tests pass |
| 2026-12-12 | C3 bounded deviation: D-H-8's written block predates R1; the §9 invariant "reasoning off, effort medium, prompt_cache system for every Haiku run" binds, so the `anthropic` route also writes `effort = "medium"` and `prompt_cache = "system"` | design §9 |
| 2026-12-12 | Process notes: one python heredoc (editing `providers.py`) and one shell heredoc (writing the C1 commit-message file) were used against the session rules; no further use (Write/Edit tools instead) | — |

## Exact next actions

1. Watch #829's impact-selected CI on the exact head; repair routine failures.
2. After #826, #819 and #820 merge: rebase on main, fold the ledger above into the design's §10 and tick §6 HB-a
   checkboxes, run C4 once (`source ~/.config/mineworld/secrets.env; test -n "$ANTHROPIC_API_KEY"`, then
   `MINEWORLD_CORRECTION_GATE_KIND=anthropic MINEWORLD_CORRECTION_GATE_BASE_URL=https://api.anthropic.com
   MINEWORLD_CORRECTION_GATE_MODEL=claude-haiku-5-5 MINEWORLD_CORRECTION_GATE_OUT=<evidence dir> cargo test -p
   mineworld-cli --test correction_memory -- --ignored --exact the_bounded_live_gate --nocapture` via with-slot),
   evidence to `.structured-coding/plans/mvp0/dialogue-memory-evidence/live-gate-<date>-haiku/`, ledger the calls in
   `../mvp0/spend-ledger.md` Haiku section, classify PASS/FAIL/INCONCLUSIVE (not blocking, Q4), red-team reads (b)(d)(f).
3. Then mark #829 ready.
