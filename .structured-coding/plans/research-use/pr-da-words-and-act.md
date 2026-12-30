# PR DA: a decision may hold words and an act, and a person keeps their own reasons

## DESIGN FROZEN (operator, 2026-12-23)

**Rulings**, relayed by the coordinator, every question of §8 as recommended:

| Q | Ruling |
| --- | --- |
| Q-DA-1 | Yes: one decision may both say something and do something |
| Q-DA-2 | Yes: a person may leave a short reason in their own words, shown later to nobody but themselves |
| Q-DA-3 | Yes: getting an item makes a person think again, for every item alike |
| Q-DA-4 | Yes: about US$14, hard stop US$17, for the tests of §6. Five pairs of runs can show only a large effect |

**Amended 2026-12-29** (operator, item 35c), by [`pr-what-i-have-and-who-sleeps.md`](pr-what-i-have-and-who-sleeps.md) §§1a and 2 D. It holds once that change is built:

- D-DA-1, the row "`sleep` or `sleep-until` with words": the sleep is no longer asked again. It is held until my line has ended, and sent once.
- D-DA-1, the row on `MOVED_ON_ACTS`: the kinds of act come from the setting `acts_after_words`, whose default is these three.
- D-DA-1, the row "A half comes back": **any** act that the world answers with `busy` before my line has ended is held in the same way. It is not asked again.
- T-6: a sleep that carries the number of its own offer is accepted, now also beside words. T-13: `sleep-until` beside accepted words is sent once, after the line, and the model is not asked again.

Frozen are the scope, the rules of §2, the acceptance of §§5 and 6 and the stops of §7. Nothing here is implemented yet. The decision record `ARC-402` is written with DA-1.

