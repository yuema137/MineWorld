# PR SA: scheduled acts in decision lists

**Lifecycle:** `DESIGN FROZEN 2026-12-09` (operator: "定稿，开始实现", "finalised, start implementing"; every question of
§6 answered as recommended, and Q-T2-1(b) as in §7). Revision r3 (red team 799 R1, R2, N1, N2, N3 addressed; r3 passed).
Scope, invariants and acceptance are frozen; the execution contract (§8), progress, evidence and bounded discoveries
stay writable. Implementation starts in a fresh session. Requested by the coordinator on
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
| What changes | a new `cognition/scheduled` crate (adapters and combinator, §4.3b); `mineworld-decision` (generic schema, act catalog); `cognition/installed` (act lines); hosts wrap a seat's model; the LM controller (read the schedule, one band before triggers) | a new pack and one line in `cognition/installed`; the pack has to learn every model it may delegate to |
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
          text: "The 08:10 to the coast is cancelled.", valid_for_minutes: 240, window_minutes: 60 }
      - { day: 19743, at: "08:00", act: send-message, to: alice, text: "…", window_minutes: 30 }   # after #798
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
- **`window_minutes`:** 15 … 1 440, default 60. The act may fire at a lattice consult `t` with `P ≤ t ≤ P + W`,
  `W = 60·window_minutes`. For `publish-notice` it must be less than `valid_for_minutes`, so any copy posted earlier in
  the window is still current at every later consult in it (§4.2). The window is fixed, independent of the pace, so the
  read-time overlap refusal below is exact. `run` refuses at start, by name, a `--pace` longer than the shortest window
  of any scheduled act (no lattice consult could fall in it); the hosted LM seat has no lattice (§4.3).
- **Refused when the list is read,** naming file, line and column as decision lists already do:
  - an unknown `act`; an unknown or duplicate key;
  - a missing field;
  - a value out of bounds;
  - a text over its byte bound or holding a control character;
  - a malformed `at`, or `day` outside the u32 range;
  - a seat not in the roster;
  - two acts of one seat with the same instant;
  - two `publish-notice` acts of one seat on the same **topic**, whatever their text, whose firing windows
    `[P, P + W]` overlap (red team 799 R1(a)). The board keeps only the newest notice of
    each (topic, publisher) (`notices` `board.rs`, SD-S31b-2), so a second act on that topic inside the first's
    window would supersede it, and the two could alternate.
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

1. Collect the seat's acts with `P ≤ t ≤ P + W`: the first consult at or after `P`, and later ones inside the
   window. Because `W < 60·valid_for_minutes`, a copy posted earlier in the window is still current, and so visible to
   the check in step 3. The edges are inclusive at both ends (`t = P` fires; `t = P + W` still fires; `P + W + 1` does
   not).
