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
- [ ] Implementation: `prompt.py` (`people_order_seed`, permutation at render), `config.py` (`shuffle_people`),
  `consult.py` (`ConsultInput.shuffle_people` passed through), `seat.py` (set from the controller config),
  reference regenerated.
- [ ] Validation:
  - off: the golden render and cassette suites (`test_home_golden`, `test_record_replay`, `test_controller_consult`,
    `test_milestone_d_replay`, `test_reference`, …) pass unchanged, and a direct test that a request built with the
    switch off equals today's;
  - on: over many trigger ids for one fixed situation of six people, every person takes every position with
    frequencies inside a chi-square bound (p ≥ 0.001), for both lists; and a person's position is uncorrelated with
    their L3 familiarity rank (Spearman |ρ| under a bound). Planted mutant: sort the shuffled list by familiarity
    rank → the independence test fails;
  - determinism: the same inputs give byte-identical requests; record then replay a scripted consult with the switch
    on gives identical decision records and a full cassette hit.
- [ ] Review: purity of `build_request` kept; the default path untouched.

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

(filled during implementation)
