# Handoff: PS-1, sleep pressure, `felt`, overcome by sleep (G-26)

A continuation aid only. The authority is the PR design,
`.structured-coding/plans/research-use/pr-ps1-sleep-pressure.md` (DESIGN FROZEN r2); its live ledger is §6.

| Field | Value |
| --- | --- |
| PROJECT / PR | research-use PS-1 (step plan `person-states.md` stage PS-1) |
| PRIMARY DESIGN DOC | `.structured-coding/plans/research-use/pr-ps1-sleep-pressure.md` |
| RELATED / BINDING DOCS | `person-states.md`; `health-affect.md` §§1.3, 2.4, 3.1; `person-model.md` §§4–5; `pr-lm-daily-life.md` §11 G-26; `pr-fr-worded-facts.md` (FR-1); CLAUDE.md §4; ENGINEERING_RULES §§4, 7–9, 23; ARC-129, ARC-284, ARC-286, ARC-370, ARC-373 |
| Worktree | `/Users/yuema137/mineworld-worktrees/impl-ps1` (held by this session only) |
| Branch | `impl/ps1-sleep-pressure` |
| Implementation base | `origin/main @ d1d535bc0` (2026-12-13). FR-1 C1/C2 **not** on main: D-PS1-6 second branch (no Wordings; pending-list cross-reference) |
| Current HEAD | see `git log`; refreshed at each milestone |
| Approved scope | design §1.3; commits C1–C4 (§4) |
| Frozen invariants | I-PS1-1 … I-PS1-9 (§1.5) |
| Endpoint authority | implementation, local validation, semantic commits, own-branch push (never force, never main), PR create/update: authorized (design freeze 2026-12-13 relayed by the coordinator; CLAUDE.md §3.4 grant 2026-11-27). Merge gate (operator 2026-12-13, relayed): local relevant tests + red team + primary's mutant; GitHub CI does not gate. Merge: never this session |
| Validation budget | crate-scoped tests through `cast-slots/with-slot.sh`, split per package; no local full workspace (R-LOAD-1); $0 spend; FIPS/R installed locally as an offline oracle only (R 4.6.2 Homebrew; FIPS 0.2.1 @ 040e6f3 in `_scratch/ps1/rlib`) |
| Stop conditions | design §4: FIPS parity unmeetable in integers; a TPM parameter differs papers vs FIPS; no reschedule/park idiom; ARC-129 loader cannot serve `needs` without a fork (D-PS1-3) — **hit, C2 stopped (ledger F-PS1-5)**; bundled world behaviour changes; a contract or kernel change needed |
| Post-merge sync owner | the primary coordinator (step + overall); this session owns the PR ledger, evidence, deviations |

## Checkpoint

- [x] C1 three-process model + felt sleepiness words (`ceb2c24af`; validated alone)
- [ ] C2 `felt` list on ARC-129's route — **STOPPED** (ledger F-PS1-5), awaiting the operator's ruling on the loader
- [x] C3 overcome by sleep (`423972d4d`, test-world fix `04fc3358c`)
- [~] C4 docs: MODULE_SPEC, reference, DEP-170 done; ARC record, READMEs, health-affect amendments, goldens wait for C2
- Draft PR opened (see `gh pr list --head impl/ps1-sleep-pressure`); lifecycle stays FROZEN / not ready

Scratch (not in the repository): `/Users/yuema137/mineworld-worktrees/_scratch/ps1/` (FIPS source clone, R library,
generator copies, test logs `t-*.log`, mutant runner `scripts/mutate.py` + `mutants.json`, logs `mutant-logs/`).
`target/` kept for the primary's mutant.

## Exact next action

Wait for the operator's C2 ruling (F-PS1-5) and the F-PS1-4 note; then implement C2 (generic label pack, `felt`,
readers, `.po` need-word keys removed), finish C4 (ARC record ≥ ARC-394 after recheck, READMEs, interaction-list
prose, health-affect §3.1/§5.3 amendments), rerun T-9/T-10 and the client checks.
