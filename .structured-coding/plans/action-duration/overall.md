# Overall — Action world-time durations ("every act occupies world time")

**Effort ID:** `action-duration` (new effort directory; one overall document until the PR split of §8 is agreed).
**Lifecycle:** `DRAFT — AWAITING OPERATOR AGREEMENT`. Nothing here is frozen. No implementation is authorized by
this document; each PR of §8 needs its own frozen design.
**Base:** `origin/main @ fe7a7bb1`. Worktree `/Users/yuema137/mineworld-worktrees/plan-action-duration`, branch
`docs/plan-action-duration`.
**Author:** action-duration design session, 2026-12-05 (Claude Opus 5.5 subagent of the primary coordinator).
**Binding parents:** `CLAUDE.md` §§1, 2, 4 (rules 2, 3, 9, 10, 11, 12, 13, 14); `docs/CORE_CONCEPTS.md` INV-3, §10
Process, §11 Event, §17 Time; `docs/decisions/ARC-67.md` (two time domains, operator-ruled), `ARC-75`, `ARC-173`,
`ARC-281`; `docs/MODULE_SPEC.md` (movement, conversation, consumption, economy sections).

---

## 0. The operator question and the short answer

> "Shouldn't we have a world clock, with every action and event occupying some time? Then even without visual
> rendering of the motions, the events, the people's memories and the whole history stay complete."
> (operator, 2026-12-05, translated)

The world clock exists (`WorldTime`, `kernel/src/clock.rs`; `CORE_CONCEPTS.md` §17). What is missing is the second
half: **most acts occupy no world time**. A spoken line, a purchase, a meal, a sit-down, a gift are each one fact
stamped at one instant; nothing in the record says how long the act took. Only Processes (sleep, group activities,
fishing, shifts) and walks (`walk-started` … `walk-ended`) have a world-time extent today.

This design proposes the smallest change that makes headless history temporally complete: every offered action
declares in its owning System's contract how it uses world time, and an act that takes time states its **act
duration** — pack data, in world seconds — on the fact that records it. The kernel carries a duration the way it
carries `at`, and learns nothing about what eating or speaking is. Embodied wall-clock pacing for players
(`ARC-67`) is unchanged; §5 gives the amendment text that reconciles the two.

---

## 1. Audit method and evidence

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

## 2. Audit table — every shipped action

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

## 3. Findings

- **F-AD-1 — Zero-duration acts.** `talk`, `buy`, `eat`, `drink`, `give`, `sit`, `stand`, `invite`, the haggling
  acts, `survey`, `publish-notice` and the bodies impulses are single facts with no extent. A conversation of
  several lines is a handful of instants a second or two apart; a meal is an instant.
- **F-AD-2 — Spec and code disagree.** `CORE_CONCEPTS.md` §10 lists "talking" and "having dinner" as Process
  examples; the shipped `conversation` and `consumption` packs resolve them as instantaneous facts. Under `CLAUDE.md`
  §2.1 rule 4 this is a defect to record and resolve; this design resolves it by giving those acts an act duration
  (§4) and amending §10's examples, rather than turning each line or bite into a Process (Q-AD-1).
- **F-AD-3 — Readers see only instants.** The fact envelope (`contracts/src/event.rs`, `EventEnvelope`, ten fields
  of `CORE_CONCEPTS.md` §11) has one time, `at`. `mineworld biography`, `mineworld perceived`, the LM memory store
  (`cognition/lm-controller/src/mineworld_cognition/memory/retrieve.py`, `compress/episodes.py` keyed on
  `record.at`, `compress/summarize.py` printing `Day N, HH:MM–HH:MM` from first and last `at`) can only show
  instants. A two-line exchange summarizes as `12:30–12:30`.
- **F-AD-4 — Answers overlap the line they answer.** Because headless seats are consulted on a one-second lattice
  offset, a reply begins 1–3 s after the line it answers, however long that line is (ids 1035, 1249). With act
  durations this becomes visible as overlap; without them it is invisible but equally untrue.
- **F-AD-5 — Walks already have an extent, but it is the cadence's.** `walk-started` … `walk-ended` is a real world
  interval, and its length is strides × the sender's cadence: 30 s a stride headless, `time_scale` s hosted. This is
  `ARC-67`/`ARC-281` working as ruled. It is out of this design's scope (Q-AD-6).
- **F-AD-6 — Processes are already complete.** Sleep, group activity, fishing, shifts and routines have start and end
  facts and need nothing from this design beyond declaring their class.
- **F-AD-7 — Clients pace speech in wall time.** The 2D client shows a bubble for the Presentation Pack's
  `events.bubble_seconds` (6.0 wall s, `clients/2d/scripts/scene/speech.gd`). That is presentation and stays so.

## 4. Proposal (DRAFT)

