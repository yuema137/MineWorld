# PR DA: a decision may hold words and an act, and a person keeps their own reasons

## DRAFT: for the operator's rulings. Not frozen; nothing here is implemented.

**Audit base:** `origin/main @ 3402ec52d`. **Evidence date:** 2026-12-23. All behavioural figures are EXPLORATORY.
**Owner:** the language-model Controller (`cognition/lm-controller`). No System changes. **Decision record:** `ARC-402`, proposed.
**Companion:** [`pr-fn-felt-needs.md`](pr-fn-felt-needs.md), which holds the shared experiment (§7), the order of all pull requests (§9) and
the operator questions (§10; those of this document are Q-DA-1 to Q-DA-3).
**Binding:** `ENGINEERING_RULES.md` §23; `CORE_CONCEPTS.md` INV-4, INV-10, §4.6 (kind iv), §9.2; `ARC-72`, `ARC-393`;
[`pr-lm-daily-life.md`](pr-lm-daily-life.md); [`pr-mt2-drive-occasions.md`](pr-mt2-drive-occasions.md) (on its own branch until it merges).

---

## 1. What was found

- **F-DA-1. The world already lets people talk and use their hands.** `conversation` refuses only a second line and sleep while
  somebody is speaking (`floor.rs`: people talk while walking, and everything else is unchanged). A meal takes 20 min and does not block talk. A player or an
  outside agent does both by sending two requests. Only the LM person's answer is limited to one act.
- **F-DA-2. LM people already answer with both, and the second half is thrown away without a word.** `validate.py` says: "Fields that do not belong to the
  chosen act are ignored, not refused." In five Market Town sessions 162 of 6,013 model decisions said something *and* named a listed offer (buy 67, give 56, drink 17,
  eat 14, pick up 5, put down 2, vote 1). One famished person said "I'll grab a bread right now" and named the bread. Only the talk happened, and nobody told them.
  Of these answers, 58 came from a famished person with food on offer and named food or drink. In the same situation 82 decisions did lead to food or drink. This breaks E-3.
- **F-DA-3. Saying is not doing.** 171 lines announced getting or eating food; 22 were followed by eating within the hour.
- **F-DA-4. The reason is not kept.** On arrival the prompt says "I have arrived at …" and nothing about why. Of 88 arrivals of a
  famished person where food was for sale, 1 led to food and 74 to nothing or talk. Of 31 foods bought while famished, 1 was eaten within
  30 min and 17 never. Memory lines of one's own acts are bare ("agenda-changed at somewhere").
- **F-DA-5. Getting an item prompts nothing.** `triggers.detect` knows a line, an arrival, a lateness and a filler's fact. A purchase or a gift is not among them.
- **F-DA-6. Refused answers lose the act.** 40 of 104 food answers were refused at first, and 13 of 77 food decisions were lost after it.

F-DA-4 is an association. A person may have changed their mind on the way, which is allowed.

## 2. Design

### D-DA-1 · Speech and acting are two parts of one answer

The answer has a speaking part (`to`, `words`) and an acting part (`act` with its fields). Either may be empty.

```text
act      attempt | go | sleep | end | fill | nothing          (the value "say" is removed)
to, words                                                     who I speak to and what I say; empty when I say nothing
offer, amount, place, minutes, fill                           the acting part's own fields, as today
why      a short reason in my own words, or null              D-DA-2
recalls  last, as today (#812)
```

| Rule | Detail |
| --- | --- |
| Two requests | The Controller sends at most two ordinary `ActionRequest`s: the `talk`, then the act. Each goes the one authority path and is validated, recorded and answered alone. **No contract, kernel or System changes** |
| Order | Words first, then the act, at the same world instant. Someone who sets out while speaking is heard, as the world already allows |
| One half refused | The other half stands. Nothing is undone. The person learns both results |
| Re-ask | Today's single re-ask, within today's cap. Its prompt says what happened ("I said that. Buying the bread was refused: the shop is closed.") and may be answered with anything, or nothing |
| Unused fields | A field that belongs to no part of the answer (an `offer` with `act: nothing`) is a content failure with a reason. It is never dropped in silence |
| `end` | Keeps its last line, as today. `end` with words is one request |
| `sleep` with words | The world refuses sleep while one is speaking. The prompt states that rule, and the refusal is shown |
| Attribution | Checks C3 and C4 read the words as today, also when an act goes with them |
| Holding (`ARC-393`) | An answer held until a line ends is held whole. If it has gone stale, both halves are dropped and counted |

