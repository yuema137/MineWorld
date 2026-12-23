# Overall — World-time extent of high-level activities in headless history

**Effort ID:** `action-duration` (new effort directory; one overall document until the PR split of §6 is agreed).
**Lifecycle:** `DESIGN FROZEN 2026-12-05` (operator approved in the primary session: every open question answered as
recommended). This document is the frozen design for the §6 PRs (conversation and meal); each implementation session fills
its execution contract here as bounded detail and escalates any change to scope, invariants or acceptance.
**Revision 2 (2026-12-05, operator scope narrowing, relayed by the coordinator):** "For social simulation, steps and
individual spoken lines don't need to be added now … focus on the high level first." Revision 1's design (an
`ActionTime` declaration on every action, a `duration` field on every event envelope, per-line speech durations and
an `ARC-67` note) is **withdrawn**. The full action audit is kept as §7 evidence.
**Base:** `origin/main @ fe7a7bb1`. Worktree `/Users/yuema137/mineworld-worktrees/plan-action-duration`, branch
`docs/plan-action-duration`.
**Author:** action-duration design session, 2026-12-05 (Claude Opus 5.5 subagent of the primary coordinator).
**Binding parents:** `CLAUDE.md` §§1, 2, 4 (rules 1, 2, 5, 9, 10, 11); `docs/CORE_CONCEPTS.md` INV-3, §10 Process,
§11 Event, §17 Time; `docs/decisions/ARC-67.md` (unchanged by this effort), `ARC-173`, `ARC-281`.

---

## 0. Question, scope and short answer

> "Shouldn't we have a world clock, with every action and event occupying some time? Then even without visual
> rendering of the motions, the events, the people's memories and the whole history stay complete."
> (operator, 2026-12-05, translated)

**Scope (operator, 2026-12-05):** only high-level activities — work, sleep, a meal, shopping or a purchase,
travel between places, a conversation as a whole, sitting or staying. Strides, impulses, individual spoken lines
and other fine-grained embodied acts **stay instantaneous**, as `ARC-67` rules; this effort does not amend `ARC-67`.

**Short answer.** The world clock exists (`WorldTime`, `kernel/src/clock.rs`). Five of the eight high-level
activities already have a world-time extent in headless history. Two do not: **a meal** (one instant) and **a
conversation as a whole** (a start fact, no end). Shopping has an extent through the shop visit; the purchase inside
it is an instant (Q-AD-2). The proposal is two pack-local Processes, no kernel or contract change.

## 1. High-level audit

Evidence: Market Town headless, seed 7, 1 and 2 days (§7.1 has the commands and excerpts). Event counts are from the
2-day run.

| Activity | How it is recorded today | Extent in headless history? | Source |
| --- | --- | --- | --- |
| Work | `shift` **Process**: `shift-started` … `shift-ended` (6 / 4 in 2 days), `late-for-shift`, `wage-due` | **Yes** | `systems/employment/src/process.rs` |
| Sleep | `sleep` **Process**: `fell-asleep` … `woke` (alarm or `wake`) | **Yes** (e.g. 83706 → 108008) | `systems/sleep/src/process.rs` |
| Group activity | `group-activity` **Process**: `group-activity-started` … `group-activity-ended` | **Yes** (e.g. 29709 → 30606) | `systems/group-activity/src/process.rs` |
| Travel between places | `walk-started` … `walk-ended`, with `person-entered-place` on the way | **Yes**; its length is strides × the sender's cadence (30 world s per stride headless), as `ARC-67`/`ARC-281` rule | `systems/movement/src/action.rs` |
| Sitting | `sat-down` … `stood-up`; the seated state is posture's component | **Yes** | `systems/posture/src/system.rs` |
| Staying in a place | `person-entered-place` / `arrived` into one place … into the next | **Yes** (presence's facts bound every stay) | `systems/presence/src/event.rs` |
| Shopping | the stay in the shop (above) bounds the visit; `buy` is one instant inside it: `sold` + `money-transferred` + `items-transferred` at one `at` | **The visit yes; the purchase no** | `systems/economy/src/action.rs` |
| A meal | `eat` / `drink` → `items-consumed` / `portion-used` at one instant (114 in 2 days) | **No** | `systems/consumption/src/action.rs` |
| A conversation as a whole | `conversation-started` when a pair has been silent for more than `gap` (300 s), then `spoke` per line; **no end fact**; the end exists only implicitly as "no line for `gap` seconds" | **No** (start only) | `systems/conversation/src/system.rs` `resolve`, `event.rs` |

## 2. Findings

- **F-AD-1 — Meals have no extent.** Every meal is one `items-consumed` instant; a reader cannot say that someone
  ate from 12:30 to 12:50.
- **F-AD-2 — Conversations have a start and no end.** `conversation-started` exists; when the conversation ended is
  a rule (`gap`, per world, class or pair via the Interaction List, `systems/conversation/src/interactions.rs`)
  that only the conversation pack evaluates. LM memory summaries (`cognition/lm-controller/.../compress/
  summarize.py`, `Day N, HH:MM–HH:MM` from first and last fact `at`) show a two-line exchange as `12:30–12:30`.
- **F-AD-3 — Spec and code disagree (`CLAUDE.md` §2.1 rule 4).** `CORE_CONCEPTS.md` §10 lists "talking" and
  "having dinner" as Process examples; the shipped `conversation` and `consumption` packs record them as instants.
  The proposal below makes the code agree with the spec (a conversation and a meal become Processes), so §10 needs
  no edit beyond, optionally, "talking" → "a conversation".
- **F-AD-4 — Fine-grained acts are instants, by ruling.** Lines, strides, impulses, gifts, sit/stand and the
  haggling acts occupy no world time (§7.2: 28 of 36 shipped actions). This is `ARC-67` item 2 and stays.

## 3. Proposal (DRAFT)

Two pack-local Processes, each owned by the pack that already owns the activity (`CLAUDE.md` §4 rule 1). No kernel,
contract, envelope or client change; the kernel's existing Process machinery (`start_process`,
`reschedule_process`, `end_process` in `kernel/src/view.rs`) is enough. The kernel learns nothing about eating or
talking (rule 2).

