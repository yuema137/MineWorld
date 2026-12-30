# What being turned down does to a person

## TD-1: DESIGN FROZEN (operator approved 2026-12-29, item 13)

- **Approval, in the operator's words:** "全部同意" (all agreed), and on the progress page that holds this item: "方向基本都同意，但是要注意generic
  不要hardcode" (I agree with the direction of basically all of it, but mind that it is generic, do not hardcode).
- **Frozen:** TD-1 alone, §§4.1 to 4.4, 4.6, its tests in §9 and the stop conditions. TD-2, TD-3, §4.5 and §7 stay drafts; nobody has approved them.
- **Earlier rulings it changes:** none.
- **It breaks saves** of worlds with `motivation` (§4.6), so its build lands in the shared window for such changes.

Nothing is implemented.

**Date:** 2026-12-24, r2. **Audit base:** `origin/main @ fb1660030`; `drive` and the evidence on #871 (`763cba136`); `recollection` on
#912 (`110279953`). Both are on `main` since.
**r2** answers the red team's D1 to D8 (§12): the first PR is the feeling alone, the line that held `drive` back is gone, and nothing about `drive` is
sized before #871's separate threshold has run.
**The finding:** `evidence/mt-2/town-run.md`, "What a refusal changes" (#871). In a town where everybody is on `drive`, one
person asks up to ten others within a minute, the next one a median of 1 s after a refusal.
**Not in this design:** one threshold for seeking company and for accepting it. #871 is trying a separate one. **It comes first:** 98 % of the refusals
(395 of 398, 391 of 404, 396 of 402) came from people who wanted neither company nor solitude and were in no activity. Such a threshold may turn many of them into a yes.
**Binding:** `ENGINEERING_RULES.md` §23 (E-1 to E-9); `ARC-28`; INV-4, INV-13. No cap, no quota, no hint to a model.
**Decision records:** one per part when it is frozen; no number is reserved here.

---

## 1. In short

| Part | What is missing | What it would change | State |
| --- | --- | --- | --- |
| **(b)** a refusal is felt, and passes | being turned down leaves no trace in the person | what the person perceives of themselves. **By itself it does not change what `drive` does** | **first PR (TD-1)**, off by default |
| `drive`'s answer to the feeling | `drive` reads no such feeling | when it asks again | decided after the new baseline (§4.5) |
| **(a)** asking and answering take time | a question and its answer are over within a second | what a player sees; **not** how many are asked | later (TD-2) |
| **(c1)** a refusal is remembered | after 30 minutes nothing says who said no | whom they ask first | later (TD-3), after #912 |
| **(c2)** willingness can be perceived | nobody can see who would like company | whether they ask at all | a design of its own |

**It corrects an expectation:** letting a question take its real time, about 5 s, leaves "nine or ten people asked in a minute" exactly as it is.

## 2. What the recorded towns say about each part

The three `drive` towns of #871 (seeds 1 / 2 / 3, eleven residents, three days), read again by
[`evidence/turned-down/replay.py`](evidence/turned-down/replay.py). It is arithmetic on asks that were made, not a run: the answers stay as recorded, and who is
where is ignored. So it says how often a rule would act, not what a town would do. EXPLORATORY, and **to be taken again after #871's threshold**, which may change every row.

| | seeds 1 / 2 / 3 |
| --- | --- |
| invitations; most by one person in 60 s | 475 / 469 / 471; 10 / 9 / 10 |
| **(a)** the same, if a question and its answer take 5 s | 10 / 9 / 10 |
| … if they take 10 s; 30 s | 6 / 6 / 6; 2 / 2 / 2 |
| **(c1)** invitations to somebody whose last answer was no | 65 / 68 / 68 % |
| yes, when the last answer was no; when never asked before | 9 / 8 / 7 %; 15 / 13 / 16 % |
| yes, when the last answer was yes | 11 / 9 / 33 %, of 43 / 33 / 42 asks |
| **(c2)** refusals at which somebody else there did want company (#871's table) | 12 / 21 / 15 % |

**(b), if a person asked only while their wish for company is in a higher band than the feeling.** Two ends: a withheld ask is lost, or it is made as soon as the
feeling allows, if the person still wants company then.

| Strength, half-life; the words begin at | Invitations left, lost … retried | Acceptances left of 50 / 43 / 53, lost … retried |
| --- | --- | --- |
| 300, 6 min; 200 | 37 / 35 / 38 … 65 / 55 / 59 % | 23 / 17 / 26 … 20 / 17 / 23 |
| 300, 6 min; 100 | 36 / 35 / 38 … 56 / 48 / 51 % | 20 / 16 / 25 … 19 / 16 / 23 |
| 300, 6 min; 400 | 60 / 54 / 59 … 82 / 73 / 76 % | 32 / 24 / 37 … 32 / 24 / 36 |
| 150, 6 min; 200 | 60 / 55 / 59 … 81 / 71 / 75 % | 32 / 24 / 37 … 32 / 24 / 36 |
| 300, 45 min; 200 | 33 / 31 / 31 … 38 / 35 / 35 % | 18 / 15 / 21 … 17 / 11 / 20 |

What follows from it:

1. **(a) is honest physics and no cure.** Only an unrealistic 30 s would slow the burst.
2. **(b) with such a rule spreads asking out, and may not make up the lost meetings.** Retrying brings invitations back, but no acceptances.
3. **The strength matters through one step:** whether one refusal is enough for the first word, or two are needed. 150 at a threshold of 200 does what 300 does at 400.
4. **A plain pause does the same.** The red team replaced the feeling by "no ask for 60 s after a no, unless lonely" and kept 178 / 177 / 184 asks, against 176 / 167 / 181 with the feeling,
   among them every ask that the feeling keeps. In these towns such a rule adds nothing that a timer would not.
5. **(c1) says whom, not whether.** Somebody who said no is about half as likely to say yes as somebody never asked.
6. **(c2) can redirect only one refusal in five to eight.** At the others there was nobody willing. Its larger effect would be not asking.
7. Most first asks come in the very second the want reaches its first band (300). A refusal leaves the want where it is, so the next ask follows one second later.

## 3. What the literature supports

**A declined invitation is felt mildly.** The one source that measures it puts the inviter's reaction near the lower end of its scale. It has no comparison with an accepted
invitation and asks once, so it gives neither a size of the change nor a duration. The large sizes below are for being excluded by a group, mostly in one computer game.

| Source | How far read | What it supports |
| --- | --- | --- |
| Hartgerink et al. 2015, *PLoS ONE* 10:e0127002 | text, most of it | 120 ball-tossing studies, N = 11 869. Right after: d = −1.36 [−1.54, −1.18]. At the last measure, 4.85 min later on average (estimated from the number of questions): −0.76 [−0.91, −0.61], k = 95. Very mixed (I² = 93 %). It names studies with full recovery in 5 to 10 min. Time since did not predict the last effect |
| Gerber & Wheeler 2009, *Perspect Psychol Sci* 4:468 | abstract | 88 experiments: mood d = −0.50; belonging frustrated, d = 0.69. Disputed by Baumeister, DeWall & Vohs in the same journal as a biased sample |
| Blackhart et al. 2009, *Pers Soc Psychol Rev* 13:269 | abstract | 192 studies: a shift toward worse mood, but typically ending **neutral**, not distressed |
| Maner et al. 2007, *JPSP* 92:42 | abstract; results of Study 4 | After rejection, more interest in **new** partners, not in whoever rejected them. Study 4 (N = 34): the rejecter seen as more hostile, d = 1.18, the new partner not. People high in fear of negative evaluation did **not** turn to the new partner |
| Büttner et al. 2025, *JPSP* 129:870 | text, up to the general discussion | Two diary studies. Being ignored or excluded: 3.43 times in 14 days (N = 323), 2.92 times in 7 days (N = 272), very unevenly spread. The strongest **wish** afterwards is to withdraw, the next to talk to somebody. In reported **behaviour** (Study 2) withdrawal is more frequent at such times (b = 1.32, logistic), talking to others is not significantly changed (b = −0.07, p = .138). **The more it threatens, the more withdrawal; the less it threatens, the more people approach others** |
| Nezlek et al. 2012, *Group Dyn* 16:91 | abstract | 40 adults, two weeks: it threatens needs more when friends do it than when acquaintances or strangers do |
| Zadro, Boland & Richardson 2006 | secondary only | Still felt after 45 min by socially anxious people |
| Givi & Kirk 2024, *JPSP* 126:1103 | text, Studies 1 to 5 | **The nearest case: declined invitations.** On a scale from 1 “not at all” to 7 “very”, inviters rate their anger, disappointment, sense of not mattering and harm to the relationship at 2.2 to 2.5 when they imagine a friend's no (Studies 1, 3, 4, 5). In 80 couples with a real invitation and a real no it is 2.91 (SD 1.64), right after reading it (Study 2, without the harm item). That they would invite less, or accept less, is rated 2.2 to 2.9. Those who decline expect worse. Every no came with a reason such as “I just want to stay home and relax” |
| Kendrick & Torreira 2015, *Discourse Process* | results | 195 answers to invitations, offers and requests on the telephone: most begin between −0.1 and 0.5 s after the question. After 0.75 s refusals are over-represented |
| Yen et al. 2026, *J Happiness Stud* 27:81 | abstract and results | An online sample of 1 738 adults in England, shown photographs. A badge "Happy to Chat" raises the interest others see (means 3.84 against 3.44, SD 0.86 and 0.74), but **not** significantly their intention to start a conversation |

What the design takes from it, and what it does not:

- **Supported:** it is felt, and it is weaker within minutes. That it is directed at whoever refused more than at others rests on one small study (Maner et al., Study 4, 34 people).
- **Weakly supported: how long.** −1.36 to −0.76 in 4.85 min is a half-life of about 6 min, if the two measures count as one scale and the
  fall as exponential. Both are assumptions, the study itself found no clear effect of time, and distraction may do part of it. So: minutes, not days. The 45 min of anxious people is known only at second hand, so that arm counts as authored.
- **Weakly supported: how strong.** Mild, by Givi & Kirk, mostly from imagined invitations. No source gives a number for our scale. Ours is authored and always run beside zero.
- **What it does to asking somebody else: the nearest evidence speaks against holding back after one mild refusal.** This was corrected on 2026-12-24, after reading the two papers
  in full. The first draft said that the laboratory finds more interest in new people and the diaries find withdrawal. Büttner et al. offer one account of both: withdrawal goes with strong threat, approach with weak threat.
  A declined invitation is the weak case, and inviters say they would invite again. The studies are correlational here, and concern friends, partners and family rather than somebody asked at the next table.
- **How often.** Residents in the recorded towns are turned down about twelve times a day each. People in the diaries note being ignored or excluded, for any reason, two to three times a week. The two are not the same event, but a
  person refused twelve times a day is outside what these studies saw.

**So no rule that holds a person back is part of TD-1** (§4.5).

## 4. (b) A refusal is felt, and passes — TD-1

### 4.1 Owner, and what exists

| | |
| --- | --- |
| **Owner** | `motivation`. It owns the wish for company, already depends on `group-activity`'s types, and already discloses `felt` words to the holder alone |
| **Exists** | `invitation-declined`, perceived by both. `relationships` lowers the inviter's regard for the decliner by 30 (`declined_regard`), for good unless a world sets `regard_decay`. `sent-invitations` (#871) shows the answer until the invitation would have lapsed. MC-1 (frozen, not built) raises the wish for company by 100 when one is ignored in a conversation |
| **Missing** | anything in the inviter that a refusal changes at once and that passes |

**Not the balance.** Adding a refusal to the wish for company, as MC-1 does for being ignored, would make the person want company more at the same
moment. In `drive` that leads to more asking. The two are different feelings, so this is a state beside the balance.

### 4.2 The rule

```text
let_down    0 … 1 000 on a Person; absent until the first refusal
refused     let_down += turned_down_by × (1 000 − let_down) ÷ 1 000        at invitation-declined, the inviter's
passes      it halves every turned_down_half_life_minutes; below 1 it is gone
words       from 200 "a little let down", from 500 "let down"
```

| `configure/motivation.yaml` | Default | Bound | Where from |
| --- | --- | --- | --- |
| `turned_down_by` | **0: off** | 0 … 1 000 | authored. Arms 150, 300, 600 |
| `turned_down_half_life_minutes` | 6 | 1 … 1 440 | §3, weak. Arms 3 and 45 |
| `turned_down_thresholds` | [200, 500] | two, increasing | authored. Arms [100, 500] and [400, 700]: whether one refusal has a word, or only the second (§2, 3) |

- The first two may be scoped by the person (`actor`), so a class, or later a trait such as fear of negative evaluation, can feel more or for longer.
- One refusal at 300 reads "a little let down" for 3.5 min. Two within seconds make 510: "let down" for about 10 s, then "a little let down", 8 min in all.
  Ten within a minute, as in the recorded towns, make about 970: "let down" for 6 min, then "a little let down", 14 min in all. More refusals can hardly make it last longer.
- **Not "hurt".** §3 says that a declined invitation is felt mildly, so both words are mild. "Hurt" is left for something worse, which this design does not have.
- Nothing counts refusals or names a person.
- With `turned_down_by: 0` no state is stored, nothing is disclosed, and no fact changes, except the configured fact.
- A lapse is not a refusal: no fact states that an invitation ran out. That stays a gap (G-TD-1).
- Being accepted does not undo it. I found no source for that.

### 4.2.1 Generic

- The three numbers are the world's, each with a default, a bound and its source. The scale of 1 000 is the pack's own, as for its urges.
- The words stand in the pack's table of states and in its label packs, one per language, like every felt word. No rule reads a word.
- The rule names one fact, `invitation-declined`, by its owner's type, as this pack reads the facts of contact. A list of facts in the configuration would have one possible entry today.
  When a second kind of refusal shall be felt, that list is the change, on the pattern of `contact_from`.
- T-7 proves it on a world of its own.

### 4.3 What the person perceives

One more entry in `felt`, to the holder only: the word, in the server's wording per locale. A model's prompt, the panels and an outside agent already show that list
without knowing its entries. Nobody else is told. When the word changes is an occasion to think, as for every felt state: the state only falls
between facts, so `next_band_change` finds the second by the bisection it already uses. The half-life and the instant are told to nobody.

### 4.4 What changes, and what does not

| Controller | With the feeling on |
| --- | --- |
| people played by a human, outside agents, models | read the word, and do as they like |
| `drive`, `rule`, `motivated` | **do what they do today.** `drive` reads `motives`, not `felt`; its acts stay the same, at the most it is asked at more instants |

**§23.5, answered.** It is one declared rule of its owner, the same for everybody, told in plain words, and it asks nothing of anybody. With the perception held fixed, no act changes.

**What a player notices:** after Ann turns you down, your own panel says "a little let down", and a few minutes later it is gone. Nothing else.

### 4.5 `drive`'s answer: later, and not by naming `invite`

r1 had a line of policy data, `held_back_by: { invite: …, approach: … }`. **It is withdrawn.** It named the acts to suppress, which §23.5 calls a patch; it did what a timer does (§2, 4);
and for one mild refusal the literature points the other way (§3). Whatever comes later:

1. is decided only after #871's threshold and a new baseline: there may be few refusals left;
2. is keyed on a **property that an action's contract declares**, "another person can refuse this", and names no act;
3. is an authored assumption of family M, off by default, and says so;
4. is compared with a plain pause of 60 s. If the two cannot be told apart, the report says so and it is not kept.

It would change `drive`'s decision schema and give `drive` a new input, the feeling's band.

### 4.6 Public changes and saves

- `motives.felt` gains a possible entry. The section `configure/motivation.yaml` gains three keys, and `motivation-interactions-configured` the same three fields. `motivation` newly reduces `invitation-declined`.
- A new stored component, so `motivation`'s version rises: a save of a world with `motivation` is refused by name. **No bundled world and no saved fixture uses `motivation` today**, on main or on #871 (only test worlds, built when the test runs). Checked again before the merge.

## 5. (a) Asking somebody, and waiting for the answer, take time — TD-2

| | |
| --- | --- |
| **Owner** | `group-activity`: the question, the answer and the waiting are states of its invitation |
| **Exists** | A spoken line takes time and holds the floor (`Speaking`, `ARC-393`, 193 words a minute). `invite` is no line and takes none. `sent-invitations` (#871) holds the open question, and `drive` alone, by its own policy, does not ask a second person while one is open. Every other Controller may |
| **Missing** | the time as a rule of the world, the same for all |

```text
asking      for ask_seconds from `invited`, the inviter is asking: a second `invite` by them is `busy`
answering   the invitee can answer from the end of the question; for answer_seconds after it they are answering, and
            `invite` by either of them is `busy`
waiting     until the answer, or until the inviter walks out of reach, or for wait_seconds: a second `invite` by them is `busy`.
            After that the question stays open for its lifetime, as today, and they are free to ask somebody else
```

| `configure/group-activity.yaml` | Default | Where from |
| --- | --- | --- |
| `ask_seconds` | **0: off**; 2 in a world that opts in | "Would you like to have a coffee?", 7 words at 193 a minute: 2.2 s |
| `answer_seconds` | **0: off**; 2 | up to 0.5 s of gap (Kendrick & Torreira), and four words: 1.2 s |
| `wait_seconds` | **0: off**; 30 | authored: how long one stands before somebody who does not answer. No source |

- **What is perceived:** the offer to invite says `busy`, as talk does while somebody speaks; those present see who is asking whom. The end of asking and of waiting is an occasion, published by the change function #871 gives `group-activity`, host only.
- **For every Controller:** the refusal and the offer give one answer, so a human's button and a model's offers wait alike.
- **A model answers slower than a person.** `wait_seconds` ends the wait, not the invitation, so a slow model neither blocks the inviter for half an hour nor loses the question.
- **Known limit.** `group-activity` can read `conversation`'s `is_speaking` (types only, as `sleep` does), so nobody asks while speaking. The other way round would close a circle of dependencies, so `talk` during the two seconds of a question is not refused. A shared "is occupied" in `presence` would settle it; that is more than this needs.
- **Restart:** the instants stand in the stored invitation and are compared with the clock. No timer is kept.
- **What a player notices:** a question over somebody's head for two seconds, a pause, an answer. People no longer answer before the question is heard. **It does not make the town ask less** (§2).

## 6. (c1) A refusal is remembered — TD-3

| | |
| --- | --- |
| **Owner** | `group-activity` declares the lesson; `recollection` (#912) keeps the row |
| **Exists** | the seam (`LessonProvider`), 30 days of holding, longer for what is met again on other days, forgetting. And regard, which falls by 30 and rises by 50 with a yes; the holder is told it; `drive` does not read it |
| **Missing** | the slot, and a use of either of the two in `drive` |

```text
group-activity.answered-me    subject: the person I asked    value: yes | no    from the answer, to the inviter alone; ordinary, 30 days
```

- **What is perceived:** "I asked Ann to have coffee on day 2; she said no", among what I did and know. It says what happened, never that she is unfriendly or would refuse again (INV-4).
- **What `drive` does:** among those it could ask, `prefer: remembered` puts a remembered yes first, then those never asked, then a remembered no. The seeded order breaks ties. Absent by default. Nobody is left out: with only a no in reach, they are asked.
- **Regard or memory?** They are fed by the same fact, so a policy that added both would count it twice. Regard is how much I like them, and does not fade by default; the row is what happened, and fades. **Recommendation:** order by the row. `prefer: regard` is the other value, needs no new state and works without #912, so both can be compared.
- **Expected effect: small** (§2, 3), and it can feed itself: whoever once said yes is asked again and again. Report how unevenly invitations fall on people.
- **What a player notices:** Vera, whom you had coffee with yesterday, comes to your table before she tries the stranger.

## 7. (c2) What one can see of somebody's willingness before asking

**Today one sees** who sleeps, who is in an activity, who is walking, who is speaking, and what place one is in. Nothing tells of a wish.

| Option | | Judgement |
| --- | --- | --- |
| W-1 disclose the wish for company to others, as a look | the world reads a private state aloud for everybody | **No.** The state is the holder's alone (INV-13, E-9), and it would make every wish certain knowledge |
| **W-2** an act: the person shows that they are open to company, or stops | their own decision, by any Controller; seen by whoever sees them; ends when they leave the place or join something. Owner `group-activity` | **The one to design.** The badge study is nearest: others see more interest, but do not clearly intend to talk more |
| W-3 infer it from what is seen: alone at a café table, not walking | needs no new state | already possible for a model or a human; for `drive` a guess in data |

W-2 needs a second look at what `drive` would do with it. If everybody who wants company shows it, it is W-1 with one more step, and the result is written into the rule. It also needs a sign in both clients, at the
quality of the other figures. So it is **not** part of TD-1 to TD-3.

## 8. How each part is measured, free

**The three-seed towns** of #871 (`make.py`, seeds 1, 2, 3, three days, no model, no spending), after the separate threshold for accepting is decided and merged. All arms on one revision.

| Arm | For |
| --- | --- |
| base | everything off; must repeat the base build's facts, but for the configured facts |
| the feeling at 150, 300, 600; 3, 6, 45 min; thresholds from 100, 200, 400 | TD-1: every act of `drive`, `rule` and `motivated` is the base's. Read: how long and how often a day each person has a word, and which |
| `drive`'s later answer; a plain pause of 60 s | §4.5, only after the new baseline |
| `ask_seconds` 2, `answer_seconds` 2, `wait_seconds` 30 | TD-2 |
| `prefer` absent, `regard`, `remembered` | TD-3 |

**Read for each:** invitations per person and waking hour; the time from a refusal to the next question; most different people asked in a minute; the share accepted; how often the same person is asked after a no; hours in a shared activity; hours awake and lonely; how unevenly invitations fall on people.
`refusals.py`, `summary.py`, `asks.py` and `replay.py` give all but the last.

**What counts, written before the run:**

- Fewer invitations is **not** a success. It is what the rule does (E-6), and no arm is chosen for its number.
- **Against `drive`'s later answer:** in all three seeds, hours in a shared activity fall by a tenth or more **and** hours awake and lonely rise by a tenth or more, and by 0.25 h a day or more. Then it is not kept, and the report says that holding back costs people company. These limits are authored.
- **Against a claim:** whatever holds only at one strength or one half-life is reported as a property of that number.
- Three seeds of eleven people show large differences only. No claim about real people follows.

A paid run with models is **not** asked for here.

## 9. Order, and the smallest useful first PR

| PR | Content | Needs | Touches |
| --- | --- | --- | --- |
| **TD-1** | §4.1 to §4.4: one state, three parameters, two words | nothing; its use in the towns is judged after #871 | `motivation`, label packs, MODULE_SPEC, reference |
| — | the new baseline, then §4.5 | #871's threshold on three seeds | `cognition/drive` |
| TD-2 | §5 | #871 merged | `group-activity`; no rule in a client, the offers carry it |
| TD-3 | §6 | #912 merged | `group-activity`, `cognition/drive` |
| — | §7, W-2 | its own design | |

**TD-1 is the smallest useful one:** one state in a pack that already owns such states, read by people and models with no change in a reader. **It does not cure the burst.** TD-2 raises `group-activity`'s version, so it too refuses older saves by name;
`visitor-in-flats` (both towns) must then be recorded again.

**TD-1's tests, in outline:**

| ID | Test | Mutant |
| --- | --- | --- |
| T-1 | by hand: 300 after one refusal, 510 after two at once, 150 after 6 min; the words at 199, 200, 499, 500 | added without the factor; never fading |
| T-2 | the word's change is named to the second and is an occasion; no change is missed over seeded states | the instant one second late |
| T-3 | only the inviter, only for a refusal; the decliner and those present are told nothing | read from the decliner's side; disclosed to others |
| T-4 | killed and resumed while it fades: the same words at the same seconds | fading counted from the restart |
| T-5 | off: stored bytes, records and facts as in the base build, but for the configured fact | a default other than 0 |
| T-6 | on, in a `drive` town: every act and its second are the base's | `drive` reading the feeling |
| T-7 | a small world made for the test, no bundled one, with other names, 400 by one refusal, a half-life of 20 min and words from 100 and 700: one refusal reads "a little let down" for 40 min, two at once (640) still do, and three at once (784) read "let down" | 300, 6 minutes, 200 or 500 in the code |
| T-8 | a class that feels 0 beside one that feels 400, in the same world | the parameter read without its scope |

**Stop and return to the operator if** a world with it off changes; if with it on an act of `drive`, `rule` or `motivated` changes; or if a source, read in full, contradicts §3.

## 10. Questions for the operator

**One question, answered yes on 2026-12-29:**

| ID | Question | Recommendation |
| --- | --- | --- |
| Q-TD-1 | Should somebody whose invitation is declined feel it for a few minutes, and then get over it? After one "no" they feel "a little let down" for about 4 minutes. After several in a row they feel "let down" for up to 6 minutes, then "a little let down" for about 8 more. Only they see it. By itself it does not change what self-driven residents do. People feel it, mildly; how strongly and for how long is our choice | **Yes, off by default**, and always tried beside "no feeling at all" |

**Not asked yet:** whether self-driven residents should hold back after a no (after the new accepting rule has been tried); whether asking takes a few seconds (TD-2; we lean to yes); whether people remember who said yes or no (TD-3; we lean to yes);
whether somebody can show that they would like company (§7; we lean to yes, only by their own choice).

## 11. Gaps

| ID | |
| --- | --- |
| G-TD-1 | An invitation that runs out unanswered is not felt: no fact states it. MC-1 handles being ignored in a conversation |
| G-TD-2 | Being refused by a friend hurts more (Nezlek et al.), with no size here. TD-1 treats everybody alike |
| G-TD-3 | Regard falls by 30 for each refusal and never recovers by default. Counting invitations alone, most pairs in the recorded towns end below zero (#871). Fewer refusals soften that; the number itself is F-MT2-49's question |
| G-TD-4 | Gerber & Wheeler, Blackhart et al. and Nezlek et al. were read only as abstracts, Zadro et al. at second hand. Givi & Kirk's five studies and Büttner et al. up to the general discussion are read; not their online supplements |
| G-TD-5 | `replay.py` takes functions out of the text of `summary.py` and `asks.py`, which arrive with #871; then it imports them. It recomputes the wish for company, up to 2 points low at a threshold, and allows for that |

## 12. Ledger (live)

| Item | State |
| --- | --- |
| Red-team review of r1 (`75b46cbb4`): D1 to D8 | [x] folded in r2: D1 §4.4; D2 §4.5; D3 header, §8, §9; D4, D5 §2, §4.2; D6, D7 §3; D8 §4.6 |
| Red-team review of r2 (`0a620b40e`): PASS with two changes of words | [x] P1: the second word is "let down", no longer "hurt", and Q-TD-1 names both words and how long they last (§4.2). P2: "People feel it, mildly" |
| Two nearest papers read (D6) | [x] §3: a mild threat goes with approach, a strong one with withdrawal |
| Operator ruling Q-TD-1: yes, off by default (2026-12-29) | [x] |
| Baseline again after #871's separate threshold | [ ] |
| Freeze of TD-1 (2026-12-29) | [x] |
