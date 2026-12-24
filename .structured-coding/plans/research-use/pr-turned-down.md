# What being turned down does to a person

## DRAFT. Not frozen; nothing here is implemented

**Date:** 2026-12-24. **Audit base:** `origin/main @ fb1660030`; `drive` and the evidence on #871 (`763cba136`); `recollection` on
#912 (`110279953`). Neither is merged.
**The finding:** `evidence/mt-2/town-run.md`, "What a refusal changes" (#871). In a town where everybody is on `drive`, one
person asks up to ten others within a minute, the next one a median of 1 s after a refusal.
**Not in this design:** one threshold for seeking company and for accepting it. That is the first cause of the 84 to 86 % refusals, and
#871 is trying a separate one. Every baseline below is taken again after that change.
**Binding:** `ENGINEERING_RULES.md` §23 (E-1 to E-9); `ARC-28`; INV-4, INV-13. No cap, no quota, no hint to a model.
**Decision records:** one per part when it is frozen; no number is reserved here.

---

## 1. In short

| Part | What is missing | What it would change | Recommendation |
| --- | --- | --- | --- |
| **(b)** a refusal is felt, and passes | being turned down leaves no trace in the person | when they ask again, and what they do instead | **first PR (TD-1)**, off by default |
| **(a)** asking and answering take time | a question and its answer are over within a second | what a player sees; **not** how many are asked | second (TD-2) |
| **(c1)** a refusal is remembered | after 30 minutes nothing says who said no | whom they ask first | third (TD-3), after #912 |
| **(c2)** willingness can be perceived | nobody can see who would like company | whether they ask at all | a design of its own |

The arithmetic of §2 gives this order. **It corrects an expectation:** letting a question take its real time, about 5 s,
leaves "nine or ten people asked in a minute" exactly as it is.

## 2. What the recorded towns say about each part

The three `drive` towns of #871 (seeds 1 / 2 / 3, eleven residents, three days), read again by
[`evidence/turned-down/replay.py`](evidence/turned-down/replay.py). It is arithmetic on asks that were made, not a run: nobody in it acts
differently, and an ask that would only come later counts as withheld. So it says how often a rule would act, not what a town would do.
EXPLORATORY.

| | seeds 1 / 2 / 3 |
| --- | --- |
| invitations; most by one person in 60 s | 475 / 469 / 471; 10 / 9 / 10 |
| **(a)** the same, if a question and its answer take 5 s | 10 / 9 / 10 |
| … if they take 10 s; 30 s | 6 / 6 / 6; 2 / 2 / 2 |
| **(b)** invitations left, if one refusal is felt at 300 of 1 000 and halves in 6 min (§4.2) | 37 / 35 / 38 % |
| … most by one person in 60 s | 2 / 3 / 2 |
| … acceptances left of those recorded, of 50 / 43 / 53 | 23 / 17 / 26 |
| **(c1)** invitations to somebody whose last answer was no | 65 / 68 / 68 % |
| yes, when the last answer was no; when never asked before | 9 / 8 / 7 %; 15 / 13 / 16 % |
| yes, when the last answer was yes | 11 / 9 / 33 %, of 43 / 33 / 42 asks |
| **(c2)** refusals at which somebody else there did want company (#871's table) | 12 / 21 / 15 % |

What follows from it:

1. **(a) is honest physics and no cure.** Only an unrealistic 30 s would slow the burst.
2. **(b) is the only part that touches the burst, and it has a price.** About half of the recorded acceptances came to an ask it would
   have held back. Some would come later instead, some not at all. People may be lonelier with it. That is measured (§8), not assumed away.
3. **(c1) says whom, not whether.** Somebody who said no is about half as likely to say yes as somebody never asked. With ten others in
   town there is soon nobody left who was never asked.
4. **(c2) can redirect only one refusal in five to eight.** At the others there was nobody willing. Its larger effect would be not asking.
5. Most first asks come in the very second the want reaches its first band (300). A refusal leaves the want where it is, so the next ask follows one second later.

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

- **Supported:** it is felt; it is weaker within minutes; it is directed at whoever refused more than at others.
- **Weakly supported: how long.** −1.36 to −0.76 in 4.85 min is a half-life of about 6 min, if the two measures count as one scale and the
  fall as exponential. Both are assumptions, the study itself found no clear effect of time, and distraction may do part of it. So: minutes, not days. The 45 min of anxious people is the long arm.
- **Weakly supported: how strong.** Mild, by Givi & Kirk. No source gives a number for our scale. Ours is authored and always run beside zero.
- **What it does to asking somebody else: the nearest evidence speaks against holding back after one mild refusal.** This was corrected on 2026-12-24, after reading the two papers
  in full. The first draft said that the laboratory finds more interest in new people and the diaries find withdrawal. Büttner et al. offer one account of both: withdrawal goes with strong threat, approach with weak threat.
  A declined invitation is the weak case, and inviters say they would invite again. The studies are correlational here, and concern friends, partners and family rather than somebody asked at the next table.
- **How often.** Residents in the recorded towns are turned down about twelve times a day each. People in the diaries note being ignored or excluded, for any reason, two to three times a week. The two are not the same event, but a
  person refused twelve times a day is outside what these studies saw.

**Consequence for the review.** §4.4's policy line, at one refusal and a mild wish, holds a person back where the evidence suggests approach. That meets this design's own stop condition (§9). What the evidence does fit is holding back
only once the feeling is strong, that is `hurt`, after several refusals in a short time. §§4 to 10 are left as they were for the red team; Q-TD-2's recommendation is **open** until then.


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
words       from 200 "a little let down", from 500 "hurt"
```

| `configure/motivation.yaml` | Default | Bound | Where from |
| --- | --- | --- | --- |
| `turned_down_by` | **0: off** | 0 … 1 000 | authored. Arms 150, 300, 600 |
| `turned_down_half_life_minutes` | 6 | 1 … 1 440 | §3, weak. Arms 3 and 45 |
| `turned_down_thresholds` | [200, 500] | two, increasing | authored |

- The first two may be scoped by the person (`actor`), so a class, or later a trait such as fear of negative evaluation, can feel more or for longer.
- One refusal at 300 reads "a little let down" for 3.5 min. Two at once make 510, "hurt". Nothing counts refusals or names a person.
- With `turned_down_by: 0` no state is stored, nothing is disclosed, and no fact changes, except the configured fact.
- A lapse is not a refusal: no fact states that an invitation ran out. That stays a gap (G-TD-1).
- Being accepted does not undo it. I found no source for that.

### 4.3 What the person perceives

One more entry in `felt`, to the holder only: the word, in the server's wording per locale. A model's prompt, the panels and an outside agent already show that list
without knowing its entries. Nobody else is told. When the word changes is an occasion to think, as for every felt state: the state only falls
between facts, so `next_band_change` finds the second by the bisection it already uses. The half-life and the instant are told to nobody.

### 4.4 What each Controller does with it

| Controller | |
| --- | --- |
| people played by a human, outside agents, models | read the word and do as they like |
| `drive` | one line of policy data, absent by default: `held_back_by: { invite: let-down, approach: let-down }`. Such an entry is passed over while the wish it serves is in no higher band than the feeling. The next entries of the list stand: accept, join, go where people are |
| `rule`, `motivated` | read nothing; their facts do not change |

This is a conflict of two felt states, not a brake on asking: somebody lonely asks although they are a little let down, and it holds for whoever
is asked. It is a policy of family M in data (E-7), and removing the line gives today's `drive`.

**§23.5, answered.** The world rule changes only what the person perceives; the Controller decides. With the perception held fixed, nothing else
acts on behaviour. Point 4 is the one to press: the policy line names `invite`. It names the *act the feeling is about*, as `serves` names acts. **The red team should say whether that passes.**

### 4.5 What a player notices

After Ann turns you down, your panel says "a little let down", and a few minutes later it is gone. Vera, turned down at the next table, does not turn to you in the same second. She drinks her coffee, and may ask later.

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
| `turned_down_by` 300 without `drive`'s line | the control: the feeling alone must change no act of `drive`, only its occasions |
| 150, 300, 600 at 6 min; 300 at 3 and 45 min, with the line | TD-1 |
| `ask_seconds` 2, `answer_seconds` 2, `wait_seconds` 30 | TD-2, alone and with TD-1 at 300 |
| `prefer` absent, `regard`, `remembered` | TD-3 |
| `rule` and `motivated` in the TD-1 world | their facts are unchanged |

**Read for each:** invitations per person and waking hour; the time from a refusal to the next question; most different people asked in a minute; the share accepted; how often the same person is asked after a no; hours in a shared activity; hours awake and lonely; how unevenly invitations fall on people.
`refusals.py`, `summary.py`, `asks.py` and `replay.py` give all but the last.

**What counts, written before the run:**

- Fewer invitations is **not** a success. It is what the rule does (E-6), and no arm is chosen for its number.
- **Against TD-1:** in all three seeds, hours in a shared activity fall by a tenth or more **and** hours awake and lonely rise by a tenth or more, and by 0.25 h a day or more. Then it stays off, and the report says that the feeling costs people company. These limits are authored.
- **Against a claim:** whatever holds only at one strength or one half-life is reported as a property of that number.
- Three seeds of eleven people show large differences only. No claim about real people follows.

A paid run with models is **not** asked for here.

## 9. Order, and the smallest useful first PR

| PR | Content | Needs | Touches |
| --- | --- | --- | --- |
| **TD-1** | §4: one state, three parameters, two words, one policy line in `drive` | #871 merged | `motivation`, `cognition/drive`, label packs, MODULE_SPEC, reference |
| TD-2 | §5 | #871 merged | `group-activity`; no rule in a client, the offers carry it |
| TD-3 | §6 | #912 merged | `group-activity`, `cognition/drive` |
| — | §7, W-2 | its own design | |

**TD-1 is the smallest useful one:** it is one state in a pack that already owns such states, it reaches the people who read `felt` with no change in a reader, and it is the only part that touches the finding. TD-3 with `prefer: regard` is smaller still, but would change little.

Saves: TD-1 raises `motivation`'s version and TD-2 `group-activity`'s, so older saves of worlds with those packs are refused by name, as with every such change.

**TD-1's tests, in outline:**

| ID | Test | Mutant |
| --- | --- | --- |
| T-1 | by hand: 300 after one refusal, 510 after two at once, 150 after 6 min; the words at 199, 200, 499, 500 | added without the factor; never fading |
| T-2 | the word's change is named to the second and is an occasion; no change is missed over seeded states | the instant one second late |
| T-3 | only the inviter, only for a refusal; the decliner and those present are told nothing | read from the decliner's side; disclosed to others |
| T-4 | killed and resumed while it fades: the same words at the same seconds | fading counted from the restart |
| T-5 | off: stored bytes, records and facts as in the base build, but for the configured fact | a default other than 0 |
| T-6 | `drive` with the line: let down and wanting company, joins or waits; lonely, asks. Without the line: today's acts | the line read without comparing bands |

**Stop and return to the operator if** the red team finds that §4.4's line is a patch under §23; if a world with it off changes; or if a source, read in full, contradicts §3.

## 10. Questions for the operator

| ID | Question | Recommendation |
| --- | --- | --- |
| Q-TD-1 | Should somebody who is turned down feel it for a few minutes ("a little let down"), and then get over it? That people feel it is well supported. How strongly after one polite "no" is not, so the strength is ours | **Yes, off by default**, and always tried beside "no feeling at all" |
| Q-TD-2 | Should a self-driven resident who is let down hold back from asking the next person, unless they are really lonely? In daily life people withdraw after a strong hurt, but after a mild one they rather turn to others (§3). People may meet less often because of it | **Open until the review.** The first draft said yes, as a switch of its own. The evidence supports it at most after several refusals in a short time |
| Q-TD-3 | Should asking and answering take a few seconds, for everybody, players too? It looks more natural, but does not make people ask less | **Yes, as the second step**, off by default |
| Q-TD-4 | Should people remember for about a month who said yes or no, and ask first whoever said yes? Nobody is ever ruled out | **Yes, as the third step**, once the memory of #912 is in |
| Q-TD-5 | Should one be able to see that somebody would like company before asking? | **Only if that person chooses to show it.** A design of its own later; never by reading a private feeling |

## 11. Gaps

| ID | |
| --- | --- |
| G-TD-1 | An invitation that runs out unanswered is not felt: no fact states it. MC-1 handles being ignored in a conversation |
| G-TD-2 | Being refused by a friend hurts more (Nezlek et al.), with no size here. TD-1 treats everybody alike |
| G-TD-3 | Regard falls by 30 for each refusal and never recovers by default. Counting invitations alone, most pairs in the recorded towns end below zero (#871). Fewer refusals soften that; the number itself is F-MT2-49's question |
| G-TD-4 | Gerber & Wheeler, Blackhart et al. and Nezlek et al. were read only as abstracts, Zadro et al. at second hand (§3). Givi & Kirk and Büttner et al. are read; not their online supplements |
| G-TD-5 | `replay.py` needs `summary.py` and `asks.py`, which arrive with #871. It recomputes the wish for company, up to 2 points low at a threshold, and allows for that |

## 12. Ledger (live)

| Item | State |
| --- | --- |
| Red-team review | [ ] |
| Operator rulings Q-TD-1 to Q-TD-5 | [ ] |
| G-TD-4, the two papers in full | [x] 2026-12-24; §3 corrected, Q-TD-2 reopened |
| Baseline again after #871's separate threshold | [ ] |
| Freeze of TD-1 | [ ] |