### 3.1 D-AD-1 — A conversation is a `conversation` Process

- When `talk` would today emit `conversation-started`, `conversation` also starts a `conversation` Process for the
  pair, waking at `at + gap`.
- Each later line of the pair reschedules the wake to `line at + gap` (the gap the Interaction List gives that pair
  at that place, as today).
- When the Process wakes with no newer line, the pack ends it and states `conversation-ended { speaker, listener,
  first_line_at, last_line_at, lines }`, recorded at the wake instant and visible to the pair, like
  `conversation-started`. The conversation's extent is `first_line_at … last_line_at`.
- Individual lines stay instants (`spoke` unchanged).
- Whether a pair is "in conversation" is now the Process's existence rather than a re-derivation from the last line.
  The behaviour is identical because the rule is the same `gap`.

**Simpler alternative, considered:** derive the interval in readers (biography, perceived, LM memory) from the first
and last `spoke` of a pair. It is less code and moves no golden, but every reader would re-implement the pack's
`gap` rule, including per-pair and per-place parameters. That is a second owner of a domain rule, and the history
itself would still hold no end. **Recommended: the Process (D-AD-1).** It is one Process kind and one fact in one
pack. Reader-derivation is the fallback if goldens churn is unwelcome (Q-AD-1).

### 3.2 D-AD-2 — A meal is a `meal` Process

- `eat` or `drink` by a person not already in a meal starts a `meal` Process (consumption) at `at`. It ends after a
  pack-data length: compiled default `MEAL_LENGTH` 20 min for food and `DRINK_LENGTH` 10 min for a drink only.
  These are content values, not calibration (Q-AD-3).
- Another `eat`/`drink` during the meal extends it to `at + length` and adds to it. No second Process is started.
- The meal ends with `meal-ended { person, items, started }`.
- Effects stay at resolution: `items-consumed` and the needs effects are unchanged, at the instant of each act. The
  Process records the activity's extent only.
- `consumption` refuses nothing new: eating while talking or walking stays allowed. The meal is not interrupted by
  leaving a place, which keeps the change minimal.

### 3.3 Not proposed

