# PR MC-0: fallback tagging — the host journals every fallback act on an LM seat; the analysis gains a `controller` column

**Lifecycle:** `DESIGN FROZEN` (scope approved by the operator's Q-MC-9 ruling, "start MC-0 now", as recommended,
relayed by the coordinator 2026-12-13; the coordinator's dispatch states that this short design counts as approved
within that scope unless a contract change is found. None is: §6 records why the lockstep `done` frame change is
inside the scope §8.2 prescribes).
**Parent:** [`mt-conversation.md`](mt-conversation.md) §8.2 (R-C8), §9 (MC-0), §10 (T-C7), AGREED DIRECTION r2 (#853).
**Evidence:** `/Users/yuema137/mineworld-worktrees/_evidence/exp-today/diagnosis-mixed-loops.md` §4 (the three
LM-seat votes: 1 content, 2 budget), §5.1 (rotated decision logs missed: budget refusals 25.9 % / 24.8 %, not 19 %).
**Binding:** `ENGINEERING_RULES.md` §23.2 (d) (cost control: every trigger recorded per seat and world day, reported
beside findings) and E-6 (`rule` acts on an LM seat after a handback are inputs of the LM arm, reported as such),
E-8 (the server does not know who drives a Person: facts unchanged); `ARC-383` (lockstep frames, run owns time);
`pr-ma-3-world-day-budgets.md` §4.2 (frames), §4.3 (handback runs the fallback at the same instant).
**Base:** `origin/main @ 4496950d7`. Worktree `/Users/yuema137/mineworld-worktrees/impl-mc0`, branch
`impl/mc0-fallback-tagging`.

## 1. Audit (2026-12-13)

| Where | What it does today | Gap |
| --- | --- | --- |
| `cognition/lm-controller/.../controller/lockstep.py` `LockstepSeat.step` (l. 288–295) | returns `bool`: the consult's outcome is in `HANDBACK_OUTCOMES` (`fell_back`, `budget`, `disconnected`) | the cause and the consult number stay in the decision log; the run is told only "hand back" |
| `.../controller/lockstep_host.py` l. 139–140 | sends `done {seat, handback: bool}` | — |
| `sdk/python/.../wire/lockstep.py` `Done`; `tools/cli/src/lockstep/frames.rs` `ChildFrame::Done`; golden `tools/cli/tests/lockstep_frames/done.json` | `handback: bool`, `LOCKSTEP_VERSION = 1` | no cause, no handback id |
| `tools/cli/src/lockstep/mod.rs` `step`, `Stepped::HandBack`, `Hosting::step` | returns whether the seat was handed back | — |
| `tools/cli/src/run.rs` main loop l. 275–297, `Consult::run` l. 344–390 | after a handback, runs the seat's fallback model (`rule`) at the same instant; allocates `ActionId` from `begun.next_action`, dispatches (journaled in the save) | **nothing records that the act was the fallback's, or why**. Facts carry `caused_by.action` and `provenance.controller_decision` (the action id), so an exact join by request id is possible once the host writes it down |
| `controller/log.py` `JsonlLog` l. 265–295 | rotates `<seat>.decisions.jsonl` to `.1` at 8 MiB, **overwriting an older `.1`** | decision logs are bounded (16 MiB per seat): they cannot be the durable record of handbacks over a long run |
| Analysis scripts | on `main`: none (only `evidence/experiments-1/scripts/extract.py`). On PR #770's branch `research/experiments-2 @ beea4ccbd`: `.structured-coding/plans/research-use/evidence/experiments-2/scripts/` holds `loop_share.py`, `voting.py`, `daylife.py`, `facts_lib.py` (byte-identical to the copies in `_evidence/exp-today/scripts/`). `model_lines.py` exists only, untracked, in `_evidence/exp-today/scripts/` | no `controller` column anywhere; `model_lines.py` matches `say` words against the cassette (misses `end`-act farewells, diagnosis §5.2); the report's decision-log counts globbed `*.decisions.jsonl` and missed `.1` |

Decision log records carry `seat`, `consult`, `record.outcome`, `record.cause` and `input.situation.at` (the consult's
world second; budget records too), but no action id.

## 2. Scope

**In.**
1. **The handback says why.** `done.handback` becomes `null` or `{cause, consult}`; `LOCKSTEP_VERSION` 1 → 2 on both
   sides. `cause` is the fallback class of §8.2: `budget | content | disconnected | stale`; `consult` is the decision
   record's `consult` number of that seat (the handback id), which joins to the decision log for the precise cause.
   Mapping from the consult's `Cause` (`consult.py` l. 78–88): `budget` → `budget`; `content`, `semantic`, `cap` →
   `content` (the model was asked and no usable act came of it); `disconnected`, `transport`, `frame` →
   `disconnected` (a link failed); `deadline`, `stale-streak` → `stale`. A record with no cause takes its outcome's
   class (`budget`, `disconnected`); any other is a defect and stops the child (`fatal`), never a guess.
2. **The host journal.** With `--cognition` (which already requires `--save`), `run` keeps
   `<save>/drivers.jsonl`, JSON Lines, owned by the CLI lockstep host (`tools/cli/src/lockstep/journal.rs`):
   - one `opened` row per invocation: `{"kind":"opened","next_action":N,"seats":[{"seat","entity","fallback"}…]}`
     for the hosted seats (`fallback` = the id of the model `run` drives the seat with after a handback);
   - one `fallback` row per request the fallback submits for a hosted seat's Person:
     `{"kind":"fallback","action":"<ActionId>","seat","entity","at","driver":"fallback","model":"rule",
     "cause":"budget","consult":165}`, written and flushed **before** the dispatch;
   - on open, rows whose `action` ≥ the save's `next_action` are dropped (a request journaled here but never
     reached the save, after a kill), so the file and the save agree after any resume.
   Facts, the save, the world journal, observations and every System are unchanged (E-8).
