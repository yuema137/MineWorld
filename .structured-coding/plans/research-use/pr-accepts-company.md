# PR: somebody who is content can say yes to company (F-MT2-49)

## DESIGN FROZEN (operator approved 2026-12-29, items 45a and 45b)

The operator's words, about every item of the progress page: "全部同意", and "方向基本都同意，但是要注意generic 不要hardcode".
Approved as recommended: whoever has nothing else to do and would rather have more company than less says yes to an invitation (45a), and answers somebody who speaks to them (45b, §9). Nothing is drawn by lot.
**Earlier rulings this changes:** D-MT2-8 ("wanting more before acting"), for the taking of an offer, in [`pr-mt2-drive-occasions.md`](pr-mt2-drive-occasions.md); D-MC2-1 (whom a line is answered to), in [`pr-mc2-drive-conversation.md`](pr-mc2-drive-conversation.md). F-MT2-43 ("可以婉拒") stays.
Scope, invariants and acceptance are frozen. How the condition "generic, nothing hardcoded" is met stands in the section *Generic*.

**Finding:** F-MT2-49 of [`pr-mt2-drive-occasions.md`](pr-mt2-drive-occasions.md) §11. **Owner:** `cognition/drive`.
**Audit base:** `origin/main @ b28b263d8`. **Evidence date:** 2026-12-29. All figures are EXPLORATORY: three recorded towns, no model, no pre-registration.
**Binding:** `ENGINEERING_RULES.md` §23 (E-1, E-2, E-9); `ARC-398`; D-MT2-8 with its three amendments.
**Revision:** 4, 2026-12-29: frozen; the point from which company is taken is a parameter (§4), the answer to a line is in (§9).
**Lands:** in no paid run's way: those use a pinned copy of the program. Not together with [`pr-filling-food.md`](pr-filling-food.md): one of the two at a time, so that each effect can be read.
**Decision record:** the next free `ARC` number when it is implemented.

---

## 1. The design in short

1. Today a `drive` person says yes to an invitation only while they are *wanting company*. Whoever is content says no, always.
2. New: somebody whom nothing else has says yes **while they would rather have more company than less**, and no when they have lately had more than they need.
3. What decides is a quantity the person already carries and is already told: the wish for company that grows alone and shrinks in company. Where on it the yes begins is a parameter, by default its middle. No chance is drawn, and no invitation, inviter or hour is counted.
4. Who goes out and asks does not change. That still begins at *wanting company*.

## 2. The problem

Market Town of 2026-12-24, 11 people on `drive`, three days, seeds 1 to 3 (code `15706239f`, [`evidence/mt-2/town-run.md`](evidence/mt-2/town-run.md)):

| | Seed 1 | Seed 2 | Seed 3 |
| --- | ---: | ---: | ---: |
| Invitations | 475 | 469 | 471 |
| Declined | 398 (84 %) | 404 (86 %) | 402 (85 %) |
| Accepted | 50 | 43 | 53 |
| Share of awake time in which a person wants company | 12 % | 14 % | 14 % |
| Refusals where nobody else awake at the place wanted company | 88 % | 79 % | 85 % |

**The cause is one number used for two questions.** `act_from: { company: 1 }` says from which feeling a person *seeks* company. `accept-invitation` stands in the same list, so it also says from which feeling they *take* it. A person is content for about 86 % of their waking time, so about that share of the invitations fails. (Roughly: the remaining time also holds the wish for quiet, and hunger or sleep refuse some.)

