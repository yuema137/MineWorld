# PR SA: scheduled acts in decision lists

**Lifecycle:** DRAFT (design only; nothing is built until the operator freezes it). Requested by the coordinator on
2026-12-09 for T2 (#766: news seeded through the in-world notices inbox). Scope changed the same day after the red
team's #798 review: build one shared capability, not a one-off `announcer` model.
**Base:** `origin/main` at the docs PR's base. Worktree `/Users/yuema137/mineworld-worktrees/plan-announcer`.
**Binding:** `MODULE_SPEC.md` §§4.1, 5 (decision lists, installed models); `ARC-33`/`ARC-85` (the installed list);
`ARC-84` (resolved decisions); `ARC-115`/`ARC-116`/`ARC-117` (notices, the price clerk); `ARC-183` (one seat, many
backends); `ARC-27` (`run`'s lattice and resume rule); `ARC-383` (lockstep); INV-1 (controllers propose, the world
decides); the realism rule (information reaches people through the world, not through their persona).

## 1. Why

T2 needs news to reach residents the way news does: someone in the world posts it, and the people who follow that
topic read it in their notice inbox. Today nothing posts a given text at a given time. `price-reporter` posts price
lines only. No model takes a written line. `run` cannot inject actions, by design: actions come from seats.

The coming `messages` pack (#798) has the same need: send a given message at a given time, for example a manager's
note at the start of a shift. And an LM seat should be able to carry the same schedule as a rule seat.

So this PR adds **scheduled acts**: a seat's decision list may carry acts that seat performs at set world instants,
through the world's own offers and judgement, on top of whatever decides the rest of its day.

**Realism.** The reference case is a station clerk who posts the morning's service announcement on the `rail`
board at 07:30. That is a Person in a seat, doing an act the world offers to people who may post on that topic. The
world judges it: topic, publisher, validity, daily limit. The world records it as `notice-published`, and it reaches
readers through their subscriptions. Nothing is placed in anyone's persona or memory directly.

## 2. Audit

- **Notices** (`systems/notices`): `publish-notice { topic, body, valid_for }`. The body is `Prices` or
  `Text(1 … 280 bytes, no control character)`.
  - The offer is made with no target, and **incomplete**, to a living person who publishes some topic
    (`system.rs` `offers`). A generic controller therefore never posts at random.
  - The judgement (`judge.rs` `judge_publish`) checks, in order: the topic is declared (`unknown-topic`); I am one of
    its publishers (`PermissionDenied`); the body kind is the topic's; `valid_for` is within the topic's own bounds
    (`validity-out-of-range`, inside 60 s … 30 days); and the per-day limit (`over-daily-limit`).
  - A publisher is disclosed its own `notice-board`: the notices current now on the topics it publishes or
    subscribes to, each with its topic, publisher, body and validity.
- **`price-reporter`** (`cognition/price-reporter`) is the precedent:
  - It is a stateless, float-free band in front of `rule`: when a slot lies in `(t − pace, t]` and `publish-notice`
    is offered, it publishes; otherwise it falls back to `rule`.
  - A refused publish is journaled by the world and not retried within its slot (SD-S31d-3).
  - Its slots come from `rule_controller::price::slots::publish_due`, in absolute world seconds.
- **Hosts:**
  - `run` consults seat `k` on the lattice `genesis + k + m·pace` (and on strides while walking). On resume it starts
    at `now + 1` when the save's head is a request (`run.rs` `Begun::new`).
  - Since MA-3b, `run --cognition` hosts external seats in lockstep, and the LM seat's consults run in Python.
- **Model composition:** a decision model is a leaf. `price-reporter` hard-codes `rule` as its fallback. There is no
  way today to put a band in front of an arbitrary model.

## 3. Options

| | (A) A decision-list layer over any model | (B) Its own Controller Pack (`scheduled`, fallback by name) |
| --- | --- | --- |
| Where | `scheduled:` beside a seat's model in `decisions.yaml`; applied by the decision crate to whatever model resolves for the seat | `models: { scheduled: { parameters: { acts: […], then: rule } } }`; the pack delegates to a named in-process model |
| Rule and motivated seats | yes | yes, by depending on each fallback crate |
| LM seats | yes: the schedule travels in `decisions --json`, and the LM controller applies it before a consult (one Python implementation, held to the Rust one by shared vectors) | no: an external model cannot be a fallback inside an in-process pack |
| What changes | `mineworld-decision` (schema, resolve, a combinator); hosts unchanged (they already drive `SeatModel`); the LM controller (read the schedule, one band before triggers) | a new pack and one line in `cognition/installed`; the pack has to learn every model it may delegate to |
| Kernel, contracts, systems | none | none |
| Determinism | the combinator is a pure function of (schedule, observation, pace); the template test covers every installed model with an empty schedule, and new tests cover a non-empty one | the same, for the pack only |

**Recommendation: (A).** It is the only option that serves the LM seat, which T2's treated residents and #798's
senders may be. It keeps "what a seat does at 07:30" in the same file and place as "which model drives the seat", and
it adds no model-to-model coupling. The cost is a Python mirror of about 150 lines in the LM controller. The same
vector file is checked by both languages, so the two cannot drift.

## 4. Design (option A)

### 4.1 The decision-list schema

```yaml
scheduled:
  - seat: clerk                       # a seat of the roster
    acts:
      - { day: 19742, at: "07:30", act: publish-notice, topic: rail,
          text: "The 08:10 to the coast is cancelled.", valid_for_minutes: 240, retry_minutes: 60 }
      - { day: 19743, at: "08:00", act: send-message, to: alice, text: "…", retry_minutes: 30 }   # after #798
```

- **`day`:** the absolute world day, `world_at // 86 400`. This is the same day the MA-3a world-day budgets and
  memory use. A pack's `begins:` instant gives the first day of its runs, and `mineworld decisions` prints each act's
  instant as `day D HH:MM`, so an author can check it. Using days since genesis instead would need the world's
  genesis inside a pure model, which the decision crate does not have (Q-SA-1).
- **`at`:** `HH:MM`, 00:00 … 23:59. The act's instant is `P = day·86 400 + at` in seconds.
- **`act`:** a closed set of act adapters, named by action type:
  - `publish-notice`: requires `topic`, `text` (1 … 280 UTF-8 bytes, no control character, the notices pack's own
    bound) and `valid_for_minutes` (1 … 43 200).
  - `send-message`: added with #798, with fields from that pack's own types.
  - Each adapter builds its request from the pack's published types, as `price-reporter` builds `PublishNotice`.
    Nothing is decoded as free JSON.
- **`retry_minutes`:** 0 … 1 440, default 0. How long after `P` the act may still fire if it could not fire at
  first. For `publish-notice` it must be less than `valid_for_minutes` (see §4.2).
- **Refused when the list is read,** naming file, line and column as decision lists already do:
  - an unknown `act`; an unknown or duplicate key;
  - a missing field;
  - a value out of bounds;
  - a text over its byte bound or holding a control character;
  - a malformed `at`, or `day` outside the u32 range;
  - a seat not in the roster;
  - two acts of one seat with the same instant;
  - two `publish-notice` acts of one seat with the same `(topic, text)` whose firing windows overlap.
- **Not refusable when the list is read,** because the decision list does not see the world's configuration:
  - **an unknown topic, or a seat that may not publish it.** The world refuses those when the act fires. The refusal
    is journaled with its code (`unknown-topic`, `PermissionDenied`) and appears in `run`'s summary as
    `requests publish-notice rejected …`.
  - **a "past" act**, one whose instant lies before the run starts or resumes. It is simply never consulted.
    `mineworld decisions` marks an act whose instant is before the pack's `begins` as `(before the world begins)`,
    as a warning, not an error.

### 4.2 When an act fires

At a consult at `t` with pace `p` (lattice consults only, never a walk stride), the scheduled band runs **before**
the seat's model:

1. Collect the seat's acts with `P ≤ t` and `t − P < p + 60·retry_minutes`, that is, the first consult at or after
   `P`, and later ones inside the retry window. For `publish-notice`, the window is cut further so that
   `t < P + 60·valid_for_minutes`: any copy posted earlier in the window is then still current, and so visible in
   the check in step 3.
2. Take the earliest by `(P, list order)`.
3. **Done already?** For `publish-notice`: the seat's own disclosed `notice-board` holds a current notice on that
   topic, by this seat, with this exact text. If so, the act counts as done, and the next due act is tried. For
   `send-message`, the equivalent is the seat's own sent record, defined with #798.
4. **Offered?** The act's offer must be available in this observation (`publish-notice` with no target). If it is,
   the band returns the request. If not, it returns nothing for this act, and the seat's model decides as usual.
5. With nothing due, offered and not done, the seat's model decides, unchanged. A seat with an empty schedule decides
   exactly as before.

**Exactly once, and restart-safe.** "Done" is read from the world (the board), never from controller state, so:
- a post made at one consult is seen as done at every later consult in its window, whether in the same process or
  after a restart;
- `run`'s resume rule (head request → `now + 1`) means the posting consult itself is never repeated;
- under lockstep, a resumed step at the same instant also reads the board, which already holds the post.
- **The world's daily limit still applies, but it cannot cause a second post:** a duplicate inside the window is
  prevented by the board check before it reaches the world.

**If the act is not offered** (the clerk is asleep, gone, or not a publisher at that instant):
- it is tried again at every consult inside its retry window, and fires at the first consult where it is offered;
- once the window ends unfired, it is skipped: the seat's model decides and the act never fires.
- The skip is named. The decision crate is pure and writes nothing, so the record is derived, not logged:
  - `mineworld decisions --schedule-report SAVE` (new) lists each scheduled act with its outcome, read from the save:
    `fired at <instant>` (the matching `notice-published` fact caused by the seat's request), `refused <code>` (the
    journaled rejection), or `not offered in its window`.
  - The T2 harness reads that report. A study can therefore never mistake a missing post for a quiet day.
- A refused post, such as an unknown topic, is **not** retried within its window. The world's refusal is final for
  that act, as `price-reporter` does (SD-S31d-3). This is decided from the journal; the band itself never sees a
  refusal. The board shows no post, so retries would repeat the same refusal. **Rule:** before firing, the band also
  checks the seat's own disclosed refusal of this act, if the notices pack discloses one. If it does not, the
  repeated refusal is bounded by the window divided by the pace, journaled each time, and reported once per act by
  the schedule report (Q-SA-3).

### 4.3 The LM seat

- `mineworld decisions --json` carries each seat's `scheduled` list. The format number goes up, and the LM
  controller's reader takes the new format.
- At each step (lockstep) or observation (hosted), the LM seat runs the same band before its trigger detection,
  with the same window and the same board check, and submits the act.
- A fired act is logged as a decision record of kind `scheduled`: the act, its instant, the answer. It is not a
  consult and calls no model.
- **Hosted, the window is on world time read from observations.** Cadence differs from `run`'s lattice, but "done" is
  read from the board, so the act still fires once.
- **Shared vectors:** `cognition/decision/tests/scheduled_vectors.json` lists observations, pace and schedule, with
  the expected request or none. The Rust tests and the Python tests both read it.

### 4.4 Say-a-line (`talk` with written words): left out

No repository rule forbids a written spoken line; I found none. But it is the weakest case for realism: a person
saying a fixed sentence at 09:00 regardless of who is there. Its "done" record would also have to be the seat's own
`spoke` fact. This PR leaves it out, and Q-SA-2 asks the operator. If it is wanted, it is one more adapter:
`talk { to, text }` fires only when `talk` is offered to that person, and "done" is a `spoke` fact by the seat with
that text since `P`.

### 4.5 Determinism and replay

- **The band** is a pure function of (schedule, observation, pace): no state, no float, no clock.
  - `run`'s history stays a function of the pack, seed, decision list (now with its schedule), age and code.
  - `mineworld replay` re-executes the journal; scheduled acts are ordinary journaled requests.
  - Under lockstep, the LM seat's band fires from the same observation, so record and replay agree.
- **The template test** (`tools/cli/tests/decision_models.rs`) still runs every installed model with an empty
  schedule, so it pins that the layer changes nothing by default. A new test runs a world with a schedule twice and
  across a kill-and-resume.

## 5. Commit plan

- **C1. Schema and resolve** (`cognition/decision`):
  - Work: the `scheduled` section, the act adapters, every refusal of §4.1, the resolved schedule per seat, and
    `decisions --json`'s new format.
  - Validation: one read test per refusal; the JSON round trip.
- **C2. The band:**
  - Work: `Scheduled<'_>` wraps a seat's `SeatModel`, and `resolve` applies it to seats with acts.
  - Validation: unit tests on the firing rules (window, earliest, board done, not offered, valid_for cut) against
    the shared vectors.
- **C3. The schedule report:** `mineworld decisions --schedule-report SAVE`. Fired, refused and not-offered acts each
  read from a real save.
- **C4. The LM seat:**
  - Work: the reader, the band in both seats, and the `scheduled` log records.
  - Validation: the vectors in Python; a lockstep run with a scheduled post, record then replay identical.
- **C5. Docs:** MODULE_SPEC §4.1; the decisions reference regenerated; a T2 example.

**Tests across the stage:**
1. A world whose notices are configured (the `tests/notices.rs` scratch copy of social-cafe), with the clerk scheduled
   to post at a set instant:
   - exactly one `notice-published` is caused by the clerk's request at the first lattice consult at or after `P`;
   - its subscribers' `mineworld perceived` streams contain it.
2. The same run killed right after the posting consult and resumed: still exactly one post.
3. The clerk asleep at `P` and awake inside the retry window: it posts at the first consult after waking. Asleep
   through the whole window: no post, and the report says `not offered in its window`.
4. An undeclared topic: a journaled `unknown-topic`, and the report says `refused unknown-topic`.
5. An empty schedule: every history unchanged (template test, Check 9).

**Mutants:**
- drop the board check (a second post appears in test 2);
- `t − P < p` without the retry window (test 3 fails);
- the window not cut at `valid_for` (a vector with a short validity posts twice);
- the band running on strides (the vectors fail);
- the LM band skipping the board check (the lockstep test posts twice after a resume).

## 6. Open questions for the operator

| Id | Question | Recommendation |
| --- | --- | --- |
| Q-SA-1 | `day` as the absolute world day (`world_at // 86 400`), or as days since the world's genesis? | **Absolute**, as world-day budgets and memory use it. `mineworld decisions` prints each act's day and time for checking. |
| Q-SA-2 | Include say-a-line (`talk` with written words)? | **No, not in this PR.** Notices and messages carry information realistically; a written spoken line is the weakest realism case. Add later as one adapter if a study needs it. |
| Q-SA-3 | A refused act retried within its window, or final at the first refusal? | **Final**, as `price-reporter` does, if the notices pack's disclosure lets the band see its own refusal. Otherwise bounded retries, reported once. |
| Q-SA-4 | Option (A) layer, or (B) own pack? | **(A)**: it serves LM seats, and adds no model-to-model coupling. |

## 7. Option note for Q-T2-1(b): residents relay what they read

**The idea.** A `rule` or `motivated` resident who reads a notice in its inbox sometimes passes it on in speech:
`"I read on rail: The 08:10 to the coast is cancelled."` News then spreads through the world by word of mouth too,
with no model.

- **Owner:** `cognition/rule-controller`, as a helper (`relay`) beside its other social helpers. `motivated` builds its
  options from `rule`'s helpers already (`options.rs`), so it gets relaying as one more option (about 40 lines). The data is already disclosed to the reader: its own `notice-board`.
- **Change:**
  - A new branch of rule's social band, used only when talk is offered to someone present and the board holds a
    notice the reader has not yet relayed. "Relayed" is read from the reader's own `spoke` facts, so no state is
    needed.
  - It draws `relay_permille` from the existing seeded draw.
  - The utterance is `"I read on <topic>: <text>"`, cut to the talk pack's bound.
- **Default behaviour preserved:** a new parameter `relay_permille` (0 … 1 000, **default 0**), so every existing
  world's history, fingerprint and golden is unchanged. A T2 world sets it.
- **Size:** about 120–180 lines in `rule-controller`, plus tests: relays at the set rate, never relays twice, a
  notice off the board is not relayed, and default 0 is byte-identical. One parameter added to the decisions
  reference. No system, kernel or contract change. About one PR.
- **Interaction with scheduled acts:** independent. Scheduled acts put the news into the world; relaying spreads it
  among rule residents. An LM resident relays, or not, by its own choice from what its prompt shows.