The prompt says what is possible and gives no advice: "I can speak and do one thing at the same time."

**What each Controller needs**

| Controller | Change |
| --- | --- |
| LM seats | The schema, `validate`, the two-request dispatch, the decision log (one decision, up to two requests), the re-ask text |
| The lockstep protocol | `MAX_SUBMITS` is 4 per step. One scheduled act, one stride, two requests and a re-ask of both make 6. The bound becomes 6 on both sides, with a test that reaches it |
| `drive`, `rule`, `motivated` | None now. They are consulted again one second after their own act's fact (MT-2), so they can speak and then act. **DA-4**, a model that returns both, is built only if MC-2's tests show a `drive` person who cannot act on a need while in a conversation |
| Players' clients | None. They send single requests |
| The agent adapter | None. `say` and the act tools are separate calls. Its tool text gains the same sentence as the prompt |

| Alternative | Why not |
| --- | --- |
| B. A compound request in the contracts, accepted or refused as a whole | Changes a public contract, every System and every client, and makes a purchase fail because the listener was busy |
| C. Consult the person again right after they spoke | Works without a schema change, but costs one more thought after every line (about 1.7 calls each), and the person has already been told they chose |
| D. Keep `say` and honour an `offer` beside it | Smallest change, but "which fields count" stays implicit, which is how the loss went unseen |

**Recommended:** two parts, two requests.

### D-DA-2 · A person keeps their own reason

- `why` is optional, at most 120 characters, and asked for as "why I do this, in my own words, or null". It goes with any act but `nothing`.
- **Where it lives:** in the Controller's own memory of that act (kind iv), keyed by the act's fact. It is never a fact, a component, a Commitment or part of any
  Observation, and no other person can perceive it. It is written with the seat's memory home, so it survives a restart.
- **Where the person meets it again:**
  - in the memory line of the act: "11:50 I set out for High Street (to get something to eat).";
  - at the end of that walk: "I have arrived at High Street. I came to get something to eat.";
  - beside an item they still hold: "Bread (I bought it at 12:04: to have for lunch).".
- **No reason given:** the line shows what they felt when they acted, from their own `felt` record ("I felt famished then"), or nothing if every word was at its first value. The Controller never writes a reason for them.
- **When it goes:** the walk's reason after the arrival has been shown, or when another walk starts; an item's reason when the item is gone. The memory line follows ordinary retention.
- It is stated in the past tense, and no line asks whether the purpose was met. The person may do something else.
- A quote from `why` never supports a recall: it is the person's own line, which `validate` already treats as `own_line`.

| Controller | How it keeps a purpose |
| --- | --- |
| `drive` | Computes it again from the bands. MT-2's engaged act already keeps it on its way |
| `rule`, `motivated` | None. Declared baselines |
| Players, outside agents | Their own heads and memories. The adapter shows the same world facts |

| Alternative | Why not |
| --- | --- |
| B. An intention component in the world | Makes private thought world state (INV-4), and other Systems would start to read it |
| C. Derive the reason from what prompted the decision | A guess about somebody's mind, shown to them as their own |

**Recommended:** the person's own words, with their own felt words when they gave none.

### D-DA-3 · Getting an item is a perceived change

- One new trigger kind, `received`: between two observations my own holdings gained an item. The line is "I now have: Bread (from Rosa's shop)." when the source is in a fact I perceived, else without the source.
- It compares the holder's own inventory record, so it covers buying, gifts, picking up and any later way, without naming a food, a shop or an act. That is E-4 item 1. It is offered once per change, never
  while asleep, and several items at one instant make one trigger.
- It takes the one waiting place like any other trigger. A line spoken to me goes before it.
- `drive` needs nothing: it already hears the fact.
- An item that leaves my hands by somebody else's act is not covered (G-DA-1).

| Alternative | Why not |
| --- | --- |
| B. A trigger when *food* is bought | Names a behaviour (§23.5) |
| C. No trigger; rely on the next swell of hunger | Free, and arm 1 of the experiment shows whether it is enough. But a person given a present would still not notice it |

