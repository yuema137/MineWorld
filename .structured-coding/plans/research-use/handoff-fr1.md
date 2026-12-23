# Handoff — PR FR-1 "worded facts" (implementation session)

Continuation aid only; the authority is the PR design. Keep no more than one milestone stale.

- **PROJECT / PR:** research-use — PR FR-1 "worded facts: the fine path, provision text, offers (G-28)".
- **PRIMARY DESIGN DOC:** `.structured-coding/plans/research-use/pr-fr-worded-facts.md` (DESIGN FROZEN r2, #839).
- **RELATED / BINDING DOCS:** `CLAUDE.md`; `docs/CORE_CONCEPTS.md` §§11, 12.1, 15; `docs/ENGINEERING_RULES.md` §23;
  `docs/ENGINEERING_STANDARDS.md`; `docs/decisions/ARC-129.md`, `ARC-380.md`, `ARC-115.md`; `pr-gov-a-provisions.md`;
  `pr-lm-daily-life.md`; `mt-conversation.md` §7 (MC-3, queued after FR-1: keep the prompt seam clean, do not
  implement); red-team review `_reviews/839-20261213.md`.
- **Implementation branch:** `impl/fr1-worded-facts`; worktree `/Users/yuema137/mineworld-worktrees/impl-fr1`.
  The coordinator's kickoff (2026-12-13) named this branch, this worktree and this handoff file; it replaces the
  contract's `impl/fr-1-worded-facts`, `impl-fr-1` and `handoff-fr-1.md` (naming only, no scope change).
- **Implementation base:** `origin/main` `f68fe44c6` (LDL r5, #850, merged — Q-FR-9 precondition met).
- **Current HEAD / working-tree fingerprint:** see `git log -1` / `git status`; updated at each milestone below.
- **Approved scope / frozen invariants / sequence:** design §14 (C1 → C6 → Gate 1); I-FR-1 … I-FR-9 (§5).
- **Endpoint authority:** implementation + local validation, semantic commits, branch push, PR create/update:
  authorized (operator freeze 2026-12-13; grant 2026-11-27). Merge: never without explicit operator authorization.
  **Merge gate (operator, 2026-12-13, relayed in the kickoff):** GitHub CI does not gate; a PR merges on local
  relevant tests, red team and the primary's mutant. Local tests run through
  `/Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh`, one package per command.
- **Validation budget:** crate-scoped tests unrestricted, no local full-workspace suite (R-LOAD-1). Luna Gate:
  one 1-day session, hard stop US$0.90, total ≤ US$1.00, logged in the ledger; key via
  `~/.config/mineworld/secrets.env`, checked only with `test -n`, never printed.
- **Coordination:** PS-1 (#848; D-PS1-6 decides who words `needs`/`sleep`), MC-0 (#855; lockstep `done` frame),
  CC-d (in progress). Never write in their worktrees; report shared-file conflicts to the coordinator.
- **ARC number:** ARC-396 (391 RP-a, 393 CC-d, 394 LT-a, 395 PS-1 are taken on open branches).

## Current checkpoint (2026-12-22, session 4: round 2 complete, pushed)

Ledger §15.11 is the authority. B1(b), B2, B4, N2 and the re-Gate are done on `origin/main` @ `cc136fb04`; FR-1 has spent
US$0.4706 of US$1.00 and no further model run is authorized.

## Exact next actions

1. When the coordinator says #859 and #845 are on main: merge `origin/main`, re-run the suites (§15.11 lists them;
   `worded_parity` and `lockstep_run` need `-- --ignored`; for cognition use
   `-m "not live_model and not slow and not scale and not scale_probe and not real_binary"`, because `-m` replaces the
   project's own expression).
2. Re-record once, with a dated reason, only what that merge moves: the `visitor-in-flats` saves (steps in their
   SOURCE.md) and any golden. Re-check the two legacy-refusal tests; both must still name their own system.
3. `test_lockstep_daily_life` stays red until `daylife.py`'s pin is settled on main (#855); not FR-1's to change.

## Recorded decisions so far

D-1 history reads unworded; D-2 worldpack + cli sdk dep; D-3 cross-path parity test with C4+; D-4 fingerprint = the
sorted lines (no SHA crate); D-5 unresolved refs are not decode fallbacks, `up_to` kept; D-6 A-1 order is the
section's newest-first; D-7 `late_by` in the deduction; D-8 tally in ballot-closed; D-9 org counterparts omitted; D-10 employment owns the request kinds; D-11 announce_topic parameter;
D-12 wording not in the home digest; D-13 lockstep catch-up worded.
