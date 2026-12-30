# What a person reads about themself, and about sleepers

## DESIGN FROZEN (operator approved 2026-12-29, item 35)

**Ruling, relayed by the coordinator.** The operator's two sentences, translated: "All agreed", and "I have read the progress page. I agree with nearly all of the direction, but mind that it is generic; do not hardcode."

| Item | Question | Ruling |
| --- | --- | --- |
| 35a | Q-1: what I have, my money, what I did (A, B) | Yes |
| 35b | Q-2: talk wakes a sleeper (C) | Yes |
| 35c | Q-3: "good night" and sleep in one answer (D) | Yes. It changes D-DA-1, T-6 and T-13 of `pr-da-words-and-act.md`, amended there by a dated note. Of D-DA-1 it changes three rows: sleep beside words, the acts that wait for the words, and what comes back: **any** act refused `busy` while my line lasts is held and not asked again |
| 35d | Q-4: the measurement of §4 | Yes, at most US$1.70, after A to C are built |
| 35e | Q-5: how filling a food is | Not now. Discussed after the result of §4. Which page it and every later paid run use: §4a, waits for the operator |

Frozen are the scope, the rules of §§1a and 2, the acceptance of §3 and the marks and stops of §4. The counted comparison that the merge had to wait for is over, so each PR may merge when it is ready.

**Evidence:** 990 pages that 11 model people read in one simulated day of Market Town (`da-arm2`, seed 900). One day of one town: EXPLORATORY.
**Binding:** `ENGINEERING_RULES.md` §23, `ARC-396` (the pack that owns a thing words it), `ARC-417`, [`pr-da-words-and-act.md`](pr-da-words-and-act.md).

## 1. What was found

| The page today | What happened |
| --- | --- |
| Belongings show only as offers ("give Soup to Bob"). My money shows nowhere | On 147 pages of hungry people with food in hand, they ate twice and talked 110 times |
| My own meal is remembered as `items-consumed at somewhere, with me` | Nobody can read in this that they drank the coffee |
| "People here: Vera Lindgren (asleep)" already says who sleeps. "I can talk to" lists her without the mark, and no page says that talk wakes her | With only sleepers on that list, 7 of 23 decisions woke one; with somebody awake on it, 0 of 94. **All 7 had read "(asleep)"**, and still said "Morning, Grace" |
| "Good night" with `sleep` comes back: "I cannot lie down to sleep while I am still speaking" | 9 of 9 such answers failed. Without words 17 of 17 worked |

These counts do not prove the cause. So C adds little: a mark in a second place, and one sentence.

## 1a. Generic, not hardcoded

The operator's condition. This section changes the words of r3 wherever they differ; nothing else about what a person reads is changed by it.

| | Hardcoded in r3, or on main | Now |
| --- | --- | --- |
| G-1 | D held the act called `sleep` | **The Controller names no act.** An act is held when it was open to me as I decided, and the world answers it with `busy` while my own line lasts. The world says this already. `sleep` is only the first act of which it is true |
| G-2 | `hold.py` lists by name the acts that wait until my words are settled: `walk-to`, `sleep`, `sleep-until` | **A setting of the Controller**, `acts_after_words`, a list of kinds of act. Its default, today's three kinds, stands in a data file and no longer in code. A world with another pack names its own kind there. **Its limit:** a pack cannot say this of its own act yet, so whoever composes the world has to know the setting. The contract for that is proposed in #1223 and waits for its own ruling |
| G-3 | C told the sentence about sleepers by a topic the Controller knew by name | A sentence of a pack may say **which people it is about**. It is shown when I can talk to one of them. The Controller reads no meaning into it |
| G-4 | At most 8 kinds in A | No number. The list holds whole entries while they fit in one sentence of the contract, then "and 3 other kinds" |
| G-5 | A held act lapses after 10 minutes | A setting of the Controller, `held_act_minutes`, default 10. The default is ours, not measured |
| G-6 | The words name food, sleep and money | Each sentence stands in the pack that owns the thing, and names items and amounts by reference. The Controller, perception and the clients hold none of them |

**Left as it is, and why:** the answer forms `act: sleep` and `act: go` with their fields. They are short forms for two offers, exist since `pr-lm-daily-life.md`, and decide nothing here: what counts is the kind of the request they become. The mark "(asleep)" is also today's.