**Recommended:** the general trigger.

## 3. The tests of `ENGINEERING_RULES.md` §23.5

| Test | D-DA-1 | D-DA-2 | D-DA-3 |
| --- | --- | --- | --- |
| Who decides? | The person; the world validates each half | The person writes it | Nothing is chosen for them |
| Same perception, mechanism changed? | The answer can hold more; no line advises using it | They read back what they wrote | The change is one they perceive |
| Another Controller? | All may already do both | Private memory is each Controller's own (INV-4) | `drive` and agents already hear the fact |
| Names a behaviour? | No | No | No: any item |
| Removable? | `words_with_act = false` | `keep_reasons = false` | `notice_received = false` |

The three switches are Controller settings, default **off** until the experiment has been read, so that each can be an arm. The silent loss (F-DA-2) is a
defect in every arm: DA-1 reports a dropped half as a content failure also when the switch is off.

## 4. Persistence, golden files, cost

- **World:** no component, fact, digest or save changes. Bundled worlds do not move.
- **Seat memory:** two optional fields (the act's `why`, the last holdings seen). A home written earlier reads as "none".
- **Golden files:** the answer schema and the prompt renders, once for DA-1 and once for DA-2. Recorded model answers used in tests need the new schema; each PR lists them.
- **Comparability:** with the switches on, the schema and prompt differ, so runs are compared only within one build. Arm 0 is run again.
- **Calls:** DA-1 adds none in the usual case. It may add re-asks: 38 % of food answers were refused. DA-2 adds about 15 tokens to an answer that acts and as many to later prompts.
  Answers are cut at 256 tokens, and 282 of 2,464 calls in one session already hit that limit, so DA-1 first measures the answer length and proposes a new limit. DA-3 adds
  about 0.5 consults a person-day for purchases (86 in 165 person-days); gifts and pick-ups are not yet counted.

## 5. Tests and planted mutants

| ID | Proves | Mutant it must catch |
| --- | --- | --- |
| T-1 | words and a purchase: two requests, in that order, at one instant; both facts on the log | the act dropped, as today |
| T-2 | the listener is busy, the shop is open: the purchase stands, the re-ask names the refused line, and the bread is not bought twice | both halves sent again |
| T-3 | the shop is closed, the listener free: the line stands and the person reads why the purchase failed | the refusal of the second half lost |
| T-4 | an `offer` with `act: nothing` is a content failure | the field ignored |
| T-5 | words with `go`: the hearer gets the line, then perceives the departure | the walk sent first |
| T-6 | the lockstep step with six submits passes and the seventh is refused, on both sides | one side left at 4 |
| T-7 | kill and resume between setting out and arriving: the arrival still shows the reason | the reason kept in process memory only |
| T-8 | nobody else's prompt, no Observation and no fact holds a `why` | the reason put in the request payload |
| T-9 | a purchase, a gift and a pick-up each give one `received`; eating, and holdings unchanged, give none; asleep gives none | the comparison by count only |
| T-10 | switches off: prompts and requests are byte-identical to those before the PR, apart from the reported dropped half | a changed default |

## 6. Change amplification, and stops

Everything is inside `cognition/lm-controller`, plus one constant in the lockstep host and one sentence in the agent adapter. No kernel, contract, System, `Person` or client edit. Both
clients keep working as they are (§12 of the engineering rules).

**Size.** `validate.py`, `consult.py` and `lockstep.py` are already large. The two-request dispatch goes in its own module, `controller/parts.py`, and the reasons in `memory/reasons.py`.

**Stop and return to the operator if:** two requests at one instant cannot both be answered inside a step; a System is found that refuses an act because of a line
in flight and is not named above; or a `why` would have to leave the Controller.

| ID | Gap |
| --- | --- |
| G-DA-1 | Losing an item by another's act prompts nothing |
| G-DA-2 | A finished act of one's own, such as a meal, prompts an LM person only through a changed felt word. MT-2's occasion for an ended activity covers `drive` |
| G-DA-3 | One act at a time: "buy two things and leave" still takes three decisions |

## 7. Ledger (live)

| Item | State |
| --- | --- |
| Red-team review | [ ] not started |
| Operator rulings (Q-DA-1 to Q-DA-3) | [ ] open |
| Freeze | [ ] not frozen |
