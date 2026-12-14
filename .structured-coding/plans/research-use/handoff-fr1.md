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

## Current checkpoint

C1–C4 committed (fd143ab12, 55ea1a7ce, 3883da71e, 001add723) and pushed. Mutants M1, M2 recorded red (C2).
Next: C5 (notices request path, standing notices, employment posting terms, `announce_topic` parameter, the static
provision label removed, world data), then C6 (offers), then build the cli (debug for the real-binary Python tests,
release for the Gate), mutants M3–M17, Gate 1, PR.

## Exact next actions

1. C5 notices: `Publisher` (person | organization, untagged), standing notices keyed (topic, publisher, key) with an
   audience, `notice-requested` / `notice-withdrawal-requested` (owned by notices, emitted internal by employment),
   `notice-withdrawn`; notices words `notice-published` / `notice-withdrawn`; delete `memory/render/notices.py`.
2. C5 employment: `announce_topic` (named-choice parameter, default off) + `announce_at_workplace`; on
   provision-applied group bound employees by resolved terms, one standing notice per set; on lifted withdraw + post
   a lifted notice (valid one day); `terms-posted` fallback at the workplace.
3. C5 cognition: drop the provision lines of `_governance`; world data (`mt-jobs-resp`, `market-town`).

## Recorded decisions so far

D-1 history reads unworded; D-2 worldpack + cli sdk dep; D-3 cross-path parity test with C4+; D-4 fingerprint = the
sorted lines (no SHA crate); D-5 unresolved refs are not decode fallbacks, `up_to` kept; D-6 A-1 order is the
section's newest-first; D-7 `late_by` in the deduction; D-8 tally in ballot-closed; D-9 org counterparts omitted.