- No per-line speech duration and no talk word-rate formula (revision 1's Q-AD-3). **Reversed 2026-12-13** by
  `ARC-393` (PR CC-d, `../research-use/pr-cc-d-speaking-time.md`): a line takes speaking time owned by conversation.
- No sit/stand, stride, impulse, gift or haggling durations.
- No `ARC-67` note, no envelope `duration` field, no `ActionTime` declaration.
- No walking-speed change: travel keeps its cadence-made extent (`ARC-281`).
- No client change: clients still draw only disclosed activities (`ARC-173`). A `meal` Process stays undisclosed
  to others unless a later pack release discloses it.
- These are **deferred**, not rejected. Revisit when social simulation reaches fine-grained detail.

## 4. Impact

| Area | Impact |
| --- | --- |
| Goldens | `facts-300s`, `journal-300s`, `sealed-300s` and fingerprints move in every world that composes `conversation` or `consumption` (social-cafe, market-town, lakeside). Each is re-recorded once per PR with a `reason` line in `scripts/baselines.txt`. Summaries gain `conversation-ended` / `meal-ended` counts. bodies-yard is unchanged. |
| Replay determinism | Wake instants are integer functions of fact instants and pack data, so `mineworld replay` reproduces them. |
| Rule controller / LLM controllers | No decision change. LM memory gains true conversation and meal intervals from the two end facts. |
| Clients, hosted, MCP agents | No change. `ARC-67` pacing is untouched. |
| Kernel | None. |

## 5. Acceptance (proposed)

- **AC-AD-1:** Market Town headless, seeds 7 and 11, 2 days.
  - Every `conversation-started` is matched by a `conversation-ended` of the same pair, or by a conversation still
    open at the end of the run.
  - `last_line_at − first_line_at` equals the spread of that pair's `spoke` facts in between.
  - Every `items-consumed` lies inside a `meal` Process interval.
  - Mutation checks: removing the reschedule makes the conversation test fail by name; removing the meal start makes
    the meal test fail by name.
- **AC-AD-2:** `mineworld replay` of that save reproduces every fact byte for byte.
- **AC-AD-3:** A world without `conversation` and `consumption` (bodies-yard) keeps its `scripts/baselines.txt` keys.
  - **Amendment 2026-12-06 (operator approved, relayed by the coordinator; AD-a discovery):** the bodies-yard wording is
    a factual error in the frozen design. `worlds/bodies-yard/world.yaml` composes `conversation`, so its keys move with
    AD-a, and no shipped world lacks the pack. AC-AD-3 now reads: *a world without the `conversation` (or
    `consumption`) pack is unchanged.* For conversation this is shown by
    `systems/conversation/tests/conversation_and_presence.rs`
    `disabling_conversation_makes_talk_unavailable_with_nothing_else_changing`, which compares entities, presence,
    relations and arrivals between two worlds differing only in that pack. For consumption the matching test is
    `systems/consumption/tests/removable.rs` `a_world_without_consumption_offers_no_meal_answers_unavailable_and_holds_still`,
    with negative control M-E7. It is narrower than the conversation test: it checks that no `eat`/`drink` is offered,
    that both answer `Unavailable` with no facts, and that holdings are unchanged, but it does not compare the rest of
    the world's state. AD-b decides whether that is enough or widens it.
- **AC-AD-4 (added 2026-12-05; operator approved in the primary session, after red-team finding B2 of
  `_reviews/669-20261205.md`):** a conversation, and a meal, that is in progress when the world is saved and restarted
  still ends correctly after the restart, with the same end fact (`first_line_at`, `last_line_at`, `lines`; the meal's
  start and items) as an uninterrupted run. The state those facts need lives in persisted Process or component state,
  never only in pack memory. Each pack bumps its `SystemVersion`.

## 6. PR split (proposed)

1. **AD-a — conversation Process** (D-AD-1): conversation pack, its README and MODULE_SPEC section, AC-AD-1
   conversation half, one baseline re-record.
2. **AD-b — meal Process** (D-AD-2): consumption pack, README, MODULE_SPEC, AC-AD-1 meal half, one re-record.

The two PRs are independent and can run in parallel. Either may merge first; the second rebases and re-records.

## 6a. AD-a — execution contract and ledger (conversation Process)

**Status:** IN EXECUTION (2026-12-05). Session: AD-a implementation subagent. Worktree
`/Users/yuema137/mineworld-worktrees/impl-ad-a`, branch `mvp0/pr-ad-a-conversation`, base `origin/main @ 963f0ae5`
plus `origin/docs/plan-action-duration` (this design, AC-AD-4 at `ec821012`).

### Execution contract

| Item | Contract |
| --- | --- |
| Scope | D-AD-1 only: the `conversation` Process in `systems/conversation`, `conversation-ended`, its section `FactDecl`, the pack README, MODULE_SPEC §4.2, the generated reference, a cognition memory renderer for the new fact (red-team M2), goldens. No kernel, contract, client, server-protocol or `ARC-67` change; no per-line duration; no consumption code (AD-b). |
| Affected paths | `systems/conversation/**`, `cognition/lm-controller/src/mineworld_cognition/memory/render/{__init__,conversation}.py`, `cognition/lm-controller/tests/{memory_fixtures,test_memory_render}.py`, `docs/MODULE_SPEC.md`, `docs/reference/**` (generated), `scripts/baselines.txt`, `tools/cli/tests/fixtures/**` (re-recorded only), this section. |
| Invariants | One owner (conversation owns the Process and the fact); the start rule `continues_a_conversation` keeps deciding begin/continue (B1); the end fact's inputs live in persisted Process state (AC-AD-4); replay determinism (wake = integer function of fact instants and section data). |
| Acceptance | AC-AD-1 conversation half, AC-AD-2, AC-AD-3, AC-AD-4 (conversation), a planted mutation caught by name, goldens re-recorded once with `reason` lines. |
| Validation | `cargo fmt`, `cargo clippy -D warnings` and `cargo test` on touched crates and the neighbouring crates that compose conversation; `ruff`, `pyright`, `pytest` on the touched cognition files; the cli test binaries whose fixtures move. No full-workspace local run (R-LOAD-1); CI on the exact head is the gate. |
| Limits | No paid generation; no Godot; no milestone dispatch. Merge after #565 (M2). |

### Bounded details resolved in execution

- **BD-a1 — the wake instant is `last line + gap + 1 s`, not `last line + gap`.** The rule continues while the silence is
  at most `gap` (inclusive). The kernel refuses a request at or after an instant at which a wake is still due
  (`KernelError::ScheduledWorkDue`, `kernel/src/dispatch.rs`), so a run loop always fires a due wake before a request at
  the same instant. A wake at `last + gap` would therefore end a conversation that a line at exactly `last + gap` should
  continue; at `+ 1 s` the Process ends exactly when the rule stops continuing. Pinned by
  `a_conversation_ends_when_the_silence_passes_the_gap_and_a_later_line_starts_another` (a line at exactly `gap` keeps it).
- **BD-a2 — the start rule stays `continues_a_conversation` (red-team B1), and the Process follows it.** The design's
  "in conversation = the Process exists" and the history rule agree in every world that leaves `remember` and `gap`
  alone. Where they could part, the rule decides: a line the rule begins anew while the Process runs (a listener with
  `remember: off`, as the README has documented since IL-e) first ends the running Process at that line
  (`conversation-ended`, caused by the action), then begins a new one; a line the rule continues with no Process running
  (a larger `gap` here than where the last line was said) begins one. So every `conversation-started` has exactly one
  `conversation-ended` or is open, and a pair's conversations never overlap. No wake re-check is needed: every line
  moves the wake, so at the wake no remembered line of the pair is within the gap.
- **BD-a3 — `conversation-ended` is stated at the Process's place** (where the conversation began), with the same audience
  lookup as `conversation-started` (participants unless the list narrows it), speaker as participant 0.
- **BD-a4 — `SystemVersion` 4 → 5** (declaration gains a fact; the section gains a `FactDecl`). Old saves are refused at
  resume as composition drift, as AC-AD-4 and N2-I14 expect.

### Commit ledger

| # | Commit | Implementation | Deterministic validation | LLM logic review |
| --- | --- | --- | --- | --- |
| 1 | `feat(conversation): a conversation is a Process and has an end` | [x] `process.rs` (kind, persisted state, `ends_after`, pair lookup), `event.rs` `ConversationEnded`, `system.rs` `keep_or_begin`/`ended`/`wake`, section `FactDecl`, version 5 | [x] `cargo test -p mineworld-conversation`: 4 binaries, 22 tests PASS (`conversation_process` 4, `conversation_and_presence` 14, `forgetting` 1, unit 2); clippy `-D warnings` clean; fmt clean | [x] see review items below |
| 2 | `feat(cognition): remember a conversation's end with its extent` | [x] renderer `conversation_ended` (`I talked with Bob, Day 1 12:00 to 12:05 (4 lines)`), importance 300 with me / 100 without | [x] `pytest test_memory_render.py` 17 PASS; ruff, ruff format, pyright clean | [x] |
| 3 | `docs: conversation Process in README, MODULE_SPEC §4.2, reference` | [x] | [x] `mineworld reference --out docs/reference` regenerated (2 files) | [x] |
| 4 | `test(cli): conversation is at v5 in the composition lines` | [x] `inspect.rs`, `social_composition.rs` | [x] both binaries PASS | [x] version strings only |
| 5 | `test(goldens): re-record the cli summaries for conversation-ended` | [x] decisions 30-day, lakeside doorways-only, posture_life x3 (+ SOURCE.md), pre-n2 2-day (+ SOURCE.md) | [x] `decisions`, `lakeside_bodies`, `posture_life`, `sleep_until`, `inspect`, `social_composition` PASS; posture-withheld independence check PASS byte-for-byte; withheld-offer build and unmodified build print the identical 87 compared lines | [x] only `conversation-ended` lines, day counts and fingerprints move |
| 6 | `test(goldens): baselines for conversation-ended` | [x] `scripts/baselines.txt`, every key of the four worlds, one `reason AD-a` line each | [x] long record of `57d5b4e6` (Darwin/arm64, 1 578 s); `ci_parity baseline check` PASS | [x] |

### Acceptance evidence

- AC-AD-4: `a_conversation_running_at_a_restart_ends_exactly_as_an_uninterrupted_one` — restart after 1, 2 and 3 lines in a
  real SQLite save, each resumed world has the Process running, and the end fact's instant, payload bytes and causation equal
  the uninterrupted run's; `verify` replays each save from genesis. PASS.
- A new line after the end begins a new conversation; two pairs keep separate Processes; `remember: off` closes the running
  one first. PASS.
- **Planted mutations** (each restored after): M1 remove the `reschedule_process` call → `conversation_process` fails 2 tests
  by name (`a_conversation_ends_…`, `a_conversation_running_at_a_restart_…`); M2 the wake never ends the Process →
  `a_reply_continues_the_conversation_and_a_later_greeting_starts_another` fails; M3 wrong `last_line_at` (first instead of
  now) → the same 2 `conversation_process` tests fail. CAUGHT.

- AC-AD-1 (conversation half), Market Town headless, 2 days, union of every resident's `perceived --json`, checked by a
  scratch script: seed 7 — 173 `conversation-started`, 173 `conversation-ended`, 0 open, 0 problems; seed 11 — 136 / 136,
  0 open, 0 problems (every end matches its pair's start; `first_line_at`, `last_line_at` and `lines` equal the pair's `spoke`
  facts in between). Social Café 30 days: 5 514 / 5 514; Lakeside 30 days: 5 764 / 5 764; consults, requests and activity
  lines identical to the pre-AD-a goldens (no decision change).
- AC-AD-2: `mineworld replay worlds/market-town` of the seed-7 2-day save: 5 359 revisions re-executed, 7 471 facts and 4
  snapshots reproduced byte for byte. PASS. (Headless runs end with no open conversation; the open-Process replay is covered
  by the AC-AD-4 test, whose saves are resumed — tail re-executed — and `verify`d with a conversation open.)
- AC-AD-3 (amended 2026-12-06, see §5): **premise wrong.** bodies-yard composes `conversation` (`worlds/bodies-yard/world.yaml`), so its keys move like the
  towns' (`facts conversation-ended 89 130` in 300 days). No shipped world lacks conversation; the intent (a world without the
  pack is unchanged) is held by `disabling_conversation_makes_talk_unavailable_with_nothing_else_changing`. Flagged to the
  operator as a correction of the AC's named world, not of its intent.
