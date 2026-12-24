# PR DA: a decision may hold words and an act, and a person keeps their own reasons

## DRAFT r2: for the operator's rulings. Not frozen; nothing here is implemented.

**Audit base:** `origin/main @ 3402ec52d`, and #884 (citations no longer stop an act that says nothing). **Evidence date:** 2026-12-23. All behavioural figures are EXPLORATORY.
**Owner:** the language-model Controller (`cognition/lm-controller`). No System changes. **Decision record:** `ARC-402`, proposed.
**Independent of** [`pr-fn-felt-needs.md`](pr-fn-felt-needs.md) and [`pr-fn2-company.md`](pr-fn2-company.md): it can be ruled, frozen and built first.
**Neighbours, not repeated here:** *what may be said* belongs to `pr-spoken-claims.md` (#886); *what a person remembers of their acts, and which act came from which decision* belongs to `person-memory.md` (#885).
**Binding:** `ENGINEERING_RULES.md` §23; `CORE_CONCEPTS.md` INV-4, INV-10, §4.6 (kind iv), §9.2; `ARC-72`, `ARC-393`;
[`pr-lm-daily-life.md`](pr-lm-daily-life.md); [`pr-mt2-drive-occasions.md`](pr-mt2-drive-occasions.md) (on its own branch until it merges).

**What r2 changes** (red team, 2026-12-23): citations judge the words only (D1); an unused field is counted, not refused (D2); every outcome of the two halves is defined and the fallback never acts after either has happened (D3);
only words wait for a line to end (D4); lost replies are stated and counted, and a farewell can go with a walk (D5); the lockstep limit is tied to the retry setting (D6); the 162 answers are read correctly.

---

## 1. What was found

- **F-DA-1. The world already lets people talk and use their hands.** `conversation` refuses only a second line and sleep while
  somebody is speaking (`floor.rs`). A meal takes 20 min and does not block talk. A player or an outside agent does both by sending two requests. Only the LM person's answer is limited to one act.
- **F-DA-2. LM people already answer with both, and nobody is told that the second half is dropped.** `validate.py` ignores fields that do not belong to the chosen act.
  In five Market Town sessions **162 of 6,013** accepted model decisions said something and also carried the number of a listed offer (buy 67, give 56, drink 17, eat 14, pick up 5, put down 2, vote 1).
  **That is not 162 lost acts.** Buying, eating, drinking and picking up are mostly meant: 98 of 103 name the item in the spoken words. `give` is noisier: 17 of 56 name another person than the one spoken to, and 27 name an item the words do not mention.
  **At most about 127 look meant; 121 under the stricter test** of [`evidence/felt-needs/dropped_halves.py`](evidence/felt-needs/dropped_halves.py) (item said, and right person). The test reads words, not intentions.
- **F-DA-3. Saying is not doing.** 171 lines announced getting or eating food; 22 were followed by eating within the hour.
- **F-DA-4. The reason is not kept.** On arrival the prompt says "I have arrived at …" and nothing about why. Of 88 arrivals of a
  famished person where food was for sale, 1 led to food and 74 to nothing or talk. Of 31 foods bought while famished, 1 was eaten within
  30 min and 17 never. A person may have changed their mind on the way, which is allowed.
- **F-DA-5. Getting an item prompts nothing.** `triggers.detect` knows a line, an arrival, a lateness and a filler's fact. A purchase or a gift is not among them.
- **F-DA-6. Refused answers lose the act.** 13 of 77 food decisions were lost after a refusal. #884 repairs this for acts without words. The design below must not bring it back for acts with words.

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
| Citations (#881, #884) | They judge the **words** only, whether by today's check or by #886's. The act half is never refused, delayed or dropped because of a citation or of anything said |
| Order | The words, then the act, in one step. In a lockstep run that is one world instant. In a hosted world it is two requests one after the other |
| Waiting (`ARC-393`) | Only **words** wait for a line to end. The act is sent at once. If the words go stale while they wait, or the speaker has said something newer, the words are dropped and counted, and the act stands |
| A half comes back | because the Controller cannot send it (an unknown offer, words too long) or the world refuses it. Only that half is asked again, within today's retry settings |
| What the re-ask holds | What happened, plainly ("I said that. Buying the bread was refused: the shop is closed."), and a schema with only the open half. **A half that was accepted cannot be answered again, so it cannot happen twice** |
| Not readable at all | As today: the whole answer is asked again. Nothing has been sent |
| A field that belongs to no part | Ignored and counted (`unused_field`), **never refused**. An offer that names the same act as the answer (a farewell with the number of its own `end-conversation`, 120 of 244 accepted ones; a sleep with that of `sleep-until`, 22 of 95) is not even counted |
| `sleep` with words | The world always refuses sleep while one is speaking, so the Controller sends the words and asks the act half again, with that reason. A farewell without words goes with sleep. None of the 95 accepted sleeps had words |

**Every outcome**, after the last permitted try:

| Words | Act | The consult ends as | Fallback acts? |
| --- | --- | --- | --- |
| accepted | accepted | `acted` | no |
| accepted | none, refused, or not sent | `acted`; the other half's end is recorded | **no** |
| none, refused, dropped, or not sent | accepted | `acted`; the other half's end is recorded | **no** |
| `none` | `nothing` | `chose`, as today | no |
| dropped as stale | `nothing` | `dropped`, as today | as today |
| refused, or failed in the Controller | none, or refused, or failed | `fell_back`, as today | as today |
| none, or dropped | refused, or failed | `fell_back`, as today | as today |

- **One accepted half means `acted`: no handback, and the breaker counts a success.** The same holds when the deadline, the call cap, the budget or the connection ends the consult after one half was accepted. So nobody else ever acts for a person who has already spoken or acted in this decision.
- The person learns the end of both halves from their own memory and from the next prompt ("My buying of the bread did not happen: …").
- The decision record gains `parts: [{part, request, end, tries}]`. `request` stays and holds the first accepted request, for older readers. #885's link from an act to its decision uses these rows.

**The lockstep limit.** At the defaults a step holds one scheduled act, one stride and two tries of two halves: 6. `MAX_SUBMITS` lives only in the run's host (`tools/cli/src/lockstep/frames.rs`) and goes from 4 to 6. The number of tries is configurable per seat, so a seat whose
`2 + 2 × tries` is above the limit is refused at start with both numbers.

**Replies that are lost.** Someone may speak and set out at once. The walk starts while the line is still being said, and the hearer can answer only when it ends, perhaps with nobody in reach any more. Real people do this too, and the hearer perceives the departure.
But every "words and go" can become a last word without a farewell. Each run counts `reply_out_of_reach`: a consult raised by a line whose speaker left the hearer's reach before the line ended. It is a pre-registered harm of arm 2 (§6).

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
- It compares the holder's own inventory record, so it covers buying, gifts, picking up and any later way, without naming a food, a shop or an act. That is E-4 item 1. It is offered once per change, never
  while asleep, and several items at one instant make one trigger. A line spoken to me goes before it.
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
| T-3 | the listener is busy, the shop is open: the purchase stands, only the words are asked again, and one bread is bought | the whole answer asked again |
| T-4 | words that fail their citations twice, with a purchase: the bread is bought, the words are not said, no fallback | the act judged with the words |
| T-5 | hosted: the other person is speaking and then ends the talk: the purchase happened at once, the words are dropped and counted | the act held with the words |
| T-6 | a farewell or a sleep with the number of its own offer is accepted; an `offer` with `act: nothing` is counted and not asked again | the field refused |
| T-7 | `talk: end` with `act: go`: the farewell, then the walk; "words and go" with a late reply counts `reply_out_of_reach` | the walk sent first |
| T-8 | the sixth submit of a step passes, the seventh is refused; a seat configured for more tries is refused at start | the limit left at 4 |
| T-9 | the connection, the deadline or the budget ends after one half: `acted`, and the record names what was not sent | `fell_back` |
| T-10 | switches off: prompts, schemas and requests are byte-identical to those before the PR on the recorded sessions | a changed default |
| T-11 | kill and resume between setting out and arriving: the arrival still shows the reason; no other prompt, no Observation and no fact holds a `why` | the reason kept in process memory, or put in the payload |
| T-12 | a purchase, a gift and a pick-up each give one `received`; eating, unchanged holdings and sleep give none | the comparison by count only |

## 6. The experiment

The method, the start state and the statistics are those of `pr-fn-felt-needs.md` §7: Market Town, 11 LM people, 3 days, five seeds, paired. It needs nothing else from that document and can run without it.

| Arm | Change | Counts against the mechanism (fixed before the run) |
| --- | --- | --- |
| 0 | the build, nothing turned on | — |
| 2 | words and act | decisions that buy, eat or drink, a person-day, not above arm 0 in at least 4 of 5 seeds; **or** `reply_out_of_reach` above 10 % of the lines said; **or** items given that the words do not mention above the 27 of 56 of F-DA-2 |
| 3 | own reason | arrivals of a hungry person where food is for sale that end in nothing or talk: not at least 10 points below arm 0 (74 of 88 in §1) in 4 of 5 seeds |
| 4 | `received` | food bought while famished and eaten within 6 h: not at least 10 points above arm 0 (9 of 31) in 4 of 5 seeds |

Arms 3 and 4 rest on about 6 to 18 events a session, so only a large effect can show. A result between the bounds is INCONCLUSIVE and is reported so. No arm has a target rate.

**Cost.** At US$0.69 a session, four arms of five sessions are **about US$14, hard stop US$17**; US$3.50 less if arm 0 is shared. Nothing is spent before Q-DA-4 is answered. If #884 or #886 lands first, arm 0 is run on that build.

## 7. Change amplification, order and stops

Everything is inside `cognition/lm-controller`, plus one constant in the lockstep host and one sentence in the agent adapter. No kernel, contract, System, `Person` or client edit. Both clients keep working as they are.

`validate.py`, `consult.py` and `lockstep.py` are already large. The two-half dispatch goes in its own module, `controller/parts.py`; the retry loop calls it instead of growing.

| Order | PR | Content | Waits for |
| --- | --- | --- | --- |
| 1 | **DA-1** | the length measurement; two halves; the counts | #861, #884 |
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

## 8. Questions for the operator

| Q | In plain words | Recommendation | Cost |
| --- | --- | --- | --- |
| Q-DA-1 | May a language-model person say something and do something in one decision ("I'll have the soup", and buying it)? Players and outside agents already can | **Yes** | Earlier language-model runs are no longer directly comparable. Sometimes people will speak and walk off before the reply; we count it |
| Q-DA-2 | May we ask them for an optional short reason when they act, and show it back later in their own words, to nobody else? | **Yes.** It is private memory, never a fact of the world | About 15 more tokens an act |
| Q-DA-3 | Should getting any item (bought, given, picked up) make a person think again? | **Yes, for every item alike**, not only food | About half an extra thought a person-day for purchases; gifts and pick-ups add to it |
| Q-DA-4 | May we spend on testing these three, one at a time? | **Yes** | About US$14, hard stop US$17 |

## 9. Ledger (live)

| Item | State |
| --- | --- |
| Red-team review | [ ] r1 reviewed 2026-12-23, not ready; r2 awaits re-review |
| Operator rulings (§8) | [ ] open |
| Freeze | [ ] not frozen |
