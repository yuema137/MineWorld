# Coordinator handoff — MVP-0

Updated: 2026-11-29 20:40 (America/Los_Angeles). Continuation aid only. The overall,
step and frozen PR designs remain the authorities; this file never overrides them.
The previous, 840-line version (dated 2026-11-22, Codex coordinator, `/tmp` worktrees)
is obsolete and is kept only in Git history.

## Who coordinates

- **Primary coordinator:** the Claude Code primary session in `/Users/yuema137/MineWorld`.
  It took over on 2026-11-29 evening. It owns dispatch, integration, shared planning
  documents (this file, `pending-decisions.md`), operator decisions and the progress page.
- **Previous coordinator:** Paseo session `b5dce0f`, archived 2026-11-29 20:22 PT after a
  usage limit. All of its sub-agents are gone. Their worktrees may hold uncommitted work:
  recover and preserve it before continuing (commit WIP on the branch, never discard).
- **Lane agents:** Claude subagents, preferring Claude Opus 5.5 (operator ruling
  2026-11-27, CLAUDE.md §3.4). Capacity ceiling: ten concurrent subagents.
- **Red-team lead:** one independent reviewer of plans and completed work. Review records
  live in `/Users/yuema137/mineworld-worktrees/_reviews/`.

## Active lanes (2026-11-29 evening)

All worktrees are under `/Users/yuema137/mineworld-worktrees/`.

| Lane | PR / issue | Worktree | Notes |
| --- | --- | --- | --- |
| Dialogue + memory PR-B | #565 | `impl-dialogue-b` | Formal gate rerun on local Ollama `qwen3.5:4b` (ruling 6A; Q-DM-G4 = A). Tonight's trial runs from `trial-luna` on this branch. |
| Baseline rerecord, S34-d1 | #551 | `impl-s34d1` | Red-team CHANGES being fixed; then rerecord baselines and recheck the 300-day save (96 MiB cap). |
| Baseline rerecord, Nightlife N2 | #582 | `impl-nightlife-n2` | Rerecords after #551. |
| Food: shove landing fix | #605 | `fix-shove-starts` | In red-team review. |
| Food: FE-d eat by portion | design #606 merged | `impl-fe-d` | Design frozen 2026-11-29; implementation PR not yet opened. |
| Food: FE-b dated prices | #597 (draft) | `impl-fe-b` | Waits for #605 and FE-d. |
| CI | #613, #571, #540; issues #609, #610, #611 | `fix-bodies-v9`, `fix-guide-home`, `ci-econ-impact-select`, `farfield-landmark` | #613 bodies v9 expectations; #571 Windows removal; #540 impact-selected CI; #609 farfield hang; #610/#611 75-minute capacity. |
| Red-team lead | — | `_reviews/` (records only) | Independent review of every PR before merge. |
| Seats | #594, #603 (draft) | `impl-s34d2`, `impl-s34c3` | S34-d2 agents see seats; S34-c3 sit points. |
| Lakeside | #601 (draft), #596, #612 (draft) | `impl-s33h`, `design-s33h-amend`, `impl-s33j` | S33-h now also carries Lakeside's Chinese place names (ruling 2026-11-29). |
| Design: LM social overlay | — (not yet opened) | to be assigned | LM decides only social behaviour; movement and routines stay on a rule layer. Found in tonight's trial (all-LM residents froze the town). |
| Design: launcher online backends | — (not yet opened) | to be assigned | Option A approved 2026-11-29: local key, spend cap, rule fallback. Design change to the frozen launcher hosting rule (R1 / ARC-372). |
| S30-h1, all-motivated not eating, S34-f | #583 (draft), issue #600, #608 (draft) | `impl-s30h1-2`, `diag-600`, `impl-s34f` | |

Other open PRs with no active owner tonight: #592 milestone handoff draft
(`milestone-handoff`), #598 relayout tool (`relayout-tool`).

## Queue order (MVP critical path)

1. #565 formal dialogue gate.
2. Baseline rerecords, one at a time: #551 → #582 → FE-b.
3. Food: #605 → FE-d → #597.
4. When all four MVP items are merged: rehearsal run, #579 trial bundle, full CI matrix
   and the real 3D run, then the #572 checklist to the operator with #592 as handoff
   material.

Estimate (unchanged 2026-11-29): first playable 2026-11-30 to 12-01; MVP acceptance
2026-12-03 to 12-04. Risks: build-slot queueing, serial baseline rerecords, the
dialogue rerun result, FE-b data.

## Rules

- CLAUDE.md §3 and §3.4 are binding. One worktree per branch, one session per worktree.
- Lane brief for every agent:
  `/Users/yuema137/mineworld-worktrees/_planning/LANE_BRIEF_20261129.md`.
- Heavy jobs only through `/Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh`
  (2 general slots; `CAST_PRIORITY=1` for the MVP critical path only when told). Delete
  `target/` when done; keep more than 50 GB free.
- CI runs only relevant tests per PR; the full matrix and a real play test only at big
  milestones. Record local and remote results separately; a test not run is not a pass.
- Standing merge authority (operator, 2026-11-27): the coordinator may merge when CI is
  green on the exact head, red team and coordinator both reviewed, a coordinator-planted
  mutation was caught, and nothing exceeds frozen scope, spends money, publishes or tags.
  Operator-ruled docs-only design PRs merge after review. Log every merge in
  `pending-decisions.md`.
- Lane agents may push feature branches and open PRs; never push main, force-push, merge,
  tag or publish.
- Spending: paid generation and API use share the operator's US$100 total budget, logged
  per call; stop and ask before crossing it. Never read or print keys.
- Batch operator questions for the next big milestone; ask separately only for spending,
  safety, irreversible actions or a blocked critical path.

## Pointers

- Previous-session summary:
  `/Users/yuema137/mineworld-worktrees/_planning/paseo-session-summary-20261129.md`.
- Previous-session full log (grep for a PR number):
  `/Users/yuema137/mineworld-worktrees/_planning/paseo-session-log-20261129.txt`.
- Decisions log: [`pending-decisions.md`](pending-decisions.md). Entries before
  2026-11-29 evening are in the operator-side log
  `~/mineworld-demos/progress/pending-decisions.md`.
- Progress page: `~/mineworld-demos/progress/index.html`, served at
  `http://127.0.0.1:8790/index.html`; data in `console-data.js`.
- Tonight's trial: `/Users/yuema137/mineworld-worktrees/trial-luna/trial/play.sh`;
  notes in `~/mineworld-demos/progress/trial-tonight.md`.
