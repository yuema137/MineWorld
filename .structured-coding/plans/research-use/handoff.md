# research-use — continuation handoff

A continuation aid only. The authority for each PR is its design document; this file never overrides it. One
section per active PR; a finished PR's section is replaced, not appended.

## HOME-a — the `home` System Pack (active)

- **PROJECT / PR:** research-use — HOME-a "the home System Pack" (commits a1–a3).
- **PRIMARY DESIGN DOC:** `.structured-coding/plans/research-use/pr-home-pack.md` (DESIGN FROZEN r3, 2026-12-09).
- **RELATED / BINDING DOCS:** as §17 of the design lists (CLAUDE.md; CORE_CONCEPTS §6.2, §8, §9, §11; MODULE_SPEC
  §4.1; ENGINEERING_RULES; ENGINEERING_STANDARDS; ARC-26, 28, 31, 35, 43, 49, 83, 90, 121, 363; pr-messages-pack.md
  §7, §16; systems/naming, systems/employment; tools/cli/tests/notices.rs; scripts/ci_parity.py).
- **Branch / worktree:** `mvp1/pr-home-a-pack`, `/Users/yuema137/mineworld-worktrees/impl-home-a`.
- **Implementation base:** origin/main e40c664a1, fast-forwarded to #805's design head 7bb9e72fd (doc only).
- **Current HEAD / fingerprint:** see `git log -1` and `git status`; refreshed at each milestone below.
- **Approved scope:** §13 a1 (pack + registration), a2 (real-binary tests + base-build parity with M12), a3 (docs,
  ARC record, regenerated reference). No edit to any other pack, the kernel, presence, cognition or a client.
- **Frozen invariants:** I-H1 … I-H6; §4 section form and refusals; §5 fact, visibility, causation, refusal codes;
  §7 self-only disclosure; §8 API; no system dependency, relation, Python API, runtime change, `residential` rule.
- **Endpoint authority:** implementation, commits, own-branch push, PR creation/update, CI repair: authorized
  (operator freeze 2026-12-09; CLAUDE.md §3.4). Merge: never by this session.
- **Implementation sequence:** a1 → a2 → a3 → push → PR → CI on exact head → red team requested.
- **Validation budget:** targeted tests through `cast-slots/with-slot.sh`; no local full-workspace suite; heavy jobs
  once each: base and head release `ci_parity.py record` (four worlds) and the M12 counter-run. $0 spend.
- **Stop conditions:** §17 (frozen content change; edit needed in another pack; a world without `home` moves;
  loosening an assertion; spend).
- **Current checkpoint:** a1 (08fb87337), a2 (9241f4b20) and a3 committed; base-build parity PASS and M12 caught
  (evidence in the design §18 and `_evidence/home-a/`). No background job running.
- **Exact next action:** push `mvp1/pr-home-a-pack`, open the PR, watch CI on the exact head, request the red
  team; keep `target/` for the coordinator's planted mutant.
