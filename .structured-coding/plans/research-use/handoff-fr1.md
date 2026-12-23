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

## Current checkpoint (2026-12-22, session 3 stopped for an operator restart; nothing pushed this session)

Red-team round 2 work on top of 34b82b9ed (all local commits, **not pushed**):
- b8eab63e3 merge origin/main bf0ec80c5 (LT-a #851); aadb1ff03 bodies `occupancy-checked` declared internal (gate
  green; bodies suite green). #859 and RP-a were NOT on main at this point.
- 4ee7d3f7c **B1(b)**: `tools/cli/tests/worded_parity.rs` (L1 fresh lockstep, P perceived, J server+joined client,
  L2 resumed lockstep; history legs equal + unworded, live = history + wording, cross-path fact and offer wordings
  equal). PASS. Mutants: **M13** (hearing.rs `record` → `FactReader::History`) RED at "L1: Alice's `shift-started`
  is worded"; **M6** (server/src/runtime/delivery.rs live learn → `FactReader::History`) RED at "J and L2 word one
  fact alike" (shift-ended). Logs `_evidence/fact-rendering/{m13,m6,parity-run1}.log`. `lockstep_run.rs`
  child-vs-export test now strips wordings (D-14); it PASSes. `a_broken_child…` (`five`) FAILs: pre-existing on
  main, fixed by #859 (stub submitted only every 200th step) — not FR-1's.
- b823d3e7f **N2**: `retrieve.LINE_BYTES` 160 → 320; s28a oracle re-captured (SOURCE.md dated entry; only section
  digests + sample texts moved); `test_fr1_bob.py::test_a_remembered_staff_notice_keeps_its_cap` (RED at 160).
  Python memory/home/scope/retention subset: 466 passed, the 4 golden fails fixed by the re-capture (44 passed on
  re-run). ruff/pyright clean. `gate/run.sh LABEL [CONFIG]`; `luna-regate.toml` (token cap 2.0M ⇒ ≤ ~US$0.70).
- eec73c528 **B4**: visitor-in-flats saves re-recorded (old ones refused: needs drift / movement v4); T-1 3D tests
  2 passed; SOURCE.md updated.

## Exact next actions

1. Legacy-refusal fixtures (stopped mid-run, no result yet):
   `cast-slots/with-slot.sh cargo test -q -p mineworld-cli --test food_energy -- a_save_written_before_fe_a` and
   `cast-slots/with-slot.sh cargo test -q -p mineworld-cli --test sleep_until` — they must still assert their own
   reasons (needs / sleep drift), not pass by another refusal.
2. Release build (stopped): `cast-slots/with-slot.sh cargo build -q --release -p mineworld-cli --bin mineworld`.
3. Re-Gate (one luna session, hard stop US$0.75, total FR-1 ≤ US$1.00; spent so far US$0.231):
   `.structured-coding/plans/research-use/evidence/fact-rendering/gate/run.sh fr1-gate-s201-n2 luna-regate.toml`,
   then `python3 -I evidence/fact-rendering/gate/checks.py <calls.jsonl>`, `mentions.sh`, spend from calls.jsonl;
   check the remembered staff notice now ends "at most $… a shift." (no `…`). Record new fingerprint unchanged
   (N2 changes memory, not wordings).
4. Python lockstep frame goldens + release-binary lockstep tests on the merged head
   (`MINEWORLD_BIN=target/release/mineworld uv run --locked pytest cognition/lm-controller/tests/test_lockstep_run.py`);
   `test_record_then_replay` stays pre-existing-red until #859 merges (re-check main first).
5. Ledger §15.11 (B1(b), M6/M13, B4, N2, re-Gate, spend), push once (never force), report head/results/mutants/spend.
## Recorded decisions so far

D-1 history reads unworded; D-2 worldpack + cli sdk dep; D-3 cross-path parity test with C4+; D-4 fingerprint = the
sorted lines (no SHA crate); D-5 unresolved refs are not decode fallbacks, `up_to` kept; D-6 A-1 order is the
section's newest-first; D-7 `late_by` in the deduction; D-8 tally in ballot-closed; D-9 org counterparts omitted; D-10 employment owns the request kinds; D-11 announce_topic parameter;
D-12 wording not in the home digest; D-13 lockstep catch-up worded.