### 4.1 D-AD-1 — Every action declares how it uses world time, in its owning System's contract

`contracts/src/action.rs` `trait Action` gains a required associated constant (no default, so the compiler finds
every action — `CLAUDE.md` §4 rule 12, no compatibility default):

```text
const TIME: ActionTime;

enum ActionTime {
    Lasting { fact: EventTypeId },  // the act takes world time; the resolver states its duration on `fact`
    Process,                        // the act starts (or is) a Process; its extent is the Process's facts
    Paced,                          // an embodied stride; its extent is the sender's cadence (ARC-67, ARC-75)
    Instant { reason: &'static str } // takes no world time, with the reason written down
}
```

The kernel never reads `TIME` (as with `ActionCategory`). It exists so that the declaration lives in the pack's
contract, is visible to tools (`mineworld interactions` may print it), and is checked by one contract test: for a
`Lasting` action, every accepted resolution emits at least one `fact` of that type, every such fact carries the same duration, and no other fact it causes carries one.

### 4.2 D-AD-2 — The fact that records a lasting act states its act duration

`EventEnvelope` gains an eleventh, optional field `duration: Option<SimDuration>` (≥ 1 s when present; serialized
only when present, so every fact that states none keeps its exact bytes). The kernel's `Emission`
(`kernel/src/system.rs`) gains a builder `lasting(SimDuration)` that the resolving System calls; dispatch copies it
into the envelope as it copies `at`. Meaning:

```text
at        the instant the act began, which is the instant it was resolved (unchanged)
duration  the act this fact records occupied [at, at + duration) in calendar time
```

The fact is still recorded at one instant and is immutable (INV-3 holds). Effects still apply at resolution — the
item is gone and the money moved at `at`. An act whose effect must land at its end, or that can be interrupted
part-way, is a Process, as today. Only the act's **defining fact** (`spoke`, `sold`, `items-consumed`, `sat-down`,
…) carries the duration; its consequences (`money-transferred`, `relationship-changed`) do not, because they are
not acts.

**Kernel ignorance.** The kernel learns that a fact may state how long the act it records lasted, in world seconds.
It already knows time; it does not learn what eating, speaking or buying is, never computes a duration, never
refuses an action because its actor is "busy", and never reads `ActionTime`.

### 4.3 D-AD-3 — Durations are pack data with compiled defaults

Each owning pack computes the duration at resolution from integers it owns, so replay is deterministic. Where the
pack already has an Interaction List section (`conversation`, `posture`, `group-activity`, `sleep`), the value is a
section parameter like `gap` or `range` (`ARC-63`); elsewhere it is a compiled default constant, made a parameter
only when a world asks (Q-AD-4). No calibration machinery, no realism tables. Proposed defaults:

| Action | Class | Default act duration |
| --- | --- | --- |
| `talk` | Lasting `spoke` | proportional to content: `max(1, ceil(words × 60 / words_per_minute))` s, `words_per_minute` 150 (section parameter, 60 … 400); a word is a whitespace-separated token, and each Han, kana or Hangul character counts as one word (Q-AD-3). A 480-byte line (`UTTERANCE_MAX_BYTES`) is at most about 32 s |
| `invite`, `propose-price`, `accept-proposal`, `decline-proposal`, `withdraw-proposal`, `accept-invitation`, `decline-invitation` | Lasting (their fact) | 5 s, 5 s, 3 s, 3 s, 3 s (spoken acts without an utterance); `accept-invitation` is also the start of the activity Process — the Process starts at `at` as today |
| `buy` | Lasting `sold` | 60 s |
| `list-for-sale`, `set-price`, `withdraw` | Lasting (their fact) | 30 s |
| `eat` | Lasting `items-consumed` | 600 s |
| `drink` | Lasting `items-consumed` / `portion-used` | 120 s |
| `give`, `pick-up`, `put-down` | Lasting `items-transferred` / its fact | 3 s, 2 s, 2 s |
| `sit`, `stand` | Lasting `sat-down` / `stood-up` | 2 s each |
| `kick`, `throw`, `shove` | Lasting (their fact) | 1 s |
| `survey` | Lasting `price-noted` (one per ask noted, all with the same duration) | 120 s |
| `publish-notice` | Lasting `notice-published` | 60 s |
| `join-group-activity`, `leave-group-activity` | Lasting (their fact) | 2 s |
| `sleep`, `sleep-until`, `fish` | Process | unchanged (alarm; spot minutes) |
| `wake` | Instant | "ends the sleep Process; the interval is the Process's" |
| `walk-to` | Instant | "starts a walk; the walk's extent is `walk-started` … `walk-ended`" |
| `walk-step`, `move` | Paced | unchanged (`ARC-67`, `ARC-281`) |
| `subscribe`, `unsubscribe` | Instant | "a registration with a board, not a bodily act" |
| `penalize` | Instant | "an administrative decision recorded against a lateness" |

