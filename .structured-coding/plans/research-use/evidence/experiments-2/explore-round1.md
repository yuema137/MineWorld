# Exploratory round 1 (phase 2c), 2026-12-09: findings

**Status.** Exploratory (plan §8 phase 2c). These sessions enter no test and set no threshold.
**Build.** Binary and LM controller from `research/experiments-2 @ dbbe7f087`: main `e40c664a1`, including #768
`shuffle_people`.
**Evidence.** `/Users/yuema137/mineworld-worktrees/_evidence/exp-social-2/explore/` holds:
- the session script `explore.sh`, the controller configuration `luna.toml` and the decision lists;
- per session: `run.txt`, `calls.jsonl` (the cassette, prompts included), `facts.tsv.gz` (utterance text kept), the
  kept save and `all.jsonl.gz`.

**Spend.** US$0.9724 (2 131 calls, 3 848 009 input and 169 002 output tokens). It is logged on its own exploratory
line in `spend-ledger.md`.

## 1. What ran

One session of the four planned.

| Session | World | Seats | Seed | Days | Calls | Cost | Wall |
| --- | --- | --- | --- | --- | --- | --- | --- |
| x-t3-resp-on-s201 | `mt-jobs-resp`, certain ballot "on" (the fine in force from day 0, 09:30) | 6 workers (Alice, Bob, Carol, Erin, Felix, Ivan) on luna; the voters and the rest on `rule` | 201 | 2 | 2 131 | US$0.97 | 62 min |

The other three sessions are **not run** (T3 off, T3 persuasion and T1/T6 decay30), because of finding F1.

## 2. Findings

**F1. LM people who talk to each other never stop: polite ping-pong loops dominate talk and cost.**
- 2 164 `spoke` facts in 2 days. Only 507 distinct lines.
- Two pairs produced **83 %** of all talk:

  | Pair | Lines |
  | --- | --- |
  | Alice ↔ Bob | 973 |
  | Carol ↔ Felix | 818 |

- The two most frequent lines, repeated every 30 world seconds (one stride) for hours:

  | Count | Speaker | Line |
  | --- | --- | --- |
  | 484× | Alice | "You're welcome, Bob. Enjoy the quiet start." |
  | 483× | Bob | "Thanks, Alice. I will." |

- Felix and Carol loop the same way:

  > Felix: "I'm checking the ready-to-eat food now—one more thing!"
  > Carol: "You told me you're checking the ready-to-eat food before eating. Go ahead, Felix."

  The pair repeats every 30 s (day 1, about 17:00 onward).
- **Mechanism, from the code.**
  - The LM controller consults a seat whenever it is spoken to (trigger T1,
    `cognition/lm-controller/src/mineworld_cognition/controller/triggers.py`).
  - In lockstep every consult is waited for, at every stride.
  - luna answers almost every line with another `say`. Neither side ever leaves the exchange.
  - Nothing in the world limits it. `conversation`'s `gap` only splits conversations; it does not rate-limit talk.
- **Consequences.**
  - **Cost.** US$0.081 per LM seat-day, against the plan's ≈ US$0.012 (plan §7: US$0.42 for 12 seats × 3 days),
    about **7× the estimate**. Most of it is the loops. At this rate every plan figure in §7 and in each
    pre-registration's cost section is wrong by about that factor. For example, T1's L-luna alone (11 seats × 5 days × 7 sessions) would cost
    about US$31.
  - **Validity.** Talk volume, partner choice, pair counts (T1), exposure hours and telling (T2) would be dominated
    by two looping pairs. That is an artefact of the controller, not social behaviour.
  - **This meets the stop rule** ("a cost above the estimate returns to the operator", plan §7 and every prereg §7).
    No further session is started.

**F2. Under the fine, the LM workers were almost never late, and nobody spoke about the rule.**
- The provision passed at day 0, 09:30 (3–0, as designed). Every LM prompt shows "Fines for lateness
  (lateness-fines): in force" once enacted. All 2 131 prompts carry the provision line; before enactment it says "not in force".
- 2 days had 1 `late-for-shift` (Bob, 32 minutes, day 0) with one `wage-deduction-due` of 165.
- The scripted pilot (`rule`, seed 1, 3 days) had 16.
- 0 of 2 164 lines mention a fine, lateness, a deduction, a vote or the ballot.
- **Reading, exploratory only.** It is not attributable to the fine. Two LM workers (Alice, Felix) never moved
  (`move 0`) and spent the days in a talk loop at work. Low lateness may come from staying put, not from the rule.
  Without the off arm there is no contrast.

**F3. Mixed LM–`rule` exchanges show `rule`'s echo template nesting into itself.** In the cross-type exchanges:

> Ivan (luna) to Hana (`rule`): "Good morning, Hana. I'm meant to be at Station Hall already … do you know a quicker
> way there?"
> Hana: "I remember you. You said "Have you been here long?". Earlier, someone else said "Good morning, Hana. I'm
> meant to be at Station Hall already, but I've only just …" to me."

Between two `rule` people the echo nests:

> Grace: "I remember you. You said "I remember you. You said "I remember you. You said "Bu…". You are the first person
> to speak to me here."

- This matters for T2's seed-only-luna comparator, whose listeners are `rule`. It also matters for T3's L-resp mixed
  design.
- The relaying the comparator credits is exactly this template. Its hop depth is now measured, not asserted
  (prereg-t2 F1). A reader of the transcripts will judge the scripted side as non-human, which the reports must
  say.

**F4. Output padding.** 19 completions ended `finish: length`, padded with tabs and newlines after a complete
answer. That is a small cost (output was 21 % of spend) and parsing still succeeded, but it is a controller or
prompt defect worth reporting.

