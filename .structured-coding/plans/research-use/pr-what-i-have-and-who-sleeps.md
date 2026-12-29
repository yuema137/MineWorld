# What a person reads about themself, and about sleepers

**DRAFT r3, not approved. Nothing here is built.** Four small changes, separable. r2 and r3 take in the two looks of an independent review.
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

## 2. The four changes

A, B and D say what a person has, did or chose. C makes a rule of the world plain (`ENGINEERING_RULES.md` §23). **No reminder, no advice.** The words are proposals.

**A. What I have with me**

```text
With me: 2 × Apple, Bread (1 of 3 portions left), Pen, Soup.
My money: $24,996.50.
```

The order is always by name, never food first. At most 8 kinds, then "and 3 other kinds"; "nothing" when I hold nothing. It replaces "Food I have started: …".

**B. What I did, in plain words**

```text
Day 1 20:28: I drank Coffee.
Day 1 23:32: I fell asleep at The Flats.
Day 2 07:00: I woke at The Flats because somebody spoke to me.
```

- One coffee is one line. While the meal lasts, the page says "I am drinking Coffee." When it ends, the memory line follows. The two `inventory` facts under it stay held and citable but are not shown, as in #992.
- The `woke` fact does not hold who spoke, so the line does not name them. The words themselves are remembered beside it.

**C. That talk wakes a sleeper**

```text
People here: Erin Walsh, Vera Lindgren (asleep)
I can talk to: Erin Walsh, Vera Lindgren (asleep)
Talking to somebody asleep wakes them.
```

- Everybody stays on both lists, so **nobody becomes harder to wake in an emergency**. The name is accepted with or without the mark.
- **It is a rule made plain, not something seen.** It stands once, however many sleep here, and names nobody. It is shown when somebody asleep is on "I can talk to" and the world has this rule.
- **The rule is the general one:** `woken_by_talk` as it holds at the place where I am, read without any person. **A setting for one person, such as a heavy sleeper, is never told.** A missing sentence would show a stranger what nobody can see. So for such a person the sentence can be wrong, and that is accepted. No bundled world has such a setting.
- **Two owners, joined by the Controller, which decides nothing itself:** `sleep` says whether talk wakes a sleeper here; `conversation` says, by its offer of `talk`, whom I can reach.
- **This adds to what the world discloses.** Today others see that somebody is asleep, and since when, but not this rule. `sleep` would give the sentence to every person who is awake, about the place they are in. Everybody who receives that person's Observation gets it: the language-model seat, rule and `drive` seats, outside agents, and the 2D and 3D clients. None of them has to show it. It is worded by `sleep`, shown and never stored, and **not declared** (#1067).

**D. Sleep waits for the end of my last line.** This changes D-DA-1 in `pr-da-words-and-act.md`, **which is frozen, and two of its tests: T-6 and T-13** say that such a sleep is not sent but asked again.

> If the words were accepted, the sleep is held with the instant at which my line ends, and sent once at the first moment I am shown the world at or after it.
> It lapses if it cannot be sent then, if I am in another place than when I decided, or if I have spoken or acted since. Choosing nothing, for example after the other's "good night", does not cancel it. My page then says that I have not lain down.
> If the words were refused or dropped, the sleep is sent at once. `sleep-until` is always taken from the newest offer.

This is new: a held walk goes as soon as the words are accepted and does not wait for the line to end. The world's rule stays: nobody falls asleep while speaking. An answer from the other person can still wake the sleeper.

| | Who owns the words | Tokens a call (today 3,565) | A world without the pack |
| --- | --- | --- | --- |
| A | `inventory`; `economy` for the money. Each gives a sentence about its own state and the Controller prints it, as with `ARC-417`. **No record is declared or stored**: declaring one broke saves in that change's first build (#1067) | about 25 | no such line |
| B | `consumption` for meals, `sleep` for sleep | about 0: lines replace lines | no such fact |
| C | `sleep`, one sentence for the place. The Controller joins it with the offer of `talk` and sets today's mark in a second place | about 3: 20 on the 12 % of pages with a sleeper | today's page |
| D | the Controller; only for its own two-part answer | saves a call each time | sleep is not offered |