3. **Analysis.** A shared `drivers.py` beside the evidence scripts answers, for a session directory, the
   `controller` of an act: the seat's model id for a seat not hosted (`rule`, `drive`, `legacy`, … from
   `seats.json`); for a hosted (LM) seat `fallback:<cause>` or `lm`. Source order: the host journal, exact by
   request id (`caused_by.action` from `all.jsonl[.gz]`); without a journal (evidence before MC-0), **inferred**
   from the decision logs, globbing `*.decisions.jsonl*` (rotated files included): the seat's record whose
   `input.situation.at` equals the act's second and whose outcome hands back → `fallback:<class>`, else `lm`. Every
   output names its source (`journal` / `inferred`).
   - `voting.py` (`--session DIR`): the `vote` rows gain `controller`; a `controllers` section counts votes per
     controller; the open-ballot row counts `yes`/`no` from the `vote` rows (diagnosis §4: the `ballot` row printed
     0/0 for an open ballot).
   - `loop_share.py` (`--session DIR` with `--lm-speakers`): a `model` row (only `lm`-controller lines) is printed
     beside every gate row (diagnosis §5.3), with the label suffix `:model`.
   - `model_lines.py`: keeps units whose fact is `lm`-controlled per `drivers.py` (exact, `end`-act farewells
     included), replacing the cassette text match; the old match stays as `--cassette` for comparison.
   - `daylife.py` (`--session DIR`; since 2026-12-22 the separate `daylife_controllers.py`, see the bounded correction
     in §9): rows gain `controller`, the person-day's consults by controller
     (`lm=N;fallback:budget=M…`), so a person-day driven by the fallback is visible beside its flags.
   - `decisions.py` (new, small): per seat and world day, consults, budget refusals and handbacks by class, from
     `*.decisions.jsonl*` — the §23.2 (d) cost-control table, and the corrected 164/634 and 162/653.

