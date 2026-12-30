# Emergence audit: every mechanism that shapes what a Person thinks and does

**Lifecycle:** `AUDIT — FROZEN 2026-12-13` (operator, on PR #840: "全部照建议，审过即定稿", "all as recommended;
final once reviewed"). Docs only; authorizes no code. Each replacement below still needs its own PR design and
`DESIGN FROZEN` approval. The rules this audit applies are
[`docs/ENGINEERING_RULES.md`](../../../docs/ENGINEERING_RULES.md) §23 (added in the same PR).
**Dated note, 2026-12-24** ([`pr-spoken-claims.md`](pr-spoken-claims.md), `ARC-404`): the L-22 guard is removed for words, so Q-EM-12 no longer asks anything about it; it remains for a `fill`. One content guard replaces it, the invented-name check
(`[controller] name_check`): declared, switched, and counted per seat and world day. The rows below are kept as audited.
**Rulings on #840 (2026-12-13, relayed by the coordinator):** Q-EM-1 … Q-EM-8, Q-EM-10, Q-EM-11 and Q-EM-14
approved as recommended; Q-EM-9 approved with the addition that calibration and evaluation targets are disjoint and
pre-registered; Q-EM-10 ruled more specifically: both controller kinds know only stock they have seen or heard
about, and `rule` gains a memory of the shops it has visited, reversing `../mvp0/pr-s35-nh-hands-and-errands.md`
Q-Nh-4 and `ARC-364` N1-I6. **Q-EM-12 and Q-EM-13 are pending** (not yet put to the operator).
**Review:** red team `_reviews/840-20261213.md`, PASS-WITH-NITS; C1 … C4 and N1 … N3 folded in r2 (this revision).
**Operator rulings applied (2026-12-13, relayed by the coordinator):**
- "我们不应该试图加入外在机制来打补丁，而应该让这些行为和思考都涌现出来" (we should not add external mechanisms as
  patches; behaviours and thoughts should emerge). Approved split: **keep** world rules and perceivable information
  (walking speed, speaking time, occupancy, body states and their consequences, feedback on fines and wages, knowing
  one's home and today's agenda); **remove or rebuild** patches that decide for a Person when to think what (clock
  triggers for meals and night, special-purpose triggers such as `part` and `idle`), replaced by **one uniform
  world-time thinking rhythm plus perceived change**; CC-b's repeat suppression is a patch once CC-d and CC-a are
  live, removed after a re-measurement shows loops do not return; **cost ceilings per seat-day** are experiment
  cost control, not world rules, kept, and reports state how often they triggered.
- Companion principle (same day): every mechanism's effect on a person reaches them as perceivable plain feedback,
  and every rule is explicit.
- Addition (same day): every mechanism is pluggable and tunable, and there are exactly two families, **M** a
  person's own motivation and behaviour, and **I** objective social institutions, which interact (both act on the
  world's physics and physiology, which belong to neither family; `ENGINEERING_RULES.md` §23.3).
**Anchors:** [`person-model.md`](person-model.md) (AGREED DIRECTION 2026-12-06: literature §2, inner model §4,
motivation as pluggable packs §5, institutions §6); [`social-framework.md`](social-framework.md) (inner state §4,
institutions and ADICO §6, agenda derived §9); [`health-affect.md`](health-affect.md) (§4, how controllers read
needs, health and mood).
**Audit base:** `origin/main @ 634db98df` (2026-12-13). In-flight branches read at their heads:
`impl/ldl-daily-life @ b5790926a` (LDL, WIP "HOLD on night/meal"; design `pr-lm-daily-life.md` r3 uncommitted in
the LDL worktree), `impl/cc-d-speaking-time @ 695c46200` (decision records only; design `pr-cc-d-speaking-time.md`
FROZEN r3 on `docs/pr-design-cc-d-speaking-time`), `docs/pr-design-lt-s-sleep-home` (`pr-lt-s-sleep-home.md`
FROZEN r2). CC-a (#815) and CC-b (#819) are merged. LE is merged (`../mvp0/pr-le-leave-early.md`).
**Method:** read-only source audit by three parallel read-only passes (LM controller; rule and `motivated`;
in-flight branches and the world side), with the load-bearing lines re-read by the author. Line numbers are on the
named revision.

Path prefixes: `LM/` = `cognition/lm-controller/src/mineworld_cognition/`; `RC/` = `cognition/rule-controller/src/`;
`MO/` = `cognition/motivated/src/`; `SYS/` = `systems/`; `LDL:` = a path on `impl/ldl-daily-life`.

---

## 1. Vocabulary of the tables

| Column | Values |
| --- | --- |
| Class | **W** world rule · **P** perceivable information · **A** attention policy (family M, bounded; §23.2) · **X** behavioural patch (form 1–6 of §23.2 (c)); **X-decl** a declared temporary patch under E-1 · **C** cost control · **IF** interface (§23.2, neutral) |
| Family | **M** person's motivation and behaviour · **I** social institution · **phys** world physics/physiology (the stage, neither family) · **C** cost · — |
| Plug | today: **pack** (installable System/Controller Pack) · **data** (parameters in `decisions.yaml` / `cognition.toml` / pack config, with defaults) · **switch** (on/off flag) · **code** (constant or code order; not tunable without a code edit) |
| Source | the theory or data the value cites in the code or its design; "none" when none is cited |

A finding marked **E-n** cites the rule of `ENGINEERING_RULES.md` §23.4 that it breaks.

---

## 2. LM controller (main)

| ID | Mechanism | Evidence | Class | Family | Plug | Source | Finding and replacement |
| --- | --- | --- | --- | --- | --- | --- | --- |
| L-1 | `spoken_to` trigger: a line addressed to me | `LM/controller/triggers.py:66-78` | P (perceived change) | M | code (core) | — | Keep. It is perceived change under E-4. |
| L-2 | `arrived` trigger: someone I remember entered my place, cooldown 1800 s | `triggers.py:79-86`; `LM/config.py:362` `greet_cooldown_s` | P (the arrival) + **A** (the filter) | M | data (cooldown), code (stable-memory filter) | none | The arrival is perceived change. The cooldown per counterpart and the "only people in stable memory" filter are attention policy: they treat every arrival alike and name no act, so they pass §23.2's bound **except** two points: the parameter is named for an act (`greet_cooldown_s`; rename `arrival_cooldown_s`), and the filter is code and its filtered count is not reported. Fix both in the rhythm PR; whether to drop the stable-memory filter is part of Q-EM-1's re-measure. |
| L-3 | Greeting gate: an arrival is held until the world offers `talk` to that person, expiry `GREETING_WAIT_S=900` | `triggers.py:401-476` | X (form 2) | M | code | operator ruling "skip the greeting nobody can hear" | Fails the attention-policy bound: it keys on an act's availability (`talk` offered), so it is a consult shaped for one behaviour (greeting). Replace: the arrival is a perceived change consulted at once; if `talk` is unavailable the Person sees that and may walk over or wait; the next rhythm tick re-presents it. Measure: greetings per arrival and wasted consults (consults whose choice was `nothing` because `talk` was unavailable) per seat-day, before/after. |
| L-4 | `complaint`: a `late-for-shift` fact about me (employee or manager), in my words | `triggers.py:87-122` | P | I (employment feedback) | code | `pr-le-leave-early.md` §0.5 | Keep: institutional feedback reaching the Person (E-3). |
| L-5 | `feeling`: a need word, health grade or mood word changed; or I woke | `triggers.py:146-158`; switch `config.py:388` | P | M (reads phys) | switch | `health-affect.md` §4 | Keep: the model of E-4's perceived change. |
| L-6 | `upcoming`: within `horizon_minutes` (60) of a punctual part, re-ask every `reask_minutes` (15) until I set out or arrive | `triggers.py:161-175`; `config.py:366,373`; offered `LM/controller/seat.py:545-571`, `lockstep.py:363` | **X (forms 1, 2)** | M | data | LE (`pr-le-leave-early.md` §0.4 item 2) | Clock-driven re-asks that exist so that a Person sets out in time. Same test as `part`. Replace: the uniform rhythm (§7) with the plan line (L-15, rewritten) in every prompt. Measure: late arrivals per shift (`late-for-shift` / shifts) and mean lateness, rhythm arm vs current, Market Town seeds 1–5; LE's acceptance numbers are the bound. |
| L-7 | `due`: a filler-listed fact type (only `day-began`, "A new day began.") | `triggers.py:62-65`; `LM/controller/fill/publish_notice.py:88` | X (form 2), minor | I (publisher role) | data (filler lists it) | S31-d §5.8.4 | A trigger for one act (publishing). `day-began` is a perceivable fact, so it may stay as perceived change if every seat perceives it, not only filler seats. Replace: a perceived fact for every seat that perceives it; the rhythm covers the rest. Measure: notices published per day unchanged (±0) on the price-reporter cassette. |
| L-8 | Pending slot: one consult in flight, newest trigger waits; a waiting `spoken_to` is never displaced; pre-emption by a newer line | `triggers.py:213-302` | IF | — | code | step-17 §3.4.5 | Neutral ordering; keep. LDL r3's planned "a waiting `feeling` is not displaced by a daily trigger" becomes moot once daily triggers go. |
| L-9 | CC-b G4 `closed`: no consult on a line from someone the world parted me from | `triggers.py:349,359-369` | **X (form 3)** with C motive | M | code | D-CC-9 G4 | The refusal itself is a world rule (CC-a parting, W-3) and reaches the Person as a refused `talk` offer. Skipping the consult decides for the Person that the line is not worth a thought. Replace: drop G4; the line is perceived change, and the Person sees `talk` refused `conversation-closed`. Measure with G5 below; also consults per `conversation-closed` refusal. |
| L-10 | CC-b G5 `repeat`: no consult when a line repeats one of the speaker's last 3 (exact, normalised) after ≥ 4 lines | `triggers.py:352`; `LM/controller/repeats.py:32-34,97-113` | **X (form 3)** — operator-named | M | code | D-CC-9 G5; Schegloff & Sacks 1973 (closing problem) | Remove after CC-d (W-1) and CC-a (W-2, W-3) are live and a re-measure with G5 **off** shows loops do not return. Measure: `loop_share.py` `norm_share` ≤ 0.10 (CC-b design §7 bound) and `longest_run`, plus a **shadow count** (would-have-suppressed, computed, not acted on) ≈ 0; baseline 71.9 % exact repeat. |
| L-11 | CC-b `budget`: no consult on a line `consult_minutes` (default 0 = off; pre-registered 11) after the conversation began | `triggers.py:354`; `config.py:403-410` | C (acts as X) | C | data | D-CC-10 | A cost control that removes thought from a conversation. Off by default: keep, but a run that turns it on declares it as a confound and reports `suppressed_budget` per seat-day (E-1, §23.2 (d)). |
| L-12 | G2 answering line: "you may answer them, end the conversation with "end", or do nothing. Conversations end; you need not reply to every line." | `LM/controller/prompt.py:317-328` | X (form 4), minor | M | code | Q-CC-6 | The options are interface; "Conversations end; you need not reply to every line." is advice. Replace with the options only. Measure: same as L-10, both lines removed together. |
| L-13 | G1 `end` act description | `prompt.py:228-232` | IF | — | code | ARC-390 | Neutral act description; keep. |
| L-14 | G3 talking extent "(X and I have been talking since HH:MM: N lines.)" | `prompt.py:431-435`; `LM/controller/consult_inputs.py:108-116` | P (own memory) | M | code | D-CC-9 G3 | Keep: a Person knows how long they have talked. It comes from the seat's memory, which INV-4 allows. |
| L-15 | Plan line: "My {label} at {where} starts at HH:MM; **I mean to be there when it begins.** Walking there takes about N minutes." | `LM/controller/situation.py:526-541` | X (form 4) inside P | M | code | LE §0.4 item 1 | The time, place and walk are perceivable (an own Commitment, `social-framework.md` §9). "I mean to be there" puts an intention in the Person's mouth. Replace: drop the clause. Measure: with L-6. |
| L-16 | Shift as a punctual part: `employment.job.from` merged into the agenda | `situation.py:451-458,489-507` | P | I (employment) | data (pack) | — | Keep: a Commitment disclosed by its owner. |
| L-17 | "If WHAT I REMEMBER begins with what you and that person said … your answer **must** take it up: … mention what they told you there, and quote those lines" | `prompt.py:264-266` | **X (form 4)** | M | code | S10 memory milestone | A behavioural instruction about what to talk about. Replace: describe memory ("What X and I said before:") and keep the recall format as interface. Measure: milestone-D memory-use metrics (recall citation rate, attribution failures) on the recorded cassette re-run live under the luna budget; a drop is a finding about the model, not a reason to keep the order. Q-EM-5. |
| L-18 | "Choose only among the people and offers listed. Never invent people, events or numbers." | `prompt.py:261` | IF | — | code | — | Keep: the world cannot accept an id it did not offer. |
| L-19 | Sleep act text "(480 for a night)" | `prompt.py:224-226` | X (form 4), minor | M | code | none | A suggested duration. Replace with the world's disclosed `sleep-terms` bounds (`SYS/sleep/src/offer.rs:46-58`) and no default. Measure: sleep duration distribution vs LDL D-2 (mean vs 7.64 h rule, 9.03 h ATUS). |
| L-20 | Re-ask on an unusable reply (3 content attempts, 2 semantic) with the reason and the previous text | `LM/controller/consult.py:311-348`; `prompt.py:159-161`; `config.py:525-532` | IF | — | data | — | Neutral; keep. |
| L-21 | Re-plan after a world refusal: "The world refused your choice: {rejection}. Choose again from what is listed." | `consult.py:348,385,391`; `prompt.py:169-171` | P with an **E-3 gap** | — | code | — | The re-plan is right, but the rendered rejection is only `rejected` or `unavailable` (`consult.py:385`): no code and no reason, short of E-3's "a refusal with its reason". Owner of the fix: FR-1 (#839, `pr-design-fact-rendering`: owners word their refusals). Measure: share of re-plans whose text carries the owner's reason = 100 %. |
| L-22 | "Unsafe digit" guard: an unsupported number in words ends the consult `fell_back` | `LM/controller/validate.py:348-356`; `consult.py:330-332` | **X-decl** (form 3, content guard) | — | code | §5 of the attribution design | Suppresses a decision so a wrong number is never spoken. Kept only as an E-1 declared temporary patch (§23.2 "a content guard"): a declared confound, switched by configuration (today it is not: add the switch), counted per seat and world day in §7.4's table. Whether research-integrity guards become a class of their own is **pending (Q-EM-12)**. |
| L-23 | Word cap: `WORDS_MAX_BYTES = 480`, `MAX_OUTPUT_TOKENS = 256` | `validate.py:44,282`; `prompt.py:37-38` | C / IF | C | code | none | A controller-side cap on how much one says. With CC-d, how long a line takes is a world rule. Recommend: the cap becomes a declared `talk` bound of the `conversation` pack (W) disclosed in the offer, or stays as an interface bound stated in the prompt. Report re-asks with `words_too_long`. |
| L-24 | Handback to the server fallback on `fell_back`, `budget`, `disconnected`, `STALE_STREAK=3` | `LM/controller/seat.py:11-16,127,381`; `consult.py:397`; `lockstep.py:104,292` | C | C | data | — | The Person is driven by another Controller for a while. Report handbacks and the fallback's acts per seat-day (LDL D-3 already requires 0 handbacks). |
| L-25 | Wall-time budgets `calls_per_wall_hour=20`, `tokens_per_wall_day=30000`, `max_in_flight=2`; world-day budgets off by default | `LM/budget.py:61-119,150-201,450` | C | C | data | ARC-57; `ARCHITECTURE.md` §9.1 | Keep. **Finding (E-1 reporting):** a refusal is logged per decision and as one stderr notice per window; there is no per-seat, per-world-day count in the run report. Add one (Q-EM-11). |
| L-26 | Breaker: failure-rate window 20, threshold 200 ‰, cooldown 3600 s | `LM/controller/breaker.py:44-50` | C | C | code | — | Keep; report trips (already counted, `log.py:107-145`). |
| L-27 | Seeded sampling, temperature 0.7; optional `shuffle_people` | `prompt.py:37-38,96-126`; `config.py:380` | IF | — | data | — | Neutral; keep. |
| L-28 | Scheduled-act band: an authored act (`publish-notice`) at P..P+window, no model call | `LM/controller/scheduled.py:1-42`; `seat.py:578-590` | X (form 5) if on a Person studied as autonomous; otherwise a declared intervention | I (publisher role) | data | S31 | Honest as a declared scripted act of a role seat (price reporter). Must never be attached to a Person whose behaviour is a result. Same for `cognition/scheduled` (`cognition/scheduled/src/band.rs:61-145`). |
| L-29 | Provisions line: every provision of `governance`, in force or not, and my open ballots, in **every** prompt | `LM/controller/situation.py:283-302` (`_governance`) | **X (form 6)**, E-9 | I (governance) | code | ARC-380 | The ballot I may vote in is perceivable (a disclosed record of mine). That every provision is in force is world truth the Person was never told: the largest privileged input in the LM prompt. Replacement owned by FR-1 (#839): rules reach a Person through notices (I-FR-7), so the Person knows a provision once they read or heard of it. Measure: for every provision line in a prompt, a perceived notice or Assertion citing it exists in the seat's memory (100 %). |
| L-30 | Clock line `Now: HH:MM` in MY DAY; plan times | `LM/controller/prompt.py:411`; `situation.py:526-541` | P **only where a clock is disclosed**; today E-9 gap | phys | code | — | Checked on main: the time comes from the Observation's protocol instant (`observation.at`), not from an in-world clock disclosure. The `calendar` pack, where installed, discloses the day record and the light phase (`calendar-day`, `calendar-light`, `systems/calendar/src/lib.rs:22-23`), never the minute. Under E-9 the line is perceivable only once the world discloses time (daylight phase; a timepiece the Person carries). LDL's `Time has passed; it is now HH:MM.` line (§4) has the same dependency. Recommend: a world-side time disclosure (default: every adult carries a timepiece, declared by the World Pack) before LDL's rhythm consults are claimed as perception; tracked as an open item, not blocking. |

---

## 3. World side: conversation, speaking time, sleep (main and frozen designs)

| ID | Mechanism | Evidence | Class | Family | Plug | Source | Finding |
| --- | --- | --- | --- | --- | --- | --- | --- |
| W-1 | CC-d speaking time: a line takes `max(1 s, ceil(units ÷ rate))`; the speaker holds the floor; `talk` by/to a speaker refused `Busy`; `speaking{until}` disclosed | design `pr-cc-d-speaking-time.md` §§4.1–4.4 (L154-362); `ARC-393` on `impl/cc-d-speaking-time` (no code yet) | W + P | phys (conversation pack) | data (rates, bounds) | Yuan et al. 2006 (193 wpm English), 228 Han/min, 345 morae/min | Keep: explicit world rule with perceivable floor. Its LM-side hold (a decided reply waits until `at ≥ until`) is interface. |
| W-2 | CC-a farewell `end-conversation`, offered complete, never forbidden | `SYS/conversation/src/action.rs:62-90`; `system.rs:131-182,333`; `closing.rs:159-188` | W + P | I (conversation norm) | pack (v7) | Schegloff & Sacks 1973; Whittaker et al. 1994; ARC-390 | Keep. |
| W-3 | CC-a parting: after a farewell, `talk` between the pair refused `conversation-closed` until `gap` | `closing.rs:42-60`; `system.rs:555-557` | W + P | I | pack | ARC-390 | Keep: the refusal reaches the Person as a refused offer (E-3). |
| W-4 | CC-a length backstop `longest_minutes` (default 0 = off), `part_after_length`; research Gate world sets 53 min | `SYS/conversation/src/interactions.rs:70-72,206-212`; `closing.rs:135-136,216-219`; `evidence/cc-b/gate-world-conversation.yaml:6` | W, but **X (form 5) in purpose** | I | data (content) | Mastroianni et al. 2021 Study 1 gamma p99; "anti-degeneracy backstop" (`closing.rs:16`) | Explicit and server-enforced, so it passes E-2, but `closes_at` is not perceivable in advance and the rule exists to cut a degenerate outcome, not to model a norm. Keep off everywhere by default; remove from the Gate world when L-10's re-measure passes with it off. Measure: `length` closings share (CC-b C-6 ≤ 5 %) and p90 minutes (C-5) with the backstop off. |
| W-5 | S35 sleep offer: parametric `sleep`, complete `sleep-until` to `morning_minute` (07:00), `wake` when asleep; residential permission; bounds 15–840 min | `SYS/sleep/src/offer.rs:46-109`; `interactions.rs:52-57`; `place.rs:20-28` | W + P | phys + I (place permission) | data | step-35; pr-nightlife N2-I2 | Keep. Minor (E-6): the complete offer pre-fills a wake time of 07:00; a Person would choose their own. Both baselines already refuse it by chance (`RC/paced.rs:142-144`, `MO/options.rs:409-411`). Recommend: LM seats see `sleep-until` as parametric only (Q-EM-13, **pending**). |
| W-6 | Sleep recovery (exponential, τ 2.4 h at 125/h); need rates hunger 120/h, tiredness 60/h | `SYS/sleep/src/recovery.rs:17`; `SYS/needs/src/interactions.rs:237-247` | W | phys | data | step-35 §6 | Keep: body properties. |
| W-7 | LT-s `own_home_only` sleep permission; `invite-to-stay` act, `stay-invitations` disclosed to the guest | `pr-lt-s-sleep-home.md` §§3.1–3.2 (L183-282) | W + P | I (home norm) | data (off by default) | — | Keep. Baselines never pick the invitation by chance (§1.3): a policy absence, allowed by E-8. |
| W-8 | Employment shifts, `late-for-shift`, wage and deductions | `SYS/employment` (ARC-287); fed to L-4, L-16, R-9 | W + P | I | pack | — | Keep: the model institution of E-3 (fines and wages reach the Person as facts). |

---

## 4. LDL (in flight, `impl/ldl-daily-life @ b5790926a`)

State: commits C1 (prompt lines) and C2 (five triggers) are on the branch. Main holds LDL frozen at **r2** (#825).
The operator's LDL rulings of 2026-12-13 are written only in the **uncommitted** design doc in the LDL worktree, as
its "r3" (`pr-lm-daily-life.md` L34-61, L385-400 there): `night`, `meal`, `part` and `idle` removed with their
parameters; one rhythm `cadence` (`cadence_minutes`; that draft chose a default of 15, the rule and `motivated`
900 s lattice of RP-b1, on its own, not by an operator ruling: r4 takes Q-EM-1's ruled 60; line "Time has passed;
it is now HH:MM."); `reached`, `arrived`, `spoken_to` and `feeling`
kept as perceived change; D-LDL-6 kept; a sleeper still consulted when spoken to and on LE's `upcoming`.
**The committed code still has all five r2 triggers.** This audit's rulings add to that revision: `upcoming`
removed (Q-EM-3), the attention-policy fixes of L-2, the clock-disclosure dependency of L-30. Together they form
**LDL r4**, a scope change to a frozen design that needs the operator's re-freeze before code (Q-EM-2, §7.5).

| ID | Mechanism | Evidence | Class | Family | Plug | Source | Finding and replacement |
| --- | --- | --- | --- | --- | --- | --- | --- |
| D-1 | `night`: inside 22:00–06:00, re-ask every `reconsider_minutes` while awake; "I notice the time: HH:MM." | `LDL:LM/controller/daily.py:73-93,148-159`; `LDL:LM/config.py:424-437` | **X (form 1)** | M | data + switch `daily_life` | rule's ATUS `Night` | Remove (ruled). Replacement: rising tiredness reaches the Person as a need-word change (L-5) and the rhythm (§7). Measure: LDL Gate D-1 (`daylife.py` valid, ≤ 25 % abnormal person-days), D-2 (`sleep_low` flags; mean sleep vs 7.64 h / 9.03 h), A-4 (no `night` in any log). |
| D-2 | `meal`: once per meal time 08:00, 12:00, 18:00, "whatever its hunger word" | `daily.py:95-106,160-165`; `config.py:440` | **X (form 1)** | M | data | ATUS A-3 local maxima | Remove (ruled). Replacement: hunger word changes (L-5) + rhythm. Measure: D-2 `no_meal` flags, items eaten per person-day, meal-hour histogram reported as an **output** compared with ATUS (not fitted). |
| D-3 | `part`: a new agenda part has begun and I am not at its place; "My day moves on: …" | `daily.py:67-70,137` | **X (form 2)** — operator-named | M | switch | `pr-lm-daily-life.md` | Remove. The part is perceivable (D-6), so the next rhythm tick shows it. Measure: share of agenda parts attended (arrived at the part's place within its span) and late arrivals per shift, rhythm vs `part`. |
| D-4 | `idle`: away from the part's place with no consult for `reconsider_minutes` (60, 15–480; "a modelling choice … not a measured behaviour") | `daily.py:108-113`; `config.py:451` | **X (form 2)** — operator-named | M | data | none | Generalise into the uniform rhythm: same for every Person, at every place and hour, not conditioned on the agenda. |
| D-5 | `reached`: my walk ended; "I have arrived at X." / "I stopped walking at X." | `daily.py:115-120,138-144,204-213` | P (perceived change) | M | switch | — | Keep as perceived change, generalised: "a Process I am in ended" (walk, conversation, activity, sleep). |
| D-6 | Home and day lines: "My home: …", "My day now: … until HH:MM. I am there.", `Now: HH:MM`, `sleep-until` end | `LDL:LM/controller/prompt.py:417-440`; `LDL:LM/controller/situation.py:321,558-607` | P | I (home, agenda) + phys (clock) | code | I-LDL-2 ("no line advises an act") | Keep (operator: knowing one's home and today's agenda). `Now:` is perceivable only where the world discloses a clock (E-9); state that in the LDL design. |
| D-7 | D-LDL-6: while my own `asleep` is disclosed, `arrived` triggers are dropped (`asleep_dropped`) | `LDL:LM/controller/lockstep.py:191,281,527`; `seat.py` ~L476 | X (form 3), interim | phys belongs in W | code | design L416-441, owner G-29 | The truth is a world rule (a sleeping Person perceives nothing). Replace with G-29 in the perception/sleep owner; then delete the drop. Measure (amended by G-29 D11): consults while asleep of any kind other than `complaint`, `spoken_to` and `upcoming` = 0, with the drop removed; those three are counted and reported by kind. The drop is removed by `ARC-408`; the row closes on that measure in the next language-model session, and stays linked to the next step of D11. |
| D-8 | Cost bound US$ ≤ 0.015 per seat-day (Gate D-4); ~27.6 calls/seat-day at r3 | design §6 (L497-520), §9 (L752-756) | C | C | data | — | Keep; D-5 already reports calls by trigger kind. |

---

## 5. Rule controller (`rule`, main)

`rule` is the deliberately simple baseline (`ARC-23` rule 2: "a literal, never derived from what it produces").
§23.4 E-6 allows a declared null model; the findings below are therefore mostly **E-7** (rates are code constants,
not policy data) and a **reporting** duty (they are inputs, not results). Every random draw is a pure hash
`mineworld_decision::Draw::new(seed, observation)` (`RC/paced.rs:267`): seeded variation, never a stateful RNG.

| ID | Mechanism | Evidence | Encodes an outcome? | Class | Family | Plug | Source | Finding and replacement |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| R-1 | Rung order: asleep → commute due → vote → eat → invitation → answer → late commute → boss → pricing → bed spot → bed → fetch → agenda → social → rest → offered → walking roll | `RC/paced.rs:266-429` | partly: precedence fixed in code | M policy | M | **code** | ARC-286 | E-7: precedence is a Controller parameter (`person-model.md` §5 "prepotency"). Move to data, default byte-identical. |
| R-2 | `ANSWERS = 75`: answers 75 % of in-window lines ("a rule's version of losing interest") | `RC/paced.rs:103-105` | **yes** (reply rate) | M policy | M | **code** | none | E-7 now (data, cited as a null-model input); later replace by a `social` need and an `activity_age`-like fatigue (P-2 needs catalog). |
| R-3 | Cumulative bands greet < 20, approach < 50, door < 62, wander < 85, stand 15 % | `RC/paced.rs:107-111` | **yes** | M policy | M | **code** | none | E-7 (data). |
| R-4 | `PASSES_THROUGH_BELOW = 80` on multi-door places | `RC/paced.rs:113-117` | yes (fix for an observed symptom) | M policy | M | code | `step-09-social.md` C3 | E-7; a symptom fix is a patch by origin (form 5). |
| R-5 | `DOOR_WINDOW = 21600`: destination door re-drawn every 6 h | `RC/paced.rs:119-122,478` | partly | M policy | M | code | none | A habit-strength stand-in. E-7 (data). |
| R-6 | Social: `ACCEPTS = 70`, `LEAVES_ACTIVITY = 10`, invite < 10, join < 18, kinds coffee/chat/walk | `RC/social.rs:36-44` | **yes** | M policy | M | code | none | E-7 (data). |
| R-7 | `FOLLOWS_AGENDA = 90` | `RC/agenda.rs:26` | **yes** | M policy | M | code | none | E-7 (data). |
| R-8 | `ATTEMPTS_OFFERED = 20`: 20 % of consults try a uniformly drawn complete affordance; chance spend ≤ 1 ‰ of the wallet | `RC/offered.rs:38,77`; `RC/needs.rs:256,275`; `RC/fetch.rs:405-424` | **yes** (all chance buying) | M policy | M | code (rate), data (spend cap) | S35 N-h r3 | E-7. Long term: buying follows a want (P-2 catalog), not a draw. |
| R-9 | Needs policy `eat_from = 600`, `fetch_from = 600`, `tired_from = 600`, `exhausted_from = 1000` | `RC/needs.rs:205-277` | no: thresholds on perceived needs | M policy | M | **data** | step-35 §6.2; Q-S35-OP1 | Keep (trait-like). |
| R-10 | **Night gate 22:00–06:00**: outside it one sleeps only when exhausted; bedtime = 22:00 + hashed 0–60 min (`bedtime_spread_minutes`); `wake_spread_minutes`; `sleep_until = NightEnd` | `RC/needs.rs:134-141,264-269,594-606,665-680` | **yes**: the population sleep window, bedtimes and wake times are imposed | X (form 5) | M | data | ATUS "Sleeping ≥ 471 ‰ 22–06"; ATUS A-3 2023 wake shares; operator ruling 2026-11-30 | The rule null model may keep it as declared input (E-6). For any claim about sleep timing, replace with a circadian body process (§7.3) and a per-Person chronotype trait. Measure: sleep share by hour vs ATUS as an output. |
| R-11 | Commute (LE): lead = min(cap, estimate × (1 + slack) + margin), slack 500 ‰, margin 5 min, cap 120 min; errands that would make one late are held | `RC/commute.rs:60-89,157-213,224-305` | partly (slack and margin are persona-like) | M policy | M | data | `pr-le-leave-early.md` SD-LE-5; ARC-282 | Keep: plan from perceived Commitment and route. The shift clock is I (employment, W-8). |
| R-12 | Boss: penalize from `warning`, share 1000 ‰ | `RC/boss.rs:9-16,86-90` | no | M policy (role) | I×M | data | ARC-287 | Keep. |
| R-13 | Governance vote: yes iff `mix(seed, observer, ballot) % 1000 < clamp(base + per_own_lateness × lateness + attribute term)` | `RC/governance.rs:9-13,236-244` | **partly**: the vote share is set by `p` | M policy | M | data | ARC-380 | The lateness term reads perceived institutional feedback: good. `base` sets the outcome; long term a Stance (kind (ii), `social-framework.md` §4) formed from facts. |
| R-14 | Pricing: re-price every 240 min, step 100 ‰, deadband 30 ‰, bounds 500–2000 ‰, scarcity 2/10 | `RC/price/block.rs:119-130`; `RC/sell.rs:7` | partly (cadence is a clock) | M policy (seller) | M | data | ARC-117 | Keep as declared; cadence could become "on perceived stock change" (E-4 analogue). |
| R-15 | Greeting text from 6 fixed strings | `RC/paced.rs:495`; `RC/act.rs:32` | no | IF | — | code | — | Keep (a rule has no language). |
| R-16 | Geometry: `CLOSE_ENOUGH = 1500 mm`, `WANDER_AXIS = 1400 mm`, bed clear of doors 1500 mm | `RC/paced.rs:97,101`; `RC/needs.rs:273,688-726` | no | IF | — | code/data | — | Keep. |

---

## 6. `motivated` controller (main)

Utility AI with Infinite Axis compensation, then a seeded weighted draw within `top_band = 100 ‰` of the best
(`MO/score.rs:22-97`; `MO/settings.rs:265`). Parameters are data (`MO/settings.rs:208-232`, written in
`decisions.yaml` under `models: { motivated: … }`), so most findings here are **E-6** (outcome as input), not E-7.

| ID | Mechanism | Evidence | Encodes an outcome? | Class | Family | Plug | Source | Finding and replacement |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| V-1 | **ATUS A-3 hour curves** (sociability, rest, restless, eating, working, shopping, leisure) from `hour = now / 3600 mod 24`, multiplied into greet/approach/invite/join, stay/sit, doors, eat, work, every non-food offer, wander | `MO/curves.rs:1-15,304-319`; `MO/options.rs:204-206`; `MO/considerations.rs:107-115,226,270,276-279,295-365` | **yes — the largest in the tree**: a population's hourly share of an activity becomes each Person's hourly propensity, independent of need or situation | **X (form 5)** | M | data (curve edition selectable) | BLS ATUS 2025 Table A-3 | E-6: not calibration but outcome as input. Replace: the hour enters only through (a) a circadian body state (§7.3), (b) institutions' hours (shifts, opening hours) and (c) the Person's own Commitments; ATUS becomes a held-out comparison. Keep the curve set as an optional, labelled "habit prior" composition, off in emergence experiments. Measure: TV distance of each activity's hourly profile to ATUS with curves **off** (a flat set), seeds 1–5, reported as the emergence result. **This comparison runs only after §7.3's circadian body pack exists**; with the curves off and no body clock, a flat profile would be an artefact of the missing physiology, not a finding (Q-EM-7, approved). |
| V-2 | `base.eat = 500`, chosen by measuring TV distance to ATUS eating row (300 → 672 ‰, 500 → 380 ‰) | `MO/settings.rs:236-246` | calibration of a property against an aggregate | M policy | M | data | Market Town seed 7; operator ruling 2026-12-05 | Allowed as calibration (E-6), recorded; but with V-1's `eating` curve in the product it calibrates an outcome curve. After V-1, re-calibrate against hunger alone and stop citing ATUS eating as evidence. |
| V-3 | `greet`, `invite` = 600 so social choices beat idling | `MO/settings.rs:270-290` | yes (tuned for sociability) | M policy | M | data | operator ruling 2026-12-06 (#686) | Replace by a `social` need (P-2 needs catalog, `person-model.md` §5) whose level the Person perceives. |
| V-4 | `loneliness` curve over hours since last contact, `social_need_hours = 3` | `MO/settings.rs:303-321` | partly: a need kept inside the controller | M | M | data | — | This is a need living in a Controller: move to the needs catalog as `social` (world fast state, kind (iii)), so every Controller kind perceives the same level. |
| V-5 | `reply_floor = 250` | `MO/settings.rs:268` | yes (minimum reply rate) | M policy | M | data | none | Replace with V-4's need plus conversation fatigue; keep declared until then. |
| V-6 | Two-process sleep: pressure = tiredness − H(minute), cosine C with `upper 960`, `lower 100`, `amplitude 140`, `peak_hour 15`; wake where tiredness meets L(t) | `MO/two_process.rs:30,55-110`; `MO/considerations.rs:198-213,286-289`; fit `MO/fit_tests.rs:6-11,120-156` | partly: reads real tiredness; C is a fixed clock fitted to ATUS sleeping | M (should be phys) | M | data | Borbély 1982; Daan, Beersma & Borbély 1984; Borbély et al. 2016 | Theory-grounded. Two issues: (1) process C is physiology, so it belongs in a world body pack, perceivable as sleepiness, not in one Controller (E-8: the LM seat lacks it); (2) the fit uses ATUS sleeping, so ATUS sleep share is calibration, not evidence. |
| V-7 | `homeward = +60` tiredness on a door home | `MO/settings.rs:249`; `MO/considerations.rs:190-194` | yes ("head home about an hour before sleep would win") | M policy | M | data | SD-Nc3-2 | Keep declared; long term, anticipation from perceived tiredness and the walk time. |
| V-8 | Hard overrides: asleep uses `NeedsPolicy::default()` (rule's defaults, not the seat's); a pressing commute removes Agenda/Door/Sit/SeekSeat/StaySeated; doors suppressed away from agenda | `MO/model.rs:71`; `MO/options.rs:348-349,398,430-433` | partly | M policy | M | **code** | ARC-286 | E-7: the asleep branch ignores the seat's own parameters; the option removals are precedence in code. Move to data. |
| V-9 | Never drawn by chance: SleepUntil, EndConversation, put-down/pick-up, sit/stand, governance | `MO/options.rs:403-416` | no | M policy (absence) | M | code | ARC-390; N2-I1b F1 | Allowed (E-8: a Controller may lack a policy). |
| V-10 | Perceived-input curves: familiarity, regard, lateness, activity_age, departure, strictness, hungry, pressure, weather | `MO/settings.rs:303-321`; `MO/options.rs:108-135`; `MO/considerations.rs:388-398` | no/partly (trait-like response shapes) | M policy | M | data | step-35 §6.3 (hungry) | Keep. |
| V-11 | Door commitment `commit_minutes = 180` | `MO/settings.rs:266`; `MO/model.rs:99` | partly (habit stand-in) | M policy | M | data | none | Keep declared. |

---

## 7. Replacements

### 7.1 One uniform thinking rhythm plus perceived change (replaces L-3, L-6, L-7 (partly), D-1, D-2, D-3, D-4)

**Amendment (operator, 2026-12-13, PR #849).** The fixed rhythm is too rigid. `ENGINEERING_RULES.md` §23 E-4 now
names three consult occasions: perceived change; an own felt state crossing a band; an own activity ending or own
Commitment coming due. The 60-minute rhythm below is a **declared interim**, off by default once the motivation
step's host consults merge ([`motivation.md`](motivation.md) §4.5, MT-2). The text below stands as the interim's
specification.

An LM seat is consulted when either holds:

1. **Rhythm:** `cadence_minutes` of world time have passed since the seat's last consult of any kind (LDL's
   `cadence`, data, bounds 15–240), the same for every Person, every place and every hour. **Default 60 world
   minutes**, with a sensitivity sweep of 30, 60 and 120 (operator, Q-EM-1, 2026-12-13). The LDL worktree's
   uncommitted draft chose 15 (RP-b1's 900 s lattice) without a ruling; LDL r4 takes 60. The first observation
   starts the count. No tick fires
   while the Person's own `asleep` is disclosed (they perceive nothing; G-29 owns this as a world rule). The line
   states a fact ("Time has passed; it is now HH:MM."), whose clock half depends on L-30's time disclosure.
2. **Perceived change:** a new fact in the Observation that the Person could notice: a line to me (L-1); a person
   entering my place (L-2); a need word, health grade or mood word changed, or I woke (L-5); a fine, wage or
   complaint about me (L-4); a message or notice reached me; my act was refused (L-21); a Process I am in ended
   (walk, conversation, activity: D-5). A prompt names the change in plain words, never a cue.

Removed: `upcoming`, `part`, `idle`, `night`, `meal`, the greeting gate, filler-only `due`. Kept as perception:
`spoken_to`, `arrived`, `feeling`, `complaint`, `reached`. The rhythm's period is a tunable Controller parameter
and is reported with every run.

**Cost.** Awake ~16 h at 60 min is at most 16 rhythm consults (32 in the sweep's 30-minute arm), fewer when
perceived changes reset the count; LDL's design estimates 31.6 calls per seat-day with the r2 triggers and 27.6 with
its r3 (§6 there). The re-measure
states calls and US$ per seat-day against LDL D-4 (≤ 0.015); a breach returns to the operator with the D-5
breakdown, as LDL's design already says.

**Measurement (one PR's acceptance):** Market Town, seeds 1–5, LM seats under the luna budget, arms
`current` vs `rhythm` (cadence 30, 60, 120 as a sensitivity sweep):
- LDL Gate D-1, D-2 (valid days; sleep mean; `no_meal`; `still`);
- late arrivals per shift and mean lateness (bound: LE's acceptance);
- share of agenda parts attended;
- calls and US$ per seat-day; calls by trigger kind;
- every cost-control trigger per seat-day (§7.4).

**If lateness fails the bound at every cadence:** the answer is perceivable anticipation, not a return of
`upcoming`: a Commitment the Person holds, the time they perceive and the walk they know produce a felt
"running late" (an owner-worded state, perceived change under E-4), or the Person's own plan (M5 prospective
memory, `memory-architecture.md`) recalls the departure. Either is designed in its own PR; the evidence returns to
the operator first.

### 7.2 CC-b guards (L-9, L-10, L-12)

After CC-d merges (W-1) with CC-a live: run the CC-b Gate with G4, G5 and the G2 advice line **off**, and the
guard in **shadow mode** (counts what it would have suppressed). Pass: `norm_share` ≤ 0.10, `longest_run` not above
the CC-b gate run, C-3 to C-6 within bounds, shadow `repeat` count ≈ 0 per 1 000 lines. Then delete the guard code
(not only switch it off). The length backstop (W-4) is turned off in the same run; `length` closings must be 0 by
construction and C-5 must hold without it.

**Pre-registration rule (as CC-d's Q-CCd-9):** no confirmatory session, luna or other, spans the removal of G4, G5,
the G2 line or the backstop. A session pre-registered with the guards on either completes before the change merges
or carries a dated amendment naming the change as a treatment difference.

### 7.3 Clock as body and institution, not as propensity (R-10, V-1, V-6)

The hour of day may legitimately affect behaviour only through: a circadian body state owned by a physiology pack
(process C of the two-process model, Borbély 1982, with a per-Person chronotype attribute, e.g. MEQ, Horne &
Östberg 1976), perceived as a sleepiness word by every Controller kind; institutions' hours (shift times, opening
hours, prices that change on market day); and the Person's own Commitments. ATUS rows then become a held-out
comparison. This is a `health-affect.md` / `person-model.md` P-2 neighbour, not a quick fix; Q-EM-7.

### 7.4 Cost-control reporting (L-11, L-24, L-25, L-26, D-8)

One table per run report: for each seat and world day, counts of budget refusals (wall and world), `consult_minutes`
suppressions, handbacks with the fallback's acts, breaker trips, `fell_back` by reason, and re-asks by reason.
A finding cites it when any count is non-zero. The same table lists the acts the `rule` fallback took for an LM
seat's Person after a handback: they are inputs of the LM arm, not results (§23.4 E-6).

### 7.5 Frozen and merged artefacts the replacements amend (red team C4)

Each replacement PR amends these in the same change, with the named owner's re-freeze where the artefact is frozen.

| Artefact | Amended by | What changes | Owner and re-freeze |
| --- | --- | --- | --- |
| Dialogue-and-memory gate rubric, `../mvp0/pr-playable-dialogue-memory.md` §6 (rubric (a)–(f), FROZEN); also used as HB-a's C4 (#829, `pr-haiku-backend.md`) and as the luna gate | L-17 (Q-EM-5) | The memory criteria the "must take it up" line served are re-stated as measured outcomes (reported recall-citation rate), not pass conditions a prompt order guarantees; a fall is recorded as a model finding | The prompt-rewrite PR carries the rubric amendment; operator re-freeze of §6. HB-a's C4 and the luna gate read the amended rubric; neither is judged against the old one after the change |
| LE, `../mvp0/pr-le-leave-early.md` §0.4 items 1–2 (merged design) | L-6, L-15 (Q-EM-3) | `upcoming` removed; the plan line keeps time, place and walk, drops "I mean to be there"; LE's lateness numbers become the bound of §7.1 | LDL r4 carries the amendment (it owns the LM triggers); operator re-freeze with LDL r4 |
| CC-b, `pr-conversation-closings.md` D-CC-9 G2/G4/G5 and the Gate world `evidence/cc-b/gate-world-conversation.yaml` (FROZEN r3) | L-9, L-10, L-12, W-4 (Q-EM-4) | Guards and the advice line removed after §7.2; backstop off in the Gate world | The removal PR; operator re-freeze of D-CC-9. **Pre-registrations:** §7.2's rule (no confirmatory session spans the change, or a dated amendment; the same rule as Q-CCd-9) |
| LDL, `pr-lm-daily-life.md` (main: r2 FROZEN, #825; worktree: uncommitted r3 with the operator's LDL rulings of 2026-12-13) | D-1 … D-4, L-6, L-2, L-30 (Q-EM-2, Q-EM-3) | r4 = r3's rulings (four triggers removed, one `cadence`, default 60 per Q-EM-1, not the draft's unruled 15) + `upcoming` removed + attention-policy fixes + the clock-disclosure dependency | LDL owner; operator re-freeze of r4 before code |
| `../mvp0/pr-s35-nh-hands-and-errands.md` Q-Nh-4 and `ARC-364` N1-I6 (global `shop-stock`) | Q-EM-10 (ruled) | Reversed: stock is known only as seen or heard; `rule` gains a memory of visited shops | A new PR design and an ARC amending `ARC-364`; operator freeze |
| CC-d (`pr-cc-d-speaking-time.md`, FROZEN r3) and LT-s (`pr-lt-s-sleep-home.md`, FROZEN r2) | — | **No conflict.** CC-d's floor, `speaking`, the sleep `Busy` and the LM hold are world rule, perceivable information and interface (W-1); LT-s is world rule and perceivable information, and its never-by-chance exclusion is an allowed policy absence (W-7, E-8) | — |
| FR-1 (#839, `pr-design-fact-rendering`, DRAFT) | L-21, L-29 | **Complementary.** FR's I-FR-7 ("a rule's text reaches a person only through an in-world channel") is E-3 and E-9 applied; its notices path is L-29's replacement and its refusal wording is L-21's. FR rewrites the same `situation.py` and `prompt.py` renders that L-15, L-17 and L-19 change: sequence FR-1 and the prompt-rewrite PR in one ready queue so the goldens are re-recorded once | FR-1 owner; cross-referenced both ways |

---

## 8. Summary

The rows are **not exclusive** (red team N3): a mechanism split under §23.2 appears in each class it was split
into (L-2 is perceived change and attention policy), and the last three rows are cross-cutting findings over
mechanisms already counted in a class (L-3 is a patch and hard-coded; V-8 is an outcome input and hard-coded). The
counts therefore do not sum to the number of rows (73: L 30, W 8, D 8, R 16, V 11).

| Class or finding | Count | IDs |
| --- | --- | --- |
| World rule | 8 | W-1 … W-8 (W-4 explicit but a patch in purpose) |
| Perceivable information / perceived change | 10 | L-1, L-2, L-4, L-5, L-14, L-16, L-21 (E-3 gap), L-30 (E-9 gap), D-5, D-6 (plus the perceivable halves of W-1 … W-3, W-5, W-7, W-8) |
| Attention policy | 1 | L-2 (two fixes) |
| Behavioural patch | 19 | L-3, L-6, L-7, L-9, L-10, L-12, L-15, L-17, L-19, L-22 (declared, E-1), L-28 (conditional), L-29, D-1, D-2, D-3, D-4, D-7, R-10, V-1 |
| M policy encoding an outcome (E-6; null-model inputs in `rule`) | 13 | R-2 … R-8, R-13, V-2, V-3, V-5, V-7, V-8 (partly) |
| Hard-coded in code, not pluggable (E-7) | 10 | R-1 … R-8, V-8, L-3 |
| Cost control | 6 | L-11, L-23, L-24, L-25, L-26, D-8 |
| Interface | 7 | L-8, L-13, L-18, L-20, L-27, R-15, R-16 |

Privileged information (E-9), noted from the world side: `shop-stock` discloses every shop's stock wherever the
Person stands (`SYS/economy/src/component.rs:517-525`, `offer.rs:89-98`; read by `RC/fetch.rs` and
`MO/considerations.rs:186`); `needs.kinds` discloses how much every food kind would nourish before it was tried
(`RC/needs.rs:446-449`); `ways` gives the route to up to 32 places (`SYS/movement/src/component.rs:96-125`), which a
resident plausibly knows; L-29's provisions line and L-30's clock line are the LM prompt's own. Dispositions:
- **`shop-stock` (ruled, Q-EM-10):** both controller kinds know only stock they have seen or heard about; `rule`
  gains a memory of the shops it has visited. This reverses Q-Nh-4 and `ARC-364` N1-I6, whose rationale ("what a
  shop window … tells a passer-by … a controller that keeps no memory needs none",
  `SYS/economy/src/component.rs:517-520`) no longer holds once every Controller keeps that memory (E-8, E-9).
- **`needs.kinds`:** that bread fills and coffee does not is ordinary cultural knowledge, perceivable to an adult;
  the privilege is the exact per-kind numbers. Coarse kinds (food or drink, filling or light) stay perceivable; the
  numbers become learnable from eating (staged with P-2, under the Q-EM-10 ruling's principle).
- **`ways`:** kept; a resident's knowledge of their town.

---

## 9. Operator questions

Ruled on #840 by the operator, 2026-12-13 ("全部照建议，审过即定稿"), relayed by the coordinator, except where marked.

| ID | Question | Recommendation | Ruling |
| --- | --- | --- | --- |
| Q-EM-1 | Adopt §7.1 (one rhythm plus perceived change, perceived-change set as listed) as the single LM consult policy, default 60 world minutes, sweep 30/60/120? | **Yes.** The sweep makes the period's effect a reported finding | **Approved:** default 60 world minutes, sweep 30/60/120 (§7.1). The LDL draft's 15 was not ruled |
| Q-EM-2 | LDL: fold r3's rulings and this audit's (Q-EM-3, L-2, L-30) into LDL r4, and land §7.1 inside LDL rather than a separate PR? | **Yes, inside LDL r4.** LDL already owns the daily triggers and their tests; its committed r2 trigger code is removed in the same PR. r4 is a scope change to a frozen design (main: r2, #825) and needs the operator's re-freeze before code | **Approved;** r4 re-freeze required (§7.5) |
| Q-EM-3 | `upcoming` (LE-c, L-6) and the "I mean to be there" clause (L-15) are patches by the same test. Remove them with §7.1, amending LE §0.4 items 1–2? | **Yes,** accepted only if lateness per shift stays within LE's acceptance numbers. If no cadence meets the bound, the answer is perceivable anticipation (§7.1), **not** re-adding `upcoming`; the evidence returns to the operator first | **Approved** |
| Q-EM-4 | CC-b: remove G5, G4 and the G2 advice line together after §7.2's re-measure, and turn the 53-minute backstop off in the Gate world in the same run? | **Yes, together,** with the guard in shadow mode for that one run, then deleted; no confirmatory session spans the change (§7.2) | **Approved** |
| Q-EM-5 | Rewrite the instructing prompt lines (L-17 memory "must take it up", L-12, L-19 "480 for a night") as description, accepting that memory-citation metrics may fall? | **Yes.** A fall measures the model, which is the research question; keep the recall format as interface; amend the dialogue-memory rubric in the same change (§7.5) | **Approved** |
| Q-EM-6 | `rule`'s fixed rates (R-1 … R-8): keep `rule` as a declared null model with its rates moved to `decisions.yaml` (byte-identical defaults, cited as inputs), rather than making `rule` emergent? | **Yes.** `rule` is the baseline by design (`ARC-23`); E-7 needs the move, not a new theory. Its acts as an LM handback fallback are inputs of the LM arm (§7.4) | **Approved** |
| Q-EM-7 | `motivated`'s ATUS hour curves (V-1): label as an optional "habit prior", off in emergence experiments, and stage a circadian body pack plus chronotype (§7.3) as the replacement? | **Yes.** Off for research arms only after the body pack exists; V-1's comparison runs only then; until then report every motivated result as "with ATUS habit prior" | **Approved** |
| Q-EM-8 | Move `motivated`'s loneliness (V-4) and the two-process C (V-6) out of the Controller into world packs (needs catalog `social`, a physiology process), so LM seats perceive the same states? | **Yes,** as part of P-2 (`person-model.md` §8); it is the E-8 gap | **Approved** |
| Q-EM-9 | Accept §23.4 E-6's calibration rule: calibrated parameters are allowed and recorded, and the calibration target is never cited as evidence (affects V-2, V-6)? | **Yes.** It is standard pattern-oriented practice and keeps findings honest | **Approved, with an addition:** calibration and evaluation targets are disjoint and pre-registered (written into E-6) |
| Q-EM-10 | `shop-stock` and `needs.kinds` as global disclosures: make them learnable (seen at the shop, told, read on a notice), staged after P-2? | **Yes, staged;** record as a known privilege in every report until then | **Ruled:** both controller kinds know only stock they have seen or heard about; `rule` gains a memory of the shops it has visited; this reverses Q-Nh-4 and `ARC-364` N1-I6 (written into E-9; §8) |
| Q-EM-11 | Add §7.4's per-seat, per-world-day cost-control table to the run report now (small, controller-side logging only)? | **Yes, first:** it is required by the ruling and blocks no other work | **Approved** |
| Q-EM-12 | The "unsafe digit" guard (L-22) is now classed a declared temporary patch under E-1 (§23.2 "a content guard"). Keep it so, or create a narrow class "research-integrity guard" with the same reporting duty? | **Keep as a declared temporary patch,** add its configuration switch, count it per seat-day; a separate class only if a second guard of the kind appears | **Pending** (not yet put to the operator) |
| Q-EM-13 | LM seats see `sleep-until` as parametric only (no pre-filled 07:00, W-5)? | **Yes,** low cost; baselines already refuse the complete offer | **Pending** (not yet put to the operator) |
| Q-EM-14 | Should `ARC` record the ruling, or is `ENGINEERING_RULES.md` §23 the sole authority? | **§23 only,** with an ARC added when the first code PR (Q-EM-1) changes a contract-adjacent behaviour; this avoids colliding with the in-flight ARC-393 numbering | **Approved** |