These numbers are content defaults the operator may change at freeze; they are not a model of reality.

### 4.4 D-AD-4 — Conversation silence is measured from a line's end

`conversation`'s `gap` ("seconds of silence before a new conversation") is measured from the previous line's
`at + duration` instead of its `at`, which is what "silence" means once lines last. The default stays 300 s.

### 4.5 D-AD-5 — No platform exclusivity

Overlap is recorded, not prevented. A person may talk while walking or eat while talking; the framework does not
decide which acts exclude each other. A pack that wants exclusivity among its own acts refuses with `Busy`, as
`sleep`, `posture` and `group-activity` already do (`systems/*/src/system.rs`). No pack adds a refusal in this
effort (Q-AD-2).

### 4.6 Non-goals

No Process per line or bite; no change to walks, strides or `RUN_STEP`; no change to time scale, pause or hosted
consult cadence; no duration on non-act facts (genesis, weather, calendar, `arrived`); no client behaviour required;
no realism calibration, no per-person speed attributes, no per-item-kind durations in this effort.

## 5. Coexistence with `ARC-67`, and the amendment text

`ARC-67` rules that *embodied* time — the wall-clock pace at which a body walks, types or animates — is not a world
quantity. An act duration is not embodied time: it is **calendar time**, a number of world seconds that the owning
pack states, independent of the time scale and identical in headless and hosted runs. Resolution remains
instantaneous at the request's arrival (`ARC-67` item 2 is unchanged); only the record gains an extent. Players'
pacing is untouched: a human's client still sends requests at human speed, the host still consults hosted
controllers every *cadence* wall seconds, and a 5 s line at 12× simply covers 0.4 wall seconds of the world's day,
like every other calendar quantity.

