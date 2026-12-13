# PR CC-d: a line takes speaking time — conversation length becomes a world rule

## DRAFT — not frozen

**Lifecycle:** DRAFT, awaiting the operator's answers to §10 and a red-team review. Nothing here authorises
implementation. Freezing requires an operator-approved `DESIGN FROZEN` header and the execution contract (§11).

**Effort:** `research-use`. This is one combined step/PR document for one PR, CC-d. It is the only authority for this
work.

**Commissioned by:** the operator, 2026-12-13, through the coordinator. #828's Q-RP-7 was ruled (A): "CC-d (per-line
speaking time) is commissioned as its own design document". The parent is
[`pr-research-parity.md`](pr-research-parity.md) (the "RP design"), frozen for RP-a and RP-b1. Its order is RP-a →
RP-b1 → **CC-d** → RP-b2.

**Reverses:** Q-CC-1 ("no per-line speaking time", ruled 2026-12-09 in
[`pr-conversation-closings.md`](pr-conversation-closings.md)), and action-duration's §3.3 "no per-line speech
duration". §3 gives the reversal rationale.

**Base:** `origin/main @ 6901a0fb0`. Worktree `/Users/yuema137/mineworld-worktrees/design-cc-d`, branch
`docs/pr-design-cc-d-speaking-time`.

**Author:** the RP design session, 2026-12-13 (a Claude Opus 5.5 subagent of the primary coordinator).