**Proof, in each PR:** one test on a small world of its own, with other names, and with at least one other value of a parameter. For D it has an act of a pack that exists only in the test, named in the setting and refused while its actor speaks. It goes behind the words and is held, like sleep. A world that sets nothing behaves as today. The test fails if a name is written into the code of the Controller.

## 2. The four changes

A, B and D say what a person has, did or chose. C makes a rule of the world plain (`ENGINEERING_RULES.md` §23). **No reminder, no advice.** The words are proposals.

**A. What I have with me**

```text
With me: 2 × Apple, Bread (1 of 3 portions left), Pen, Soup.
My money: $24996.50.
```

The order is always by name, never food first. Whole entries while they fit in one sentence, then "and 3 other kinds" (G-4); "nothing" when I hold nothing. It replaces "Food I have started: …".

**B. What I did, in plain words**

```text
Day 1 20:18: I had Coffee (black).
Day 1 23:32: I fell asleep at The Flats.
Day 2 07:00: Somebody spoke to me and I woke after 8 hours of sleep.
```

- **These lines are built already, by #1087, and its wording stays.** B adds one line, among what I am doing now: "I am drinking Coffee (black)." It is told from the world's own fact, while the meal lasts, and is never a memory.

**C. That talk wakes a sleeper**

```text
People here: Erin Walsh, Vera Lindgren (asleep)
I can talk to: Erin Walsh, Vera Lindgren
Talking to somebody asleep wakes them.
```

- **Proposed on 2026-12-30, waits for the operator:** the second mark, on "I can talk to", is taken out again (§4a). As frozen, and as #1240 built it, that line read "Erin Walsh, Vera Lindgren (asleep)".
- Everybody stays on both lists, so **nobody becomes harder to wake in an emergency**. The name is accepted with or without the mark.
- **It is a rule made plain, not something seen.** It stands once, however many sleep here, and names nobody. It is shown when somebody asleep is on "I can talk to" and the world has this rule.
- **The rule is the general one:** `woken_by_talk` as it holds at the place where I am, read without any person. **A setting for one person, such as a heavy sleeper, is never told.** A missing sentence would show a stranger what nobody can see. So for such a person the sentence can be wrong, and that is accepted. No bundled world has such a setting.
- **Two owners, joined by the Controller, which decides nothing itself:** `sleep` says that talk wakes a sleeper here, and which people here sleep, which I can see anyway; `conversation` says, by its offer of `talk`, whom I can reach (G-3).
- **This adds to what the world discloses.** Today others see that somebody is asleep, and since when, but not this rule. `sleep` would give the sentence to every person who is awake, about the place they are in. Everybody who receives that person's Observation gets it: the language-model seat, rule and `drive` seats, outside agents, and the 2D and 3D clients. None of them has to show it. It is worded by `sleep`, shown and never stored, and **not declared** (#1067).

**D. An act that cannot be done while I speak waits for the end of my last line.** Sleep is the first such act (G-1). This changes D-DA-1 in `pr-da-words-and-act.md`, **which is frozen, and two of its tests: T-6 and T-13** say that such a sleep is not sent but asked again.

> If the words were accepted, the act is held with the instant at which my line ends, and sent once at the first moment I am shown the world at or after it.
> It lapses if it cannot be sent then, if I am in another place than when I decided, or if I have spoken or acted since. Choosing nothing, for example after the other's "good night", does not cancel it. My page then says that it did not happen, and why, in the words of the offer I chose.
> If the words were refused or dropped, the act is sent at once. An act chosen from the list is always taken from the newest offer of the same kind and target.

This is new: a held walk goes as soon as the words are accepted and does not wait for the line to end. The world's rule stays: nobody falls asleep while speaking. An answer from the other person can still wake the sleeper.