2. Take the earliest by `(P, list order)`.
3. **Done already?** For `publish-notice`: the seat's own disclosed `notice-board` holds a current notice on that
   topic, by this seat, with this exact text, **issued at or after `P`** (red team 799 R1(b)). Without that last
   clause, an act repeating an earlier act's text would find the earlier notice current, count itself done and never
   fire. If the condition holds, the act counts as done, and the next due act is tried. **An observation without a
   `notice-board` record** (nothing current on the seat's topics) means not done. For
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
- it is tried again at every consult inside its window, and fires at the first consult where it is offered;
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
- **Hosted (red team 799 R2): pending until the world answers or the board shows it. Recommended over restricting
  scheduled acts to lockstep,** because #798's senders and an operator's hosted LM seats need them too.
  - Hosted observations arrive asynchronously. An observation computed before the post was dispatched can arrive
    after the submit, show no notice, and would make the band submit again.
  - The Python band therefore keeps, per act, `pending`: set when it submits the act. While pending, it never submits
    that act again. It clears `pending` when the answer is a refusal (the act is then final, Q-SA-3), and once an
    accepted answer's action id is reflected in an observation (`acted_through ≥ that id`, the SDK's existing marker)
    that shows the notice. Only observations with `acted_through` at or past the act's action id are used for its
    "done" check, so a stale observation can never trigger a resubmit.
  - **A submit that fails or goes unanswered** (red team 799 N3) must not leave the act pending until a restart. The
    SDK raises `AnswerLost` when the connection carrying a submit ends before its answer, and `NotConnected` when
    nothing was sent. The band also stops waiting after `SCHEDULED_ANSWER_S = 30` wall seconds without an answer
    (a hosted answer normally takes milliseconds). In each case `pending` is cleared and the board check decides, but
    only on an observation that cannot predate the submit's dispatch:
    - after `AnswerLost` or `NotConnected`, an observation from a later connection (the SDK's connection number);
    - after the 30 s timeout, an observation received after the timeout ends.
    If that observation shows the notice (issued at or after `P`), the act is done; if not, it fires again inside its
    window. A duplicate is then possible only if the server took more than 30 s to dispatch the first submit; the
    world's own record would show it, and the schedule report lists every `notice-published` an act caused, so it
    is never silent. The timeout is wall time, but it only decides when to look again; what the seat does is still
    decided by the board.  - This is per-process state, but reconstructible: after a restart, the board check (issued at or after `P`) covers
    a post already made, and a submit whose answer was lost is either on the board or not in the world.
  - In-process seats need no `pending`: `run` and the server's in-server controller observe, decide and dispatch
    in one synchronous step, so the next observation always reflects the post.
  - Hosted, there is no lattice: the band runs at each observation, and the window is world time from observations.
  - Under lockstep, dispatch is synchronous and the next step's observation already reflects the post; `pending`
    is still kept, and is simply cleared within the step.
- **Shared vectors** (`cognition/scheduled/tests/vectors.json`): each case is a schedule, a pace, a sequence of
  observations (with `acted_through` where it matters) and the expected request or none at each. The Rust tests and the
  Python tests both read it. The cases (red team 799 N2):
  - window edges: `t = P` fires; `t = P + W` fires; `t = P + W + 1` does not; `t = P − 1` does not;
  - the validity edge: `W = 60·valid_for_minutes − 60` accepted at read, `W = 60·valid_for_minutes` refused;
  - done: a current notice by this seat on this topic with this text issued at `P` or later counts; the same text
    issued before `P` does not (R1(b)); a different text on the topic does not;
  - two acts on one topic with overlapping windows refused at read (R1(a)); with adjacent windows accepted;
  - an observation with no `notice-board` record: not done;
  - not offered: nothing, then fired at the first offered consult inside the window;
  - delayed observation (R2): after a submit, an observation with `acted_through` before the act's id and no notice
    yields nothing (pending), not a second request;
  - unanswered submit (N3): after a submit with no answer within 30 s, an observation received after the timeout
    that shows the notice issued at or after `P` yields nothing (done); one without it yields the request again;
    an observation received before the timeout yields nothing (still pending);
  - a walk stride (`run`): the band does not run.

### 4.3b Where the code lives (red team 799 N1)

The firing band is runtime controller behaviour, and the act adapters depend on System Packs' published types
(`mineworld-notices` now, `messages` later). `mineworld-decision` resolves configuration and must not depend on
System Packs, so the band does **not** go there:
- **`cognition/scheduled`** (new crate `mineworld-scheduled`): the act adapters (each parses and bounds its own
  fields, builds its request from its pack's types, and says how "done" reads from the observation), and the
  `Scheduled` combinator that wraps a seat's `SeatModel`.
- **`mineworld-decision`**: the `scheduled` section is read generically (a seat, and per act `day`, `at`,
  `window_minutes`, `act` and the act's own fields as a block), and each block is handed to an **act catalog** for
  checking, in the same way model parameter blocks are handed to the model catalog. The catalog is provided by
  `cognition/installed`, which lists the build's act adapters beside its models (one line per act).
- **The hosts** wrap a seat's resolved model with `Scheduled` when it has acts; nothing else in them changes.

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

- **C1. Schema, catalog and adapters** (`cognition/decision`, new `cognition/scheduled`, `cognition/installed`):
  - Work: the generic `scheduled` section, the act catalog, the `publish-notice` adapter, every refusal of §4.1, the
    resolved schedule per seat, and `decisions --json`'s new format.
  - Validation: one read test per refusal; the JSON round trip.
- **C2. The band:**
  - Work: `Scheduled` (in `cognition/scheduled`) wraps a seat's `SeatModel`; the hosts apply it to seats with acts;
    `run` refuses a `--pace` longer than the shortest window.
  - Validation: the shared vectors (§4.3) in Rust.
- **C3. The schedule report:** `mineworld decisions --schedule-report SAVE`. Fired, refused and not-offered acts each
  read from a real save.
- **C4. The LM seat:**
  - Work: the reader, the band in both seats, and the `scheduled` log records.
  - Validation: the vectors in Python; a hosted seat test with a delayed observation (a stale observation after the
    submit yields no second submit; the post appears once); a lockstep run with a scheduled post, record then replay
    identical.
- **C5. Docs:** MODULE_SPEC §4.1; the decisions reference regenerated; a T2 example.

**Tests across the stage:**
1. A world whose notices are configured (the `tests/notices.rs` scratch copy of social-cafe), with the clerk scheduled
   to post at a set instant:
   - exactly one `notice-published` is caused by the clerk's request at the first lattice consult at or after `P`;
   - its subscribers' `mineworld perceived` streams contain it.
2. The same run killed right after the posting consult and resumed: still exactly one post.
3. The clerk asleep at `P` and awake inside the window: it posts at the first consult after waking. Asleep
   through the whole window: no post, and the report says `not offered in its window`.
4. An undeclared topic: a journaled `unknown-topic`, and the report says `refused unknown-topic`.
5. An empty schedule: every history unchanged (template test, Check 9).

**Mutants:**
- drop the board check (a second post appears in test 2);
- only the first consult at or after `P` considered, without the window (test 3 fails);
- the read-time `W < valid_for` refusal dropped (the validity-edge vector is accepted);
- "done" without `issued_at ≥ P` (the R1(b) vector counts an old notice as done);
- the per-topic overlap refusal reduced to same text (the R1(a) vector is accepted);
- the Python `pending` dropped, or stale observations used (the delayed-observation vector and the hosted test submit
  twice);
- the band running on strides (the vectors fail);
- the LM band skipping the board check (the lockstep test posts twice after a resume).

## 6. Questions, ruled by the operator on 2026-12-09

All four were answered as recommended. The ruling column is the binding answer.

| Id | Question | Recommendation | Ruling |
| --- | --- | --- | --- |
| Q-SA-1 | `day` as the absolute world day (`world_at // 86 400`), or as days since the world's genesis? | **Absolute**, as world-day budgets and memory use it. `mineworld decisions` prints each act's day and time for checking. | Absolute world day. |
| Q-SA-2 | Include say-a-line (`talk` with written words)? | **No, not in this PR.** Notices and messages carry information realistically; a written spoken line is the weakest realism case. Add later as one adapter if a study needs it. | No say-a-line in this PR. |
| Q-SA-3 | A refused act retried within its window, or final at the first refusal? | **Final**, as `price-reporter` does, if the notices pack's disclosure lets the band see its own refusal. Otherwise bounded retries, reported once. | A refused act is final, and reported (realised as D-SA-1 below). |
| Q-SA-4 | Option (A) layer, or (B) own pack? | **(A)**: it serves LM seats, and adds no model-to-model coupling. | Option (A), a controller layer. |

**D-SA-1 · how Q-SA-3 ("a refused act is final") is realised.** The band itself sees no refusal: observations do not
disclose the journal, and the band is a pure function. So the host supplies the band with the seat's **acts already
submitted**, derived from durable records, and the band never submits such an act again; its outcome is the world's:
- `run` and the server's in-server controller: from the journal, the seat's dispatched `publish-notice` requests
  whose topic and text match an act and whose instant lies in its window (rebuilt on resume, so a resumed run equals
  an uninterrupted one);
- the LM seat: from its own `scheduled` decision-log records (rebuilt when its store opens, as `SaidFrom` is).
A refused act is therefore final: not retried within its window, and listed as `refused <code>` by the schedule
report. The board check stays, as the second guard and as the only one an observation alone can give.

**Q-T2-1(b) ruling (operator, 2026-12-09):** `relay_permille` in `rule`, default 0, as in §7; a study fixes it in its
pre-registration and never tunes it. It is a separate PR from this one.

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
- **Pre-registered, never tuned:** a study fixes `relay_permille` in its pre-registration before any run, with the
  reason for the value; it is not adjusted after looking at results, and every run records it in its decision list
  (the resolved list's digest is in the run header).
- **Default behaviour preserved:** a new parameter `relay_permille` (0 … 1 000, **default 0**), so every existing
  world's history, fingerprint and golden is unchanged. A T2 world sets it.
- **Size:** about 120–180 lines in `rule-controller`, plus tests: relays at the set rate, never relays twice, a
  notice off the board is not relayed, and default 0 is byte-identical. One parameter added to the decisions
  reference. No system, kernel or contract change. About one PR.
- **Interaction with scheduled acts:** independent. Scheduled acts put the news into the world; relaying spreads it
  among rule residents. An LM resident relays, or not, by its own choice from what its prompt shows.

## 8. Execution contract (filled at freeze, 2026-12-09)

```text
PR:                SA "scheduled acts in decision lists"; one implementation PR, fresh session, own worktree under
                   /Users/yuema137/mineworld-worktrees/; branch research-use/pr-sa-scheduled-acts from origin/main
PRIMARY DESIGN:    this document (§§4, 5, 6 rulings, D-SA-1); ledger appended as §9
SCOPE:             cognition/scheduled (new crate: act catalog entry, publish-notice adapter, Scheduled band);
                   cognition/decision (generic `scheduled` section, act catalog, resolved schedule, decisions --json
                   format bump); cognition/installed (one act line); tools/cli (hosts wrap a seat's model; run's
                   --pace check; acts-already-submitted from the journal; `decisions --schedule-report SAVE`);
                   server's in-server controller wrapping only if it already drives SeatModel (no protocol change);
                   cognition/lm-controller (reader of the new format, the band in hosted and lockstep seats,
                   pending with the N3 clearing rule, `scheduled` log records); docs (MODULE_SPEC §4.1, references
                   regenerated, a T2 example). send-message waits for #798; say-a-line is out (Q-SA-2)
NOT TOUCHED:       kernel, contracts, System Packs (notices is read through its published types only), the WebSocket
                   protocol, clients
COMMITS:           C1 schema, catalog, adapter; C2 band, host wrapping, --pace check, acts-already-submitted;
                   C3 schedule report; C4 LM seat (hosted pending + N3, lockstep); C5 docs. Each with implementation,
                   deterministic validation and LLM logic review tracked separately, with evidence, in §9
CHECKS (local,     cargo fmt; cargo clippy -D warnings on the touched crates; cargo test -p mineworld-scheduled,
through slots):    -p mineworld-decision, -p mineworld-installed-models; the new tools/cli tests (scheduled run,
                   kill-and-resume, asleep window, unknown topic, schedule report) and decision_models (template),
                   run, decisions, reference; ruff, ruff format --check, strict pyright on touched Python; the whole
                   cognition/lm-controller test directory with a built binary; the shared vectors in both languages
MUTANTS (each      board check dropped; window reduced to the first consult; W < valid_for refusal dropped; "done"
alone, must fail): without issued_at >= P; per-topic overlap refusal reduced to same text; acts-already-submitted
                   ignored (a refused act retried; a resumed run posts twice); Python pending dropped or stale
                   observations used; N3 clearing never happens (the unanswered vector stays pending forever) or
                   happens on an observation from before the timeout; band run on strides; LM band without the
                   board check (lockstep resume posts twice)
CI:                relevant only: `fast` plus the impact-selected suites (scripts/ci_impact.py); no milestone label;
                   the PR touches tools/cli and cognition, so the CLI's and the lm-controller area's suites run;
                   the full matrix only if the change reaches CI itself
SPENDING:          $0; no live model; no paid API
PUBLICATION:       push the feature branch, open the PR ready for review; never force-push or push main; merge is the
                   coordinator's after review (squash)
STOP CONDITIONS:   a change to a frozen invariant, a public contract beyond the `scheduled` section and the
                   decisions --json format, an ownership boundary, the kernel, the protocol or a System Pack; a test
                   that passes only by widening a bound; any paid model call
DONE:              C1..C5 implemented, validated and reviewed with evidence; every test of §5 and every mutant above
                   shown; the PR open with CI on its exact head tracked
```

## 9. Implementation ledger (live)

**Session:** implementation session, 2026-12-09. Worktree `/Users/yuema137/mineworld-worktrees/impl-sa-scheduled`, branch
`research-use/pr-sa-scheduled-acts` from `origin/main` `e40c664a1`, with #799's design branch (`255265d7a`) merged in
(`f8b1ad9c3`) because it was not yet on main. **PR #807.** Lifecycle: **READY FOR OPERATOR REVIEW — red team
PASS-WITH-NITS (`_reviews/807-20261209.md`), nits N1–N4 addressed in §9.13; awaiting CI on the final head and the
coordinator's merge. Implementation context CLOSED / AWAITING OPERATOR ACTION.** Endpoint authority: implementation, local
checks, semantic commits, branch push, PR creation and CI repair authorized by §8 PUBLICATION and the coordinator's
kickoff of 2026-12-09; merge is the coordinator's only. Spend $0.

### 9.1 Progress

| Commit | Implementation | Validation | Review |
| --- | --- | --- | --- |
| C1 schema, catalog, adapter | [x] see 9.2 | [x] see 9.3 | [x] see 9.4 |
| C2 band, host wrapping, `--pace` check, acts already submitted | [x] 9.5 (`d6d01938e`) | [x] 9.6 | [x] 9.7 |
| C3 schedule report | [x] 9.8 | [x] 9.8 | [x] 9.8 |
| C4 LM seat (hosted pending + N3, lockstep) | [x] 9.9 | [x] 9.9 | [x] 9.9 |
| C2b refactor: run's consult through `Scheduled::consult` (`b50c6c4f3`) | [x] 9.10 | [x] 9.10 | [x] 9.10 |
| C5 docs | [x] 9.11 | [x] 9.11 | [x] 9.11 |
| Mutants (all ten of §8, plus three variants) | — | [x] 9.12 | [x] 9.12 |

### 9.2 C1 implementation

- `cognition/decision/src/act.rs` (new): `ScheduledAct` (object-safe, pure: `request`, `offered`, `done(observation,
  since)`, `realised_by(record)`, `window_below`, `exclusive_key`), `ActAdapter` (`ID`, `PACKAGE`, `decode(fields)`,
  `schema`), `ActRefusal` (field to blame + detail) and `Act` (name, runtime, canonical fields). Declared here as
  `DecisionModel` is; implemented in `cognition/scheduled` (§4.3b, N1).
- `models!` takes `act crate::Type,` lines; `Catalog` gains `acts`, `decode_act`, `act_schema`, `act_type_names`,
  `act_packages`, `listed_acts` (defaults empty).
- `cognition/decision/src/scheduled.rs` (new): the positioned pass (`RawScheduledSeat` with `deny_unknown_fields`;
  `RawAct` keeps `day`/`at`/`act`/`window_minutes` as `Spanned` and gathers the other keys as the act's fields with
  their key positions) and every §4.1 refusal in `Checker::scheduled`; `ScheduledEntry { day, minute,
  window_minutes, act, at }` with `instant()`, `window()`, `covers(t)` (both edges inclusive), `clock()`.
- `read.rs`: `scheduled` top-level key; `Checker`, `refuse`, `seat` made `pub(crate)` for the section module.
  `resolve.rs`: `ResolvedSeat.scheduled`; the digest carries each seat's acts (without positions) only when some
  seat has one, so every existing list keeps its digest. `json.rs` + `schedule_json.rs`: `JSON_FORMAT` 3 → 4,
  `SeatJson.scheduled: [ScheduledActJson { act, day, at, instant, window_minutes, fields, source }]`.
  `schema.rs`: `scheduled` and `$defs/ScheduledSeat`, one item schema per installed act.
- `cognition/scheduled` (new crate `mineworld-scheduled`, workspace member): `PublishNoticeAct` /
  `ScheduledNotice` — fields decoded by hand (unknown key, missing field, `topic` via `TopicId::new`, `text` 1 … 280
  bytes and no control character, `valid_for_minutes` 1 … 43 200); request built from `mineworld_notices::
  PublishNotice` with a `Text` body; offered = `publish-notice` with no target and available; done = own
  `notice-board` holds a notice by me, this topic, this text, `issued_at ≥ P` (no record = not done);
  `realised_by` = a `publish-notice` record with this topic and text (D-SA-1); `window_below` = validity;
  `exclusive_key` = topic.
- `cognition/installed`: one `act mineworld_scheduled::PublishNoticeAct,` line and the manifest dependency; the
  guard test counts act adapter crates as listed crates and pins the act list (`every_act_is_listed_once_with_its_package`).
- `tools/cli/src/decisions.rs`: `mineworld decisions` prints each act as `scheduled day D HH:MM +W min: <act> on
  <topic> (file:line:col)` and appends `(before the world begins)` when `P < begins` (warning only).
- `docs/reference/decisions.md` and `schema/decisions.schema.json` regenerated by `mineworld reference --out
  docs/reference`. `tools/cli/tests/fixtures/decisions/memory.json` (the CLI golden) moved to format 4.

**Bounded deviations (C1):**
- *Duplicate key in an act.* Planned as our own refusal; the YAML decoder (serde-saphyr) already refuses a duplicate
  mapping key with its position (`duplicate mapping key: day`), so the extra bookkeeping was removed and the test
  pins the decoder's refusal. Impact: none on behaviour; one less code path.
- *Read-time vectors.* §4.3 lists the validity edge and the per-topic overlap among the shared vectors. The Python
  side never parses YAML (it reads the resolved JSON), so those two read-time cases are owned by the Rust read tests
  (`cognition/scheduled/tests/read.rs`) rather than by the language-shared vector file; the band vectors (C2/C4)
  are shared.
- *A duplicate `scheduled:` entry for one seat* is refused (`a second entry for seat …`), as `assign:` and
  `memory.assign:` refuse theirs; §4.1 did not list it.
- *`text: y`* in YAML decodes as a boolean (YAML 1.1); a test text was changed to a word. Not a product change.

### 9.3 C1 validation

- `cargo test -p mineworld-decision` 20 PASS (schema test pins `$defs/ScheduledSeat` keys; the JSON golden moved to
  format 4 with `"scheduled": []`); `-p mineworld-scheduled` 13 PASS (`tests/read.rs`: acceptance and resolution,
  JSON format 4 round trip and digest unchanged by an empty schedule, and one test per refusal: unknown act, unknown
  key on entry and on act, duplicate key, each missing field, each bound, malformed `at`, text bound and control
  character, seat not a seat / not a person / named twice, same instant, per-topic overlap with adjacent accepted,
  the validity edge `W = valid − 1` accepted / `W = valid` refused / defaulted 60 refused — each with its line and
  column, checked against the node it should name); `-p mineworld-installed-models` 5 PASS.
- `cargo test -p mineworld-cli --test decisions` 7 PASS (golden format 4), `--test reference` 9 PASS (pages current).
- `cargo clippy -p mineworld-decision -p mineworld-scheduled -p mineworld-installed-models --tests -D warnings`
  PASS; `cargo fmt --all` applied.
- All local, through `with-slot.sh`, on the C1 working tree over `f8b1ad9c3`.

### 9.4 C1 review

- Every consumer of `ResolvedSeat`/`SeatJson` audited (`grep`): only `mineworld-decision` builds them; `tools/cli`
  reads them through `decisions.rs`, `run.rs`, `serve.rs`; no struct literal outside the crate, so the new field
  breaks no caller. The LM controller reads format 3 only until C4 (the PR's final head carries both).
- The digest: an existing list (no `scheduled:` or an empty one) serializes exactly as before (field skipped), pinned
  by `the_json_document_carries_the_schedule_and_the_digest_ignores_an_empty_one`.
- The window/validity check runs after the adapter decodes, so it uses the typed validity; a defaulted window is
  checked too (pinned).
- Overlap is closed-interval on both ends, matching §4.2's inclusive edges; `P_j = P_i + W_i` overlaps, `P_j = P_i
  + W_i + 60` (next minute) is "adjacent" and accepted.
- `--seat-model` does not touch a seat's schedule; a seat whose chain ends at `none` keeps its acts (applied only
  by a host that drives the seat).

### 9.5 C2 implementation

- `cognition/scheduled/src/band.rs` (new): `Scheduled::new(acts) -> Option<Self>` (none for an empty schedule, so
  only seats with acts are wrapped), `due(observation, submitted)` (due by `covers(t)`, ordered by `(P, list
  order)`, skipping submitted and done acts, first offered → `(index, request)`), `decide(model, consult,
  submitted)` (band, else `model.decide().or_else(model.step())`, as every host's lattice consult), `step(model,
  consult)` (model only: the band never runs on a stride), `realised(record, at, submitted)` (D-SA-1: the first
  act by `(P, order)` covering `at`, not yet submitted, whose adapter recognises the request), `shortest_window()`.
  `Submitted` is a `BTreeSet<usize>` of act indices.
- `tools/cli/src/scheduled.rs` (new): `SeatSchedule { band, submitted }` with `record(record, at)`; `bands(resolved)`;
  `check_pace(resolved, schedules, pace)` refuses `pace > W_min` naming the seat, the act's instant, file, line
  and column; `rebuild(backend, observers, record)` streams the journal (`revisions_after(0)`) and hands each
  `WorldInput::Dispatch` of a seat to `record(k, intent.payload(), at)`.
- `run.rs`: bands built and the pace checked after resolution; on a resumed save with any act, the journal is read
  once on a second read-only connection and every seat's submitted acts rebuilt; `Consult::run` takes the seat's
  `Option<&mut SeatSchedule>`, runs the band on the lattice, and records every dispatched request of the seat
  (accepted, rejected or faulted — all journaled). `run/host.rs`: the lockstep host records the cognition
  process's requests of a scheduled seat the same way, so a fallback consult at a handed-back instant never
  repeats an act the LM seat already submitted.
- `hosted.rs` (`server --town`): `PacedSeat::scheduled(Option<SharedSchedule>)`; the lattice branch runs the band
  under the shared lock; `answered` marks the fired act submitted when the world considered it
  (`HostedAnswer::Answered`), not when the server refused it before the world saw it (never journaled, so tried
  again). `SharedSchedule = Arc<Mutex<SeatSchedule>>` is shared by every controller a seat's factory builds, so a
  rebinding never forgets. `serve.rs`: schedules built once; `rebuild_submitted` reads the save's journal on the
  world thread, after resume, on a second connection. No server-crate or protocol change.

**Discovery (bounded, validation route only) — "asleep" does not make `publish-notice` unavailable.**

```text
Previous assumption:  §5 test 3, "the clerk asleep at P and awake inside the window: it posts at the first consult
                      after waking", assumed sleep withdraws the notices offer.
Audit evidence:       systems/notices/src/system.rs `offers` offers publish-notice to any living person who
                      publishes some topic, with no other condition; systems/sleep/src/offer.rs refuses only its
                      own acts (`Busy`); no kernel rule withdraws other packs' offers from a sleeper (presence
                      interaction.rs: availability is each owning pack's question). social-cafe does not enable
                      sleep either. No installed pack makes publish-notice's offer vary over time.
Corrected understanding: in today's packs a seat is either offered publish-notice throughout (a publisher) or
                      never (not a publisher).
Implementation consequence: none; the band's retry-until-offered rule is generic and stays as designed.
Validation consequence: "not offered at P, fired at the first offered consult inside the window" is owned by the
                      shared vectors (real adapter, real observation shapes; case "not offered: nothing, then
                      fired …"); the end-to-end half of test 3 uses a seat that is never offered (not a
                      publisher), whose report line is `not offered in its window` (C3). A realistic "asleep"
                      case needs notices (or a future availability rule) to withdraw the offer from a sleeper —
                      outside this PR's scope (System Packs untouched); recorded as a follow-up.
```

**Discovery — D-SA-1 also guards an accepted post across a resume.** With the journal-derived submitted set, a
resumed `run` never re-fires an act it already posted, even if the board check were gone; the board check remains
the guard within a hosted LM seat and the only one an observation alone gives. Consequence for the mutant "board
check dropped": it is caught by the shared vectors ("done: … issued at P counts"), not by the run-level resume
test, whose second post is prevented twice over.

### 9.6 C2 validation

- `cognition/scheduled/tests/vectors.json` (new, shared with Python in C4): 21 cases; 15 run in Rust
  (`tests/band.rs`, `the_shared_vectors_hold_for_the_rust_band`): window edges `P`, `P + W` fire, `P + W + 1`,
  `P − 1` do not; done with `issued_at = P`; not done for the same text before `P` (R1(b)), a different text,
  another publisher, an empty board record; not offered then fired at the first offered consult, then done; never
  offered through the window; already submitted; a refused answer final; two acts due, earliest by `P` first;
  a stride never runs the band. Each fired request is also checked to realise its own act (D-SA-1). Plus
  `a_dispatched_request_realises_its_act_only_inside_the_window_and_once` (edges, topic, text, validity ignored,
  once). `cargo test -p mineworld-scheduled` 15 PASS (13 read + 2 band).
- `tools/cli/tests/scheduled.rs` (new, real binary, scratch social-cafe with `notices` and topic `rail`):
  `one_post_at_the_first_lattice_consult` (test 1: exactly one accepted `publish-notice`, one `notice-published`
  at 32 407 = hana's first lattice consult at or after `P` = 32 400, caused by a request; hana, bob and carol
  perceive it, dev does not); `a_resumed_run_posts_once` (test 2: `--days 1` then `--days 2` with `P` = 110 700
  posting at 110 707 just before the first run ends at 111 600; the resumed run posts nothing; the split save
  equals the uninterrupted save byte for byte — facts, journal, snapshots); `a_refused_act_is_final_across_a_resume`
  (test 4 + D-SA-1: one `unknown-topic` rejection, never retried, also after a resume inside the window; split equals
  uninterrupted); `a_pace_longer_than_a_window_is_refused` (`--pace 3600` against a 30-minute window refused by
  name; `--pace 1800` runs); `decisions_prints_each_act_s_instant` (`day 0 06:00 … (before the world begins)` and
  `day 0 09:00` without the warning). 5 PASS.
- `tools/cli/src/hosted.rs` `a_paced_seat_runs_its_band_on_the_lattice_only` (in-server seat: fires on the lattice in
  the window; a request refused before the world saw it is tried again; a stride never runs the band); hosted
  tests 8 PASS.
- Test 5 (an empty schedule changes nothing): `cargo test -p mineworld-cli --test decision_models` 1 PASS (every
  installed model, twice and across a resume, 52 s); `--test run` 4 PASS (incl. the 300-day same-seed history,
  207 s) — through one slot.
- `cargo clippy -p mineworld-cli --bin mineworld --test scheduled -p mineworld-scheduled --tests -D warnings` PASS;
  `cargo fmt --all` applied.

### 9.7 C2 review

- The band is pure and the host owns the only state (the submitted set), rebuilt from the journal; `run`'s history
  stays a function of pack, seed, decision list and code (the split-equals-whole tests pin it with an act).
- A seat without acts is never wrapped (`Scheduled::new` → `None`; `Consult::run`'s `(None, true)` branch is the
  old code path), so every existing history is unchanged (template test).
- `record` runs for every dispatched request of a scheduled seat, whatever the answer, matching what the journal
  rebuild will see; the lockstep host does the same for the cognition process's requests.
- Server: `answered` marks submitted only on `HostedAnswer::Answered` (the world considered it, so it is journaled);
  the factory shares one `SharedSchedule` per seat across rebindings; the journal rebuild runs on the world thread
  after resume. The `Answered` branch has no unit test (the server's `Submitted` has no public constructor); it
  is two lines, reviewed, and the same rule as `run`'s, which the resume tests pin.
- Size: `run.rs` grows from 808 to ~835 lines (pre-existing strong-warning size; the growth is the minimum wiring:
  bands + pace check, the resume rebuild, `Consult::run`'s band branch and record). No new function over 50 lines.
  Test helper `copy_dir`/`replaced_once` duplicates `tests/notices.rs`'s private ones (two small test helpers;
  recorded as minor test debt, not refactored to keep `notices.rs` untouched).
- Follow-up: a sleeper is still offered `publish-notice` (notices' offer ignores sleep) — realism gap outside scope.

### 9.8 C3 schedule report

- **Implementation.** `tools/cli/src/schedule_report.rs` (new); `mineworld decisions <world> [--decisions FILE]
  --schedule-report SAVE [--json]` (flag in `main.rs`; `perceived::check_save` made `pub(crate)` to refuse a
  save of another pack the same way). The decision list is read exactly as `run` reads it; seat keys map to
  entities through the pack's load (`perceived`'s method); one streamed pass over the journal offers every
  dispatched request of a scheduled seat to its band's `realised` with an empty submitted set (so a second
  request realising one act — the hosted N3 residual — is listed, not hidden), recording the instant, the answer
  (`accepted`, a `System` code such as `unknown-topic`, a kernel rejection's name such as `PermissionDenied`,
  `unavailable`, `faulted`) and the facts the revision caused. Outcome: `fired` (any accepted attempt), `refused`,
  `not-offered` (no attempt, window ended before the head), `window-open`, `not-yet-due`. Text lines name the
  seat, `day D HH:MM +W min`, the act, its source position and the outcome; `--json` prints `{ world, head, acts:
  [{ seat, …ScheduledActJson, outcome, attempts: [{ at, answer, caused }] }] }`, the form the T2 harness reads.
  `docs/reference/cli.md` regenerated.
- **Validation.** `tools/cli/tests/scheduled.rs` `the_schedule_report_names_each_outcome` (real save, one-day run):
  bob (never offered: publishes nothing) `not offered in its window`; hana's 09:00 rail act `fired at 32407
  (notice-published N)`; hana's 12:00 act on the undeclared `nowhere` `refused unknown-topic at 43207`; hana's
  day-3 act `not yet due at the save's head`; the `--json` outcomes in roster then list order and the refusal's
  answer `unknown-topic`. `--test scheduled` 6 PASS; `--test reference` 9 PASS (cli.md current); clippy
  (`--bin mineworld --test scheduled`) PASS.
- **Review.** Derived, never logged: the report and a resumed host read the same journal through the same
  `realised`, so they cannot disagree about which request was which act. `head` is the newest journal entry's
  instant (an `advance` is journaled only when something was due, so a save's head may be earlier than the run's
  end; an act whose window ended after that head is honestly `window open`). A save of another pack is refused by
  name; a seat key that is not a person of the pack is refused.

### 9.9 C4 the LM seat

- **Implementation.**
  - `controller/scheduled.py` (new): `ScheduledAct` / `PublishNoticeFields` / `SourceSpan` (strict models of format
    4's `scheduled` entries); the pure band — `offered`, `done` (own `notice-board`, by me, topic, exact text,
    `issued_at ≥ P`; no record = not done), `request_for` (the same `publish-notice` payload the Rust adapter
    builds), `due(acts, observation, skipped)` ordered by `(P, list order)`; `SeatBand` (`submitted` set + waiting
    acts: `_Sent(connection, since)` freed after `SCHEDULED_ANSWER_S = 30` wall seconds on the next observation,
    `_Lost(connection)` freed by an observation of a later connection; `answered(index, considered)` makes a world
    answer final and frees a request the server refused before the world saw it); `ScheduledRecord` (log kind
    `scheduled`: seat, world instance, act identity `[P, act, fields]`, instant, the world instant it fired at,
    answer); `logged_answer`; `submitted_from_logs(log, instance, acts)` (D-SA-1: records of this instance whose
    answer the world gave — `accepted`, `rejected:*`, `unavailable` — matched to acts by identity, over `<log>.1`
    and `<log>`).
  - `assignment.py`: format 4 (`FORMAT = 4`, `Literal[4]`); `SeatEntry.scheduled` (required) → `LmSeat.scheduled`.
    `log.py`: `ScheduledRecord` in `LogLine`, `DecisionLog.scheduled`.
  - Hosted `seat.py`: the band is built in `_hold_store` (the welcome names the instance) with the log's submitted
    acts; a fourth task `_scheduled` reads every observation (`seat.changed`), asks `band.next(observation,
    connection, clock())`, submits under the submit lock, and waits for the answer at most `SCHEDULED_ANSWER_S`
    (`before`, the shielded submit keeps running; a late answer is applied and logged by a done-callback);
    `AnswerLost` / `NotConnected` mark the act lost on that connection; every outcome is one `scheduled` record.
  - Lockstep `lockstep.py`: the band is built in `open()` from the log; each step absorbs the step's facts, then runs
    the band before trigger detection (`_scheduled`): dispatched in the step, so its answer is read at once.
  - Fixtures: `tests/fixtures/decisions_format3.json` → `decisions_format4.json` (with one scheduled act on alice);
    test documents in `test_inspect_cli.py`, `test_lockstep_seat.py` at format 4; `test_assignment.py` refuses formats
    1, 2, 3 and 5 by name and pins the act reaching the seat.
- **Bounded deviation — the `acted_through` gate is subsumed.** §4.3 clears `pending` "once an accepted answer's action
  id is reflected in an observation", using only observations with `acted_through` at or past it. With D-SA-1, an
  answered act is in the submitted set and never sent again, so a stale observation after the answer can never
  resubmit; before the answer, the act waits. The gate would add nothing, so the band does not read
  `acted_through`; the R2 vector (observations with `acted_through` short of the act, before and after the answer)
  still pins the behaviour. Impact: none on what is sent.
- **Known limit (recorded).** The in-process fallback band (at a lockstep handback instant) and the LM band each keep
  their own submitted set; the Rust host also records the cognition process's requests (C2), but the Python seat
  does not learn of a request the Rust fallback made in the same process. An accepted post is still guarded by the
  board; a refused one could be tried once more by the other band. Rare (a handback at an act's instant), bounded,
  and listed by the schedule report.
- **Validation.**
  - `tests/test_scheduled_band.py`: the 20 shared vectors that list Python (all but the stride case) PASS, each fired
    request's payload checked against the act; `test_every_shared_case_for_python_ran`.
  - `tests/test_scheduled_seat.py` (real `SeatRunner`, scripted server): `test_a_delayed_observation_after_the_submit_sends_no_second_one`
    (R2: one submit across a stale observation, the answer and two observations with the notice; one `scheduled`
    record `accepted` at P); `test_a_restarted_process_rebuilds_what_it_submitted_from_its_log` (a refused act —
    `rejected:unknown-topic` — is not sent again by a new runner over the same store, inside the window, board
    empty). 2 PASS.
  - `tests/test_lockstep_scheduled.py` (real binary, `run --cognition` with the shipped `--lockstep` entry and the
    scripted model, scratch social-cafe with notices, hana on `lm`): record then replay — one `notice-published` at
    32 407 caused by her request, one `scheduled` record `accepted` at 32 407 for P = 32 400, the replay's fact log,
    journal, decision and scheduled records equal; a resume inside the window posts once and the split save equals
    the uninterrupted one. 2 PASS (19 s).
  - `test_assignment.py`, `test_lockstep_seat.py`, `test_controller_seat.py`, `test_inspect_cli.py`,
    `test_shutdown.py`, `test_supervised.py`: PASS (95 + 31 tests) after the format move.
  - `ruff check`, `ruff format --check`, strict `pyright` on `cognition/lm-controller`: PASS (0 errors).
- **Review.** The Python band's rules are line for line the Rust band's (`covers`, order, skip, done, offered),
  pinned by one vector file read by both. The hosted task never blocks the consults (its own task; one request in
  flight through the shared submit lock). A world refusal is final in both seats; a server refusal before the world
  saw it is not journaled and frees the act, as in the Rust in-server seat. No secret or provider concept enters the
  `scheduled` record (I-P6-8): act identity, instants and the answer code only. `seat.py` grows by ~90 lines
  (pre-existing ~840 → ~930: the file was already past the strong-warning size; the new logic lives in
  `scheduled.py` and the seat only wires it).

### 9.10 C2b — the stride rule pinned on the host's own path

Found while planning the stride mutant: the vectors' stride case called `Scheduled::step`, which `run` did not call
(it called `model.step` itself), so a mutant in `run`'s wiring could not be caught by the vectors. Fix: one entry,
`Scheduled::consult(model, consult, lattice, submitted)` (band on the lattice, the model's stride otherwise); `run`
calls it for every seat with acts, and the vector test calls it too. `cargo test -p mineworld-scheduled` 15 PASS;
`--test scheduled` 6 PASS; clippy PASS. Commit `b50c6c4f3` (with `cargo fmt` of `schedule_report.rs`).

### 9.11 C5 docs

- `docs/MODULE_SPEC.md` §4.1: the example file carries a `scheduled:` entry; rule 7's digest names the acts; new rule 9
  (fields and bounds, read-time refusals, what is not refusable, firing, D-SA-1, the schedule report, realism, the T2
  example). §5.1: the `act` line of `models!` and where adapters live. §8.1 `decisions`: the JSON example moved from
  the stale format 2 to format 4 (with `scopes` and `scheduled`), the `scheduled` key, the text form's act lines and
  `--schedule-report` (text and `--json`).
- `docs/reference/decisions.md`, `schema/decisions.schema.json` (C1) and `cli.md` (C3) regenerated by `mineworld
  reference --out docs/reference`; `--test reference` PASS.
- `cognition/scheduled/README.md` (human): what a scheduled act is, one example, the report command, links.

### 9.12 Mutants (each alone, then reverted; `git checkout` of the file)

| # | Mutant (design §8) | Where | Killed by | Result |
| --- | --- | --- | --- | --- |
| 1 | board check dropped | `band.rs` `due`: no `done` | vector "done: … issued at P counts" | **killed** |
| 2 | window reduced to the first consult | `ScheduledEntry::covers`: `t < P + 900` | vectors "t = P + W fires" and `realised` edge test | **killed** |
| 3 | `W < valid_for` refusal dropped | `scheduled.rs` window check never true | `the_window_must_be_shorter_than_the_validity` | **killed** |
| 4 | "done" without `issued_at ≥ P` | `publish_notice.rs` `mine` | vector "not done: the same text issued before P (R1(b))" | **killed** |
| 5 | per-topic overlap refusal reduced to same text | `scheduled.rs` `distinct` also requires equal text | `overlapping_windows_on_one_topic_are_refused_and_adjacent_ones_accepted` | **killed** |
| 6 | acts already submitted ignored (live and rebuilt) | `SeatSchedule::record` no-op | `a_refused_act_is_final_across_a_resume` (refused act retried in the run), `the_schedule_report_names_each_outcome` | **killed** |
| 6b | the journal rebuild skipped on resume | `run.rs` rebuild condition never true | `a_refused_act_is_final_across_a_resume` (the resumed run retries) | **killed** |
| 7 | Python `pending` dropped | `SeatBand.next` records no waiting act | vectors R2 delayed observation, N3 before the timeout | **killed** (vectors); the hosted runner test survives — see below |
| 7b | stale observations used | `_Lost` freed by the same connection | vectors "lost answer", "nothing sent" | **killed** |
| 8 | N3 clearing never happens | `_Sent` never freed | vector "unanswered … without the notice fires again" | **killed** |
| 8b | N3 clearing before the timeout | `_Sent` freed at once | vectors R2, "before the timeout, still pending" | **killed** |
| 9 | band run on strides | `Scheduled::consult` ignores `lattice` | vector "a walk stride: the band does not run" (on `run`'s own entry since C2b); in-server: `a_paced_seat_runs_its_band_on_the_lattice_only` | **killed** |
| 10 | LM band without the board check | Python `due`: no `done` | vectors "done … counts", N3 "… showing the notice is done", lost answer | **killed** |
| 10b | LM log-derived submitted ignored | `submitted_from_logs` returns `{}` | `test_a_restarted_process_rebuilds_what_it_submitted_from_its_log` | **killed** |

**Survivals at the integration layer, and why (not weakened, recorded):**
- Mutants 1 and 10 do not make the run-level and lockstep resume tests post twice, as §5 expected: D-SA-1's submitted
  set (journal for `run`, log for the LM seat) also guards an accepted post across a resume. The board check stays the
  guard an observation alone gives (hosted, between restarts with a lost log); the vectors own it.
- Mutant 7 does not make the hosted runner submit twice: the runner's `_scheduled` task awaits each submit's answer
  (bounded by `SCHEDULED_ANSWER_S`) before it reads the next observation, so a stale observation cannot reach the band
  while the act is unanswered. `pending` matters to the band as a function (the vectors own it) and after a timeout.
  The hosted test still pins the observable claim (one submit across a delayed observation, then the answer).
- Mutant 10b does not break the lockstep resume test: after an accepted post the board guards it; the restarted
  hosted test with a refused act owns the log rebuild.

### 9.13 Red-team review of #807 (PASS-WITH-NITS) and the follow-up push

- **N3: the code now matches the frozen §4.2 step 4.** Before, `due` fired the first remaining act that *was*
  offered, so an earliest act that was not offered let a later one fire in its place. The frozen text takes the
  earliest remaining act (neither submitted nor done) and, if the world does not offer it, returns nothing: the
  seat's model decides. Both bands now do exactly that: Rust `Scheduled::due`, and Python `due`, whose `offered`
  now takes the act as the Rust adapter's does. With `publish-notice` alone the two rules give the same result
  (every act shares one offer); they differ once an act kind's offer varies per act (`send-message`, #798).
  Pinned with a stub act whose offer is its own: Rust `an_earliest_act_not_offered_leaves_the_consult_to_the_model`;
  Python `test_an_earliest_act_not_offered_leaves_the_seat_to_its_model`. Planting the old rule fails both.
- **N1: the board check as the only guard, hosted.**
  `test_with_the_log_gone_the_board_alone_keeps_an_accepted_act_from_a_second_post`: an accepted act; the
  decision log removed; a restart inside the window. With the notice on the board, nothing is sent. Without the
  notice, one submit is sent (with neither the log nor the board, nothing else guards the act). This is now the
  integration home for mutant 10: the LM board check dropped fails it.
- **N2: the in-server `answered` branch.** `tools/cli/tests/scheduled.rs`
  `the_in_server_seat_submits_a_refused_act_once` runs the real `server --town --solo --time-scale 60 --cadence 1`
  with `--save`. hana's act on an undeclared topic is refused once and never tried again over eight further
  wall seconds of lattice consults; the check reads the schedule report. Mutant: marking submitted on
  `HostedAnswer::Refused` instead of `Answered` gives nine refusals and fails the test. No server-crate change:
  the test goes through the real binary, not a test-only constructor.
- **Red team edge (recorded):** if the LM seat's *own*, model-driven `publish-notice` on the same topic
  supersedes the scheduled copy on the board, the act no longer reads as done. The Python band, which does not see
  a Rust-fallback post, could then post the act again inside its window. This is rare, journaled, and listed by
  the schedule report (every attempt). It lies inside §4.2's tolerance for repeated attempts that the observation
  cannot disclose.
- **The realism gap is filed:** #810, "notices offers publish-notice to sleepers (realism)".
- **N4: size, existing debt that grew.** `tools/cli/src/run.rs` (808 → ~840 lines) and
  `cognition/lm-controller/src/mineworld_cognition/controller/seat.py` (~840 → ~930) were already past the 800-line
  strong warning before this PR. The scheduled logic itself lives in new modules (`cognition/scheduled`,
  `tools/cli/src/scheduled.rs`, `schedule_report.rs`, `controller/scheduled.py`); the two files only wire it in.
  Recorded as existing debt that grew, not new debt; a split of `run.rs` (its consult and its `Begun`) and of
  `seat.py` (its task bodies) is a follow-up for their owners. The duplicated `copy_dir` / `replaced_once` test
  helpers (`tests/scheduled.rs` and `tests/notices.rs`) are minor test debt.
- **Validation of this push (local, through slots):** `cargo test -p mineworld-scheduled` 16 PASS (13 read,
  3 band); `-p mineworld-cli --test scheduled` 7 PASS; clippy `-D warnings` and `fmt --check` PASS. Python:
  `test_scheduled_band.py` 22, `test_scheduled_seat.py` 3, plus `test_lockstep_scheduled.py`,
  `test_lockstep_seat.py`, `test_controller_seat.py` (53) PASS; ruff, ruff format and strict pyright PASS. The whole
  lm-controller directory passed at `ed246d63b` (941 passed, 5 skipped, 57 deselected). This push changes only
  `scheduled.py`'s `due`/`offered` and adds tests, and the affected test files were re-run.

### 9.14 CI red on the merge with main (`97cfdb30a`): one missed format pin

- **Finding.** Every failing job (`test (1/6)`, `test-windows (3/8)`, `test-macos core 4/4`, `removability-shard 3d 1/6`
  and `lm 1/6`) failed one assertion: `tools/launch/tests/launcher/cognition.rs:302` `assert_eq!(document["format"],
  3)` against the launcher's real `run/assignment.json`, which is now format 4. This is this PR's own miss, not main's:
  C1's audit grepped for `"format": 3` spellings and did not match `document["format"], 3`. Nothing from CC-a, HOME
  or B2 moved any test this PR owns.
- **Fix.** The launcher test pins format 4 and names why. Stale "format 3" mentions of the *current* document are
  corrected: `tools/launch/src/cognition.rs` (doc comment), `cognition/lm-controller/examples/local.toml`,
  `docs/cognition-supervised.md`. Historical mentions ("format 3 added scopes") are left as they are. No golden
  re-recorded and no bound changed.
- **Validation** (local, at origin/main merged in again as `fca70f8a1`): `-p mineworld-launch --test launcher` 10 PASS
  (it was the failing test); `-p mineworld-cli --test scheduled` 7, `--test decisions` 7, `--test reference` 9,
  `--test decision_models` 1 (template); `-p mineworld-decision` 20, `-p mineworld-scheduled` 16,
  `-p mineworld-installed-models` 5; Python scheduled band/seat, lockstep scheduled, assignment and lockstep seat 56.
  All PASS. `cargo fmt --check` PASS.