**Binding parents:**
- `CLAUDE.md` §1.1 (one set of rules for headless, 2D and 3D) and §4 rules 1, 2, 3, 7, 9, 10, 12, 15 and 16.
- `docs/CORE_CONCEPTS.md` §10 (Process) and §17 (time).
- `docs/decisions/ARC-67.md`, amended by the RP design's ARC-391 for walking.
- The RP design §5.2 (reply consults) and §5.4 (RP-b2's precondition).
- CC-a/CC-b (`pr-conversation-closings.md`: closings, parting, the guard).
- The memory rules *realism first*, *realistic defaults* and *tools first*.

---

## 0. Short answer

- **A `talk` (and a farewell with words) takes speaking time in world time.** The duration is
  `d = max(1 s, ceil(units / rate))`, where the units and the rate come from cited conversational speech-rate
  measurements (§4.1).
- **The line is heard as it begins.** `spoke` is stated at the request's instant, as today, and now carries `until`
  (the instant the line ends).
- **The speaker holds the floor until then.** The speaker's own next line, and a line to the speaker, are refused
  `Busy` until `until` (§4.3).
- **Silence is measured from the end of the last line, not from its start.** This applies to the conversation gap,
  the Process's last line and the continuation rule.
- **Every controller replies at the world's instant.**
  - In-process seats get their reply consult at `until` (RP-b1's `h + 1` becomes `max(h + 1, until)`).
  - LM seats hold a reply until the observation's instant reaches `until`.
  - Clients show the bubble for the line's duration and hold a player's send until the floor is free.
- **Conversation length becomes a property of what people say, not of any host.** This is RP-b2's precondition (B1
  of the RP review).
- **An honest limit, stated up front:** rule people say about five short lines, so their conversations will last
  about 10–20 s, still far below real ones. CC-d measures this. Whether the rule model needs a turn-continuation
  model before RP-b2 is Q-CCd-5.

---

## 1. Audit (repository truth at `6901a0fb0`)

| Item | Today | Evidence |
| --- | --- | --- |
| A line | An instant: `talk` is validated and resolved at the intent's `issued_at`, and states `spoke { speaker, listener, utterance }` (schema 1) | `systems/conversation/src/action.rs:30-47`; `event.rs:153-200`; `system.rs:137-230` |
| Utterance | At most 480 bytes of UTF-8 | `utterance.rs:13, 37-40` |
| Conversation Process | `first_line_at`, `last_line_at`, `lines`, `gap_s`, `closes_at`; the silence wake at `last_line_at + gap + 1`; `with_line_at(at)` | `process.rs:1-31, 92-181` |
| "Individual lines stay instants" | Stated as ARC-67 item 2 | `process.rs:30-31` |
| Continuation rule | `now − last heard (start instant) ≤ gap` | `closing.rs:264-285` |
| Gap | `CONVERSATION_GAP` 300 s, configurable per section | `system.rs:39` |
| `Busy` refusal | Exists in contracts | `contracts/src/action.rs:217` |
| Q-CC-1's reason for deferring | "It would amend ARC-67 … and would not bound the loop: about 2 s of speech per line against a 30 s headless stride (Yuan et al. 2006)" | `pr-conversation-closings.md:171, 327, 1028-1032` |
| Reply timing after RP-b1 | Reply consult at `h + 1` for in-process seats; LM seats trigger on `spoken_to` | RP design §5.2 |
| Measured conversation length | 3 s mean at the 900 s pace; 179 s at 60 s; both are cadence artefacts | RP design §1.3; `evidence/research-parity/measurements-20261212.txt` |
| Speech display | The 2D client shows speech bubbles from observed facts | `clients/2d/scripts/app.gd:103-104, 199-200` (`scene/speech.gd`) |
| Word segmentation | No `unicode-segmentation` in the workspace | `Cargo.lock` |

---

## 2. Invariants

| Id | Invariant |
| --- | --- |
| INV-CCd-1 | A line's duration is the conversation pack's: a pure function of the utterance and the configured rates. No host, client or controller supplies or changes it |
| INV-CCd-2 | The same world, seed and inputs give the same `spoke.until`, refusals and conversation extents in `run`, lockstep and the server, at every time scale and cadence |
| INV-CCd-3 | No rule reads the time scale (ARC-67 item 3) |
| INV-CCd-4 | A refused line changes nothing; an accepted one is heard by the same audience as today |
| INV-CCd-5 | Replay is byte-identical for new saves; older saves are refused by name (conversation `VERSION` bump, `spoke` schema 2) |

---

## 3. Reversal rationale

**Q-CC-1 was deferred for two reasons, and neither holds now.**

1. *"It would amend ARC-67."* The RP design (ARC-391) has already withdrawn ARC-67's "embodied" classification for
   walking. The same evidence applies to speech: a duration owned by nobody becomes a duration owned by the host. The
   RP audit measured conversation lengths of 3 s at the 900 s pace and 179 s at 60 s, from one world and one seed.
   After RP-b1's reply consults, conversations shrink to seconds in every host. That is consistent, but it describes
   people who speak instantly.
2. *"It would not bound the loop."* CC-d makes no claim to bound the loop. The loop is CC-a/CC-b's concern, and their
   guard and closings stay. CC-d is about what a conversation *is* in world time: RP-b2 needs a conversation length
   that comes from the world (RP review B1).

**What stays embodied:** *typing* a line. A human composes at human speed in wall time, and a model thinks in wall
time. Neither is a world quantity. What becomes world time is *saying* it.

---

## 4. Design

### 4.1 Duration of a line (D-CCd-1)

```text
units(utterance) = Σ over UAX #29 word segments that contain a letter or digit:
                     1 per segment in a script written without spaces (Han, Hiragana, Katakana, Thai …), per
                       character (one character ≈ one syllable in Mandarin);
                     1 per segment otherwise (one word)
d(utterance)     = max(1 s, ceil(words / word_rate + syllables / syllable_rate))
```

- **Word rate: 196 words per minute (3.27 words/s).** Yuan, Liberman and Cieri (2006), *Towards an integrated
  understanding of speaking rate in conversation*, Interspeech/ICSLP, 541–544. This is conversational English
  telephone speech, with a range of 111–291 wpm across conversations. The repository already cites it
  (`pr-conversation-closings.md:171`).
- **Syllable rate, for scripts without spaces:** the Mandarin conversational rate from the same paper, if it reports
  one (it analyses a Mandarin corpus as well). Otherwise Pellegrino, Coupé and Marsico (2011), *A cross-language
  perspective on speech information rate*, Language 87(3):539–558, which gives 5.18 syllables/s for Mandarin. Commit
  c1 reads both sources and cites the page; until then the value is marked **unverified**.
- **Turn transition gap:** about 200 ms (Stivers et al. 2009, *PNAS* 106:10587–10592; Levinson and Torreira 2015).
  That is below the 1 s granularity of `WorldTime`, so it rounds to zero: a reply may begin at `until`.
- **Configuration:** the conversation section takes `speech: { words_per_minute, syllables_per_second }`, both
  optional, with the defaults above. A value ≤ 0 or above 600 wpm / 15 syllables/s is refused at assembly, naming the
  file and key. A world for which speech timing makes no sense sets nothing; the duration is then never zero, only at
  least 1 s.
- **Worst case:** 480 bytes is about 80 English words, or 25 s. A 160-character Chinese line at 5.18/s takes 31 s.
- **Segmentation: adopt `unicode-segmentation`** (UAX #29; MIT/Apache-2.0; the standard Rust crate for it). It sits
  behind one private function in `conversation`, and a DEP record is written in c1 (REUSE_POLICY). The rejected
  alternative, splitting on whitespace and counting CJK characters ourselves, gets punctuation, emoji and mixed
  scripts wrong. That is the wheel-reinvention case.

### 4.2 Facts and state (D-CCd-2)

- `spoke` gains `until: WorldTime` (schema 2) and stays Place-audible as today. It is stated at the request's instant
  `t`. `until = t + d`. A reader that showed the line at `t` still does; a reader that needs the floor reads `until`.
- `ConversationHistory` entries record `until`. The continuation rule measures `now − last.until ≤ gap`, so silence is
  silence *after* someone stops talking.
- The `Conversation` Process records `last_line_at = until`, so `with_line_at(until)`. The silence wake moves to
  `until + gap + 1`. `closes_at` (CC-a's length backstop) still counts from `first_line_at`.
- **A new owned component `Speaking { until, listener }`** on the speaker, written at resolution. Whether it is
  current is judged by the intent's `issued_at`: `until > now` means the speaker is still speaking. It is overwritten
  by the next accepted line and never needs a wake.
  - It is disclosed to whoever perceives the speaker (`speaking { until }`), so that clients and models know when the
    floor frees.
  - Rejected alternative: keep the floor in the Conversation Process. A line to a *new* listener has no Process yet,
    and the speaker is busy whoever they speak to.
- A farewell with words (`end-conversation`) takes speaking time like a line. The parting it starts counts from
  `until`.

### 4.3 The floor (D-CCd-3, Q-CCd-2)

| Request at `t` | While | Answer |
| --- | --- | --- |
| `talk` by A | A's `Speaking.until > t` | `Busy`: still saying the last line |
| `talk` to A by B | A's `Speaking.until > t` | `Busy`: A is mid-line, whoever B is |
| `end-conversation` without words | any | accepted (taking leave is never forbidden, D-10 of CC-a) |
| `walk-to`, `move`, anything else | any | unchanged: people talk while walking |

`Busy` is the existing contract refusal, and its detail names `until`, so that a client can say "Alice is still
speaking". Interrupting is out of scope (Q-CCd-2).

### 4.4 Controllers reply at the world's instant (D-CCd-4)

- **In-process seats (RP-b1).** `SeatModel::addressed` returns `Option<WorldTime>` instead of `bool`: the instant to
  consult, `max(h + 1, spoke.until)`. Hosts (`run`, `PacedSeat`) schedule the reply consult there. RP-b1's resume rule
  becomes: pending replies are the addressed facts whose reply instant is ≥ `S`. These are recomputed from the facts
  with `h ≥ S − 31` (the longest line), not only `S − 1`. This amends RP-b1's trait, which is internal to cognition
  and the hosts. It is not a public contract, so the change is bounded and recorded in RP-b1's design note.
- **Rule and motivated.** No change to their decision logic. At the reply consult, `Speaking` of the person who spoke
  to them is no longer current, so their reply is admissible.
- **LM seats (hosted and lockstep).** A decided reply is held until an observation's `at ≥ until` of the line it
  answers. This uses observation time, never a wall clock.
  - In lockstep the step is 30 s, so the reply is submitted at the first step at or after `until`, and in practice
    nothing changes.
  - Hosted at scale 1, a consult takes 2–5 wall s and a line about 2–6 s, so a hold is short or absent.
  - A held reply that becomes stale (the conversation ended) is dropped by the existing stale-trigger rule (#821).
  - Files: `controller/seat.py`, `controller/lockstep.py`, `controller/situation.py`.
- **Players (2D and 3D).** The client draws the bubble for `(until − at) ÷ time_scale` wall seconds. A line the player
  sends while the floor is held is shown as "waiting" and sent when an observation reports the floor free. The server
  still refuses a premature one (`Busy`), and the client renders that refusal. The client holds only as a
  convenience; the authority is the server's. Typing stays the player's own time.

### 4.5 What it does to conversation length

`length ≈ Σ d(line) + Σ reply latency`. After CC-d, reply latency is 0–1 s for in-process seats, and a model's
consult time for LM seats (wall time × scale hosted; 0 in lockstep beyond the step grid).

Expected lengths, to be measured in c6:
- **rule** greetings and replies (2–7 words; 1–3 s each; about 5 lines): **10–20 s**;
- **LM** lines (about 15–30 words; 5–10 s each; tens of lines in the experiments-2 sessions): **minutes**.

For comparison, the CC design's natural conversation-length reference (Mastroianni et al. 2021, Study 1, p99 53 min)
is minutes to tens of minutes. CC-d makes length *honest*. It does not make rule people talkative. That is Q-CCd-5.

### 4.6 Ownership

| Concern | Owner |
| --- | --- |
| Line duration, the floor, `Speaking`, `spoke.until`, silence from the end | `conversation` |
| When a seat is consulted to reply | the host adapter, from `addressed` (cognition) |
| Holding a decided reply | the LM controller, by observation time |
| Bubble duration, holding a player's send | clients (presentation only) |

The kernel, contracts (`Busy` already exists), presence, movement and the server runtime are unchanged. The server
learns no conversation vocabulary.

---

## 5. Commit plan

Each planned commit tracks implementation, deterministic validation and LLM logic review as separate items, with
evidence.

### c1 — records

- **Scope:** new `docs/decisions/ARC-393.md` (speaking time is conversation's; §3's rationale), with dated notes on
  ARC-67 item 2 (saying a line is world time; typing stays embodied), `pr-conversation-closings.md` Q-CC-1 (reversed),
  and action-duration §3.3. New `docs/decisions/DEP-NN.md` (adopt `unicode-segmentation`). The sources of §4.1 are read
  and cited by page.
- [ ] Implementation
- [ ] Validation: link check
- [ ] Review: terminology; no requirement relaxed

### c2 — the conversation pack

- **Scope:** `systems/conversation/src/`:
  - `utterance.rs` (`units`, `duration`);
  - `component.rs` (`Speaking`; history entries with `until`);
  - `event.rs` (`Spoke` schema 2);
  - `system.rs` (validate: the floor; resolve: `until`, `Speaking`);
  - `closing.rs` and `process.rs` (silence from `until`);
  - the configuration decoder;
  - `VERSION` bump;
  - its tests.
- [ ] Implementation.
- [ ] Validation. `systems/conversation/tests/speaking.rs` (new):
  - (i) the duration of fixed English, Chinese and mixed utterances equals the formula, with a minimum of 1 s;
  - (ii) the speaker's second line before `until` is refused `Busy` and is accepted at `until`;
  - (iii) B's line to A mid-line is refused `Busy`;
  - (iv) a silence of `gap` measured from `until` continues the conversation, and `gap + 1` starts a new one;
  - (v) a farewell without words is accepted mid-line;
  - (vi) the Process's `last_line_at` equals `until`;
  - (vii) save, resume and replay are identical;
  - (viii) a pre-CC-d save is refused by name;
  - negative: bad `speech` configuration values are refused at assembly.
  - Existing CC-a tests are migrated: instants move by line durations, and the assertions keep their meaning.
- [ ] Review: `system.rs` (596 lines) must not pass about 650. The floor check goes in its own module (`floor.rs`).

### c3 — hosts and in-process seat models reply at `until`

- **Scope:** `cognition/decision` (`addressed` → `Option<WorldTime>`), `cognition/rule-controller`,
  `cognition/motivated`, `tools/cli/src/run.rs` (the reply schedule and the resume window), `tools/cli/src/hosted.rs`.
- [ ] Validation:
  - a rule seat addressed by a 3 s line replies at `t + 3`, in `run` and in the hosted test clock at scales 1 and 12;
  - kill-and-resume at `t + 1 … t + 3` gives the same history;
  - RP-b1's cadence-invariance test still passes (60 s vs 900 s).

### c4 — LM controller

- **Scope:** `cognition/lm-controller/src/mineworld_cognition/controller/{seat.py, lockstep.py, situation.py}`; the
  situation text says "Bob is still speaking" while the floor is held.
- [ ] Validation:
  - a recorded-cassette lockstep day is reproduced twice;
  - a hosted-seat test holds a reply until `at ≥ until`, then submits;
  - a stale held reply is dropped.

### c5 — clients

- **Scope:** `clients/2d/scripts/scene/speech.gd` and the chat send path; the 3D slice's speech display and send path;
  locale strings ("still speaking", "waiting").
- [ ] Validation:
  - Godot headless checks (macOS, Linux, Windows): the bubble lasts `(until − at)/scale` ±1 frame, and a held send goes
    out when the floor is free;
  - `tools/cli/tests/ac13_semantic_parity.rs` keeps passing.

### c6 — goldens and measurements

- **Scope:** re-record the conversation-touching goldens (decision summaries, posture-life, the CC-a fixtures), each
  with its reason. Evidence goes in `.structured-coding/plans/research-use/evidence/cc-d/`.
- [ ] Measurements, all free:
  - Market Town, rule and motivated, seeds 1–5, 7 days, pace 60 and 900 after RP-b1. Report: line duration
    distribution, conversation length (mean, median, p90), lines per conversation, talk share (with daylife's 60 s
    per-conversation floor removed for this comparison, since lines now carry their own time), `Busy` refusals per
    1 000 lines.
  - One recorded LM lockstep session (cassette): the same metrics.
- **Acceptance:**
  - line durations match the formula exactly;
  - conversation length is cadence-invariant (the RP-b1 relation);
  - `Busy` refusals of in-process seats are 0, since they reply at `until`;
  - rule conversation lengths are reported against §4.5's expectation and against Mastroianni's distribution, as an
    input to Q-CCd-5.

---

## 6. Tests and mutants

| Mutant | Must fail |
| --- | --- |
| M-1: `until = t` (no duration) | `speaking.rs` (i), (ii) |
| M-2: the gap measured from the line's start | `speaking.rs` (iv) |
| M-3: no floor check for a line *to* the speaker | (iii) |
| M-4: a reply consult at `h + 1`, ignoring `until` | c3's "replies at t + 3" test, and `Busy` refusals > 0 in c6 |
| M-5: the LM hold on wall time instead of observation time | c4's hosted test at scale 12 |
| M-6: duration scaled by the time scale anywhere | the parity case at scales 1 and 12 |
| M-7: whitespace word count (CJK line = 1 word) | (i), the Chinese case |

---

## 7. Interactions

| Work | Interaction |
| --- | --- |
| RP-a | Disjoint (movement); CC-d is based on it |
| RP-b1 | Prerequisite. CC-d amends `addressed` (bool → instant) and RP-b1's resume window (§4.4) |
| RP-b2 | Its precondition. RP-b2's calibration measures `D̄` after CC-d |
| CC-a / CC-b (#819) | Closings, parting and the guard are unchanged. Parting and the length backstop count as stated in §4.2. CC-b's guard counts lines, not seconds, so it is unchanged. Its "4 lines" threshold still holds |
| #825 LDL | `spoken_to` is unchanged; a reply is held until `until` (c4) |
| #807 Scheduled acts | A scheduled `talk` act is subject to the floor like any line; a refused act is retried at the next lattice consult inside its window, per #807's band |
| #816 MSG-a | Letters are not speech; unaffected |

---

## 8. Risks

| Risk | Mitigation |
| --- | --- |
| Players find `Busy` irritating | The client holds a send until the floor is free and says why; lines are a few seconds at scale 1 |
| Rule conversations stay seconds long | Stated, measured, and Q-CCd-5 |
| The speech rate is English-centric | A per-script syllable rate; configurable per world; the sources are cited |
| Long LM lines (up to about 25–31 s) block a reply | Realistic; a farewell without words is never blocked |

---

## 9. One PR

CC-d is a single PR. One pack owns the rule, and the host, controller and client changes are each small and follow
from it. It is about 6 commits.

---

## 10. Operator questions (each with a recommendation)

| Id | Question | Options | Recommendation |
| --- | --- | --- | --- |
| Q-CCd-1 | Where a line is heard: at its start (with `until`), or only when it ends | (A) at the start, `spoke` carries `until`; (B) `spoke` stated at the end | **(A).** Listeners hear words as they are said, clients show the bubble at once, and the fact's instant stays the request's |
| Q-CCd-2 | Interruptions | (A) none: a line to someone mid-line is refused `Busy`; (B) allow overlap; (C) a separate `interrupt` act later | **(A) now, (C) if a world needs it.** Turn-taking research has overlap as the exception (Stivers et al. 2009) |
| Q-CCd-3 | Speech-rate defaults | (A) 196 wpm (Yuan et al. 2006) and the Mandarin syllable rate from Yuan et al. or Pellegrino et al. (2011), configurable per world; (B) one rate for all scripts | **(A)** |
| Q-CCd-4 | Word segmentation | (A) adopt `unicode-segmentation` behind a private function (DEP record); (B) our own whitespace-and-CJK splitter | **(A)** (REUSE_POLICY: commodity infrastructure) |
| Q-CCd-5 | After CC-d, rule conversations are expected to last 10–20 s, so RP-b2's plausibility check would likely fail for `rule` | (A) decide at RP-b2's design, using c6's measurement: a turn-continuation model for `rule` (turn counts from conversation-analysis data) as its own PR, or RP-b2 calibrating `motivated` and the LM seats only; (B) decide now | **(A).** It needs c6's numbers |
| Q-CCd-6 | Players' sends while the floor is held | (A) the client holds the send and sends it when free; the server refuses premature ones; (B) the server queues it | **(A).** The server stays stateless about intents (ARC-27/ENGINEERING_RULES §8) |

---

## 11. Execution contract (to fill at freeze)

| Item | Value |
| --- | --- |
| Base | `origin/main` after RP-b1 merges |
| Worktree / branch | `/Users/yuema137/mineworld-worktrees/impl-cc-d`, `impl/cc-d-speaking-time` |
| Owner | one implementer subagent; red-team review of the design and the PR |
| Local validation | crate-scoped per commit; heavy runs through `cast-slots/with-slot.sh`; no local full-workspace runs (R-LOAD-1) |
| CI | impact-selected; client jobs on macOS, Linux and Windows; no `milestone` label |
| Spending | none; LM checks use recorded cassettes |
| Stop conditions | any rule reading the time scale; a server change that names conversation vocabulary; RP-b1 invariance failing after c3 |
| Merge | by the primary under the 2026-11-27 grants: CI green on the exact head, red-team review passed, a planted mutant caught. The save break is logged |

---

## 12. Progress

- [x] Audit (§1).
- [ ] Operator answers to §10.
- [ ] Red-team review.
- [ ] `DESIGN FROZEN`.