Proposed note to append to `docs/decisions/ARC-67.md` (for the operator's ruling; not applied by this PR):

> **Note 2026-12-xx — act durations are calendar time (`action-duration` overall, D-AD-1 … D-AD-5).** Item 2 is
> unchanged: a per-request rule is resolved at the instant its request arrives, and no fact, component, Process or
> rule carries embodied (wall) time. An owning System Pack may in addition state, on the fact that records an act,
> the act's **duration in calendar time** — world seconds computed from the pack's own data at resolution (a
> spoken line from its length, a meal from a pack default). It is world data, scale-independent and identical in
> headless and hosted runs; it does not delay the act's effects, does not pace any input, and is never converted to
> or from wall time by a pack. Strides (`walk-step`, `move`) remain paced by their sender (`ARC-75`, `ARC-281`).

Proposed matching edits, in the same PR as D-AD-1/2: `CORE_CONCEPTS.md` §11 schema gains `Duration (optional: how
long the act this fact records lasted, in calendar time)`; §17 gains the term **act duration** beside the four
existing ones, worded as in the note; §10's examples keep "sleeping", "working", "attending class" and drop
"talking" and "having dinner", adding one sentence: a single spoken line or a meal in the shipped packs is an act
with an act duration, not a Process; a pack that models an interruptible dinner may still make it one. INV-3 is
unchanged.

## 6. Impact

| Area | Impact |
| --- | --- |
| Goldens | PR AD-a (contracts, kernel, declarations, no pack states a duration) is byte-identical: `scripts/baselines.txt` keys and every facts golden stay. PR AD-b moves `facts-300s`, `journal-300s`, `sealed-300s` and fact fingerprints in every world that composes the changed packs (market-town, social-cafe, lakeside; bodies-yard for the impulses), re-recorded once with a `reason` line (the FG-a precedent). Summaries move only through D-AD-4 if a conversation boundary shifts. |
| Replay determinism | Durations are integer functions of the payload and pack data at resolution; `mineworld replay` re-derives them byte for byte. Word counting is defined on Unicode scalar classes, not locale, so every platform agrees (`AC-12`). |
| Rule controller | No change required: it is consulted every `PACE` (900 s) and every default above is ≤ 600 s, so a seat's own lasting acts do not overlap its next decision. Replies at the seat lattice may begin inside the line they answer (F-AD-4); recorded truthfully, Q-AD-2. |
| LLM controllers | The cognition record of a fact gains `duration`; the memory view renders `10:00:06–10:00:13` for a lasting fact; episode grouping (`compress/episodes.py`) extends `last_at` to `at + duration`; summaries print true intervals. Recency stays keyed on `at`. Recorded-cognition fixtures that render facts are re-captured in that PR only. |
| Memory recency / forgetting | Unchanged ordering (by `at`); an act is "recent" from when it began. |
| 2D / 3D clients | No required change. A client may use `duration` as the upper bound of a depiction it is already allowed to draw (`ARC-173`): it never draws an act longer than its duration ÷ the time scale it was told, and never draws an undisclosed act. The 2D bubble keeps `bubble_seconds` (wall, presentation, F-AD-7). No Godot work in this effort. |
| Hosted server, MCP agents | Same dispatch path; the duration is stamped exactly as headless. No pacing change. |
| Biography / perceived CLI | Print `at` and, when present, `+Ns`; `--json` carries the envelope field. |
| Kernel | One optional envelope field, one `Emission` builder, one copy in dispatch. No domain knowledge. |

## 7. Invariants and acceptance (proposed)

- **I-AD-1** Every shipped action declares `ActionTime`; a build with an undeclared action does not compile.
- **I-AD-2** Every accepted `Lasting` action emits at least one fact of its declared type; each carries the same
  `duration ≥ 1 s`; no other fact it causes carries one.
- **I-AD-3** No System Pack, controller or kernel code reads the time scale to compute a duration (`ARC-67` rule 1).
- **I-AD-4** A world whose packs state no duration has byte-identical history before and after (AD-a).
- **AC-AD-1** Market Town headless, seeds 7 and 11, 2 days: every `spoke`, `sold`, `items-consumed`, `sat-down`,
  `stood-up`, `items-transferred` fact carries a duration; `spoke` durations are monotone in word count; no seat's
  own lasting acts overlap each other. Mutation: drop the `lasting` call in `consumption` → the test names `eat`.
- **AC-AD-2** `mineworld replay` of that save reproduces every fact byte for byte.
- **AC-AD-3** A world without the changed packs (or with them disabled) keeps its `scripts/baselines.txt` keys.

## 8. PR split (proposed)

1. **AD-a — contract and kernel.** `ActionTime` on `Action`; `EventEnvelope.duration`; `Emission::lasting`; every
   shipped action declares its class (durations not yet stated); `CORE_CONCEPTS` §§10, 11, 17 and the `ARC-67` note;
   the contract test of I-AD-2 (vacuous until AD-b). Byte-identical goldens. The external `acme-fishing` pin needs a
   one-line `TIME = Process` release under `ARC-66` before AD-a can merge (Q-AD-5).
2. **AD-b — packs state durations.** conversation (with D-AD-4), consumption, economy, item-transfer, posture,
   group-activity, notices, price-survey, bodies; AC-AD-1/2/3; one baseline re-record.
3. **AD-c — readers.** `biography` / `perceived` printing; cognition memory view, episodes and summaries; fixture
   re-capture.

## 9. Open questions (each with a recommendation)

| # | Question | Recommendation |
| --- | --- | --- |
| Q-AD-1 | Should a spoken line or a meal become a Process (start and end facts) instead of a fact with a duration? | **No.** A Process per line doubles the facts of the busiest type (215 `spoke` in 2 days of Market Town) for no extra truth, since a line is not interrupted part-way in any shipped pack. Keep Processes for what can be interrupted or whose effect lands at the end. |
| Q-AD-2 | When a reply or a second act begins inside an earlier act's duration, should the world refuse (`Busy`) or record the overlap? | **Record it** in this effort (D-AD-5). Refusing would make headless replies wait a whole `PACE` (15 min). Revisit only if measured overlaps in hosted play look wrong; the remedy then is a pack's own `Busy`, never a kernel rule. |
| Q-AD-3 | How is speech length measured across languages? | **Words at 150 per minute**, a word being a whitespace token or one Han/kana/Hangul character; `words_per_minute` is a section parameter so a world can tune it. No per-language tables. |
| Q-AD-4 | Should every default (eat 600 s, buy 60 s …) be a world-configurable parameter now? | **Only where a section already exists** (conversation, posture, group-activity). Others stay compiled constants until a world needs another value; per-item-kind meal lengths are a later content request. |
| Q-AD-5 | External packs (`acme-fishing`) must declare `TIME`; does AD-a wait for them? | **Yes**: the pack owner releases a one-line change and re-pins under `ARC-66` in AD-a. A required constant is preferred over a default because a silent default is exactly the zero-duration gap this effort closes. |
| Q-AD-6 | Should walks get a calendar duration too (headless walks run at 0.045 m/s because `RUN_STEP` is 30 s)? | **Not in this effort.** Walk extent is cadence-made by operator ruling (`ARC-67`, `ARC-281`). If the operator wants realistic headless walking speed, the smallest lever is the headless `--stride` default (`ARC-341`), a separate decision. |
| Q-AD-7 | Field name: `duration` on the envelope? | **Yes**, `duration`, defined in `CORE_CONCEPTS` §17 as "act duration"; it is not a synonym of any defined term. |
| Q-AD-8 | Do the operator's default numbers (§4.3 table) need sources? | **No**: they are content defaults, ruled once at freeze, changed as content later. Only the speech rate cites a common figure (≈150 words per minute for conversational English). |
