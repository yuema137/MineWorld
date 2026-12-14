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
   - `daylife.py` (`--session DIR`): rows gain `controller`, the person-day's consults by controller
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
- [ ] Implementation: `Handback {cause: FallbackCause, consult: u64}` (Rust, closed enum) / `Handback` model (Python);
  `Done.handback: Option<Handback>`; `Stepped::HandBack { submits, handback }`; `LockstepSeat.step` returns
  `Handback | None` via `fallback_class(record)`.
- [ ] Validation: golden frames round-trip on both sides (new `done-handback.json`); the seat tests assert
  `{"cause":"budget","consult":2}` for the world-day refusal and `{"cause":"content",…}` for the invalid answer;
  a version-1 `ready` is refused; an unknown cause is refused by name.
- [ ] Review: every reader of `handback` (Rust, Python, stub) updated; no `bool` left.

### C3 — the host journal `drivers.jsonl`
- **Scope:** new `tools/cli/src/lockstep/journal.rs`; `tools/cli/src/run.rs` (open after `begun`, pass the row to
  `Consult::run`, written before `begun.dispatch`); `tools/cli/tests/lockstep_run.rs`.
- [ ] Implementation as §2 item 2.
- [ ] Validation: `a_handback_runs_the_fallback_at_the_same_instant` extended: the set of Alice's journaled
  request ids in the save equals the set of `fallback` rows' `action`s, each with the stub's cause and consult and
  the same `at`; a resumed run (stop after day 1, run to day 2) leaves no duplicate and no orphan row; the
  determinism tests unchanged (I-MC0-1). Unit: open drops rows at or past `next_action`.
- [ ] Review: write-before-dispatch ordering; resume; a run without `--cognition` writes no file.

### C4 — analysis: `drivers.py`, the `controller` column, rotated logs
- **Scope:** `.structured-coding/plans/research-use/evidence/experiments-2/scripts/`: new `drivers.py`,
  `decisions.py`, `test_drivers.py`; `voting.py`, `loop_share.py`, `daylife.py`, `facts_lib.py` (from #770 at
  `beea4ccbd`, see §5), `model_lines.py` (from `_evidence/exp-today/scripts/`).
- [ ] Implementation as §2 item 3.
- [ ] Validation: `test_drivers.py` (synthetic session: journal path exact; inferred path; rotated `.1` read;
  a journal row overrides an `lm` inference); the re-analysis of `_evidence/exp-today/sessions/mix-adv-s10{1,3}`
  (§7).
- [ ] Review: every script's default output unchanged without `--session` (old invocations keep working).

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

(live; filled during execution)