**Audit base:** `origin/main @ 2c77c55f5` (with #884: citations no longer stop an act that says nothing). **Evidence date:** 2026-12-23. All behavioural figures are EXPLORATORY.
**Owner:** the language-model Controller (`cognition/lm-controller`). No System changes. **Decision record:** `ARC-402`.
**Independent of** the felt-needs drafts (#882: hunger, company): it can be ruled, frozen, built and tested without them.
**Neighbours, not repeated here:** *what may be said* belongs to `pr-spoken-claims.md` (#886); *what a person remembers of their acts, and which act came from which decision* belongs to `person-memory.md` (#885).
**Binding:** `ENGINEERING_RULES.md` §23; `CORE_CONCEPTS.md` INV-4, INV-10, §4.6 (kind iv), §9.2; `ARC-72`, `ARC-393`;
[`pr-lm-daily-life.md`](pr-lm-daily-life.md); `pr-mt2-drive-occasions.md` (#871).

**What r2 changes** (red team, 2026-12-23): citations judge the words only (D1); an unused field is counted, not refused (D2); every outcome of the two halves is defined and the fallback never acts after either has happened (D3);
only words wait for a line to end (D4); lost replies are stated and counted, and a farewell can go with a walk (D5); the lockstep limit is tied to the retry setting (D6); the 162 answers are read correctly.
**What r3 changes** (re-review, same day): walking off and lying down wait until the words are settled (A1); the lockstep limit is 5, after #845 (A2); a `fill` is judged by its own text (A3); the bars of §6 are called what they are, a sign (A4, A5); an item gained while asleep is noticed on waking (A7).

---

## 1. What was found

- **F-DA-1. The world already lets people talk and use their hands.** `conversation` refuses only a second line and sleep while
  somebody is speaking (`floor.rs`). A meal takes 20 min and does not block talk. A player or an outside agent does both by sending two requests. Only the LM person's answer is limited to one act.
- **F-DA-2. LM people already answer with both, and nobody is told that the second half is dropped.** `validate.py` ignores fields that do not belong to the chosen act.
  In five Market Town sessions **162 of 6,013** accepted model decisions said something and also carried the number of a listed offer (buy 67, give 56, drink 17, eat 14, pick up 5, put down 2, vote 1).
  **That is not 162 lost acts.** Buying, eating, drinking and picking up are mostly meant: 98 of 103 name the item in the spoken words. `give` is noisier: 17 of 56 name another person than the one spoken to, and 27 name an item the words do not mention.
  **At most about 127 look meant; 121 under the stricter test** of [`evidence/words-and-act/dropped_halves.py`](evidence/words-and-act/dropped_halves.py) (item said, and right person). The test reads words, not intentions.

  > **Correction, 2026-12-29** (an independent check of the counting; the text above stays as it was approved). The three figures about gifts and the total are wrong. The five sessions ran with `shuffle_people`: the model reads the offers that name a person in a drawn order, but the
  > decision log keeps the list as it stood before the draw (issue #1089). The script looked the number of an answer up in the log's list, so for a gift it found another gift. Read from the recorded page of the same attempt:
  >
  > | | As written above | Correct |
  > | --- | --- | --- |
  > | `give` that names another person than the one spoken to | 17 of 56 | **0 of 56** |
  > | `give` that names an item the words do not mention | 27 of 56 | **7 of 56** (12.5 %) |
  > | answers that look meant, the stricter test | 121 of 162 | **150 of 162** |
  > | "at most about 127" | no script | withdrawn. It is the sum 98 + 29 gifts whose item was said; the same sum is now 98 + 49 = 147 |
  >
  > So `give` is **not** noisy in persons at all. Buying, eating, drinking and picking up keep their figures (98 of 103): those offers name no person and are never moved. `dropped_halves.py` now reads the page. **No act was carried out wrongly:** the program checks an answer against the list the model read. Only the count was wrong.
- **F-DA-3. Saying is not doing.** 171 lines announced getting or eating food; 22 were followed by eating within the hour.
- **F-DA-4. The reason is not kept.** On arrival the prompt says "I have arrived at …" and nothing about why. Of 88 arrivals of a
  famished person where food was for sale, 1 led to food and 74 to nothing or talk. Of 31 foods bought while famished, 1 was eaten within
  30 min and 17 never. A person may have changed their mind on the way, which is allowed.
- **F-DA-5. Getting an item prompts nothing.** `triggers.detect` knows a line, an arrival, a lateness and a filler's fact. A purchase or a gift is not among them.
- **F-DA-6. Refused answers lose the act.** 13 of 77 food decisions were lost after a refusal. #884 has repaired this for acts without words. The design below must not bring it back for acts with words.

## 2. Design

### D-DA-1 · Speech and acting are two parts of one answer

```text
talk     say | end | none                          speaking part: a line, a farewell (words may be empty), or nothing
to, words                                          who I speak to, and what I say
act      attempt | go | sleep | fill | nothing     acting part
offer, amount, place, minutes, fill                the acting part's own fields, as today
why      a short reason in my own words, or null   D-DA-2
recalls  last, as today (#812)
```

Taking leave belongs to speaking, so "goodbye, I'm off home" is one answer (`talk: end`, `act: go`). The prompt says what is possible and gives no advice: "I can speak and do one thing at the same time."

**Two requests.** The Controller sends at most two ordinary `ActionRequest`s. Each goes the one authority path and is validated, recorded and answered alone. **No change to `contracts`, the kernel, a System or a save.** One protocol limit changes: the lockstep host's
`MAX_SUBMITS` (below).

**Each half stands alone.** This is the one rule from which the rest follows:

| Point | Rule |
| --- | --- |
| Citations (#881, #884) | Those of the answer judge its **words**, whether by today's check or by #886's. They never refuse or drop the act half. **One exception:** a `fill` publishes text of its own (a notice), so that text is judged, as #884 and #886 keep it. A `fill` is judged by its own text only, never by the words spoken beside it |
| Order | The words first. In a lockstep run both halves are sent at one world instant. In a hosted world they are two requests, one after the other |
| When the act goes: **every act but those of the next row** | Sent **at once**. It does not wait for a line to end, nor for words that are asked again |
| An act whose type is in `MOVED_ON_ACTS` (`walk-to`, `sleep`, `sleep-until`), **whatever form it came in** (`go`, `sleep`, or an `attempt` of an offer of that type) | Sent **once the words are settled**: accepted, refused for the last time, or dropped. Otherwise the person would walk off and their farewell would be dropped as stale (`hold.py`). They wait for the words but are never lost because of them. With no words, or a farewell without words, there is nothing to wait for |
| Waiting for a line to end (`ARC-393`) | Only **words** wait for it. If they go stale meanwhile, or the speaker has said something newer, the words are dropped and counted, and the act stands |
| Running out of time | If the deadline, the call cap or the budget ends the words, they are settled as not sent, and an act that waited for them is then sent. That needs no model call. Only a lost connection leaves it unsent |
| A half comes back | because the Controller cannot send it (an unknown offer, words too long) or the world refuses it. Only that half is asked again, within today's retry settings |
| What the re-ask holds | What happened, plainly ("I said that. Buying the bread was refused: the shop is closed."), and a schema with only the open half. **A half that was accepted cannot be answered again, so it cannot happen twice** |
| Not readable at all | As today: the whole answer is asked again. Nothing has been sent |
| A field that belongs to no part | Ignored and counted (`unused_field`), **never refused**. An offer that names the same act as the answer (a farewell with the number of its own `end-conversation`, 120 of 244 accepted ones; a sleep with that of `sleep-until`, 22 of 95) is not even counted |
| `sleep` or `sleep-until` with words, whatever form it came in | The world always refuses sleep while one is speaking. If the words were accepted, the Controller does not send the sleep but asks the act half again, with that reason. If they were refused or dropped, the sleep is sent. A farewell without words goes with sleep. None of the 95 accepted sleeps had words |

**Every outcome**, after the last permitted try:

| Words | Act | The consult ends as | Fallback acts? |
| --- | --- | --- | --- |
| accepted | accepted | `acted` | no |
| accepted | `nothing`, refused, or not sent | `acted`; the other half's end is recorded | **no** |
| `none`, refused, dropped, or not sent | accepted | `acted`; the other half's end is recorded | **no** |
| `none` | `nothing` | `chose`, as today | no |
| dropped as stale | `nothing` | `dropped`, as today | as today |
| refused, or failed in the Controller | `nothing`, refused, or failed | `fell_back`, as today | as today |
| `none`, or dropped | refused, or failed | `fell_back`, as today | as today |

> **Dated note, 2026-12-24** ([`pr-spoken-claims.md`](pr-spoken-claims.md) §3.6, by the operator's answer to its Q-SC-2). Words are no longer refused for their citations, only for an invented name or an internal
> identifier. That changes one row for those two causes: words so refused, with an act that is `nothing`, refused or failed, end the consult as **`chose`**, cause `unknown_name` or `leak`, and the fallback does not act, however the
> consult then ends. Words that "failed in the Controller" for any other cause keep the row. In T-4 and T-13 the words are refused for an invented name; what the tests prove stays.

- **One accepted half means `acted`: no handback, and the breaker counts a success.** The same holds when the deadline, the call cap, the budget or the connection ends the consult after one half was accepted. A half still waiting then is settled first, as above. So nobody else ever acts for a person who has already spoken or acted in this decision.
- The person learns the end of both halves from their own memory and from the next prompt ("My buying of the bread did not happen: …").
- The decision record gains `parts: [{part, request, end, tries}]` (as built, also `events` and `cause`, and `refusals`: see the ledger, §9). `request` stays and holds the first accepted request, for older readers. #885's link from an act to its decision uses these rows.

**The lockstep limit is `1 + 2 × tries`: 5 at the defaults.** Once #845 is merged a step holds no stride, only one scheduled act and two tries of two halves. `MAX_SUBMITS` lives only in the run's host (`tools/cli/src/lockstep/frames.rs`) and goes from 4 to 5. The number of tries is
configurable per seat, so a seat whose `1 + 2 × tries` is above the limit is refused at start with both numbers. DA-1 waits for #845, so the limit moves once.

**Replies that are lost.** Someone may speak and set out in one decision. The walk starts once the line is accepted, while it is still being said, and the hearer can answer only when it ends, perhaps with nobody in reach any more. Real people do this too, and the hearer perceives the departure.
But every "words and go" can become a last word without a farewell. Every run, arm 0 included, counts `reply_out_of_reach`: a consult raised by a line whose speaker left the hearer's reach before the line ended. It is a pre-registered harm of arm 2 (§6).

**What each Controller needs**

| Controller | Change |
| --- | --- |
| LM seats | the schema, `validate`, the two-request dispatch, the record, the re-ask text |
| `drive`, `rule`, `motivated` | None now. They are consulted again one second after their own act's fact (MT-2), so they can speak and then act. **DA-4**, a model that returns both, is built only if MC-2's tests show a `drive` person who cannot act on a need while in a conversation |
| Players' clients | None. They send single requests |
| The agent adapter | None. `say` and the act tools are separate calls. Its tool text gains the prompt's sentence |

| Alternative | Why not |
| --- | --- |
| B. A compound request in the contracts, accepted or refused as a whole | Changes a public contract, every System and every client, and makes a purchase fail because the listener was busy |
| C. Consult the person again right after they spoke | No schema change, but one more thought after every line (about 1.7 calls each) |
| D. Keep `say` and honour an `offer` beside it | Smallest change, but it would also carry out the noisy `give` answers of F-DA-2 |

**Correction, 2026-12-29, on option D.** The reason given in the table falls: the `give` answers of F-DA-2 are not noisy (0 of 56 to another person, 7 of 56 with an unnamed item). **The choice stands on what is left:**

- D covers only acts that are a numbered offer beside `say`. A farewell and a walk, or words and a walk, stay two decisions, because `go` names a place and `end` is an act of its own. "Goodbye, I'm off home" is one of the cases this design is for.
- D saves only the schema. Which half goes first, what a refused half does and what is asked again have to be settled in the same way for D.
- What speaks for D is that people already answered in this form, and 150 of 162 such answers look meant. That shows that they use it, not that it is enough.

**Recommended:** two parts, two requests.

### D-DA-2 · A person keeps their own reason

- `why` is optional, at most 120 characters, and asked for as "why I do this, in my own words, or null". It goes with any act but `nothing`.
- **Where it lives:** in the Controller's own memory (kind iv), on the row that links the act's fact to the decision. #885's MA-1 creates that row (`memory/provenance.py`); if DA-2 is built first, it creates the same row and MA-1 extends it. It is never a fact, a component, a Commitment or
  part of any Observation. It survives a restart.
- **Where the person meets it again:**
  - at the end of that walk: "I have arrived at High Street. I came to get something to eat.";
  - beside an item they still hold: "Bread (I bought it to have for lunch).";
  - in the memory line of the act, in brackets after the wording that the fact's owner and #885 give it. This design writes no memory line of its own.
- **No reason given:** the line shows what they felt when they acted, from their own `felt` record ("I felt famished then"), or nothing if every word was at its first value. The Controller never writes a reason for them.
- **When it goes:** a walk's reason after the arrival has been shown, or when another walk starts; an item's reason when the item is gone. The rest follows #885's retention.
- It is stated in the past tense, and no line asks whether the purpose was met.
- A quote from `why` never supports a claim: it is the person's own line (`own_line` today, `own` in #886).

`drive` computes its purpose again from the bands. `rule` and `motivated` have none. Players and outside agents have their own heads.

| Alternative | Why not |
| --- | --- |
| B. An intention component in the world | Makes private thought world state (INV-4) |
| C. Derive the reason from what prompted the decision | A guess about somebody's mind, shown to them as their own |

**Recommended:** the person's own words, with their own felt words when they gave none.

### D-DA-3 · Getting an item is a perceived change

- One new trigger kind, `received`: between two observations my own holdings gained an item. The line is "I now have: Bread." with the giver or shop when a fact I perceived names it.
- It compares the holder's own inventory record, so it covers buying, gifts, picking up and any later way, without naming a food, a shop or an act. That is E-4 item 1. It is offered once per change, and several items at one
  instant make one trigger. A line spoken to me goes before it.
- **While asleep nothing is noticed, and nothing is lost.** The holdings compared against stay those of the last waking observation, so whatever was gained in the night is noticed once, on waking. If waking prompts a thought at that same observation, there is one thought, and its prompt holds the line.
- `drive` needs nothing: it already hears the fact.

| Alternative | Why not |
| --- | --- |
| B. A trigger when *food* is bought | Names a behaviour (§23.5) |
| C. No trigger | Free, but a person given a present would not notice it |

**Recommended:** the general trigger.

## 3. The tests of `ENGINEERING_RULES.md` §23.5

| Test | D-DA-1 | D-DA-2 | D-DA-3 |
| --- | --- | --- | --- |
| Who decides? | The person; the world validates each half | The person writes it | Nothing is chosen for them |
| Same perception, mechanism changed? | The answer can hold more; no line advises using it | They read back what they wrote | The change is one they perceive |
| Another Controller? | All may already do both | Private memory is each Controller's own (INV-4) | `drive` and agents already hear the fact |
| Names a behaviour? | No | No | No: any item |
| Removable? | `words_with_act = false` | `keep_reasons = false` | `notice_received = false` |

The three switches are Controller settings, default **off** until the experiment has been read, so that each can be an arm. With `words_with_act = false` the prompt, the schema and every request stay **byte for byte** as before. A dropped offer is only counted in the log, without a re-ask, so that arm 0 is today's behaviour with a number attached.

## 4. Persistence, golden files, cost

- **World:** no component, fact, digest or save changes. Bundled worlds do not move.
- **Seat memory:** two optional fields (`why`, the last holdings seen). A home written earlier reads as "none".
- **Golden files:** the answer schema and prompt renders of the switched-on form are added; the existing ones stay. Recorded answers are not replayed across the switch.
- **Answer length first.** Answers are cut at 256 tokens, 41 of the 162 answers of F-DA-2 had a first answer cut short, and in one session 282 of 2,464 calls were. DA-1's first commit measures the length needed and proposes the limit. #886's rule for an answer cut inside its citations fits this schema: both halves come before `recalls`.
- **Calls:** DA-1 adds none in the usual case; a half that comes back costs one, as a refused answer does today. DA-2 adds about 15 tokens to an answer that acts and as many to later prompts. DA-3 adds about 0.5 consults a person-day for purchases (86 in 165 person-days); gifts and pick-ups are not counted yet.

## 5. Tests and planted mutants

| ID | Proves | Mutant it must catch |
| --- | --- | --- |
| T-1 | words and a purchase: two requests, in that order, in one step; both facts on the log | the act dropped, as today |
| T-2 | every row of the outcome table, by a scripted model and world; the fallback is asked to act only where neither half was accepted, exactly as today | a handback after accepted words |
| T-3 | the listener is busy, the shop is open: the purchase happens at once and stands, only the words are asked again, and one bread is bought | the whole answer asked again |
| T-4 | words that fail their citations twice, with a purchase: the bread is bought, the words are not said, no fallback | the act judged with the words |
| T-5 | hosted: the other person is speaking and then ends the talk: the purchase happened at once, the words are dropped and counted | the act held with the words |
| T-6 | a farewell or a sleep with the number of its own offer is accepted; an `offer` with `act: nothing` is counted and not asked again | the field refused |
| T-7 | `talk: end` with `act: go`: the farewell, then the walk; "words and go" with a late reply counts `reply_out_of_reach` | the walk sent first |
| T-8 | the fifth submit of a step passes, the sixth is refused; a seat configured for more tries is refused at start | the limit left at 4 |
| T-9 | the connection, the deadline or the budget ends after one half: `acted`, and the record names what was not sent | `fell_back` |
| T-10 | switches off: prompts, schemas and requests are byte-identical to those before the PR on the recorded sessions | a changed default |
| T-11 | kill and resume between setting out and arriving: the arrival still shows the reason; no other prompt, no Observation and no fact holds a `why` | the reason kept in process memory, or put in the payload |
| T-12 | a purchase, a gift and a pick-up each give one `received`; eating and unchanged holdings give none; two items gained while asleep give one on waking, and none before | the comparison by count only; the holdings taken as seen while asleep |
| T-13 | **hosted:** a reply with `go` is decided while the other person is still speaking: the words are said when that line ends, and then the walk starts. The same when the words are asked again for their citations, and when they are finally refused or dropped: the walk still starts, once. All of it again with `walk-to` chosen as an `attempt` of a listed offer; and `sleep-until` chosen as an offer beside accepted words is not sent but asked again | the walk sent first; the walk lost with the words; the rule read from the answer's `act` instead of the request's type |
| T-14 | a `fill` whose own text fails its check is asked again while the words beside it are said; a sound `fill` stands when the words fail | the `fill` exempt from its own check, or judged by the words |

## 6. The experiment

**Set-up.** One session is Market Town, 11 LM people, 3 days, one seed, from the town's ordinary start. The same five seeds in every arm; each arm changes one thing; results are paired by seed. People in a session influence each other, so the session is the unit.
The measures come from the needs-prompting report and the seats' logs, with the counts of §2. The report's tool must first learn the `received` trigger. The registration is written before the first run.

**Every arm sets `answer_tokens = 512`** (§9), arm 0 included, so that no arm differs in how often an answer is cut. Arm 0 therefore differs from the v2.3 runs, which used 256, and is not compared with them.
Arm 0 runs on the build that holds DA-1, never on an older one (note of 2026-12-24).
**Dated note, 2026-12-24, before any paid run:** `[controller] notice_told` (#960) is on in every arm, arm 0 too, so ballots, changed rules, wages, fines and shift ends raise a thought in all of them alike. "Nothing turned on" in the table means none of this design's three switches. Market Town has no notices, so the runs say nothing about those.

**What arm 2 against arm 0 measures** (note of 2026-12-24): the whole new answer form. The prompt, the schema and the re-asks of a two-part decision all differ from those of a one-part one, so a difference cannot be put down to the permission to act alone. `reply_out_of_reach` counts every such line, also when it was the hearer who walked off.

**What this can show: a sign, not a result.** If nothing had changed, "at least 4 of 5 seeds" would still come out in 6 of 32 cases, 19 %. For arm 2, which has no minimum size of effect, that is the whole test. Five pairs can show only a large effect. A pass is a reason to keep the switch and look
further, never a finding about people. A result between the bounds is INCONCLUSIVE and is reported so. No arm has a target rate.

| Arm | Change | Passes as a sign only if | Harms that count against it, fixed before the run |
| --- | --- | --- | --- |
| 0 | the build, nothing turned on | — | its lost replies and dropped offers are counted too |
| 2 | words and act | decisions that buy, eat or drink, a person-day, are above arm 0 in at least 4 of 5 seeds | `reply_out_of_reach` above 10 % of the lines said **and** above arm 0's share in at least 4 of 5 seeds; **or** a share of mistaken gifts above 48 % (27 of 56 in F-DA-2), judged only if at least 20 gifts were made beside words. Below 20 the number is reported without a judgement |
| 3 | own reason | arrivals of a hungry person where food is for sale that end in nothing or talk are at least 10 points below arm 0 (74 of 77; corrected below, 74 of 88 in §1) in at least 4 of 5 seeds | — |
| 4 | `received` | food bought while famished and eaten within 6 h is at least 10 points above arm 0 (2 of 31; corrected below, was 9 of 31) in at least 4 of 5 seeds | — |

**Correction, 2026-12-29, before any measure by arm was read: where the 48 % comes from.** The share of mistaken gifts behind that bar is 7 of 56, **12.5 %**, not 27 of 56 (see F-DA-2). **The bar itself is unchanged** until the operator has decided. It is loose: a share between 12.5 % and 48 % would be worse than before and still not count as harm, so the report gives both figures.

**Correction of two baselines, 2026-12-24, before any paid run. Arms, thresholds and harms are unchanged.** Only decisions made by the language model count in this experiment, not those of the rule that stands in for it. Two figures did not follow that:

- **Arm 4: 2 of 31, not 9 of 31.** The purchases are the model's, but whoever ate was counted. The words above leave open who eats and what happens to a food in portions. Fixed here: a purchase counts when the model decided to eat **any portion** of it within 6 h. Every food eaten belongs to one purchase of its kind, the oldest first; a food begun before the purchase belongs to none. Within 6 h the model ate of 2, only the rule of 5, and 24 were not eaten. By seed: 1, 0, 1, 0, 0 of 8, 5, 9, 6, 3. **Limit:** a whole older food of the same kind, already in hand, is credited to the new purchase.
- **Arm 3: 74 of 77, not 74 of 88.** At 11 of the 88 arrivals the model gave no usable decision, so they are not in what is divided by. The 74 were the model's already.

Each arm also reports, deciding nothing: the foods only the rule ate, those not eaten in 6 h, and the model's share among the foods the rule alone did not eat (2 of 26).
**What the thresholds can show, if arm 0 is as in v2.3,** by simulation with independent events (with 512 tokens and #910 arm 0 may start higher, and arm 4 then needs a higher share to pass):

| | no effect | a true share of | |
| --- | --- | --- | --- |
| Arm 4 passes in | about 1 % of cases | 30 % / 40 % / 50 % | 61 % / 83 % / 94 % |
| Arm 3 passes in | under 1 % | 80 % / 75 % / 70 % | 53 % / 77 % / 91 % |

The 19 % above is for arm 2. **A second reading for arm 4, deciding nothing alone:** the five seeds together, at least 10 points above arm 0. If arm 0 is as in v2.3, that comes out in about 6 % of cases without any effect.
**Arm 2's measure counts any purchase,** not food only: in v2.3's arm A 35 of 161 such decisions were for candles, pens, flowers, newspapers or coffee. The food-only figure is reported beside it and decides nothing.

A **mistaken gift** is one given beside words that do not mention the item. Arms 3 and 4 rest on about 18 and 6 events a session.

**Cost.** At US$0.69 a session, four arms of five sessions are **about US$14, hard stop US$17**. Q-DA-4 approves this and no more; it is spent only after DA-1 to DA-3 are merged and the runs are registered. All four arms run on one build; if #886 lands first, on that one.

## 7. Change amplification, order and stops

Everything is inside `cognition/lm-controller`, plus one constant in the lockstep host and one sentence in the agent adapter. No kernel, contract, System, `Person` or client edit. Both clients keep working as they are.

`validate.py`, `consult.py` and `lockstep.py` are already large. The two-half dispatch goes in its own module, `controller/parts.py`; the retry loop calls it instead of growing.

| Order | PR | Content | Waits for |
| --- | --- | --- | --- |
| 1 | **DA-1** | the length measurement; two halves; the counts | #845, #861 |
| 2 | **DA-3** | the `received` trigger | DA-1 |
| 3 | **DA-2** | own reasons | DA-1; whichever of DA-2 and #885's MA-1 comes first makes the row |
| 4 | DA-4, only if MC-2 shows the need | an in-process model returns both | MC-2 |

#886 and DA-1 both edit `validate.py` and `consult.py`; they are not built at the same time. In either order the speech rule sits in the words half only. Where #886 hands an invented name back to the fallback, the outcome table above decides: not if the act was accepted.

**Stop and return to the operator if:** two requests in one step cannot both be answered inside it; a System is found that refuses an act because of a line
in flight and is not named above; or a `why` would have to leave the Controller.

| ID | Gap |
| --- | --- |
| G-DA-1 | Losing an item by another's act prompts nothing |
| G-DA-2 | A finished act of one's own, such as a meal, prompts an LM person only through a changed felt word |
| G-DA-3 | One act at a time: "buy two things and leave" still takes three decisions |
| G-DA-4 | A noisy `act` half is now carried out. If somebody names a gift by mistake, the gift is given. The experiment counts it |

**Correction, 2026-12-29, on G-DA-4.** The gap is real but smaller than F-DA-2 made it look: 12 of the 162 second halves do not look meant, 7 of them gifts, and none of the gifts was for another person than the one spoken to.

## 8. Questions for the operator (all ruled as recommended, 2026-12-23)

| Q | In plain words | Recommendation | Cost |
| --- | --- | --- | --- |
| Q-DA-1 | May a language-model person say something and do something in one decision ("I'll have the soup", and buying it)? Players and outside agents already can | **Yes** | Earlier language-model runs are no longer directly comparable. Sometimes people will speak and walk off before the reply; we count it |
| Q-DA-2 | May we ask them for an optional short reason when they act, and show it back later in their own words, to nobody else? | **Yes.** It is private memory, never a fact of the world | About 15 more tokens an act |
| Q-DA-3 | Should getting any item (bought, given, picked up) make a person think again? | **Yes, for every item alike**, not only food | About half an extra thought a person-day for purchases; gifts and pick-ups add to it |
| Q-DA-4 | May we spend on testing these three, one at a time? | **Yes.** Five pairs of runs can show only a large effect | About US$14, hard stop US$17 |

## 9. Ledger (live)

| Item | State |
| --- | --- |
| Red-team review | [x] r1 not ready; r2 passes after corrections; r3 "freeze" with one line changed, which is made here (2026-12-23) |
| Operator rulings (§8) | [x] Q-DA-1 to Q-DA-4 as recommended, 2026-12-23 |
| Freeze | [x] 2026-12-23 |
| Baselines of arms 3 and 4 | [x] corrected 2026-12-24 (§6), before any paid run; no threshold changed |
| **Figures on gifts (F-DA-2)** | [x] corrected 2026-12-29 at F-DA-2, option D, the 48 % bar and G-DA-4. No arm, measure or bar changed. Open: the operator's answer on the bar |
| **Bounded addition: the answer's length is its own setting** (coordinator, 2026-12-23) | `[controller] answer_tokens`, default 256, so a seat with nothing switched on sends the same bytes as before. In the five Market Town sessions of v2.3, **1,233 of 10,909 decision calls (11 %) were cut at 256 tokens, every one inside its citations** ([`evidence/words-and-act/answer_length.py`](evidence/words-and-act/answer_length.py)). The two-part form is estimated to need up to about 384, and more with `why`; 512 leaves room. If the length came with `words_with_act`, arm 2 would change two things |
| **As built beside the frozen record** (bounded, 2026-12-24) | A row of `parts` also holds `events`, the facts its request caused, which tell the words' facts from the act's; and `cause`, what ended the half: without it, words that were never said beside an accepted act could not be counted. `refusals` holds what the world said to each refused request, because one answer can be refused twice and an attempt keeps one failure; a replay reads it. All are left out when empty |
| **What the next prompt says of a half that did not come about** (2026-12-24, red team R1) | The one line of D-DA-1 is built as `What I chose to do ("Buy Bread for $4") did not happen: <the world's reason>.` and `What I wanted to say to Bob was not said: <reason>.` In front stands the decision's own time, `Day 2 21:40:`, as on a remembered line, since the next prompt may be a night later. The act is quoted as the person read it in their list: an offer's wording is the pack's own text, and turning it into "my buying of" would need a grammar for each language. It is said once, stays until a model has answered a prompt that held it, and is logged with the decision's input. A lockstep seat keeps it in its state file; a hosted seat in memory only, so if the cognition process restarts first, the person is not told |
| **A lockstep run killed inside a decision** (2026-12-24, red team R2) | The state is saved after every request the world accepts, so the run resumes after that instant and sends nothing twice. The half still open is lost, and that decision has no row in the log |
| **To read again before it is built**: `pr-lt-e-lockstep.md` | It still counts 4 requests a decision (`MAX_SUBMITS`); it is 5 since DA-1 |
| DA-1 | [x] implementation, on the code of `pr-spoken-claims.md` · [ ] validation · [ ] logic review |
| **DA-3 as built** (2026-12-24) | The line gives the count: `I now have: Bread from Everyday Mart; Soup (2 more, 3 in all).` A gain waits until a model has answered a consult that told it, and joins another thought that waits and is told in words, so waking makes one. It is taken back if the item is gone first. Givers are named only when what they handed over is all of the gain; an unnamed one, or a part picked up, leaves the source out. A shop's keeper is an organization, whose name nobody perceives; what is bought there names the place, from the `sold` fact of the same purchase. An abandoned consult or a killed process has told nothing. After a consult that no model answered, the gain only joins the person's next thought, so a model that does not answer is not asked again at every observation; it is told with its own time in front, `Day 2 21:40: I now have: Bread.`, and may raise a thought again once a model has answered the person. Somebody who has no thought at all is not told until they think. A hosted seat keeps the state in one row of its memory, written only with the switch on; a lockstep seat in its state file. The needs-prompting report does not know the trigger yet: **arm 4 is not paid for before it does** (§6) |
| DA-3 | [x] implementation · [ ] validation · [ ] logic review |
| **DA-2 as built** (2026-12-24) | The lines, with the reasons `to get something to eat` and `I am hungry`: `I have arrived at High Street. I came to get something to eat.` and `... I came for this reason: "I am hungry".`; stopped elsewhere, `I stopped walking at Bakery. I had set out to ...`; `I still have: Bread (I got it to have for lunch).`; beside the memory of the act, `(to have for lunch)` or `(my reason then: "I am hungry")`. Without a reason: `I felt famished when I set out`, `when I got it`, `then`. If words to the person come first, the walk's end stands before them with its own time. `why` is asked for as this design words it, with "at most 120 characters" added; a longer one is cut and never costs the act |
| **Bounded departures of DA-2** (accepted by the coordinator, 2026-12-24) | (1) "I got it", not "I bought it": the Controller knows that the item came with the act, not how. (2) A reason that is not one plain "to ..." is quoted: rewording it would change the person's words, and unquoted it could read as a fact ("to eat. The shop is closed") |
| **Choices of DA-2** (2026-12-24) | The provenance row is a `meta` row of the seat, so MA-1 keeps its schema step. One act shows its reason on one memory line. Words (`say`, `end`) keep a reason if one was given, never the feeling; in the two-part form `why` belongs to the act alone. An act without a reason or a feeling leaves the older reason of the same kind of item. The end of a walk after a restart is noticed by a hosted seat too, if a reason waits for it |
| **Operator ruling, 2026-12-26** (review of #931, R1) | [x] Yes. Reasons beside memories have a bound of their own, 640 bytes, on top of the memory section's 6,000 (`ARC-59`), so that they push out no memory and arm 3 changes one thing |
| **DA-2 with the recollection pack** (merge of main, 2026-12-26; `ARC-405`, #912) | Reasons are put beside the memories after "What I did and know" has found its room, so they cost neither a memory nor a row; the memory part is at most 6,000 bytes and 640 more. A row that replaces the home's line about my own act carries its reason: `I bought Bread for 200. (to have for lunch)`. The golden of the switched-on form moved in one word, `Bread` for `an item`, since a remembered purchase names its item (#928) |
| **A repair of `notice_told`** (MT-2b, #960; asked for by the coordinator, 2026-12-26) | Newer words can end a thought of one act while the world still considers its request. Without `keep_reasons` nobody then waited for the answer: with `notice_told` on, my own act came back to me as news, and where the walk ended was not noticed. The paid arms all have `notice_told`, only arm 3 has `keep_reasons`, so they would have differed in more than reasons. `notice_told` now sends as `keep_reasons` does (`_send_for`). A thought of two parts that has sent its act is not ended, and a lockstep seat ends none. With both switches off nothing changes: `switches_off_interrupted.json` was recorded from main's code |
| **DA-2 and `mineworld-memory recollection`** (#947, 2026-12-26) | A reason beside a row is no part of the row: the report counts neither its bytes nor its room, so runs with and without reasons compare. When the page is put back as it was before the section, the reason returns with the line that comes back |
| **MA-1 must know** | MA-1 writes rows without the switch; `keep_reasons` then governs only `reason`. A missing row means "not known". `keep`, `chosen` and `reasons` are the only access. To join a row to the decision log, use the `ActionId` in the fact's `caused_by`: a hosted seat's decision numbers restart |
| DA-2 | [x] implementation · [x] validation: server-free suite without `slow` 1,586 passed, `test_words_and_act_run.py` on the real server passed with the switch on, 60 of 60 planted mutants caught; Windows, Linux, `slow` tests and arm 3 not run · [x] logic review: two reviews, all findings handled. Open: the operator's answer on the 640 bytes |
| The paid arms (§6) | [ ] registered · [ ] run · [ ] read |
