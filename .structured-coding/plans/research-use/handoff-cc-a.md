# Handoff: CC-a, conversation closings (`systems/conversation`)

A continuation aid only. The authority is the PR design,
`.structured-coding/plans/research-use/pr-conversation-closings.md` (DESIGN FROZEN r3), §9.1 and §12.2; its live
ledger is §13.

| Field | Value |
| --- | --- |
| PROJECT / PR | research-use CC-a, `systems/conversation` closings (§9.1) |
| PRIMARY DESIGN DOC | `.structured-coding/plans/research-use/pr-conversation-closings.md` |
| RELATED / BINDING DOCS | §12.1 of the design: CLAUDE.md; CORE_CONCEPTS §§10, 12, 17; ENGINEERING_RULES; ENGINEERING_STANDARDS; MODULE_SPEC §4.2; ARC-67, ARC-151, ARC-281, ARC-383; action-duration overall D-AD-1; `.structured-coding/standards.md` |
| Worktree | `/Users/yuema137/mineworld-worktrees/impl-cc-a` (held by this session only) |
| Branch | `impl/cc-a-conversation-closings` |
| Implementation base | `origin/main @ f635509f8` (#811 merged, the frozen design) |
| Current HEAD | see the PR head (#815); C1–C5 committed, rebased on main `672c2003c` (HOME-a) |
| Working-tree fingerprint | clean at the PR head |
| Approved scope | §9.1 affected paths; commits C1–C5 |
| Frozen invariants | §12.2 (ownership; no kernel/contract/protocol/client-logic/ARC-67 change; one parted check in `talk_terms`; defaults 0/false, no reference world sets them; `closes_at` and parting gap persisted; `end-conversation` outside the section, complete, excluded by rule and motivated; reference decisions unchanged; schema 2 decodes v1 as silence; `system.rs` ≤ 650, `closing.rs` ≤ 300) |
| Endpoint authority | implementation + local validation, commits, own-branch push, PR create/update, CI repair: authorized (design §12.1: operator freeze 2026-12-09; CLAUDE.md §3.4 grant 2026-11-27; working rules §§14, 21). Merge: never this session (the primary, §3.4) |
| Validation budget | unit/integration/static unrestricted, through `cast-slots/with-slot.sh`, one heavy job at a time; one local long record for C5; S-1 Godot once locally (done, PASS); no LLM call; US$0 |
| Stop conditions | a frozen invariant would change; rule or motivated decisions move; a test passes only by loosening; any spend |
| Post-merge sync owner | the primary coordinator; this session owns the PR section's evidence, deviations and merge identity |

## Checkpoint

- [x] C1 pack + exclusions + V1–V3, V5–V8 + S-1 (`2746e2e82`); C1b motivated M6 test (`390b93230`)
- [x] C2 memory wording (`f3adea9e8`)
- [x] C3 MODULE_SPEC, README, ARC-384, reference (`71df074e6`)
- [x] C4 CLI goldens (`63e1f2618`): only history fingerprints moved
- [x] C5 baselines (long record of `390b9323`, baseline check PASS), output
  `/Users/yuema137/mineworld-worktrees/_evidence/cc-a/long-390b9323.txt`, log `…/long-390b9323.log`
- [x] Mutations M1–M6b: all caught (ledger §13.4)
- [x] V4 300-day half: only history fingerprints differ from a base `f635509f` record (ledger §13.5)
- [x] PR #815 opened; CI on the exact head: see the PR

## Exact next action

Watch CI on #815; repair routine failures (D-7: LM prompt fixtures may move). Keep `target/` until the primary has
planted their mutant. Merge is the primary's.
