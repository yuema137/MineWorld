# research-use — continuation handoff

A continuation aid only. The authority for each PR is its design document; this file never overrides it. One
section per active PR; a finished PR's section is replaced, not appended.

## HOME-b — homes in the default worlds (active)

- **PROJECT / PR:** research-use — HOME-b "homes in the default worlds" (commits b1–b2). HOME-a merged as #808
  (672c2003c); its section here is replaced.
- **PRIMARY DESIGN DOC:** `.structured-coding/plans/research-use/pr-home-pack.md` (DESIGN FROZEN r3, 2026-12-09),
  §12, §13 HOME-b, §17; evidence in §18 "HOME-b execution".
- **RELATED / BINDING DOCS:** as §17 lists (CLAUDE.md; CORE_CONCEPTS; MODULE_SPEC §4.1; ENGINEERING_RULES;
  ENGINEERING_STANDARDS; ARC-35, 49, 83, 388; scripts/ci_parity.py); red-team record
  `/Users/yuema137/mineworld-worktrees/_reviews/805-20261209.md`.
- **Branch / worktree:** `mvp1/pr-home-b-worlds`, `/Users/yuema137/mineworld-worktrees/impl-home-b`.
- **Implementation base:** origin/main 672c2003c (HOME-a merged).
- **Current HEAD / fingerprint:** see `git log -1` and `git status`; refreshed at each milestone below.
- **Approved scope:** b1 — the 32 person files (Social Café and Market Town: ten residents plus `visitor` →
  `apartments`; Lakeside: six → `cottages`, four → `boathouse`), three `world.yaml` (`home` appended; in Market
  Town after the six market packs), AC-1 `GENERIC_PACKS` + ARC-35 note, `worldpack/tests/social_cafe.rs` strip list,
  new `worldpack/tests/homes.rs`, the MCP agent audit, and tests that read these worlds' exact history;
  b2 — `scripts/baselines.txt` for social-cafe, market-town, lakeside. No edit to any pack, kernel, presence,
  cognition or client.
- **Frozen invariants:** I-H1 … I-H6; §12/Q5 exactly the listed people housed (`wanderer` and bodies-yard none);
  I-H6: after id normalization (envelope and payload) only the `housed` facts and the composition entry differ; any
  other divergence is a stop.
- **Endpoint authority:** implementation, commits, own-branch push, PR creation/update, CI repair: authorized
  (operator freeze 2026-12-09; CLAUDE.md §3.4). Merge: never by this session.
- **Implementation sequence:** b1 → b2 → push → PR → CI on exact head → red team requested.
- **Validation budget:** targeted tests through `cast-slots/with-slot.sh`; no local full-workspace suite; heavy jobs
  once each: 30-day seed-7 before/after runs of three worlds; one long `ci_parity.py` record. $0 spend.
- **Stop conditions:** §17 (frozen content change; edit needed in another pack/kernel/presence/cognition/client; a
  difference beyond I-H6 after normalization; loosening an assertion; spend; heavy job beyond budget).
- **Current checkpoint:** b1 (3caa87032) and b2 committed; I-H6 PASS in all three worlds; mutants M10, M11, M14
  caught; long record 1 649 s, `baseline check` PASS, bodies-yard unchanged. No background job running.
- **Update 2026-12-11:** PR #818 opened, red team passed, coordinator's mutant caught; merged with main 4ec7cddc5
  (ce24dc4d9), baselines re-recorded from one long record, every moved key explained (design §18 "Red team and merge
  with main").
- **Exact next action:** CI on the pushed head; report it. Keep `target/`.
- **Evidence directory:** `/Users/yuema137/mineworld-worktrees/_evidence/home-b/`.

## RI-a: ties a world starts with (active)

- **Primary design:** `pr-relationships-initial.md` (DESIGN FROZEN r3); progress and open items in its §9.1.
- **Branch:** `impl/ri-a-initial-acquaintance`.
- **Next:** review; then the small follow-up of OI-RI-2 (the biography names with whom). RI-b, the content, belongs to Step LT's generator.