**Loop share under amendment LS-1** (2026-12-12; the window is limited to one conversation): LM speakers 0.778, still degenerate (`explore/degeneracy-round1.tsv`, sha256 `3b4c99b9e918ebb24e316f9da404e67e0896db6ba21b5ab20b6a409fbafd4128`, from the re-extracted facts). CC-b Gate 1, for comparison: 0.020 (`explore/degeneracy-gate1.tsv`).
Superseded first measurement: **Loop share** (`scripts/loop_share.py` r2, window 3, normal form; `explore/degeneracy-round1.tsv`, sha256 `6f4da541ec507b3135be080b20237ce7881bf257fa334905a987141a575194ed` in `degeneracy-round1.tsv.sha256`; ack share 0.000): LM speakers 0.789 (1 594 of 2 021 lines; exact 0.784; distinct ratio 0.204; longest run 483), degenerate at B = 0.10. All speakers (reference, `explore/loop-share-round1.tsv`): 0.750.

## 3. What looks valuable

- **The loop itself is a finding about LM agents in a world with no turn-taking norm.** Politeness without exit
  produces unbounded exchanges. The world, not the agent, would have to supply the norm: fatigue, a time cost for
  talking, or conversations that end. The question is whether conversation should cost something or end, and
  that belongs to the world, not the controller. It is worth putting to the operator as a mechanism question
  rather than only patching the prompt.
- Workers saw the rule in every prompt and never discussed it. Even in T3's on arm, the rule did not become a topic
  of talk. That is relevant to H3.3 (persuasion through talk), whose sessions have not run.

## 4. Proposed changes (to the red team and the coordinator; the arms and costs change, so also the operator)

1. **Before any further LM session**, resolve F1 in its owning module. The options:
   - (a) The LM controller does not re-consult on a line that answers its own last line within the same exchange
     after K turns, or offers an explicit "end the conversation" act. Owner: `cognition/lm-controller`.
   - (b) A world-level conversation norm: talk takes time, or a conversation closes after N exchanges or M minutes,
     and re-opening needs a new reason. Owner: `systems/conversation`, as a configurable parameter. It applies
     to every controller alike.
   - Recommendation: (b) for realism and controller-independence, with (a) as a cheap guard. Either needs a design.
2. **Re-estimate every LM cost** from a short exploratory session after the fix. The plan's §7 table and each
   prereg's §7 are suspended until then.
3. **Add a loop measure to every theme's outcomes**: the share of `spoke` lines that repeat the speaker's previous
   line to the same listener. A session whose share exceeds a pre-registered bound is reported as degenerate.
4. **T3 response:** run the off arm on the same seed once F1 is fixed, and record movement (stays at the workplace)
   as a covariate of lateness.

## 5. Spend so far (exploratory line)

| Session | Calls | Input tokens | Output tokens | US$ |
| --- | --- | --- | --- | --- |
| x-t3-resp-on-s201 | 2 131 | 3 848 009 | 169 002 | 0.9724 |
| **Total** | | | | **0.9724** of the US$3.00 exploratory allowance |

The project's luna total is now US$1.6648. The overall ledger total is US$3.2048 of US$100, under the US$95.0 stop.

## 6. Normal-life re-analysis (2026-12-12, no spend)

Operator direction, 2026-12-12: people must live normal lives, not only converse. Round 1 was re-extracted from its
kept `all.jsonl.gz` (`explore/x-t3-resp-on-s201/reextract-20261212/`) and measured with `scripts/daylife.py`
(prereg block "Normal life"; reference ATUS 2025 Table 1). The scripted reference is the same world on the CC-a
build (`worlds-v7/mt-jobs-resp`, decision list `t3-resp-on-rule`, seed 1, 2 days, free), with the same six
workers.

| Mean hours per person-day | sleep | meal | work | travel | talk (exclusive) | idle | talk (union) | Abnormal person-days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Round 1, six LM workers | **0.00** | 0.46 | 3.70 | 0.42 | 1.37 | 18.05 | 1.61 | **12 / 12, INVALID** |
| The same six workers under `rule` (v7) | 7.64 | 1.09 | 3.53 | 1.72 | 0.31 | 9.71 | 0.41 | 0 / 12, valid |
| ATUS 2025 (all persons) | 9.03 | 1.21 | 3.03 (7.65 on days worked) | in categories | 0.58 (1.92 among those who did) | — | — | — |

**What the LM workers' days lacked, and why (read from the cassette and the controller code):**
- **No sleep in 2 days.**
  - At 22:00 Alice's prompt reads "How I feel: hunger: hungry; tiredness: exhausted", "My food energy: 250 of 2000
    kcal". The act choices offered are `["say", "attempt", "go", "nothing"]`, with no `sleep`.
  - Her places to walk to are listed as "High Street, somewhere, somewhere (2), … somewhere (7), The Daily Bean",
    so she cannot name her home.
  - `tiredness: exhausted` reached 7 LM prompts. No LM consult chose sleep.
- **No movement after work.** The LM controller consults a seat only when it is spoken to, when a remembered person
  arrives, when a *punctual* routine part is near, on a lateness complaint, when a need word changes, or on a
  filler fact (`controller/triggers.py`). Non-punctual routine parts ("walk" at 14:00, "home" at 18:00) raise no
  consult. 7 of 12 LM person-days had no place change.
- **Meals:** 2 LM person-days had none, although the worker was hungry with "eat" offered.

These are realism gaps in the controller and the world, listed for the coordinator in the plan (§5 G-24 to G-27).
They are not patched around here. Round 1 predates CC-a and CC-b; the re-estimate session will show which of
these persist once the loops are gone. The normal-life check decides it.