**Out.** The hosted (server) `SeatRunner` handback path (`seat.py`): research runs are lockstep; the hosted path
has its own handback period and is tagged by its decision log; a later PR if a hosted study needs it. The
`drive` fallback (MC-2, Q-MC-4). The cost-control table in run reports beyond the script (Q-EM-11's own PR).
Walk strides the cognition child takes after a fallback `go` stay `lm`-submitted (the child submits them; recorded
as a limit).

## 3. Invariants

- **I-MC0-1** Facts, the save and every observation are byte-identical with and without the journal: the
  existing lockstep determinism tests (two runs, identical history) pass unchanged.
- **I-MC0-2** Every request the fallback dispatches for a hosted seat has exactly one `fallback` row with that
  `action`; no row names an action that is not in the save; no row exists for a request the child submitted.
- **I-MC0-3** A handback always carries a cause in the four classes and the consult number of a logged decision
  record of that seat; a `done` without a handback carries `null`.
- **I-MC0-4** The analysis never labels a hosted seat's act `lm` when the journal or the decision log says it was
  the fallback's; inferred labels are marked as such.

## 4. Commits

### C1 — design (this file)
- [x] Implementation: this document. Validation: N/A (documentation). Review: scope against §8.2 and T-C7 [x].

### C2 — the handback carries its cause and consult (frames v2, both sides)
- **Scope:** `tools/cli/src/lockstep/{frames.rs,mod.rs}`, `tools/cli/tests/lockstep_frames/{done.json,
  done-handback.json}`, `tools/cli/tests/lockstep/stub_child.py`, `sdk/python/src/mineworld_sdk/wire/lockstep.py`,
  `sdk/python/tests/test_lockstep_frames.py`, `cognition/lm-controller/.../controller/{lockstep.py,
  lockstep_host.py}`, `cognition/lm-controller/tests/test_lockstep_seat.py`.
- [x] Implementation: `Handback {cause: FallbackCause, consult: u64}` (Rust, closed enum) / `Handback` model (Python);
  `Done.handback: Option<Handback>`; `Stepped::HandBack { submits, handback }`; `LockstepSeat.step` returns
  `Handback | None` via `fallback_class(record)`.
- [x] Validation: golden frames round-trip on both sides (new `done-handback.json`); the seat tests assert
  `{"cause":"budget","consult":2}` for the world-day refusal and `{"cause":"content",…}` for the invalid answer;
  a version-1 `ready` is refused; an unknown cause is refused by name.
- [x] Review: every reader of `handback` (Rust, Python, stub) updated; no `bool` left.

### C3 — the host journal `drivers.jsonl`
- **Scope:** new `tools/cli/src/lockstep/journal.rs`; `tools/cli/src/run.rs` (open after `begun`, pass the row to
  `Consult::run`, written before `begun.dispatch`); `tools/cli/tests/lockstep_run.rs`.
- [x] Implementation as §2 item 2.
- [x] Validation: `a_handback_runs_the_fallback_at_the_same_instant` extended: the set of Alice's journaled
  request ids in the save equals the set of `fallback` rows' `action`s, each with the stub's cause and consult and
  the same `at`; a resumed run (stop after day 1, run to day 2) leaves no duplicate and no orphan row; the
  determinism tests unchanged (I-MC0-1). Unit: open drops rows at or past `next_action`.
- [x] Review: write-before-dispatch ordering; resume; a run without `--cognition` writes no file.

### C4 — analysis: `drivers.py`, the `controller` column, rotated logs
- **Scope:** `.structured-coding/plans/research-use/evidence/experiments-2/scripts/`: new `drivers.py`,
  `decisions.py`, `test_drivers.py`; `voting.py`, `loop_share.py`, `daylife.py`, `facts_lib.py` (from #770 at
  `beea4ccbd`, see §5), `model_lines.py` (from `_evidence/exp-today/scripts/`).
- [x] Implementation as §2 item 3.
- [x] Validation: `test_drivers.py` (synthetic session: journal path exact; inferred path; rotated `.1` read;
  a journal row overrides an `lm` inference); the re-analysis of `_evidence/exp-today/sessions/mix-adv-s10{1,3}`
  (§7).
- [x] Review: every script's default output unchanged without `--session` (old invocations keep working).

## 5. Where the scripts live, and the reconciliation with PR #770

The tracked home of the research evidence scripts is #770's
`.structured-coding/plans/research-use/evidence/experiments-2/scripts/`, not yet on `main`. MC-0 adds, at that same
path on `main`, the four #770 files it needs (`facts_lib.py` unchanged; `voting.py`, `loop_share.py`, `daylife.py`
as #770 @ `beea4ccbd` plus MC-0's hunks) and the new files. Whichever PR merges second resolves an add/add conflict
on those files by taking MC-0's version (a strict superset of #770's at `beea4ccbd`); if #770 has changed one of
them since, the MC-0 hunks are re-applied to #770's newer text. The untracked copies in `_evidence/exp-today/scripts/`
are not edited: they are the record of what produced the 2026-12-13 report.