- Before / after, Social Café seed 7, day 1, Alice's perceived stream: before (`a9cc944d` build) `968 36906
  conversation-started`, `969 36906 spoke`, then the next pair's `1448 45002 conversation-started` with nothing in between;
  after, `976 36906 spoke` … `990 37207 conversation-ended caused_by=process:26` with payload `{first_line_at 36906,
  last_line_at 36906, lines 1}`, and `1535 46209 conversation-ended {first_line_at 45900, last_line_at 45908, lines 2}`.

### Review items (debt, boundaries, sizes)

- Boundaries: the Process kind, its state and the end fact are the conversation pack's; the kernel gains nothing; no reader
  re-implements the gap rule. Cognition gains one renderer (a reader of the fact), no pack logic.
- Sizes: `system.rs` 499 → ~600 lines (grows by `keep_or_begin`, `ended`, `wake`; the file was at the ~500 review trigger
  before; the new Process code that needs no `WorldView` lives in the new `process.rs`, ~130 lines). No function over ~50
  lines. Recorded as existing size, slightly grown; not split further, to keep the start rule beside the code that applies it.
- Robustness: an undecodable Process state or a Process without a place fails `wake` with `ProcessNotRunning`, as
  group-activity does; `lines` saturates.
- Debt: `ConversationHistory::last_heard_from` remains the start rule's input (no new debt). The pair lookup scans running
  Processes (`O(processes)` per line); acceptable at town scale, noted for a later index if profiles show it.

### Red-team dispositions (`_reviews/669-20261205.md`)

- **B1** (boundary): resolved by BD-a1 and BD-a2; the start rule is unchanged, the wake is at `+ 1 s`, keyed on the unordered
  pair, and a test pins a line at exactly `last + gap`. The `+ 1 s` wake was chosen over a wake re-check because the kernel's
  `ScheduledWorkDue` ordering makes it exact and a re-check could never find a line.
- **B2** (restart): AC-AD-4 met by persisted Process state and the restart test; SystemVersion bumped (BD-a4).
- **M2** (LM memory): a renderer replaces the generic line (commit 2). Re-run of #565's dry gates and the Milestone D checks
  after #565 lands: pending (#565 open at hand-back; it touches no System Pack or world, so no sim golden moves with it).
- **M3** (goldens): the re-record covers `scripts/baselines.txt`, `tools/cli/tests/fixtures/posture_life/*` (with the
  posture-withheld independence check) and `pre-n2-market-town/run-seed-7-days-2.txt` (withheld-offer method). Whichever of
  AD-a and AD-b merges second re-records everything.

### #683 red-team review (`_reviews/683-20261206.md`, PASS-WITH-NITS at `6ce10b50`) and the final-push plan

- **Mutations** (red team, with-slot): wake at `last + gap` KILLED; dropped `set_process_state` KILLED.
- **Drift check:** a build at the merge base `90fba8b0` matches that commit's `summary-300` baselines in all four worlds,
  so no drift was folded into the re-record. Clean.
- **Nit: no equality assertion.** `conversation-ended` = `conversation-started` held in these runs, but it is not a rule,
  because a run may end with a conversation open. No test asserts it. The golden notes were reworded at `afb3329f`.
- **Nit: cross-build evidence for AC-AD-3.** A no-conversation variant of one world, run on main and on this branch, is to
  print byte-identical summaries. **Pending:** done at the final push.
- **Merge condition** (written in the PR body): after #565, with its dry gates (`g16`, the correction scenario) and the
  Milestone D context checks re-run on the merged branch.
- **Final push, in this order,** once #565 and #682 (AD-b) are on main:
  1. Merge main.
  2. Re-run the dry gates and Milestone D.
  3. Run the AC-AD-3 cross-build check.
  4. Re-record every golden last: `baselines.txt`, the decisions and lakeside summaries, `posture_life` with the
     posture-withheld check, and pre-N2 with the withheld offer.
  5. Push once.

### Bringing #683 current (2026-12-06, after #565 and #682 merged; main `31d71760`)

- **Merge `4815f9fa`.** The conflicts were text only, and none was in code: the cli composition lines, now
  `conversation v5` with `bodies v11`, and AD-a's goldens and their notes. The goldens and notes were taken from main and
  will be re-recorded once, last, after #601. No conflict touched the conversation pack, AD-b's meal Process, or
  dialogue B's code.
- **Gates on the merged tree (Darwin/arm64):**
  - `mineworld-conversation`: 21 tests, PASS.
  - `inspect` and `social_composition`: PASS.
  - Correction scenario `she_answers_with_the_corrected_place_after_a_restart`: PASS.
  - Gate dry run (`MINEWORLD_CORRECTION_GATE_DRY=1`): PASS, with (e) holding, 7 consults (5 + 1 + 0 across the phases).
    No `conversation-ended` reached Alice's shown context: the turns are less than the 300 s gap apart.
  - Milestone D `she_remembers_across_the_two_views`: PASS. Default `milestone_d`: PASS.
  - pytest `test_memory_render`, `test_milestone_d_replay`, `test_milestone_d_fallback`: 21 passed.
- **AC-AD-3 across builds.** `worlds/bodies-yard` with `conversation` removed, run headless with seed 7 for 30 days, once
  by a debug build of main `31d71760` and once by this branch. The summaries, every line but `wall`, are
  **byte-identical** (sha256 `62bbdd8f…`, 53 lines, 123 154 facts). A world without the pack is unchanged by AD-a.

### Final record (2026-12-07, after #601)

- Merge `d4bf64fa`: a normal merge of main, after #601 and the other merges of 2026-12-06 and 2026-12-07. It merged
  without conflicts.
- **Cli goldens.** Re-recorded at `482a4f24`:
  - Lakeside doorways-only.
  - posture_life Lakeside and Market Town, by the writer. The posture-withheld independence check passes.
  - Pre-N2 Market Town, by the withheld-offer method. The unmodified build prints the same 88 lines; new sha256
    `06bacfbc…`.
  - Social Café's two summaries already carried AD-a's line and still pass.
- **Baselines.** All 24 keys come from one long record of `d4bf64fa` (heavy-job slot, 1 725 s) by `baseline write`;
  `baseline check` PASS. Every earlier reason line is kept, and one AD-a reason line is added per world. Every
  `summary-*` key grows by exactly one line, the `facts conversation-ended` line.

### CI fix after the final record (2026-12-08, run 47935012830 at `d61b2e29`)

- **Failure on every OS:** `cognition/lm-controller/tests/test_ac10.py::test_no_text_holds_an_entity_id_and_every_payload_decoded`
  failed with `assert leaks == []` (`['I talked wi…1 line)', …]`).
  - This is the AP4-4 (d) oracle. It allows numbers in a memory text only inside recall's labelled fields
    (`tests/ac10_harness.py` `LABELLED`).
  - The `conversation-ended` renderer wrote `Day 1 12:00 to 12:05 (4 lines)`. The end time and the count fell outside
    those fields.
- **Fix:** the renderer now writes the span and count in fields the oracle already allows:
  - `Day n, HH:MM–HH:MM` within one day, the episode field;
  - `Day n HH:MM to Day m HH:MM` across midnight;
  - `n exchanges`.
  - The oracle is unchanged. `test_memory_render.py` now asserts the property on the three gists.
  - Local result: `test_ac10.py` 8 passed; `test_memory_render.py` passed; ruff and pyright clean.
- **Windows `python 2/3` was cancelled, not failed.** It reached the job's 75-minute limit while
  `test_memory_scale_probe` ran, after a 2 264 s pytest step. The probe took 766 s on Ubuntu and 506 s on macOS in this
  run. In other PRs' runs without AD-a it took 347–597 s on Ubuntu and 466–507 s on macOS. The Windows 2/3 shard of
  #fix/leave-waits-closing (run 47942220640) also failed. Nothing points to AD-a, so this is recorded as the Windows
  shard's capacity, not fixed here.

## Open questions (each with a recommendation)

**Ruled 2026-12-05 (operator, primary session):** every question below is answered as recommended ("好的 我们就用这些").

| # | Question | Recommendation |
| --- | --- | --- |
| Q-AD-1 | Conversation extent: a pack Process with a `conversation-ended` fact, or readers deriving it from first/last line? | **The Process.** It is slightly more work than reader derivation, but the end lives in the history and the `gap` rule keeps one owner. |
| Q-AD-2 | Should a purchase itself get an extent, beyond the shop visit that presence already bounds? | **No, not now.** The visit is the high-level activity and is already complete; a purchase transaction is fine-grained, like a line. |
| Q-AD-3 | Meal lengths: compiled defaults (20 min food, 10 min drink only), or a section parameter now? | **Compiled defaults now.** Make them a parameter when a world needs another value. Per-item-kind lengths later, as content. |
| Q-AD-4 | Should others see that someone is eating (disclosure, `ARC-173`)? | **Not in this effort.** Disclosing `meal` to persons present is a separate pack decision, like fishing's `Angler`. |

---

## 7. Evidence — full action audit (revision 1, kept)

### 7.1 Method and run evidence

**Source audit.** Every `impl Action` in a shipped System Pack was found with
`grep -rn "ACTION_TYPE: ActionTypeId" systems/` plus the installed external pack
`acme-fishing` (`systems/installed/Cargo.toml`, rev `26221378`), and each resolver was read for `start_process`,
`SimDuration`, `defer` and the facts it emits. Server-internal probe actions in
`server/src/runtime/advance/town.rs` (`rest`, `rise`, `chime`, `nudge`) and test-only actions are not shipped
vocabulary and are excluded.

**Run evidence.** A prebuilt `mineworld` debug binary of 2026-12-01
(`/Users/yuema137/mineworld-worktrees/impl-s30h1-2/target/debug/mineworld`, built from `a9cc944d`, a merge of
`origin/main` #657+; no rebuild because a PRIORITY_ONLY machine lock is active) ran:

```text
mineworld run worlds/market-town --headless --seed 7 --days 1 --save <scratch>/mt1 \
  --packs entities --packs presentation/mineworld-default            # 4 714 facts, 0.8 s wall
mineworld run worlds/market-town --headless --seed 7 --days 2 --save <scratch>/mt2 …   # for fact counts
mineworld perceived worlds/market-town --save <scratch>/mt1 --person grace [--json] …
mineworld biography worlds/market-town --save <scratch>/mt1 --person grace …
```

Excerpts that carry the findings (event id, `at` in world seconds, type, cause):

```text
1032  36006  spoke  "Nice to see you."                                    action:616  (grace → visitor)
1035  36009  spoke  "I remember you. You said \"Nice to see you.\". You are the first person to speak to me
                     here."  (92 bytes)                                    action:619  (visitor → grace)
1248  41406  spoke                                                         action:769
1249  41407  spoke  (the reply, one second after the line it answers)     action:770
 676  28806  items-consumed                                                action:360  (one instant, no extent)
1893  49504  sold     /  1897 49506 items-consumed                         (buy, then eat: two instants)
 798  29701  sat-down                                                      action:461
 807  29706  invited  / 810 29709 invitation-accepted / 811 29709 group-activity-started   (Process begins)
 839  30606  left-group-activity / 840 30606 group-activity-ended          (Process extent 897 s)
 235  25206  walk-started  …  427 25806 walk-ended                         (walk extent 600 s = 20 strides × RUN_STEP 30 s)
4472  83706  alarm-set  …  4603 108008 woke                                (sleep Process, alarm-driven)
```

The reply spacing comes from the run loop, not from any rule: seat `k` is consulted at `genesis + k + m·PACE`
(`tools/cli/src/run.rs`, `PACE` 900 s, `RUN_STEP` 30 s), so a listener whose seat follows the speaker's answers one
to a few seconds later, whatever the length of the line.

### 7.2 Every shipped action

Classes used below: **Instant** = one fact at one instant, no world extent; **Process** = starts a Process whose end
is a later fact; **Paced** = an embodied stride whose world extent is the sender's cadence (`ARC-67`, `ARC-75`,
`ARC-281`). "Looks like 0 s" = a reader of the fact log, the biography, a perceived stream or LM memory cannot tell
the act took any time.

| Pack (file) | Action | Resolves as | Duration comes from | Headless history shows | Looks like 0 s in memory / observation? |
| --- | --- | --- | --- | --- | --- |
| conversation (`systems/conversation/src/action.rs`) | `talk` | Instant: `spoke` (+ `conversation-started` after a 300 s gap) | nothing; the 300 s `gap` is silence between lines, not a line length | `spoke` at one instant; a 92-byte reply 1–3 s after the line it answers | **Yes** |
| economy (`systems/economy/src/action.rs`) | `buy` | Instant: `sold`, `money-transferred`, `items-transferred` at one `at` | nothing | a sale at one instant | **Yes** |
| economy | `list-for-sale`, `set-price`, `withdraw` | Instant: `listed`, `price-set`, `withdrawn` | nothing | one instant each | Yes |
| economy (`systems/economy/src/haggle.rs`) | `propose-price`, `accept-proposal`, `decline-proposal`, `withdraw-proposal` | Instant; the *proposal* has a validity window (`PROPOSAL_VALID_FOR` 900 s, `proposal.rs`) | the window is an offer's lifetime, not the act | one instant each | Yes (spoken bargaining with no extent) |
| consumption (`systems/consumption/src/action.rs`) | `eat`, `drink` | Instant: `items-consumed` / `portion-used` | nothing | a meal at one instant (114 `items-consumed` in 2 days, each 0 s) | **Yes** |
| item-transfer (`action.rs`, `hands.rs`) | `give`, `pick-up`, `put-down` | Instant: `items-transferred` … | nothing | one instant | Yes |
| posture (`systems/posture/src/action.rs`) | `sit`, `stand` | Instant: `sat-down` / `stood-up`; the *seated state* is a component with an extent | nothing for the act; the sitting lasts from `sat-down` to `stood-up` | posture changes at instants; the seated interval is complete | The act yes; the sitting no |
| group-activity (`systems/group-activity/src/action.rs`) | `invite`, `accept-invitation`, `decline-invitation`, `join-group-activity`, `leave-group-activity` | Instant facts; `accept-invitation` starts the `group-activity` **Process** (`process.rs`, `ACTIVITY_LENGTH` 3 600 s, section `activity_length`) | Process: pack data; the invitation itself: none | the activity has an extent (`started` … `ended`); the asking and answering are instants | The activity no; the invitation yes |
| sleep (`systems/sleep/src/action.rs`) | `sleep`, `sleep-until` | **Process** `sleep` (`process.rs`), alarm = now + `for` / `at` | the payload, bounded by section `shortest_minutes … longest_minutes` | `fell-asleep` … `woke` (`caused_by process`) | No |
| sleep | `wake` | Instant: ends the Process (`woke`, `reason: asked`) | — | one instant | No: it is the end of an interval |
| fishing (external `acme-fishing`, `src/action.rs`, `src/process.rs`) | `fish` | **Process** `catch` (`system.rs`: now + spot minutes) | the spot's authored minutes | `fishing-started` … `fishing-ended` (angler only, `ARC-173`) | No |
| movement (`systems/movement/src/action.rs`) | `walk-to` | Instant `walk-started`; creates the `Walking` component (no Process) | — | the walk's extent is `walk-started` … `walk-ended` | No, but the extent is cadence-made (next row) |
| movement | `walk-step`, `move` | **Paced**: one stride (≤ 1 340 mm / ≤ 2 000 mm) at the request's instant | the sender's cadence: 30 world s headless (`RUN_STEP`), `time_scale` world s per wall second hosted, a keypress for a human (`ARC-281`) | a 20-stride walk spans 600 s headless (0.045 m/s) | No, but walking speed in world time depends on the host |
| bodies (`systems/bodies/src/action.rs`) | `kick`, `throw`, `shove` | Instant; the flight is simulated in sub-steps (`flight.rs`, `rapier.rs`) and lands at the same instant | nothing in world time | `person-shoved`, `object-placed` at one instant | Yes (an object in flight lands at the instant it was thrown) |
| notices (`systems/notices/src/action.rs`) | `publish-notice` | Instant `notice-published`; the *notice* has `valid_for` | the payload's `valid_for` is the notice's lifetime, not the act | one instant | Yes |
| notices | `subscribe`, `unsubscribe` | Instant | — | one instant | n/a (a registration, not a bodily act) |
| price-survey (`systems/price-survey/src/action.rs`) | `survey` | Instant: copies the asks on display into the surveyor's book | nothing | one instant | Yes |
| employment (`systems/employment/src/action.rs`) | `penalize` | Instant: docks wages for an open lateness | nothing | one instant | n/a (an administrative decision; the shift is a Process) |

**Count:** 36 shipped action kinds. 4 start or are a Process (`sleep`, `sleep-until`, `accept-invitation`, `fish`);
`wake` ends one; 3 are paced strides or start a walk (`move`, `walk-step`, `walk-to`). The other **28 occupy zero world
time**, including every social, commercial, eating and posture act a reader of history cares about.

---

## 8. AD-b — execution contract and ledger (meal Process)

**Session:** AD-b implementation (Claude subagent of the primary coordinator), 2026-12-05. Worktree
`/Users/yuema137/mineworld-worktrees/impl-ad-b`, branch `mvp0/pr-ad-b-meal`, base `origin/main @ 963f0ae5` with
`docs/plan-action-duration` (this document, through `ec821012`: AC-AD-4) merged in.

### 8.1 Execution contract

| Item | Contract |
| --- | --- |
| Scope | D-AD-2 only: the `meal` Process in `systems/consumption`, its README, the MODULE_SPEC paragraph (§4.2 needs, after the portion rule, where `eat` is specified), tests, goldens. |
| Owner | `consumption` owns the `meal` Process kind and `meal-ended`. No kernel, contract, client or controller change; no other pack touched. Conversation code is AD-a's. |
| Invariants | Effects (`items-consumed` / `portion-used`, needs' fold) stay at each act's instant and are unchanged. One meal per eater. A later act never shortens a meal. `meal-ended` reaches the eater alone (`Visibility::Participants`, sole participant), not biographical, nothing disclosed to others (`ARC-173`, Q-AD-4). Nothing new is refused. Fine-grained acts stay instants. |
| Lengths | Compiled defaults `MEAL_LENGTH` 1 200 s (food), `DRINK_LENGTH` 600 s (drink), Q-AD-3. |
| Persistence | The meal's eater and items live in the kernel-persisted Process state (`MealState`); `started` is the Process record's own `started`. Nothing in pack memory (AC-AD-4, B2). `ConsumptionSystem::VERSION` 2 → 3. |
| Acceptance | AC-AD-1 meal half (every `items-consumed` and `portion-used` inside a meal interval), AC-AD-2, AC-AD-3, AC-AD-4 meal half; mutation check; goldens re-recorded once with reason lines. |
| Validation | Affected test binaries only (`-p mineworld-consumption`, the CLI goldens tests that move), fmt + clippy on the touched crate; CI on the exact head is the gate. |

### 8.2 Bounded details resolved in execution

- **BD-AD-b-1 — "extends it to `at + length`".** The new end is `max(current end, at + length of this act)`. A drink
  10 min into a food meal therefore does not pull the 20-min end in; food after a drink pushes the end to the bite +
  20 min. A Process that is only rescheduled when the end moves out; the kernel ignores the superseded wake.
- **BD-AD-b-2 — Start point.** The meal starts or extends in `resolve` of an accepted `eat`/`drink`, whichever of
  `items-consumed` or `portion-used` the act states (red-team M1), as group-activity starts its Process in
  `resolve`. Replay re-executes the dispatch, so the Process is reproduced (AC-AD-2).
- **BD-AD-b-3 — `items` and portions (red-team M1).** `meal-ended.items` lists the item (kind) of every act in
  order, duplicates kept: a portion contributes its unit's kind once per bite, with no `of`/`left` (those stay on
  inventory's `portion-used`). Proposed one-line wording for §3.2 if the coordinator wants it in the design:
  "`items` is the kind of every eat/drink in order, one entry per act, a portion counting as its kind."
- **BD-AD-b-4 — Lookup.** A person's running meal is found by scanning the running Processes for kind `meal` with
  participants `[person]` (the pattern of `server/src/runtime/advance/town.rs` `resting_of`); no new component, so
  `consumption` still owns no component and discloses nothing.
- **BD-AD-b-5 — Interruption.** Default (`interrupt` leaves it running); the meal is not ended by leaving a place,
  as §3.2 says.

### 8.3 Ledger

| # | Commit | Implementation | Deterministic validation | LLM logic review |
| --- | --- | --- | --- | --- |
| 1 | `2c32ba15` `feat(consumption): a meal is a meal Process ending in meal-ended` | [x] `src/meal.rs` (new, 170 lines), `system.rs` resolve/wake, `codec.rs`, `lib.rs`, README, MODULE_SPEC §4.2 | [x] `cargo test -p mineworld-consumption` all binaries PASS (meal 3/3, eat, paced, needs_* incl. restart); fmt, `clippy --all-targets -D warnings` clean | [x] §8.5 |
| 2 | `498be28d` `test(goldens): re-record the CLI fixtures for the meal Process` | [x] pre-n2 `run-seed-7-days-2.txt`, posture_life Market Town + Lakeside, Lakeside `doorways-only-30d-seed7.txt`, each with its reason | [x] `sleep_until`, `posture_life`, `lakeside_bodies::without_bodies_only_the_doorways_moved` PASS on the new files; posture-withheld independence check PASS; withheld-offer build identical to unmodified | [x] every moved line is a `meal-ended` count or a day line moved by exactly the meal ends |
| 3 | `test(baselines): re-record scripts/baselines.txt for the meal Process` | [x] lakeside and market-town sections, one AD-b reason line each | [x] `ci_parity.py record --profile long` of `2c32ba15` (Darwin/arm64, 3 010 s); `baseline check` before: FAIL on lakeside and market-town only (bodies-yard, social-cafe PASS: AC-AD-3); after `baseline write`: PASS | [x] every summary is +1 line (`facts meal-ended`); no number edited by hand |

### 8.4 Review dispositions (red-team `_reviews/669-20261205.md`)

- **B2 (HIGH)** — addressed: state in Process state, `SystemVersion` 3, AC-AD-4 test
  `tests/meal.rs::a_world_stopped_mid_meal_and_resumed_ends_the_meal_with_its_whole_extent` (SQLite save, drop,
  `PersistentWorld::resume`, the meal survives and ends with `started` and all items; facts byte-equal to the
  uninterrupted run).
- **M1** — addressed: BD-AD-b-2, BD-AD-b-3; the restart test eats by the portion (`portion-used`) on both sides of
  the restart.
- **M3** — addressed in the goldens commit: the posture_life fixtures (with the posture-withheld independence check)
  and the pre-n2 `run-seed-7-days-2.txt` (withheld-offer method, SOURCE.md) besides `scripts/baselines.txt`. Whichever
  of AD-a / AD-b merges second re-records all of them.
- **B1, M2** — AD-a's; not touched here. **L1** — no motivated-run counts are added to AD-b's goldens.

### 8.5 Evidence and review (AD-b)

**AC-AD-1 (meal half), Market Town headless, 2 days, local debug build of `2c32ba15`.** `mineworld run
worlds/market-town --headless --seed {7,11} --days 2 --save <scratch>`, then for every person `mineworld perceived
… --json` checked by a scratch script (each `items-consumed` / `portion-used` lies in `[started, at)` of one of that
person's `meal-ended` and is in its `items`; the item counts match; every `meal-ended` has the eater as sole
participant):

```text
seed 7   acts 73 (items-consumed 24, portion-used 49)  meals 67  acts in a meal still open at the end 0  violations 0
seed 11  acts 75 (items-consumed 22, portion-used 53)  meals 71  acts in a meal still open at the end 0  violations 0
```

Before / after (Alice, seed 7, `mineworld perceived … --person alice`):

```text
before (main build a9cc944d, 1 day)              after (2c32ba15, 2 days)
640  27900 items-consumed  action:336            709  28800 items-consumed  action:390
671  28800 items-consumed  action:355            787  29400 meal-ended      process:23   (a drink: 10 min)
1101 39600 items-consumed  action:655            975  34200 items-consumed  action:577
2654 60300 items-consumed  action:1809           1014 34800 meal-ended      process:27
                                                 2065 55800 items-consumed  action:1345
                                                 2103 57000 meal-ended      process:34   (food: 20 min)
```

`meal-ended` payload, e.g. `{"items":[{"entity":"29","entity_type":"item"}],"person":{"entity":"10",…},"started":28800}`.
The seed-7 2-day summary differs from the base only by `facts meal-ended 67` and day lines that move by exactly those
67 facts and their advance rows: no decision moved.

**AC-AD-2.** `mineworld replay worlds/market-town --save …`: seed 7 5 301 revisions, 7 365 facts and 4 snapshots
reproduced byte for byte; seed 11 5 288 / 7 329 / 4. Neither run ends with an open meal (nobody eats at midnight);
an open meal across save/restore is covered by AC-AD-4's test, whose resume re-executes the journal.

**AC-AD-3.** The long record's `baseline check` against the base's `scripts/baselines.txt`: bodies-yard and social-cafe keep every key; only lakeside and market-town move. PASS.

**AC-AD-4.** `systems/consumption/tests/meal.rs::a_world_stopped_mid_meal_and_resumed_ends_the_meal_with_its_whole_extent`:
SQLite save, a portion of a loaf at 05:00 (`portion-used`), stop at 05:10 (meal running, end 05:20), drop, resume,
the meal is still there; another portion at 05:15 (end → 05:35), water at 05:30 (end → 05:40); `meal-ended` at 05:40
with `started` 05:00 and `items` [loaf, loaf, water]; the resumed world's facts equal the uninterrupted world's byte
for byte. PASS.

**Mutation checks.** (a) the meal is never extended (`reschedule_process` skipped): `meal::a_meal_starts_…` and
`meal::a_world_stopped_mid_meal_…` FAIL by name. (b) the meal never ends (`finish` reschedules to no end and states
nothing): all three `meal` tests FAIL by name. Both reverted; 3/3 PASS.

**Review (debt, boundaries, sizes).**
- Boundaries: the Process kind, its state and `meal-ended` are `consumption`'s; no other pack, no kernel, contract,
  client or controller file changed. Inventory's facts and needs' fold are untouched (effects at each act's instant).
- `ARC-173`: `meal-ended` is `Visibility::Participants` with the eater alone; `consumption` still discloses no
  component. Perceived streams of others carry nothing about a meal (checked by the scratch script: every
  `meal-ended` a person perceives is their own).
- Sizes: `meal.rs` 170 lines, longest function `partake` 35 lines; `system.rs` 131 → 147; `tests/meal.rs` 308. No new
  debt; no threshold crossed.
- Lookup is a scan of the running Processes (one per eater at most, a few dozen in a town); a component index would
  add an owned component for no measured need (BD-AD-b-4). Reconsider if a world runs thousands of eaters.
- Robustness: a Process whose state does not decode is an explicit `ProcessNotRunning` error, as sleep does; a
  superseded wake is ignored by the kernel.

**Merge order (M3, L1).** #600's fix and AD-a move the same Market Town keys and fixtures. Whichever merges after
AD-b re-records all of them (`scripts/baselines.txt` long record; pre-n2 by the withheld-offer method; posture_life with
the posture-withheld check; Lakeside doorways-only); if AD-b merges after them, it does so itself before merge.