A and B belong to phase FR-2 of [`pr-fr-worded-facts.md`](pr-fr-worded-facts.md) §11, which is approved. New are the words, and doing them first.

## 3. Acceptance, free of charge

| | |
| --- | --- |
| A, B, C | The 990 stored pages are written again. Only these lines differ; no line shows an entity id or is cut; the average grows by at most 45 tokens |
| A | The line equals what the world holds for me, also with nothing, a started food, and more than 8 kinds. Sorting food first fails. A committed save of before opens and resumes |
| B | Alice's coffee of 20:18 is one line. These kinds leave the list of unworded facts |
| C | One sentence, also with three sleepers. None when no sleeper is in reach, or when the rule at this place is off. **A setting for one person changes no page of anybody else.** A sleeper named in an answer still wakes. Without `sleep` the page is today's, byte for byte. A committed save of before opens and resumes |
| D | The nine answers again, with a scripted model: 9 of 9 sleep, once, after the words. Also: the other says "good night" and I choose nothing; I act; I am moved; the connection or the budget is lost; a restart. Hosted and lockstep. T-6 and T-13 are rewritten |

Every test has a planted fault that it must catch. **All four merge only after the last paid run**; runs before and after are not comparable.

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

- **The mark, fixed before the first call:** in row 2, new minus old, the 95 % interval lies above 0. The three answers to a page are averaged first, then the pages of a resident, and each of the 11 residents counts once, however many runs they were in. The interval is the **exact sign-flip interval**: all 2^11 = 2,048 ways to flip the signs of the 11 differences are counted, and the interval holds every shift that this test does not reject at 5 %, two-sided. No other interval is reported beside it.
- **The safety check, fixed before the first call:**
  - Before any call, 20 situations of each kind are written by hand as **Observations**, in a fixed order. The real code makes both pages from them.
  - The old page is asked first. A situation is kept when at least 2 of its 3 answers wake the sleeper, until ten of a kind are kept. Those answers are then thrown away, and **both pages are asked anew**.
  - **C goes back to review if the share that wakes the sleeper falls by more than 15 points**, new against old, on the mean over the pages. A smaller fall is reported.
  - **With fewer than 20 pages kept, the result is "not decided", never "safe".** With 20 to 29 it is read, and the number is stated.
  - The three kinds are reported apart, so that a lost emergency cannot hide behind ten alarm clocks.
  - *Must-catch:* the 30 pages once more, with the sleepers left off "I can talk to" (the mistake of r1). This must send C back. If it does not, the check is void.
  - *Its limit:* 30 pages find a large loss, not a small one.
- With 11 residents only a clear effect can show. **No effect is also a result:** the lines are there so that people know what they have, not to make them eat, and they would stay.
- **It cannot show** what follows over a day, or which of A and B did it. D needs no model.

## 5. Questions for the operator

| | Question | Recommended |
| --- | --- | --- |
| Q-1 | Shall people read what they have with them, their money, and their own acts in plain words (A, B)? | Yes |
| Q-2 | The page already marks who is asleep, and people woke them all the same. Shall it also say, once and for nobody in particular, that talking to somebody asleep wakes them (C)? | Yes |
| Q-3 | Shall "good night" and sleep work in one answer (D)? It changes a frozen rule and two of its tests | Yes |
| Q-4 | May §4 be paid, at most US$1.70, once A to C are built? | Yes |
| Q-5 | Shall people know how filling each food is, for example "Soup: a meal; Apple: a snack"? Grown people know this, but it is knowledge, not something they see on the shelf | Decide after §4: together with A it could not be told apart. It is in none of the four changes |

**Work once approved:** three PRs: A with B, then C, then D. The files, the tests and six findings from reading the code are in [the implementation plan](pr-what-i-have-and-who-sleeps-plan.md).