## 6. Contract check

The lockstep frames are a host-to-controller transport in the composition root, "not world vocabulary"
(`frames.rs` header); both ends ship together and `hello`/`ready` already refuse a version mismatch by name.
§8.2 prescribes that the host journal the cause and the handback id, which only the child knows, so a field on
`done` is the plan's own requirement, not a new contract. No world contract, fact, System or save format changes.
Bumping the version (no compatibility shim) follows ENGINEERING_STANDARDS rule 12.

## 7. Acceptance (T-C7)

1. Integration (stub child, real `run`): every fallback request on Alice's LM seat carries `driver: fallback` and
   a cause; I-MC0-2 holds across a resume.
2. Real cognition process (`test_lockstep_seat.py`): budget → `budget`, invalid answers → `content`, with the
   logged consult number.
3. Re-analysis on today's evidence (inferred source): `voting.py` splits the LM-seat votes as diagnosis §4:
   felix `fallback:content`, alice `fallback:budget` (s101), carol `fallback:budget` (s103); `decisions.py` gives
   budget refusals 164/634 = 0.259 and 162/653 = 0.248.

**Mutants** (each must turn a named test red): M1 the host writes no row for a fallback act (C3 test); M2 the
row's cause hard-coded `content` (C3 test, stub sends `budget`); M3 `fallback_class` maps `budget` to `content`
(C2 seat test); M4 the journal is not truncated on resume (C3 resume test); M5 `drivers.py` globs only
`*.decisions.jsonl` (rotated test, and §7.3 gives 0.19); M6 the journal lookup ignored, inference only
(test_drivers journal-overrides test).

## 8. Execution contract

Local validation only for touched packages, through `/Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh`;
CI relevant-tests on the PR. Spend US$0 (no model call). The session may commit, push its branch and open the PR;
never force-push, never merge. Stop and report on any contract change beyond §6.

## 9. Progress and evidence

Base `origin/main @ 4496950d7`; all runs on the working tree of this branch, macOS (darwin 25.2), heavy jobs under
`cast-slots/with-slot.sh`, `CARGO_TARGET_DIR=/Users/yuema137/mineworld-worktrees/_targets/impl-mc0`. US$0 spent.

**Commit mapping (bounded deviation).** C2 and C3 landed as one commit: `lockstep/mod.rs` carries both the `Stepped`
change (C2) and the journal in `Hosting` (C3) in interleaved hunks, and C3's integration test is the only end-to-end
check of C2's Rust side. The design's checklists are kept per concern below.

**Bounded discoveries.**
- D1: a hosted seat with scheduled acts runs its band inside the fallback consult (`Consult::run`); a request the
  band makes is journaled with `model: "scheduled"` (still `driver: fallback`), so it is never attributed to `rule`.