People do not work like that. Askers underestimate how often others say yes, by 48 % over 14,000 requests in a review of the help literature ([Bohns](https://ecommons.cornell.edu/entities/publication/2c50b460-fb5c-4490-9047-9bb02b9f6f25)). In five experiments with more than 2,000 people, invitees accept partly because they think a no would hurt ([Givi & Kirk](https://www.eurekalert.org/news-releases/1010510)). **No study was found that says how often a content person accepts a coffee.** The design therefore aims at no rate.

## 3. What makes a no possible

"Content always accepts" would be the same switch turned round. These are the reasons for a no, and where each stands.

| Reason | Does the person perceive it? | State |
| --- | --- | --- |
| wanting quiet, hungry, sleepy | yes, as a feeling | **today, and kept.** It has them, so they decline |
| on the way to eat, to bed or home for quiet; in an activity | yes: their own walk, their own activity | **today, and kept.** What they are doing keeps them |
| in a conversation | yes | no reason, as today: it is company too, and whoever is in one takes an invitation up (D-MT2-8, third amendment, item 2) |
| waiting for the answer to an invitation of their own | yes | no reason, as today: whoever waits takes up an invitation they receive (first amendment, part 2) |
| just had a coffee | yes: the wish for company has fallen below its middle, although no word has changed | **new, §4** |
| work begins soon | they are told where their day goes next, and when | **not in this version**, below |
| does not like the person who asks | they are told the regard | not in this version. `drive` reads regard nowhere. It comes with the partner choice of [`pr-mc2-drive-conversation.md`](pr-mc2-drive-conversation.md) |

**Work.** A `drive` person has no motive yet that takes them to work (known gap G-MT2-1; stage MT-4 brings it). Somebody who refuses a coffee "because my shift begins" and then does not go would act on a reason that is not theirs. When MT-4 gives them the motive, it has them like hunger does, and this rule answers no without a change. **Until then a `drive` person may accept a coffee ten minutes before their shift.** That is a limit of this version.

## 4. D-AC-1 · The rule

The social balance runs from −1 000 to +1 000. Alone it rises, in company it falls. The words begin at 300 on either side; between them a person is `content`. The person's own `motives` record already states the strength of both wishes: `company` is above 0 on one side of the middle, `solitude` on the other.

`takes_company_from` is 1 point by default: just above the middle.

When the list of D-MT2-8 has chosen nothing, and an invitation is held, `drive` today declines. New, just before that:

> Accept, if no other motive is at or past its `act_from`, I take part in no activity, I am on no walk for food, sleep or quiet, and my wish for company is at least `takes_company_from`. Otherwise decline.

**What it means in a day,** at the pack's half-lives (378 minutes alone, 90 in contact; a person's own traits stretch both):

| Balance when the coffee begins | After an hour of coffee | Says no after it, if then alone, for | Wants company again after |
| ---: | ---: | ---: | ---: |
| 100 | −307, *had enough company* | 2.4 h | 5.7 h |
| 125, the median refuser in seed 1 | −291, *content* | 2.3 h | 5.6 h |
| 299 | −182, *content* | 1.5 h | 4.8 h |

The same person says yes at ten, no at noon and yes again in the afternoon. The no comes out of what they have done.

One thing is odd and stays: the answer turns from yes to no at the middle, and no word of theirs changes there. They feel `content` on both sides.

**On the recorded refusals.** The balance of every refuser was computed at the second of their answer:

| Balance | Seed 1 | Seed 2 | Seed 3 | Would answer |
| --- | ---: | ---: | ---: | --- |
| wanting company (300 or more), but something else had them | 3 | 13 | 6 | as today |
| content, above 0 | 294 | 300 | 299 | yes, if nothing has them |
| content, 0 or below | 101 | 91 | 97 | no |

**This is not a prediction.** The first yes puts a person into an activity and lowers their balance, so later answers change. How many invitations are accepted afterwards has to be run.

**Setting.** `choice.takes_company_from` of the model `drive`: a strength of the wish for company in points, 1 to 1 000, **default 1**; or `as-sought`, which is today's rule: company is taken only from the feeling from which it is sought (`act_from`).

- Source of the default: none is needed for the middle, it is where the two wishes meet. **Any other value is a world's own, authored.**
- A world, or one person's entry under `models`, states another value without touching code, like every parameter of `drive`.
- A value at or above `act_from` for company does the same as `as-sought`: from there on the list accepts anyway.
- The save and every fact keep their shape. No Controller but `drive` changes, and no word anybody reads.

### 4.1 The view holds no moving quantity

`drive`'s view holds no continuous value, so that a consult between two changes returns what the last one did (P2 of `ARC-398`). The wish passes the point without a word changing and without an occasion. So the view does not keep the number. It keeps one yes or no, and only for somebody **awake** who holds an invitation. Asleep, an invitation can lie there while the wish passes the point; a sleeper decides nothing, and their view must not change either.

That is safe with `unwanted_invitations: decline`: an invitation is answered at the first occasion on which nothing else has the person, so nobody awake holds one while the wish passes the point. With `ignore` an invitation can stay open, and the answer could depend on when the host asks. A number together with `ignore` is therefore refused at load, with its line. As a number is the default, a world that writes `ignore` must also write `as-sought`; no bundled world writes `ignore`. One existing test expects `ignore` alone to load: `a_list_may_leave_them_unanswered` in `cognition/drive/tests/choice.rs`. It is changed on purpose and writes both.

### 4.2 Options

| Option | Verdict |
| --- | --- |
| **A. The side of the middle** | **chosen.** The no comes from the person's own last hours, and nothing is added |
| B. Content always accepts | declined: the opposite switch. Somebody could go from coffee to coffee until they want quiet |
| C. A chance of yes that grows with the wish | declined: a rate nobody has measured, and the same person would answer differently for no reason |
| D. Another mark, such as 150 | not the default: an authored number without a source, while the middle is where the two wishes meet. A world that wants it sets the parameter |
| E. Fewer invitations: a pause or a limit after a refusal | declined: a brake on the act (§23), and it leaves the cause |

**The limit of A:** it is still one point. A person at 1 says yes and at −1 no. What moves is where they stand, not the point.

## 5. What earlier answers say

| Earlier answer | What it says | Effect |
| --- | --- | --- |
| **MT-2, D-MT2-8** (frozen) | a motive is acted on from its `act_from`; the first act of its list that is offered is taken | **Changes, for one act.** `accept-invitation` may also be taken below `act_from` |
| **F-MT2-43**, 2026-12-23: "可以婉拒" | whoever does not want company now may say no | **Stays; its reach becomes smaller.** The question spoke of people who do not want company now. We built it as "is not feeling a want", which takes in everybody who is content |
| "no term counts invitations or names an inviter" (third amendment, 1) | | stays true |
| **MC-2, D-MC2-1** (frozen, not built) | a line addressed to me is answered only if `company`, with what I feel for the speaker, reaches `act_from` | **Changes too** (item 45b, #1134): the same switch, in conversation. §9 |
| **F-MT2-9**, 2026-12-22: "能看到，并等答复" | whoever has asked somebody waits for the answer | stays |
| **#1066** (draft) | the word `wanting company` ends 25 below where it began | independent. It moves a word's end; this rule reads the middle, and only while an invitation is held |
| **Hunger** ([`pr-fn-felt-needs.md`](pr-fn-felt-needs.md), frozen) | `drive` acts on food from `hungry` | not touched. Hunger still comes before an invitation |
| **#917** (draft, being turned down) | waits for a separate accepting threshold and a new baseline | this is that threshold |

## 6. How we see whether it worked

Free runs, no model, no keys: Market Town, three days, the same seeds with `as-sought` and `1` on one revision. First the chance bounds, as in #1066: the same setting on two sets of seeds. A difference inside those bounds is reported as none.

| Read | Expected if the cause is right |
| --- | --- |
| share of invitations accepted, and by whom (wanting, content above 0) | clearly up; content people make most of it |
| refusals: how many from content people at or below 0 | there are some. **None at all means the rule is only the opposite switch** |
| invitations sent | down, since an asker who gets a yes stops asking. If they stay up, the burst has a second cause |
| lowest and median regard between pairs | less far below 0 |

**Harm, read beside it and decided before the run:** hours a day spent together and the longest unbroken stretch, share of awake time *wanting quiet*, hours *very hungry*, sleep, and `walks` for each person.

**The bar.** Today the median person spends 20, 14 and 18 % of their waking time in shared activities (seeds 1 to 3, computed from the same saves). **If the median person comes above 25 %, the rule is not adopted:** the default becomes `as-sought`, and the question goes back to the operator. The number is written down before the run, and this is its reason. The arithmetic takes the half-lives of §4 and somebody who finds company the moment they want it, which is the most the rule can give. It was done twice, by the reviewer and by this design's author, for 16 to 17.5 waking hours a day; the ranges hold both results:

| Person | Today's rule, at most | New rule, at most |
| --- | ---: | ---: |
| middling in `ei`, which is this town's median | 22 to 27 % | 28.5 to 31 % |
| the most outgoing | about 56 to 58 % | about 64 to 65 % |

So 25 % is about the most that today's rule could give a middling person who never has to look for company. A median above it means more togetherness than the old rule was built for, and the new rule can reach it, so the run can fail.

The most outgoing person is read beside the median and reported by name, since a median hides them. Theirs has no bar: today's rule already allows them more than half.

Activities begun within an hour before a person's own shift are counted too. That is a reading and no harm yet, since nobody on `drive` goes to work.

**Cost for the study:** runs with `drive` people made before this change cannot be compared with runs made after it.

**Not part of this PR.** What a refusal costs in regard (`declined_regard`, −30 now) is compared at 0, −10 and −30 only afterwards, on the new baseline: most of the refusals it was measured on may be gone.

## 7. Work

| Commit | Content | Test, and the fault it must catch |
| --- | --- | --- |
| C1 | the setting, its refusal together with `ignore`, the yes or no in the view, the rule in `choice.rs` | reference town: a content person above 0 accepts; at or below 0 declines; hungry, sleepy, on a walk to food or in an activity declines or stays. Faults: the order swapped so that food no longer comes first; the sign turned; the view keeping the number; the middle written into the code (§10, T-GEN) |
| C2 | the free runs of §6, evidence | the three-seed table by the committed scripts |
| C3 | `ARC`, `MODULE_SPEC` §5.1, D-MT2-8's dated amendment, the ledger | the two document checks |

About 60 lines of code in one crate. No save break, no new record, nothing a client shows.

## 8. The operator's answers

**Q-AC-1** (whoever is content and has not had enough company says yes): approved 2026-12-29, item 45a. **#1134** (the same for a line said to them): approved the same day, item 45b, together with 45a.

## 9. D-AC-2 · Somebody who speaks to me (item 45b, #1134)

MC-2 is not built. This changes its frozen rule before it is, so that it is not built with a switch we already know to be wrong. The dated amendment stands in D-MC2-1.

> A line said to me that waits for my answer is also answered while I am content, if no other motive is at or past its `act_from`, my wish for company is at least `takes_company_from`, and my regard for the speaker is not in the lowest of `partner.regard_bands`. Otherwise D-MC2-1 decides as before.

- **The same parameter as for invitations:** it is one question, from where on I take company that is offered. With `as-sought` both are today's rules.
- **Who starts a talk does not change.** That still begins at *wanting company*.
- **Being in a shared activity is no reason for silence**, unlike in §4: people having coffee together talk.
- **The answer belongs to the conversation I am in.** `keep_margin_bands` does not hold it back. Without this even somebody who wants company would not answer a stranger (found in the audit of #1134).
- Each further line is asked again. In a talk the wish only falls, so a talk ends when one of the two has had enough or has nothing new to say.
- **Where silence still comes from:** enough company, the wish for quiet, hunger, sleepiness, dislike.
- The view keeps one yes or no, and only while a line waits for my answer. In a talk the wish only falls, so a no does not turn into a yes while the line is open.

**On recorded moments** (six free runs, seven days, no model): somebody they hardly knew spoke to a `drive` person 177 times. As frozen, MC-2 would answer 10 of them, with this rule about 138. **That is a reading of old records, not a prediction and not a target.**

**It is built with MC-2** and tested there: a content person answers a stranger; not at or below the point; not when hungry; not somebody they dislike. Planted: the sign turned; hunger no longer first; dislike ignored; the answer held back by the margin. In the free runs of MC-2 both rules are read against one bar for time spent together, written down before the run, since both draw on the same wish.

## 10. Generic: the condition of the approval, point by point

| | |
| --- | --- |
| 1. Names | none in the rule. It speaks of a motive, an act that takes up somebody's offer, and the bands of regard. Which acts and places serve a motive is data (`choice.serves`) |
| 2. Numbers | one, `takes_company_from`, points, default 1 = the middle. The dislike band and the half-lives are parameters already |
| 3. Kinds | it reads the wish that `motivation` discloses, for whoever has one |
| 4. Data | nothing moves into code; no world file changes |
| 5. Proof | T-GEN: a made-up world with other names, one shared activity of another kind, half-lives of its own, *wanting company* from 500 on, and `takes_company_from: 200`. A person at 150 declines and at 250 accepts, which by today's rule would be a no. It fails if the 1 or the 300 is written into the code |
| 6. No abstraction | no general rule for offers to any motive: company is the only motive that somebody else can offer today |
| 7. Changed by the condition | the draft had a switch with two fixed positions (`wanting`, `rather-more`); it is a parameter now, with the approved rule as its default |
