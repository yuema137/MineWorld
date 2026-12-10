# Handoff: CC-a, conversation closings (`systems/conversation`)

A continuation aid only. The authority is the PR design,
`.structured-coding/plans/research-use/pr-conversation-closings.md` (DESIGN FROZEN r3), §9.1 and §12.2.

| Field | Value |
| --- | --- |
| PROJECT / PR | research-use CC-a, `systems/conversation` closings (§9.1) |
| PRIMARY DESIGN DOC | `.structured-coding/plans/research-use/pr-conversation-closings.md` |
| RELATED / BINDING DOCS | §12.1 of the design: CLAUDE.md; CORE_CONCEPTS §§10, 12, 17; ENGINEERING_RULES; ENGINEERING_STANDARDS; MODULE_SPEC §4.2; ARC-67, ARC-151, ARC-281, ARC-383; action-duration overall D-AD-1; `.structured-coding/standards.md` |
| Worktree | `/Users/yuema137/mineworld-worktrees/impl-cc-a` (held by this session only) |
| Branch | `impl/cc-a-conversation-closings` |
| Implementation base | `origin/main @ f635509f8` (#811 merged, the frozen design) |
| Current HEAD | see `git log -1`; updated at each milestone below |
| Approved scope | §9.1 affected paths; commits C1–C5 |
| Frozen invariants | §12.2 (ownership; no kernel/contract/protocol/client-logic/ARC-67 change; one parted check in `talk_terms`; defaults 0/false, no reference world sets them; `closes_at` and parting gap persisted; `end-conversation` outside the section, complete, excluded by rule and motivated; reference decisions unchanged; schema 2 decodes v1 as silence; `system.rs` ≤ 650, `closing.rs` ≤ 300) |
| Endpoint authority | implementation + local validation, commits, own-branch push, PR create/update, CI repair: authorized (design §12.1: operator freeze 2026-12-09; CLAUDE.md §3.4 grant 2026-11-27; working rules §§14, 21). Merge: never this session (the primary, §3.4) |
| Validation budget | unit/integration/static unrestricted, through `cast-slots/with-slot.sh`, one heavy job at a time; one local long record for C5; S-1 Godot once locally if present, otherwise CI; no LLM call; US$0 |
| Stop conditions | a frozen invariant would change; rule or motivated decisions move; a test passes only by loosening; any spend |
| Post-merge sync owner | the primary coordinator; this session owns the PR section's evidence, deviations and merge identity |

## Checkpoint

- [ ] C1 pack + exclusions + V1–V8 + S-1
- [ ] C2 memory wording
- [ ] C3 MODULE_SPEC, README, ARC-384, reference
- [ ] C4 CLI goldens
- [ ] C5 baselines (one long record)
- [ ] Mutations M1–M6b
- [ ] PR opened, CI green on exact head

## Exact next action

Implement C1 in `systems/conversation`.