- D2: `fallback_class` raises `ValueError` for a handed-back record with no cause and an outcome other than
  `budget`/`disconnected` (unreachable by `consult.py`'s `_end`); the child then dies and the run stops naming it,
  rather than §2's "`fatal`". Same effect (the run stops by name), no new error type.
- D3: `FallbackCause::as_str` was dropped (dead code under clippy `-D warnings`); serde names the variants.
- D4: `daylife.py --controllers` counts consults by controller per person-day from the decision logs (the
  §23.2 (d) per seat-day record), not acts: a handback whose fallback decided nothing has no journal row.

### C2 + C3 — frames v2 and the host journal
- [x] Implementation: `frames.rs` `FallbackCause`, `Handback`, `Done.handback: Option<Handback>`,
  `LOCKSTEP_VERSION = 2`; `mod.rs` `Stepped::HandBack { handback }`, `Hosting::{step → Option<Handback>,
  journal_fallback}`, `open(hosted, next_action)`; new `journal.rs` (`DriverJournal`, `HostedSeat`); `run.rs`
  `Consult.fallback`, row written before `begun.dispatch`; SDK mirror `Handback`/`FallbackCause`;
  `lockstep.py` `FALLBACK_CLASS`, `fallback_class`, `step → Handback | None`; stub cycles the four causes.
- [x] Validation:
  - `cargo clippy -p mineworld-cli --all-targets -D warnings`: clean.
  - `cargo test -p mineworld-cli --bin mineworld lockstep`: 7 passed (frames round-trip incl. `done-handback.json`,
    unknown cause and bare `true` refused, journal rows and reopen truncation, bad line refused by name).
  - `cargo test -p mineworld-cli --test lockstep_run -- --include-ignored`: 12 passed, 21.9 s; the extended
    `a_handback_runs_the_fallback_at_the_same_instant` checks every Alice request in the save against
    `drivers.jsonl` (same id and instant, one row each, cause and consult as the stub sent) after day 1 and again
    after a resumed run to day 2; the two determinism tests pass unchanged (I-MC0-1).
  - `pytest sdk/python/tests/test_lockstep_frames.py cognition/lm-controller/tests/test_lockstep_seat.py`:
    33 passed (budget refusal → `{"cause":"budget","consult":2}`; invalid answers → `{"cause":"content",
    "consult":1}`; a version-1 `hello` is refused). With the real binary (`MINEWORLD_BIN`, debug build of this tree):
    `test_lockstep_run.py` + `test_lockstep_seat.py` + `test_lockstep_frames.py`: 39 passed, 269 s. `ruff check`/`format`, `pyright` on the touched files: clean.
- [x] Review: every reader of `handback` updated (Rust `step`, `Hosting`, `run.rs`, Python `Done`, `lockstep_host`,
  stub, tests); no `bool` left. The row is written before the dispatch and the reopen drops rows at or past the
  save's `next_action`; a run without `--cognition` opens no journal (`hosting` is `None`). `run.rs` grows by 48
  lines (already past 800: existing debt, not split here; the journal itself lives in `lockstep/journal.rs`).

### C4 — analysis scripts
- [x] Implementation: `drivers.py`, `decisions.py`, `test_drivers.py` (new); `voting.py`, `loop_share.py`,
  `daylife.py` gain `--controllers`; `model_lines.py` rewritten on `drivers.py` (old rule kept as `--cassette`);
  `facts_lib.py` copied unchanged from #770 (`voting.py` imports it).
- [x] Validation: `python3.12 -I test_drivers.py`: 11 checks passed. Re-analysis of today's evidence (inferred
  source; no journal existed then), `_evidence/exp-today/sessions`:

  | Check | mix-adv-s101 | mix-adv-s103 | Diagnosis |
  | --- | --- | --- | --- |
  | `decisions.py` consults / budget / share | 634 / 164 / **0.259** | 653 / 162 / **0.248** | §3.1, §5.1 ✓ |
  | `voting.py --controllers`, LM-seat votes | felix (15) `fallback:content`, alice (10) `fallback:budget` | carol (12) `fallback:budget` | §4 ✓ (1 content, 2 budget) |
  | `voting.py` other votes | 3 × `rule` | 3 × `rule` | — |
  | `voting.py` open ballot yes/no | 2 / 3 | 2 / 2 | §4 (was 0 / 0) ✓ |
  | `loop_share.py --controllers` gate / model row | 51/379 = 0.135 / 47/365 = 0.129 | 46/386 = 0.119 / 46/379 = 0.121 | §2.1 ✓ |
  | `model_lines.py` on `units-seat.jsonl` | 365 of 379 kept (cassette rule 356) | 379 of 386 (369) | §5.2: 14 / 7 fallback lines ✓ |
  | `daylife.py --controllers` | alice day 0 `fallback:budget=35;lm=57`, day 1 `39;39` | — | 74 of 172 refused ✓ |