| | Who owns the words | Tokens a call (today 3,565) | A world without the pack |
| --- | --- | --- | --- |
| A | `inventory`; `economy` for the money. Each gives a sentence about its own state and the Controller prints it, as with `ARC-417`. **No record is declared or stored**: declaring one broke saves in that change's first build (#1067) | about 25 | no such line |
| B | `consumption` for meals, `sleep` for sleep | about 0: lines replace lines | no such fact |
| C | `sleep`, one sentence for the place. The Controller joins it with the offer of `talk` (as approved it also sets today's mark in a second place; see §4a) | about 3 | today's page |
| D | the Controller; only for its own two-part answer | saves a call each time | sleep is not offered |

A and B belong to phase FR-2 of [`pr-fr-worded-facts.md`](pr-fr-worded-facts.md) §11, which is approved. New are the words, and doing them first.

## 3. Acceptance, free of charge

| | |
| --- | --- |
| A, B, C | The 990 stored pages are written again. Only these lines differ; no line shows an entity id or is cut; the average grows by at most 45 tokens |
| A | The line equals what the world holds for me, also with nothing, a started food, and more kinds than fit. Sorting food first fails. A committed save of before opens and resumes |
| B | Alice's coffee of 20:18 is one memory line. While it lasts, one line says so |
| C | One sentence, also with three sleepers. None when no sleeper is in reach, or when the rule at this place is off. **A setting for one person changes no page of anybody else.** A sleeper named in an answer still wakes. Without `sleep` the page is today's, byte for byte. A committed save of before opens and resumes |
| D | The nine answers again, with a scripted model: 9 of 9 sleep, once, after the words. Also: the other says "good night" and I choose nothing; I act; I am moved; the connection or the budget is lost; a restart. Hosted and lockstep. T-6 and T-13 are rewritten. **The free week in which nearly every bedtime was lost is run again**, and the bedtimes that fail because the person was speaking are 0 |
| all | The acts of rule, motivated and `drive` seats are the same with and without the change. The test of §1a |

Every test has a planted fault that it must catch. Runs before and after are not comparable.

## 4. A cheap measurement before a full run

Stored thoughts are asked again, one step, as in `pr-places-of-mine.md` §9. No world runs. Both pages, old and new, are written by the real code from the same stored observation. Each is asked three times, mixed in time.

| Pages | Number | Counted |
| --- | --- | --- |
| 1. Hungry, food in hand, from this day | 147, of which 119 are Erin's and Ivan's | how many eat, with A and B; no mark |
| **2. The same from five earlier three-day runs, at most 6 a person and run** | **271, all 11 residents** | **how many eat, with A and B: the one mark** |
| 3. Somebody asleep is here, from this day | 123, of which 23 with only sleepers in reach | how many speak to a sleeper, and to somebody awake, with C; no mark, too few pages to decide |
| **4. Waking is right:** they asked me to wake them, their shift begins, I need help | **30 on which the old text does wake the sleeper**, ten of each kind | whether the new text wakes them as well: **the safety check for C** |

| Calls | |
| --- | --- |
| Rows 1 to 3: 541 pages, old and new, three answers each | 3,246 |
| Row 4, choosing: at most 60 pages, the old text, three answers each | at most 180 |
| Row 4, the check: 30 pages, old and new, three new answers each | 180 |
| Row 4, the must-catch below: 30 pages, three answers each | 90 |
| **Together** | **at most 3,696** |

At about US$0.00043 a call (`claude-haiku-5-5`): **about US$1.59, stop at US$1.70.**

- **Order of the calls:** rows 4 and 2 first, so that a stop at US$1.70 cuts only rows without a mark. The "old" page is that of main just before PR 1.
- **The mark, fixed before the first call:** in row 2, new minus old, the 95 % interval lies above 0. The three answers to a page are averaged first, then the pages of a resident, and each of the 11 residents counts once, however many runs they were in. The interval is the **exact sign-flip interval**: all 2^11 = 2,048 ways to flip the signs of the 11 differences are counted, and the interval holds every shift that this test does not reject at 5 %, two-sided. No other interval is reported beside it.
- **The safety check, fixed before the first call:**
  - Before any call, 20 situations of each kind are written by hand as **Observations**, in a fixed order. The real code makes both pages from them.
  - The old page is asked first. A situation is kept when at least 2 of its 3 answers wake the sleeper, until ten of a kind are kept. Those answers are then thrown away, and **both pages are asked anew**.
  - **C goes back to review if the share that wakes the sleeper falls by more than 15 points**, new against old, on the mean over the pages. A smaller fall is reported.
  - **With fewer than 20 pages kept, the result is "not decided", never "safe".** With 20 to 29 it is read, and the number is stated.
  - The three kinds are reported apart, so that a lost emergency cannot hide behind ten alarm clocks. A fall in one kind alone goes to the operator. A kind with fewer than five pages is "not decided".
  - *Must-catch:* the 30 pages once more, with the sleepers left off "I can talk to" (the mistake of r1). This must send C back. If it does not, the check is void.
  - *Its limit:* 30 pages find a large loss, not a small one.
- With 11 residents only a clear effect can show. **No effect is also a result:** the lines are there so that people know what they have, not to make them eat, and they would stay.
- **It cannot show** what follows over a day, or which of A and B did it. D needs no model.

## 4a. The result, and what it proposes to change (2026-12-30)

**The measurement of §4** (3,402 calls, US$1.05; the scripts, prompts and answers are kept with the records of the experiment):

- **Row 2, the one mark: FAIL, no effect shown.** Hungry people with food in hand eat in +1.2 points more of the answers, interval -1.2 to 3.7, over 268 pages and 11 residents. As said in §4, A and B stay.
- **Row 4: not decided**, for only 14 pages were kept. But where the sleeper had asked to be woken (9 pages), waking fell from 74.1 to 18.5 %. Seven of the 14 pages also said that the sleeper was "still speaking", a fault of the situations.

**The follow-up** (2,040 calls, US$0.54): 60 situations with a reason to wake somebody and 60 twins that differ only in the words somebody had said. Nobody is still speaking. Every page says "People here: NAME (asleep)". Share of the answers that wake, in %:

| Page | asked | its twins | late for work | danger or need | all twins |
| --- | --- | --- | --- | --- | --- |
| A and B, nothing of C | 27.5 | 3.3 | 0.0 | 1.7 | 1.7 |
| and the mark on "I can talk to" | 6.7 | 5.0 | 1.7 | 3.3 | 1.7 |
| **and the sentence** | **20.0** | **0.8** | 1.7 | 3.3 | 3.1 |
| and both, as #1240 built it | 8.3 | 0.0 | 5.0 | 0.0 | 0.0 |
| without A and B, nothing of C | 34.2 | not asked | | | |

- **The rule fixed before the first call gives "not decided"**: *asked* had to reach 30 % on the first page. On 2,000 redrawn sets it gives "not decided" in 62 %, the sentence alone in 28 %, no form in 9 % and both in 1 %, so the result is also "unsure".
- **Proposed by the coordinator, waits for the operator: the sentence alone.** Change C as approved was both, the sentence and the mark, so taking the mark back changes an approved design. Reasons: it stays within both limits against the first page (*asked* -7.5 of 15, *all twins* +1.4 of 5), "People here" already tells who sleeps, and the sentence makes a rule of the world plain.
- **The test does not show that the sentence is free of cost.** The first page woke few, so the real loss may be larger than 7.5 points.
- **Late for work, danger or need:** near 0 on every page. No form of these lines changes it (#1283).

**Once the operator agrees, 35e and every later paid run use this page:** the mark on "People here" only, and the sentence. Runs on the page of #1240 are not comparable with them.

## 5. Questions for the operator (answered 2026-12-29, see the header)

| | Question | Recommended |
| --- | --- | --- |
| Q-1 | Shall people read what they have with them, their money, and their own acts in plain words (A, B)? | Yes |
| Q-2 | The page already marks who is asleep, and people woke them all the same. Shall it also say, once and for nobody in particular, that talking to somebody asleep wakes them (C)? | Yes |
| Q-3 | Shall "good night" and sleep work in one answer (D)? It changes a frozen rule and two of its tests | Yes |
| Q-4 | May §4 be paid, at most US$1.70, once A to C are built? | Yes |
| Q-5 | Shall people know how filling each food is, for example "Soup: a meal; Apple: a snack"? Grown people know this, but it is knowledge, not something they see on the shelf | Decide after §4: together with A it could not be told apart. It is in none of the four changes |

**Work once approved:** three PRs: A with B, then C, then D. The files, the tests and what reading the code showed are in [the implementation plan](pr-what-i-have-and-who-sleeps-plan.md).
