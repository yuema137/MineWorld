# Handoff: CC-b, the LM controller's guard (`cognition/lm-controller`)

A continuation aid only. The authority is the PR design,
`.structured-coding/plans/research-use/pr-conversation-closings.md` (DESIGN FROZEN r3), §9.2, §7.1 and §12.3; its
live ledger for this PR is §14.

| Field | Value |
| --- | --- |
| PROJECT / PR | research-use CC-b, `cognition/lm-controller` guard (§9.2) |
| PRIMARY DESIGN DOC | `.structured-coding/plans/research-use/pr-conversation-closings.md` |
| RELATED / BINDING DOCS | §12.1 of the design: CLAUDE.md; CORE_CONCEPTS §§10, 12, 17; ENGINEERING_RULES; ENGINEERING_STANDARDS; MODULE_SPEC §4.2; ARC-67, ARC-151, ARC-281, ARC-383; action-duration overall D-AD-1; `.structured-coding/standards.md`; red-team reviews `_reviews/811-20261209.md`, `_reviews/815-20261209.md` |
| Worktree | `/Users/yuema137/mineworld-worktrees/impl-cc-b` (held by this session only) |
| Branch | `impl/cc-b-lm-guard` |
| Implementation base | CC-a's branch `impl/cc-a-conversation-closings @ 60542ebe5` (#815 open at start, 2026-12-11); rebased onto `origin/main` once #815 merges, before review (§12.3) |
| Current HEAD | see `git log`; this file is refreshed at each semantic milestone |
| Working-tree fingerprint | recorded at each milestone below |
| Approved scope | §9.2 affected paths; commits B1–B3 |
| Frozen invariants | §12.3: the guard changes only when a consult is spent; `SOCIAL_CHOICE_SCHEMA` byte-identical when `end-conversation` is not offered; G4 only on a talk offer refused `conversation-closed`; G5 keeps digits, window 3, K = 4, from the memory store only; `consult_minutes` ships 0, activation (§7.1 over-talk with `norm_share` ≤ 0.10) sets 11 with one re-run; suppression counted per seat by reason |
| Endpoint authority | implementation + local validation, commits, own-branch push (never force, never main), PR create/update, CI repair: authorized (design §12.1: operator freeze 2026-12-09; CLAUDE.md §3.4 grant 2026-11-27; working rules §§14, 21). Merge: never this session (the primary, §3.4) |
| Validation budget | unit/integration/static unrestricted; heavy jobs through `cast-slots/with-slot.sh`, no local full-workspace suite (R-LOAD-1); scripted cassettes re-recorded at US$0; Gate 1: one live luna check, then at most 2 sessions of §7.1, ≤ US$1.00 in total (Q-CC-9), logged in `.structured-coding/plans/mvp0/spend-ledger.md`; stop before exceeding US$1.00 |
| Stop conditions | a frozen invariant would change; any spend beyond US$1.00; Gate 1 FAIL by under-talk (to the operator); Gate 1 over-talk re-run also fails (to the operator); a test passes only by loosening |
| Post-merge sync owner | the primary coordinator; this session owns the PR section's evidence, deviations and merge identity |

## Checkpoint

- [x] B1 end act + prompt (G1, G2, G3) and B2 guard (`f26384e9b`)
- [x] B2 lockstep scripted tests, D-b7, Milestone D re-record; mutants M7–M11 all caught (`ae745db6f`)
- [x] B3 Gate 1: live check + s1 = US$0.0920. **FAIL on C-1/C-2 with norm_share 0.129** (outside the
  pre-registered activation case; the budget could not change it). Session 2 not launched. Ledger §14.6
- [x] rebased onto CC-a's branch `628762fb0` (main merged into it); stacked PR on that branch
- [ ] retarget/rebase onto main once #815 merges; CI on the exact head

## Exact next action

Gate 1 disposition recorded (§14.7: FAIL on C-1/C-2, accepted by the operator 2026-12-11). Not pushed: push together with the retarget/rebase onto main after #815 merges. Keep `target/` for the primary's mutant. Gate evidence:
`_evidence/cc-b/gate1/` (18 MB). Base worktree for the baseline was removed.