- [x] Review: without `--controllers` every script's output is #770's, except `voting.py`'s open-ballot yes/no
  (a correction, diagnosis §4). Model rows never gate (`degenerate n/a`).

### Mutants (each run, each killed)

| Mutant | Killed by | Evidence |
| --- | --- | --- |
| M1 no journal row for a fallback request (`self.fallback.filter(|_| false)`) | `a_handback_runs_the_fallback_at_the_same_instant` | "the journal and the save disagree" |
| M2 row cause hard-coded `Content` | same | panicked at the cause assertion (`lockstep_run.rs:399`) |
| M3 `FALLBACK_CLASS["budget"] = "content"` | `test_a_world_day_refusal_hands_back_and_a_choice_does_not` | 1 failed |
| M4 reopen keeps every row | `rows_name_the_request_and_a_reopen_drops_what_the_save_never_reached` | 1 failed |
| M5 `drivers.py` reads only `*.decisions.jsonl` | `test_drivers.py` (alice's vote `lm`); `decisions.py` on evidence gives 96/470 = 0.204 and 90/490 = 0.184, the report's undercount | FAIL |
| M6 journal ignored (inference only) | `test_drivers.py` "a journal: exact" | FAIL |

### Limits
- Walk strides the cognition process submits after a fallback `go` are the child's (`lm`); inferred labels at a
  handed-back instant also cover a child stride made before the consult (drivers.py docstring). RP-a (#845) removes
  `walk-step` (a walk becomes one Process started by its `go`), which removes this limit (red team N5).
- The hosted (server) runner's handbacks are not journaled (§2 Out); `research-plan-social-sim.md` level-4 item 2
  now requires the hosted follow-up or "fallback attribution: decision log only" (red team N4).

### Red-team round 1 (`_reviews/855-20261213.md`, PASS-WITH-NITS): conditions and nits
- **C3, merge.** `origin/main @ f68fe44c6` (RP-b1 #852, LDL r5 #850) merged. RP-b1 moved the loop into
  `run/schedule.rs` and `Consult` into `run/consult.rs`; `run.rs` was taken from main and MC-0's hunks re-applied:
  `open_hosting` names each hosted seat's fallback model; `ConsultSchedule::round_consult` keeps the handback and
  passes a `Fallback` to `Consult` (reply consults pass none); `Consult::run(self)` journals before dispatch. The
  `daylife.py` add/add was resolved to MC-0's version (main's equals #770's).
- **C1.** `journal::reconcile` runs on every `run` of a save holding `drivers.jsonl`, with or without
  `--cognition`, before anything is appended: a `fallback` row is kept only when the save holds request `action`
  and its actor is the row's `entity`; an `opened` row only when not past the save's next action. An invocation
  hosting no seat appends an `opened` row with no seats, and `drivers.py` labels a hosted person's request made
  there `unhosted:<model>`. Test `the_journal_is_reconciled_across_a_kill_and_a_resume_without_cognition`: hosted
  day 1; forge a row naming another seat's request and one naming the next (never dispatched) request; resume
  without cognition (both rows gone, an `opened` row with no seats appended); resume with cognition to day 3; the
  journal agrees with the save over the hosted invocations.
- **C2.** Inferred path: a seat whose lowest kept consult number is above 1 lost records to rotation; acts before
  its first kept record are `unknown (log rotated)` and counted (`unknown_rotated`). Journal path: hosted acts
  labelled `lm` because no row names their request id (`lm_by_absence`), or because the fact carries no request id
  (`no_request_id`), and `unhosted` labels are counted. Every script prints the counts beside its table
  (`voting.py` `drivers` row, `loop_share.py` `# drivers` line, `model_lines.py` summary; `daylife.py` marks
  person-days up to the covered interval). On today's evidence every seat keeps consult 1: `unknown_rotated=0`, the
  numbers above are unchanged.
- **N1.** Each row is `sync_data()`ed before its dispatch.
- **N2.** No tool hashes or copies a save directory as a whole: `Fingerprint::of_save` streams the save's facts
  through `SqliteBackend`; persistence opens `world.sqlite` by name; the launcher reads no save folder (only its
  `logs/` and the bundle's client folder) and `--fresh` deletes the folder. `drivers.jsonl` needs no exclusion.
- **N3.** `test_drivers.py` reads `FALLBACK_CLASS` from `lockstep.py` (AST, no import needed) and checks it equals
  `drivers.CLASS`.
- **M7** (reconcile without the actor check): killed by the journal unit test (request 6 under Dev's id kept);
  the C1 integration test forges the same row. **M8** (`covered_from` ignored): killed by `test_drivers.py` ("an act
  before the covered interval is unknown, not lm"). **M9** (row after dispatch): not run. A crash-injection hook
  would be test-only code in `run`; the write-before-dispatch order is reviewed (`Consult::run`), and its failure
  consequence (a row whose request never reached the save) is what the C1 test forges and reconciliation drops.
- **Exact-head validation** (code head `ba3b95a1a`; the next commit is this ledger only): `cargo fmt --check`,
  `cargo clippy -p mineworld-cli --all-targets -D warnings` clean; `--bin mineworld lockstep` 7 passed;
  `--test lockstep_run --include-ignored` 12 passed, 1 failed (the pre-existing broken-child test below), including
  the new reconcile test, the handback test and the two lockstep determinism tests; `--test reply_consults` 1
  passed; `--test run_restart --include-ignored` 3 passed (byte-for-byte restart); real-binary pytest
  (`test_lockstep_run.py`, `test_lockstep_seat.py`, `test_lockstep_frames.py`) 38 passed, 1 failed:
  `test_record_then_replay_gives_the_same_history_and_the_save_replays_alone` ("Alice acted on at least one
  consult"), which fails identically on `origin/main @ f68fe44c6` (probe worktree, its own build). `test_drivers.py`
  17 checks passed. `origin/main` has since moved to `ed429d7a5` (#848), touching none of these files; `git
  merge-tree` merges clean.
- **Pre-existing failure, not MC-0.** `a_broken_child_stops_the_run_by_name_and_the_save_resumes` fails on
  `origin/main @ f68fe44c6` unchanged (a detached probe worktree built from main: "2880 steps, 0 submits": the
  stub's `five` mode never finds a `talk` offer since #852/#850), and identically here.

### Bounded correction (2026-12-22, approved by the coordinator): `--controllers` leaves the frozen `daylife.py`

- **What was wrong.** C4 added `--controllers` to `daylife.py` in place (#855). That file is the pre-registered
  normal-life check: `pr-lm-daily-life.md` pins its SHA-256 (`365b0c2d6e52...`), says it gains categories "only through
  a new pre-registration, never by editing the frozen one", and asks to stop on a mismatch. From #855 on,
  `test_lockstep_daily_life.py` and `gate_report.py` refused it (`add3dfe6464f...`).
- **Correction.** `daylife.py` is restored byte for byte. The option is a script of its own, `daylife_controllers.py`,
  with the same arguments: it runs the frozen check unchanged and appends the `controllers` / `controller` column. Read
  every `daylife.py --controllers` above as this script.
- **No result changes.** Without the option, #855's script gave the frozen one's output on three real sessions
  (`adv-s103`, `ballot-s102`, rp-a `after-s7`). With it, `daylife_controllers.py` gives the same bytes as #855's script,
  summary and rows, on six (`x-t3-resp-on-s201`, `iso-a-rhythm60`, `iso-b-rhythm-off`, `luna-1`, `qwen-1`, `luna-3`; 24
  person-days each; one with rotated logs, four with fallbacks).
- **Check.** `test_drivers.py` runs both scripts on its scratch session and compares them line by line.
