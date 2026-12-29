# PR G-13: the order of people in a consult's prompt, seeded per consult

**Lifecycle:** DESIGN (scope set by the coordinator's dispatch of 2026-12-07; operator freeze pending through the
coordinator). Gap G-13 of the research plan (#766), a prerequisite of the level-4 studies T1 and T2.
**Audit:** the read-only audit of 2026-12-07 (MA-3b implementation session), summarised in §1.
**Base:** `origin/main @ 7d9236e64`. Worktree `/Users/yuema137/mineworld-worktrees/impl-g13`, branch
`research-use/pr-g13-people-order`.
**Binding:** `ARC-58` (cassettes keyed by request content), `ARC-72` (the consult), pr-s10-p6 §5.2.4 (`build_request`
is a pure function: no clock, no randomness, the sampling seed from seat and trigger), MA-3b / `ARC-383` (lockstep
replay reproduces the history from the cassette).

## 1. Audit: how people are ordered today

| Prompt list | Built at | Key |
| --- | --- | --- |
| `People here` | `controller/situation.py` `Situation.of`, `present = sorted(…, key=(label, entity))`; rendered by `controller/prompt.py` `_user` | label alphabetically, then entity id. A person whose name the seat does not know is `someone` (lowercase), so every named person sorts before every stranger |
| `I can talk to` | `Situation.of`, `talk_to`, in the order of the observation's available `talk` affordances; `systems/presence/src/observe.rs` `affordances` | target entity id (the pack's declaration order), stably sorted by pack category |
| `Offers:` (numbered) | `Situation.of`, `offers`, observation order; `intent.py` maps a chosen number back through `Offer.position` | category, then target id |
| memory `People I know` (L3) | `memory/retrieve.py` | meetings, most first: familiarity, by design |

Every order is a deterministic function of the observation and memory, so a person's position never varies between
consults. Where names are learned by introduction, "known name" means "familiar", and familiar people are always
listed first. Where every name is disclosed, the order is alphabetical, a fixed per-person position that may happen
to correlate with familiarity. Either way, an LM "prefers familiar people" result could be a list-position artefact.

## 2. Design

**Goal.** With `[controller] shuffle_people = true`, the two people lists of the prompt are shown in an order drawn
per consult from a seed, so a person's position is independent of who they are, of their name and of their
familiarity. With the default `false`, every prompt is byte-identical to today's.

- **Where.** At rendering only: `controller/prompt.py` `build_request` gains the keyword `shuffle_people: bool =
  False` and passes the permuted lists to `_user`. `Situation` is not changed, so the decision log's `situation`
  keeps the world's order and stays comparable across the switch.
- **What is permuted.** `People here` and `I can talk to`, each by its own permutation drawn from the same seeded
  generator, in that order. The **offers are not permuted** in this PR: their numbers are what the model answers
  with, and `choice.py`/`intent.py` resolve a number through the offers' current order; changing that mapping is
  out of scope (it would touch validation, not rendering).
- **The seed.** `sha256("people:<seat>:<trigger event id>:<world_at>")`, the first eight bytes, seeding a
  `random.Random` used only for this permutation. `world_at` is the world instant of the situation being rendered
  (`Situation.at`, the observation's instant). No new randomness source and no wall clock: the permutation is a
  pure function of the request's own inputs, as `sampling_seed` is (§5.2.4). Different layers of one consult
  (a re-ask) keep the same order while the situation is the same; a rebuilt situation at a new instant gets a new
  order, deterministically.
- **Replay.** The cassette key is the request's canonical JSON (`ARC-58`). The permuted request is a function of
  inputs that are themselves reproduced on replay, so record and replay build the same request and the key hits.
  Under MA-3b's lockstep (`ARC-383`), the same holds for a whole run.
- **Plumbing.** `ControllerConfig.shuffle_people: bool = False` (per seat through `seat_overrides`, as every
  controller field); `ConsultInput.shuffle_people: bool = False`; the seat runner sets it from its controller
  config; `consult()` passes it to `build_request`. The reference (`docs/reference/cognition-toml.md`) is
  regenerated.

**Non-goals.** No change to memory's L3 order (familiarity is its content; a study logs it or runs an arm without
it). No change to the offers' order or numbering. No change to the world, the server or the protocol.

## 3. Commit plan

**C1. This design.** Docs only.

**C2. The switch and the permutation.**
- [x] Implementation: `prompt.py` (`people_order_seed`, permutation at render), `config.py` (`shuffle_people`),
  `consult.py` (`ConsultInput.shuffle_people` passed through), `seat.py` (set from the controller config),
  reference regenerated.
- [x] Validation (local, macOS; see §5):
  - off: the golden render and cassette suites (`test_home_golden`, `test_record_replay`, `test_controller_consult`,
    `test_milestone_d_replay`, `test_reference`, …) pass unchanged, and a direct test that a request built with the
    switch off equals today's;
  - on: over many trigger ids for one fixed situation of six people, every person takes every position with
    frequencies inside a chi-square bound (p ≥ 0.001), for both lists; and a person's position is uncorrelated with
    their L3 familiarity rank (Spearman |ρ| under a bound). Planted mutant: sort the shuffled list by familiarity
    rank → the independence test fails;
  - determinism: the same inputs give byte-identical requests; record then replay a scripted consult with the switch
    on gives identical decision records and a full cassette hit.
- [x] Review: purity of `build_request` kept (a seeded generator, no clock, no unseeded draw); the default path is
  `shown = situation`, so every request with the switch off is the one built before; the offers keep their order and
  numbering; `Situation` and the decision log are unchanged. The per-seat override `[seat_overrides.<key>.controller]
  shuffle_people` was added beside the global key (every controller field has one), for within-world study arms.

