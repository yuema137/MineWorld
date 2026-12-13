# Pre-registration — T2: information diffusion through conversation

**Status.** `DRAFT r3` pre-registration under the approved plan
[`research-plan-social-sim.md`](research-plan-social-sim.md) (APPROVED, operator 2026-12-07).
- **r3 (2026-12-09).** The news enters through the world rather than a persona sentence (operator: "这个为什么加在人物设定啊
  难道不是给alice发一个消息之类的", "why is this put in the character settings? shouldn't it be a message sent to Alice
  or something like that"; coordinator: seed through the `notices` inbox, "尽量真实", "as realistic as possible").
- **Before any run.** It must be red-teamed and frozen before the T2 pilots. No T2 luna call is made, exploratory
  ones included, until all three hold:
  - #768 (G-13) has merged;
  - the coordinator gives the go;
  - **prerequisite `announcer`** (§2.1) has merged. The coordinator assigned its design to the MA-3b lane on
    2026-12-09; it goes to the operator for freeze together with Q-T2-1 (§4), which stays open.

**Theme.** T2 of the plan (§4), targeting level 4. The plan's rules bind throughout: §2.1 level-4 conditions, §3.1
common method, §7 budget and stop rules, §8 phase 2c (exploration first), and the §9 rulings.
**Base.** `origin/main @ cf9beafd4` for the audit in §2.1. Worlds and scripts are in
`/Users/yuema137/mineworld-worktrees/_evidence/exp-social-2/` (`scripts/make_variants.py`). Per Q-RP-5, world
copies stay in the evidence directory.
**Author.** Delegated Claude subagent, lane `exp-social-1` (batch 2).

---

## 1. Question and interaction channel

How far does something one person learns travel through talk, through whom, and how faithfully? Does it reach
people the schedule never puts next to the source?

A message moves only from a speaker to a listener (or an overhearer, under the place audience). Reach is a
property of the chain of conversations, not of any one person (S-4). From r3 on, the chain starts at a fact in the
log, so it is traceable from its origin.

## 2. Setting: the news arrives as a notice in one person's inbox

| Item | Value |
| --- | --- |
| Mechanism | The `notices` System Pack (`ARC-115`, `systems/notices/`): a world declares topics, named publishers post, and each subscriber receives each notice. No shipped world enables it; the T2 variants do. |
| Topic | `rail`, `body: text`, `publishers: [clerk]`, `valid_for: { min: "1h", max: "48h" }`, `per_day: 1`, no `defaults.by_tag` (Market Town does not enable `attributes`, so the `notices:` person section is the source). |
| Publisher | A new seated Person in every T2 variant, `clerk` (Rosa Quint, the station clerk; her routine keeps her at the station by day), driven by the seeding model of §2.1. Not an LM seat in any arm. Excluded from every reach count. |
| Seed | At day 0, 07:00, the clerk posts on `rail`: "The 6:10 to Harbor City is cancelled tomorrow." `valid_for` 24 h. One post per session. |
| Worlds | Every T2 variant adds `notices`, the topic and the clerk to Market Town. Each person's persona is unchanged from Market Town, with no seed sentence. The variants differ only in who subscribes and in what is posted. |
| `t2-news-hub` | Alice subscribes to `rail` (`notices: { subscribe: [rail] }`); nobody else does. |
| `t2-news-peripheral` | Dev subscribes instead of Alice. |
| `t2-news-hub-cut` | As hub, plus `talk` forbidden in every place (`configure/conversation.yaml` regions). |
| `t2-news-none` | As hub, but the post is "The 6:10 runs on time tomorrow." It has no token, so this is the leakage arm. |
| People | 13: the 12 of Market Town (11 seats plus Otto) and the clerk (a seat). 11 seats are LM seats in all-LM arms. |
| Duration | 3 world days from 07:00 on day 0. |
| Token | "Harbor City". It occurs in no rule line, no persona and no system prompt text (audit, §6). From r3 on, its only origin is the seed notice. |
| LM | luna (`gpt-5.6-luna`, `reasoning = "off"`). Qwen (`qwen3.5:9b-q4_K_M-mwgate`, untuned) is reported. MA-3b lockstep: `mineworld run … --cognition -- python -m mineworld_cognition --lockstep`. `[recording] mode = "record"`, `[tiers] summarize = "none"`, `[controller] shuffle_people = true`. |
| Scripted | `rule` (the world's `decisions.yaml`) and `motivated` (`cognition/motivated/examples/social-cafe-all-motivated.yaml`), with #689 in effect. |

**The seed and its source are facts.**
- The post is one `notice-published` fact at day 0, 07:00, by the clerk, on `rail`.
- Its audience is `Visibility::Entities` = the topic's subscribers at that instant plus the publisher
  (`systems/notices/src/event.rs:265`, `system.rs:225`). In hub that is {Alice, clerk}.
- Every later telling is a `spoke` fact. The whole chain is in the log, from the post to the last listener.

### 2.1 Audit of main (`cf9beafd4`): what delivers one specified line to one Person at a set time

| Question | Finding | Evidence |
| --- | --- | --- |
| Does a per-Person inbox exist? | **Yes.** `notices`: the subscribers and the publisher receive `notice-published`; the board record is disclosed only to the observer, for topics the observer subscribes to or publishes. | `systems/notices/src/lib.rs`, `event.rs:265`, `component.rs:75`, `system.rs:434` |
| Can a non-subscriber see the notice? | **Not as a fact.** The fact's audience is subscribers ∪ publisher, fixed at the posting instant. The **board** shows current notices on the observer's topics, and `subscribe` is offered to every person for every declared topic, with no spatial requirement (`judge.rs:91`). So a later subscriber would see a still-current notice on their board. Mitigation in §6 (e). | `judge.rs:91`, `component.rs:75` |
| Who subscribes on their own? | Scripted seats never subscribe: `rule` and `motivated` never request `subscribe` (AC-b-6, `tools/cli/tests/notices.rs`, "no subscribed, unsubscribed or notice-published" in 30 days). LM seats are offered it and could take it. | `tools/cli/tests/notices.rs:22` |
| Does the LM prompt show the notice to the subscriber? | **Yes, through memory, not the board.** `notice-published` is rendered as a memory record: "<publisher> posted rail (valid until Day n HH:MM): \"<text>\"", importance 400 ("notable"). The board record is **not** rendered: `controller/situation.py` renders a fixed list of components, and the board is not among them. A later LM subscriber therefore sees no earlier notice. | `cognition/lm-controller/src/mineworld_cognition/memory/render/notices.py:85`, `memory/render/__init__.py:142`, `controller/situation.py:300` |
| Do `rule` / `motivated` read notices or relay them? | **No.** Neither reads `notice-published` or the board (no notice code in either crate). They relay only **heard speech**: `reply_to` (`cognition/rule-controller/src/act.rs:119`, used by paced `rule`, `paced.rs:455`, and by `motivated`, `model.rs:205`) answers a speaker with "Earlier, <Name> said \"…\" to me", quoting the newest line someone else said to them, cut at 80 characters (`QUOTED_AT_MOST`). | as cited |
| Can any in-process model post a **specified text** notice at a set time? | **No.** `price-reporter` posts only price bodies, at its slots. The LM's `publish-notice` filler posts only prices (`config.py:392`). `rule` and `motivated` never publish. The notices CLI tests publish through a protocol client. | `cognition/price-reporter/src/lib.rs`, `cognition/lm-controller/.../config.py:392`, `tools/cli/tests/notices.rs:17` |
| Can a decision list, a world event or a CLI flag inject the line? | **No.** A decision list picks a model and its parameters per seat; no installed model takes a scripted line. `happenings` announces Public happenings to everyone, not to one Person. `run` has no intent-injection flag. Otto has no seat, so he cannot act at all. | `cognition/installed/src/lib.rs` (models: rule, motivated, price-reporter, external lm); `systems/happenings/src/lib.rs` |
| A `spoke` seed instead? | **Also not deliverable.** No model says a specified line, and `talk` needs co-presence, so a set-time line to Alice would need Alice at the speaker's place at that instant. | `systems/conversation` talk requirement |

**The gap (to the coordinator before anything is built).** Main has the inbox, the visibility and the LM rendering.
It has **no deterministic way for a seated Person to post a specified text notice at a set time.**
- **Owning module:** a Controller Pack under `cognition/`, registered in `cognition/installed`. No kernel, contracts
  or System change.
- **Smallest design:** a new deterministic model `announcer` (`cognition/announcer`):
  - parameters in `decisions.yaml`: `posts: [{ day, at, topic, text, valid_for_minutes }]`;
  - one consult: if a post's instant lies in (t − pace, t] and `publish-notice` is offered for that topic, request
    `publish-notice { topic, body: text, valid_for }`. Otherwise behave as `rule` with its default parameters,
    the pattern of `price-reporter`'s band 3;
  - no state and no float. The slot logic is copied from `price-reporter`;
  - registration is one line in `cognition/installed` plus the manifest;
  - **red-team note on scope:** #798 (the `messages` design) independently proposes that a decision list can
    schedule `send-message` acts. One **scheduled-acts capability for decision lists** (publish-notice,
    send-message and the like) may serve both better than a one-off `announcer` pack. The coordinator decides the
    shape with the MA-3b lane. T2 needs only "post this text on this topic at this instant from this seat." The template determinism test
    (`tools/cli/tests/decision_models.rs`) then covers it with no test edited;
  - `notices` judges the post as for any publisher.
- It is not built in this lane (the lane brief excludes controllers). Assigned by the coordinator to the MA-3b lane (2026-12-09); its PR design goes to
  the operator for freeze with Q-T2-1.

## 3. Arms and seeds

| Arm | World | Seats | Seeds | Role |
| --- | --- | --- | --- | --- |
| A-luna-hub | hub | 11 luna; clerk `announcer` | exploratory 201+; pilots 101–102; confirmatory 1…n | primary LM arm |
| A-seedluna-hub | hub | Alice luna; the others `rule`; clerk `announcer` | 1…n, paired with A-luna-hub | **level-4 comparator** (H2.1, H2.1-x): the same seed and the same seed prompts; only the listeners differ |
| A-rule-hub, A-mot-hub | hub | all `rule` / all `motivated`; clerk `announcer` | 1…30 | level 2 (H2.5) and the exposure and talk-volume reference. Token 0 **by construction** (§4 note) |
| A-cut | hub-cut | 11 luna | 1…n, paired | channel-cut sanity check (plan §2.1 4b); 0 by construction for S |
| A-luna-periph | peripheral | 11 luna | 1…n, paired | H2.4 (secondary) |
| A-luna-private | hub, plus `spoke` audience `participants` | 11 luna | 1…n, paired | H2.3 (secondary) |
| A-qwen-hub | hub | 11 Qwen | 1…3 | reported (D-5) |
| A-nonews | none | 11 luna | 1…2 | **leakage evidence** with audit (a): the token must occur 0 times |

**Exploration first (plan §8, phase 2c).**
- T2's exploratory round is 1–3 A-luna-hub sessions of 1–2 world days on seeds 201+, plus one A-seedluna-hub
  session.
- What is read:
  - does Alice say the news at all;
  - to whom, and in what words;
  - does anyone carry it on;
  - does anyone subscribe to `rail`;
  - is the seed visible in Alice's prompt at her first consult after 07:00?
- A findings note follows. The pilots run only if exploration shows the news moving at all.

**n** is set after the pilots, by the plan's §2.1 item 1 simulation of the sign-flip test.
- Pilots are A-luna-hub and A-seedluna-hub, seeds 101–102.
- **Pilot gate.**
  - If either all-luna pilot has S ≤ 3, the theme goes back to the operator before any confirmatory session.
  - If Alice's prompts never carry the seed (§6 f), the theme goes back to the operator.
  - If n > 5, the theme goes back to the operator (ruling Q-RP-4).

## 4. Outcome definitions (computed on facts, identically in every arm)

Facts come from the union of every person's `perceived --json` (`scripts/run_one.sh`, `extract.py` with text kept
for the token search). `extract.py` keeps `notice-published`, `subscribed` and `unsubscribed` (added in r3).
- **Seed person.** The subscriber who receives the token notice: Alice in hub, Dev in peripheral. They are
  *informed* at the `notice-published` fact.
- **Population.** The 13 people minus the seed person and the clerk: 11 people.
- **Told.** Person p is *told* at the first `spoke` fact whose `listener` is p and whose utterance contains the token
  (case-insensitive "harbor city"). The teller is that fact's speaker.
- **First-hand / second-hand.** p is *first-hand* if their first telling has the seed person as speaker; otherwise
  *second-hand*. The clerk can be a teller only by relaying heard speech: `announcer` behaves as `rule`, which
  never reads notices.
- **Reach R(t).** The number of the population told by world time t.
- **Second-hand reach S.** The number told second-hand by day 3, never by the seed person. **Primary outcome.**
- **Exposure opportunity O.** For each person not yet told: the co-present seconds (same place, by the
  `person-entered-place` timeline) with any already-told person or the seed person, from the seed fact until the
  person is told or the run ends. O is the sum over people, in hours. *Reach per exposure-hour* is R(day 3) / O
  (reported).
- **Second-hand exposure O₂.** As O, but counting only co-presence with already-told people who are not the seed
  person. *Second-hand reach per exposure-hour* is S / O₂ (the H2.1-x measure). **When O₂ = 0, the ratio is 0.**
- **Talk volume.** `spoke` per person-day.
- **Fidelity.** The share of the token lines that are not the seed person's and that also contain "cancel".
- **Time to 50 % reach.** The first t with R(t) ≥ 6. If never reached, it is 3 days (censored).
- **Who told whom.** The tree from the `notice-published` fact, with depth and branching, as descriptive output.
- **Seed latency (new in r3).** From the seed fact to the seed person's first token line.

**Design fact under r3 (what in-world seeding changes and what it does not).**
- **What changes.** The seed and its source are facts (§2). The chain is traceable from the clerk's post. The
  persona audit item becomes "no persona mentions the news".
- **What does not change: scripted arms still carry no token by construction.** `rule` and `motivated` do not read
  notices (§2.1). In A-rule-hub and A-mot-hub the seed person therefore never says the token, and S = 0 by
  construction, exactly as under r2.
  - The coordinator's expectation that rule/motivated could relay mechanically "via recall" holds only for a
    **heard** line: `reply_to` quotes speech, never a notice.
  - So H2.1-s stays report-only, and **the primary contrast is unchanged**: A-luna-hub against A-seedluna-hub.
  - Seed-only-luna stays the level-4 comparator and is not demoted to secondary.
- **What scripted listeners do in A-seedluna-hub.** Alice (luna) reads the notice from memory and may say it. A
  `rule` listener who heard her quotes her line (80 characters) to the next person who speaks to them. That
  person is told second-hand if the token falls within the quote. Whether a later hop still carries the token depends
  on the exact prefixes `reply_to` writes and on where "Harbor City" sits in each quoted line. The maximum
  mechanical hop depth is therefore **not asserted; it is measured** (red-team F1 on r3). It is measured twice: in the
  scripted phase-1 arms, as the maximum depth to which any quoted line survives (H2.5); and in every A-seedluna-hub
  session (exploratory, pilot and confirmatory), as the maximum depth at which the token itself survives. Both are
  reported. The comparator's S is small but
  not 0 by construction.
- **Seedluna is not a biased comparator (red-team, r3 review).** Alice's notice, its memory record and the clerk's
  scripted seat are identical in both arms; only the listeners differ. Any change in how much Alice repeats the news
  because her listeners are LMs is part of the treatment ("LM listeners"), not a bias.
- **Q-T2-1 (to the coordinator and operator).**
  - **(a) Keep it as above.** Notices seed; scripted arms are report-only for the token. *Recommended*: it changes
    no controller, and the seed-only-luna contrast already isolates what LM listeners add.
  - **(b) Also make scripted people read their inbox.** `rule`'s `reply_to` would gain "I read on <topic>: …". This
    is a controller change (owning modules `cognition/rule-controller`, `cognition/motivated`), with its own PR
    design. H2.1-s would then become a real level-2/3 contrast. Its relaying mechanism would be hand-written, so it
    shows what a fixed relaying rule achieves, not a natural baseline.
  - Exploration (phase 2c) runs under (a) in either case.

**Primary contrasts (re-derived for r3; unchanged in form).**
- **H2.1 (primary).** d_s = S(A-luna-hub) − S(A-seedluna-hub), paired by seed, Δ = 2.5 (at least 3 more people).
  LM listeners relay to people the seed person never told, beyond what mechanical relays achieve.
- **H2.1-x (co-primary).** d_s = S / O₂ (A-luna-hub) − S / O₂ (A-seedluna-hub), paired by seed, Δ = 0. The gain
  is relaying, not LM people moving differently and so being exposed for more hours.
- Both are needed. Prompt leakage is controlled by the identical seed fact and seed prompts in both arms, plus the
  audit (§6). Position bias is controlled by `shuffle_people` (§6 c–d).

### Normal life: a validity check on every LM session (pre-registered 2026-12-12, before any run)

Operator direction, 2026-12-12: "社会模拟我们一定要让人们正常生活 而不是纯对话；越真实越好" ("in social simulation people must
live normal lives, not only converse; the more realistic the better"). A session is evidence only if its LM people
lived recognisable days: sleep, meals, work and pay, errands, moving between places, with talk as one part of life.

- **Measure.** `scripts/daylife.py` on extracted facts. The world begins at 07:00, so person-day d is
  [07:00 + d days, 07:00 + d + 1 days). Each minute of a person-day is assigned once, in the order sleep > meal >
  work > travel > talk > idle:

  | Category | Interval |
  | --- | --- |
  | sleep | `fell-asleep` to the next `woke` |
  | meal | `meal-ended` [started, at] |
  | work | `shift-ended` [at − worked, at] |
  | travel | `walk-started` to the next `walk-ended` |
  | talk | `conversation-ended` [first line, last line], at least 60 s |
  | idle | the rest |

  Talk is also reported non-exclusively, as the union of conversation time including talk at work.
- **Reference.** U.S. Bureau of Labor Statistics, *American Time Use Survey — 2025 annual averages*, Table 1, "Time
  spent in primary activities", people 15 and over, average hours per day
  (<https://www.bls.gov/news.release/atus.t01.htm>, read 2026-12-12):

  | ATUS activity | Hours per day (all persons) | Hours per day (people who did it) |
  | --- | --- | --- |
  | Sleeping | 9.03 | 9.04 (99.9 % sleep on a given day) |
  | Eating and drinking | 1.21 | 1.25 (96.9 % eat) |
  | Working | 3.03 | 7.65 (39.6 % work on a given day) |
  | Purchasing goods and services | 0.69 | 1.74 |
  | Household activities | 1.99 | 2.46 |
  | Leisure and sports | 5.16 | — |
  | Socializing and communicating | 0.58 | 1.92 (30.4 %) |

  ATUS counts related travel inside each category (its footnote 1). The world's separate travel share is therefore
  reported, not compared.
- **Report.** Mean hours per person-day by category, for LM people and, as a reference, for scripted people,
  beside the ATUS column.
- **Flags per LM person-day.** These are gross-deviation thresholds, fixed now from ATUS, not fitted to any session:

  | Flag | Condition | Basis |
  | --- | --- | --- |
  | `sleep_low` | sleep < 4 h | ATUS 9.03 h |
  | `sleep_high` | sleep > 16 h | |
  | `no_meal` | no meal ended | 96.9 % eat on a given day |
  | `talk_high` | non-exclusive talk > 4 h | about 2 × the 1.92 h of people who socialised |
  | `work_low` | a shift ended with worked < 50 % of its scheduled length | |
  | `still` | no `person-entered-place` | never moved between places |

  A person-day with any flag is abnormal.
- **Verdict.** A session is **INVALID** when more than **25 %** of its LM person-days are abnormal. An invalid
  session is kept in the evidence, excluded from the primary test, and counted by arm. It is subject to the same
  guards as the loop-share rule: the theme stops on an arm difference of 2 or more; seed pairs are removed and
  replaced from the pre-listed seeds 61–65; the n floor is re-checked; and an all-seeds sensitivity analysis is
  reported. The verdict file is committed with its hash before outcomes are read, as for loop share.
- **Applied to round 1 (exploratory, after the fact; the thresholds were set from ATUS, not from it).** 12 of 12 LM
  person-days were abnormal, so the session is INVALID.
  - The LM workers **never slept**: 0 h in 2 days, against 9.03 h.
  - 7 of 12 LM person-days had no place change.
  - 2 had no meal.
  - 2 talked more than 4 h.

  Evidence: `evidence/experiments-2/explore-round1.md` §6.

### Loop share: a degeneracy check on every LM session (r2, after red-team review 2026-12-09)

Added after exploratory round 1 (`evidence/experiments-2/explore-round1.md`, F1). In the one session run, LM people
answered each other every stride, and the LM speakers' normalised loop share was 0.789. **All LM sessions are on
hold** until the conversation norm and the LM-controller guard merge (operator ruling 2026-12-09: "世界规则 +
控制器兜底", world rules plus a controller safeguard). Red-team review: `_reviews/prereg-loopshare-20261209.md`
(F1–F4, applied here).

- **Measure.** `scripts/loop_share.py`, run on facts extracted with utterance text. Every session of this study is
  extracted with `--keep-text`.
  - **Normal form:** NFC, casefold, whitespace collapsed, punctuation removed, digits mapped to `#`.
  - **Repeat:** a line whose normal form equals any of the speaker's **last 3** lines to the same listener. So
    alternation (A, B, A, B) and near-duplicates count. A line with no listener is keyed to "-".
  - **Reported per session:**
    - `norm_share`, **the gate**: repeats in normal form over lines in scope;
    - `exact_share`, the same on raw text;
    - `distinct_ratio`, distinct normal forms over lines, a model-free signal;
    - `top_pair_share`;
    - `longest_run`: consecutive repeats on one (speaker, listener) key; a non-repeat ends the run.
- **Scope (F2).** The gate counts **only LM speakers' lines** (`--lm-speakers` = the Person ids of the seats the arm's decision list assigns to `lm`, derived by
  `scripts/lm_speakers.py` from `mineworld decisions … --json`, the world's person files and `people.tsv`; red-team N4). In mixed worlds the scripted speakers' lines are excluded. `rule`'s replies are templated (plan G-22), so
  scripted loop share is high by design. It is reported as a **reference** row and **never gates**.
- **Bound (F3).** **B = 0.10, fixed now**, before any further session. The cost re-estimate session after the fix
  is a pilot outside the confirmatory data. Through a recorded amendment it may **tighten** B, never loosen it.
- **Amendment LS-1 (pre-confirmatory, 2026-12-12; operator ruling relayed by the coordinator).** "loop_share's repeat
  window stays within one conversation. Re-greetings in later conversations are not repeats."
  - The window of the last 3 lines now holds only the current conversation's lines.
  - A `conversation-started` or `conversation-ended` fact for the pair (CC-a, conversation v7) empties both
    speakers' windows and ends their runs. Facts are taken in id order.
  - A file without those facts, and any line with no listener, falls back to 300 s of silence in the pair
    (conversation's default `gap`).
  - B stays **0.10**. The gate, the scope (LM speakers only) and every guard are unchanged.
  - Made before any confirmatory session, and recorded in every pre-registration.
  - Values under LS-1:

    | Session | LM-speaker `norm_share` | Lines | Verdict at B = 0.10 |
    | --- | --- | --- | --- |
    | Round 1 (x-t3-resp-on-s201, before CC-a and CC-b) | **0.778** | 2 021 | degenerate |
    | CC-b Gate 1 (`_evidence/cc-b/gate1/s1`, re-extracted from a copy of its save) | **0.020** | 101 | under B |

    Gate 1's spoke-only file under the 300 s fallback gives the same 0.020.
- **Degenerate session.** An LM-scoped session with `norm_share` > B. It is kept in the evidence and excluded from
  the primary test, with the count stated.
- **Guards on exclusion (F4).** Degeneracy can depend on the arm, so exclusion selects on a post-treatment
  variable. Therefore:
  - **Counts by arm** are reported for every contrast.
  - **If two arms of one contrast differ by 2 or more** degenerate sessions, the theme stops and goes back to the
    coordinator.
  - **Pairing.** A degenerate seed is removed from both arms of its paired contrast.
  - **Replacement seeds, pre-listed now, used in this order:** 61, 62, 63, 64, 65. A replacement seed runs in
    every arm of the contrast, including its free scripted baselines.
  - **Floor.** The sign-flip floor (n ≥ 5; n ≥ 6 where Holm applies) is checked after removal and replacement. If
    replacements run out below the floor, the theme stops.
  - **Sensitivity.** Every primary test is also reported on **all seeds**, degenerate ones included, beside the
    gated result. A verdict that holds only in one of the two is reported as such.
- **Mechanical order (F4).** Exclusions are fixed before any outcome is computed:
  - `loop_share.py --out` writes the session's degeneracy file;
  - the file is committed with a record file holding its SHA-256 (`shasum -a 256 FILE > FILE.sha256`);
  - every LM outcome script starts with `gate.require(record, labels)` (`scripts/gate.py`). That call refuses to
    run if the file is missing, its hash differs from the committed record, any row's bound exceeds 0.10, or any
    session label the script uses has no row (red-team N1–N3). It returns the degenerate labels to exclude.
  - Report only (N5): `ack_share`, the share of repeats that are 1–2 word acknowledgements. It never enters the
    gate.
- **Closings (CC-a, conversation v7; added 2026-12-12).** Every LM world of this study carries the research
  closings content: `longest_minutes: 53, part_after_length: true` (Q-CC-2), built by `make_variants.py … --closings`
  into `worlds-v7/`. `scripts/closings.py` reads each `conversation-ended` fact's `how` field and reports, per
  session and by arm:
  - counts by `how`: silence, farewell, length, begun-anew;
  - median lines and minutes;
  - the longest conversation.

  A `length` closing means a pair reached the 53-minute anti-degeneracy backstop. The share of LM conversations
  ending by `length` is reported beside loop share as a second degeneracy signal. It is **report only**; the gate
  stays `norm_share` > B.
  The validation run (`rule`, seed 1, 2 days, `worlds-v7/mt-two-quarters-decay30`) read 193 conversations, all
  `how: silence`. It also confirmed F2: `rule`'s reference loop share is 0.150, above B, because its replies are
  templated.
  - The scripted arms' existing analyses are not gated (F2).

## 5. Hypotheses, tests, thresholds

All LM contrasts are paired by seed:
- **Test.** The exact one-sided sign-flip test on d_s − Δ (H0: mean ≤ Δ), α = 0.05. **Zeros** (d_s − Δ = 0, possible
  only for H2.1-x) **count against**: they get a negative sign.
- **Estimate.** A t-interval for the mean of d_s.
- Scripted arms use 30 seeds, with bootstrap intervals (plan §3.1).
- Exploratory sessions (seeds 201+) enter no test.

| ID | Level | Hypothesis | d_s and Δ | Counts against |
| --- | --- | --- | --- | --- |
| **H2.1 (primary)** | 4 | LM listeners relay the news to people the seed person never told | d_s = S(A-luna-hub) − S(A-seedluna-hub), paired; **Δ = 2.5** | not significant |
| **H2.1-x (co-primary)** | 4 | The gain is relaying, not movement | d_s = S / O₂ (A-luna-hub) − S / O₂ (A-seedluna-hub), paired; Δ = 0; R / O reported beside it | not significant |
| H2.1-c | — (sanity check) | Channel cut: no telling without talk | the token appears in no `spoke` fact of A-cut | any occurrence |
| H2.1-s | — (report only under Q-T2-1 (a)) | Scripted contrast of plan §4 | S(A-luna-hub) − max(S(A-rule-hub), S(A-mot-hub)); the latter are 0 by construction under (a) | not evidence |
| H2.2 | 4 | Fidelity | share ≥ 0.8 in A-luna-hub (session mean) | < 0.5 |
| H2.3 | 3/4 (secondary) | Overhearing widens reach | d_s = R(A-luna-hub) − R(A-luna-private), Δ = 2.5 | not significant |
| H2.4 | 3/4 (secondary) | Seed position matters | d_s = T50(peripheral) − T50(hub), Δ = 0 | not significant |
| H2.5 | 2 | `rule` relays attributions mechanically | in A-rule-hub, attributed third-party mentions ("Earlier, <Name> said …") exist (batch-1 replication, `scripts/diff_r.py`); the **maximum hop depth** of a quoted line is measured and reported, not asserted (F1), on A-rule-hub and on A-seedluna-hub (the token's own hop depth) | — (descriptive) |

**Level-4 verdict for T2** requires all of the following. Otherwise the theme is graded at the highest level whose
conditions hold:
- H2.1 and H2.1-x, both significant;
- the audit (§6);
- every LM save replaying from its cassette;
- G-13 in effect.

Qwen's results are reported beside luna's; a Qwen-only shortfall is a model limitation.

## 6. Leakage audit (plan §2.1 4a), re-checked for in-world seeding

Scripts scan every recorded prompt in every cassette and every person's perceived facts.
- **(a) Prompts.** The token appears in an LM prompt only:
  - in the seed person's memory as the rendered notice ("… posted rail …: \"The 6:10 to Harbor City …\""), or
  - inside perceived speech, or memory of speech.

  It is in no persona, no system text, and no other person's prompt outside speech. The clerk has no prompt.
- **(a′) Facts (new in r3).** Over every person's `perceived --json`, a `notice-published` fact carrying the token
  appears only for the seed person and the clerk. This is checked against presence's export, as `notices.rs` AC-b-8
  does. Any other recipient voids the session.
- **(b) Wording.** None of these phrases appears in any persona or system text: "tell", "spread", "mention",
  "news", "pass on", "let people know", "inform". From r3 on, no persona mentions trains, Harbor City or the clerk's
  notice. The notice's own text is the only source.
- **(c) Shuffling.** Every T2 session's controller configuration has `shuffle_people = true` for every seat, set per
  session (all seats on, or all off). The per-seat override is used only in checks, never in a study arm.
- **(d) Offer order.** #768 shuffles "People here" and "I can talk to", but not the numbered offers. For every LM
  decision that names a person, the analysis records the chosen item's list position from the cassette. That
  position is a covariate.
- **(e) Subscriptions (new in r3).** `subscribe rail` is offered to every person (§2.1). Every `subscribed` or
  `unsubscribed` fact is extracted.
  - A subscription by anyone other than the seed person, while the seed notice is current, is reported.
  - The LM prompt does not render the board, so such a subscriber sees no earlier notice. Audit (a) still checks
    their prompts.
  - Any token reaching a prompt by that route voids the session.
  - Scripted seats never subscribe (AC-b-6).
  - If a future change renders the board in the LM prompt, (e) catches it by construction: any token reaching a
    non-seed prompt outside speech voids the session.
- **(f) Seed delivery (new in r3).** In every LM session, the seed person's first consult after the seed fact must
  carry the notice in its prompt. If recall drops it, the session is reported as **unseeded**, and that counts
  against the pilot gate. Seed latency (§4) is reported.

Any violation of (a), (a′), (b) or (c) voids the session.

## 7. Runs, cost and stop rules

**Operator ruling (2026-12-09; plan §9 Q-RP-9).** The budget is US$100, with a hard stop at **US$95.0**.
- Every confirmatory n comes from the pilots, at most 7 per arm. More than 7 goes back to the operator.
- The secondary arms and the channel cut run at full counts, paired by seed.

Per-session cost:
-  About **US$0.495** per 3-day session with 11 LM seats; the clerk is not an LM seat.
- seed-luna (1 LM seat): about US$0.045.

Planned spend:
- **Exploratory (phase 2c, own ledger line).** 1–3 all-luna sessions of 1–2 days (US$0.17–0.33 each) plus one
  seed-luna session: at most about **US$1.0**, inside the plan's US$3 exploratory allowance.
- **Pilots.** 2 all-luna sessions (US$0.99) and 2 seed-luna sessions (US$0.09).
- **Confirmatory, at n per arm (5 ≤ n ≤ 7):** A-luna-hub, A-seedluna-hub, A-cut, A-luna-periph and A-luna-private,
  n each; A-nonews 2.
- **At n = 7:** 32 all-luna sessions (US$15.84) plus 9 seed-luna (US$0.41): **US$16.25**, plus exploration (≤ US$1.0, counted in the plan's exploratory allowance). At n = 5: about US$12.20. Plan total at n = 7 in every theme: US$82.07, with a margin of US$9.93 under the US$95.0 hard stop (plan §7).

Afterwards and limits:
- After the pilots, the measured cost, tokens per consult, call vs consult counts and SD_d are recorded here before
  any confirmatory session.
- Qwen: 3 sessions with the machine reserved (`cast-slots` priority); no money.
- **Stop.** Any of these returns to the operator: n > 7, a cost above the estimate, the pilot gate (§3), or
  unseeded sessions (§6 f).

## 8. What this does not show

- Spread among people who hold opinions: there is no Stance or Issue (G-6), so it is news, not opinion.
- Anything about real people's rumour spreading (S-3).
- Spread beyond 3 days or in other worlds, unless run later.
- How news reaches a person in the first place: one subscription and one notice are the experimenter's
  intervention. Only what happens after the inbox is measured.

## 9. Phase-1 status (scripted arms, run 2026-12-07 on `0d446145b`, under the r2 persona seed)

**Exploratory context only (2026-12-12).** These runs used the old `run` cadence (stride 30, pace 900) and pre-home, pre-closings worlds (plan §8). The scripted baselines are re-run on `worlds-v7` at the hosted cadence (`--stride 12 --pace 60`) before any confirmatory use.

Each arm ran 30 seeds × 3 days with faults 0. Evidence: `evidence/experiments-2/results/phase1-t2-*.tsv`.

| Arm | `spoke` / 3 days | distinct pairs | token "Harbor City" in any fact | attributed third-party mentions told (pairs) |
| --- | --- | --- | --- | --- |
| A-rule-hub | 380 [349, 402] | 38.2 | **0 in 30/30** | 36.2, of which 16.3 before any direct contact |
| A-mot-hub | 58 [53, 62] | 17.0 | **0 in 30/30** | 6.7, of which 4.1 before direct contact |
| A-rule-peripheral | identical to hub, seed by seed (rule ignores personas) | | 0 | |
| A-mot-peripheral | 58 [52, 62]; differs from hub in a few seeds (world ids differ; under investigation, not a T2 measure) | | 0 | |

- **H2.5 holds.** `rule` relays attributions mechanically.
- Talk volume under `motivated` after #689 is about 1/7 of `rule`'s.
- **Under r3 these runs must be redone** on the notices worlds, because adding the clerk and `notices` changes the
  population and the composition. They need no luna, so they run once `announcer` exists. The token stays 0 by
  construction under Q-T2-1 (a).