**C3. After MA-3b (#751) merges:** a lockstep record-then-replay e2e with `shuffle_people = true`
(`test_lockstep_run.py` style), showing an identical history. Until #751 is on main, replay is shown on the hosted
consult path (C2), which uses the same `build_request` and cassette keying.

## 4. Acceptance

| Id | Condition |
| --- | --- |
| G13-1 | With the switch off (the default), every request is byte-identical to before; all golden and cassette tests pass unchanged |
| G13-2 | With it on, positions in both lists are uniform within a chi-square bound and independent of familiarity rank; the familiarity-sorting mutant is caught |
| G13-3 | With it on, the request is a pure function of (seat, trigger event, situation, memory, feedback); record then replay is identical |

## 5. Ledger

**Bounded discoveries.**
- D-G13-1: `world_at` is the rendered situation's instant (`Situation.at`, the observation's). `build_request` sees
  no other instant, and a re-ask with the same situation keeps its order.
- D-G13-2: on `main` the consult input is assembled in `SeatRunner._consult_once`; MA-3b (#751) moves that assembly
  into `controller/consult_inputs.py`. Whichever merges second carries `shuffle_people` into that one place: a
  one-line merge resolution, and the lockstep seat then inherits the switch.

**Evidence (C2).** `tests/test_people_order.py`, 6 passed:
- off: both lists in the situation's order; that order fails the uniformity and independence tests, as a control;
- on: 3 000 consults, chi-square below 52.62 (p = 0.001, 25 df) for both lists, |r| with familiarity rank under
  0.06; the two lists are drawn apart;
- pure: the same inputs give the same cassette key; other triggers or instants give other orders;
- plumbing: `consult()` passes the switch, and a hosted `SeatRunner` takes it from `[controller]`;
- replay (G13-3, hosted path): recorded with the switch on, the consult replays from the cassette with the same
  request.

Mutants, each alone, all caught: GM1 the shuffled list sorted by familiarity (2 failed); GM2 no shuffle (5); GM3 an
unseeded generator (3); GM4 one order for both lists (1); GM5 a seed without the instant (1); GM6 `consult` drops the
switch (2); GM7 the seat drops it (1).

Goldens and cassettes (G13-1): `test_reference`, `test_controller_consult`, `test_record_replay`, `test_needs_prompt`
51 passed; the whole `cognition/lm-controller` directory: see the PR body.

**Red team 768 and C3 (after #751 merged as be60c2bec).**
- Person-targeted offers (an `invite with Alice` is in pack declaration order): now shuffled too, within their action
  type, so categories and non-person offers stay in place. Each slot keeps its number; the offer moved into it takes
  that number and keeps its `position`. The shuffle moved from rendering into `prompt.shown_situation`, which
  `consult()` applies once per attempt and passes to **both** `build_request` and `validate`, so a chosen number
  resolves through `Offer.position` to the affordance shown beside it (D-G13-3: the design said "at render only";
  the offers need the validated situation to be the shown one). `build_request` lost its `shuffle_people` keyword.
- `controller/consult_inputs.prepare` sets `shuffle_people` from the seat's controller config, so the hosted and the
  lockstep seat both take it; `seat.py` keeps main's side of the merge.
- Tests added: person-targeted offers uniform over 3 000 consults and uncorrelated with familiarity, every slot
  keeping its number, non-person offers in place; the number chosen beside `invite with Cy Ward` submits an invite
  to Cy in every one of eight consults, though Cy was shown under several numbers. C3
  (`test_lockstep_run.py::test_shuffled_people_vary_across_consults_and_replay_identically`): a lockstep day with the
  switch on shows the same group of people in more than one order across consults (red team N2), and a replay from
  its cassette gives the same history and decisions.
- Mutants, each alone: OM1 validate against the unshuffled situation (display only) — CAUGHT; OM2 the moved offer keeps
  its own number — CAUGHT (2); OM3 offers not shuffled — CAUGHT (2); GM1 sort by familiarity — CAUGHT (2); GM3
  unseeded — CAUGHT (3); GM6 consult ignores the switch — CAUGHT (3); GM7 `prepare` drops the switch — CAUGHT by the
  unit seat test and by C3 ("the same people were always shown in one order").
- **N3 (red team 768):** each logged decision input records `shuffle_people` (`DecisionInput.shuffle_people`, left
  out of the encoding when false, so logs and goldens with the switch off are byte-identical), and the logged-input
  replay (`replay_log`) carries it, so a logged consult with the switch on replays to the same keys. Test: the seat
  test reads the log (on: `true`; off: key absent) and replays the recorded log with no mismatch. Mutants: LM1 the
  flag not logged — CAUGHT; LM2 always encoded — CAUGHT; LM3 the replay drops it — CAUGHT. Log, seat, lockstep seat,
  Milestone D replay, record/replay, reference and consult suites: 103 passed; `test_home_golden` passed.
  **Dated note, 2026-12-29 (#1089):** the log now holds the situation in the drawn order, marked `as_shown`. A new
  row no longer records `shuffle_people`: a reader of older rows draws the order again wherever it finds that key, and
  would draw twice. The replay gives the consult that situation and no longer passes the switch on; the keys are the same.
- Local (macOS): `test_people_order.py` 8 passed; `test_lockstep_run.py` 6 passed (214 s); with
  `test_lockstep_seat`, `test_controller_consult`, `test_reference`: 57 passed.
