# PR: a hungry person takes the food that fills them most (F-MT2-50)

## DESIGN FROZEN (operator approved 2026-12-29, item 46)

The operator's words, about every item of the progress page: "全部同意", and "方向基本都同意，但是要注意generic 不要hardcode".
Approved as recommended: a hungry person takes the most filling food in front of them that they can pay for, and keeps what is left for the next meal. This says nothing about telling people in words how filling a food is; that is item 35.
**Earlier rulings this changes:** D-MT2-8 ("equal options are decided by the hash"), for food, in [`pr-mt2-drive-occasions.md`](pr-mt2-drive-occasions.md).
Scope, invariants and acceptance are frozen. How the condition "generic, nothing hardcoded" is met stands in the section *Generic*.

**Finding:** F-MT2-50 of [`pr-mt2-drive-occasions.md`](pr-mt2-drive-occasions.md) §11. **Owner:** `cognition/drive`.
**Audit base:** `origin/main @ b28b263d8`. **Evidence date:** 2026-12-29. All figures are EXPLORATORY: recorded towns, no model, no pre-registration.
**Binding:** `ENGINEERING_RULES.md` §23 (E-1, E-2, E-9); `ARC-398`; D-MT2-8 with its three amendments.
**Revision:** 3, 2026-12-29: frozen; §10 added.
**Lands:** in no paid run's way: those use a pinned copy of the program. Not together with [`pr-accepts-company.md`](pr-accepts-company.md), and **before #1008** (§6).
**Decision record:** the next free `ARC` number when it is implemented.

---

## 1. The design in short

1. Today a hungry `drive` person treats every food as equal. A hash that never changes picks one, so a person whose hash says "apple" buys apples all day.
2. New: of the foods in front of them they take the one that takes away most hunger. If two are equal, the hash decides as today.
3. They already know how filling each food is: the world tells every person, for food they have eaten and for food they have not.
4. The same order holds for eating, picking up and buying, each on its own: food in the hand or on the floor still comes before the shop, so an apple they hold is eaten before a loaf is bought. No purchase is limited and no food is forbidden.

## 2. The problem

Market Town of 2026-12-24, 11 people, three days, seeds 1 to 3 added together (99 person-days):

| Controller | Units of food bought | Under 200 kcal each | Energy bought a person and day | Money a person and day |
| --- | ---: | ---: | ---: | ---: |
| `drive` | 478 | 55 % | 1,590 kcal | $14.88 |
| `rule`, which takes the most filling | 151 | 0 % | 1,790 kcal | $6.80 |
| `motivated` | 354 | 26 % | 1,550 kcal | $12.72 |

In seed 3 Carol went to buy 51 times: 38 apples, 12 juices and one loaf. In seed 2 Felix bought 26 things in one day, nearly all of them apples. Each apple takes 77 of the 1,200 or more kcal they lack, so they are still hungry and buy again.

**The cause:** D-MT2-8 breaks every tie by `hash(seed, person, option)`. It names two open shops and two invitations as ties. Two foods were left to the same rule, although they are not equal to somebody hungry.

People choose by how filling they expect a food to be. In a review, the expected fullness of a food went with the energy people put on their plate (r = −0.8), and liking it mattered little ([Brunstrom 2014](https://pmc.ncbi.nlm.nih.gov/articles/PMC4105578/)). Whether hunger as such drives people to richer food is disputed, and the design does not rely on it.

## 3. D-FF-1 · The rule

Where an entry of the `food` list offers several kinds (`eat`, `drink`, `pick-up`, `buy`), take the kind that takes away most hunger. If several take away the same, the hash decides.

**What the person knows.** Their own `needs` record lists **every** food kind of the world, eaten before or not, with how much hunger one of it takes away, its energy and its serving, like a label on the packet. `drive` already reads this list, but keeps only whether the number is above 0. It would now keep the number. Nothing new is disclosed. They use it only for food that is offered to them where they stand, or that they hold.

**What it gives in the town** (one unit; the scale is hunger, 0 to 1,000):

| Kind | Energy | Hunger it takes away | Price | Where |
| --- | ---: | ---: | ---: | --- |
| loaf of bread, three sittings | 1,508 kcal | 754 | $2.67 | store |
| sandwich | 520 kcal | 260 | $8.00 | café |
| cake | 410 kcal | 205 | $4.25 | café |
| soup | 260 kcal | 130 | $2.49 | café |
| croissant | 250 kcal | 125 | $4.00 | café |
| milk | 150 kcal | 75 | $1.55 | store |
| juice | 120 kcal | 60 | $0.83 | store |
| apple | 77 kcal | 39 | $0.79 | store |

A sitting is at most 600 kcal, so a loaf is eaten in three.

The order goes by the **whole unit**, for eating too. By the sitting, a loaf (about 251) and a sandwich (260) would be equal in all but name; no shop here sells both. **A limit:** in a world with a large bag of small portions, the bag would come before a real meal. Then the number has to be divided by the portions, which the record also states.

The rest of a loaf stays in the hand, and `eat` stands before `buy` in the list: the next hunger is met from it, without a walk.

**No setting.** `rule` already ranks food by the same number. A world that wants the old behaviour has no reason we could name.

### 3.1 "What I do not need does not count" falls away

An earlier sketch let only the part of a food count that the person still lacks, so that a slightly hungry person would take the apple. It would never decide anything today: `drive` acts on food only from `hungry`, when at least 1,200 kcal are missing, and only the loaf holds more. It would also put a moving quantity into `drive`'s view, which holds none (P2 of `ARC-398`). It belongs to a later design in which somebody `peckish` eats a snack.

### 3.2 Options

| Option | Verdict |
| --- | --- |
| **A. The most filling food first** | **chosen.** One order, from what the person is told, as `rule` has it |
| B. Filling foods win more often, by a weighted hash | declined: a weight nobody has measured, and an apple person stays possible |
| C. A new hash every time | declined: different food each time, but still half the purchases under 200 kcal; and it breaks "same person, same options, same choice" (T-5) |
| D. At most so many purchases a day | declined: a cap on the act (§23) |
| E. Most energy for the money | declined for now, §4 |

**The limit of A:** everybody hungry in the café takes a sandwich, and everybody in the store a loaf. `drive` has no taste. Today it has none either: the hash gives each person one food for good. A real taste belongs in the person's traits and needs a design of its own.

## 4. Money

| | Today | After |
| --- | --- | --- |
| What a person can buy | only what they can pay: the world offers `buy` for nothing dearer than their purse | the same |
| Does the price count beyond that? | no | no |
| Do they think of tomorrow? | no | no |
| $3 in the store | the hash decides. Three apples: 231 kcal, $0.63 left | a loaf: 1,508 kcal, $0.33 left, and bread for the next two meals |
| $9 in the café | the hash decides, perhaps the sandwich | the sandwich at $8.00; $1.00 left for tomorrow, though a soup at $2.49 was there |

So yes: **somebody poor may spend almost everything on one meal, today and after.** In the store the new rule helps them, because bread is both the most filling and the cheapest for its energy. In the café it can hurt them. No bundled person is in that position: they begin with $10,000 or $25,000. A person who saves needs a reason to, and `drive` has no motive for money. If a world makes people poor, that motive comes first; weighing the price here would only imitate it.

## 5. What earlier answers say

| Earlier answer | What it says | Effect |
| --- | --- | --- |
| **MT-2, D-MT2-8** (frozen) | equal options are decided by the hash; food may be anything that nourishes | **Changes, for food.** Two foods are equal only if they fill the same |
| **MT-2, `act_from: food 2`** (frozen) | a person acts on food from `hungry` | stays |
| **Hunger that comes in waves** ([`pr-fn-felt-needs.md`](pr-fn-felt-needs.md), frozen) | only a meal of 200 kcal or more forms a habit | stays, but **its effect grows.** An apple, a juice or a milk forms no habit; a loaf or a sandwich does. `drive` people will learn meal times faster, and hunger will then ease more between them. Its free runs were made with the old choice and **have to be repeated** |
| **#1065, Q-5** (draft, open) | shall people know how filling each food is, for example "Soup: a meal; Apple: a snack"? Recommended there: decide later | **Touches the same knowledge.** Q-5 is about showing it in words to people led by a language model. `drive`'s record already states it as a number. A yes here does not answer Q-5; a no there would raise the question whether `drive` may use it |
| **#1010** (draft, what was in the shop) | nobody walks to a shop where nothing would feed them that they can pay for | stays: "would feed them" is still any food |
| **#1066**, **#957** | the word for wanting company; a shove that wakes a sleeper | no contact with this design |

## 6. Why before #1008

With the default list, `drive` people never walk to the store, because no place carries the word `grocery` (#1006). They eat in the café, where nothing is under 250 kcal. **So until #1008 lands the gain is small:** mostly the sandwich at $8.00 in place of a dish at $2.49 to $4.25. The apple days come from runs whose list named the store. #1008 opens the store for everybody. If it lands first, the apple days arrive with it.

## 7. How we see whether it worked

Free runs, no model, no keys: Market Town, three days, the list that names the store, same seeds before and after on one revision. First the chance bounds on two sets of seeds, as in #1066. A difference inside them is reported as none.

| Read | Expected if the cause is right |
| --- | --- |
| units bought under 200 kcal while something more filling was offered and affordable | none; otherwise the rule is not in force |
| most purchases by one person in one day | from dozens to a few |
| walks to a shop, each person (`walks`) | down |

**Harm, read beside it and decided before the run:** energy eaten a person and day must not fall outside the bounds, hours `very hungry` must not rise, hands full and food left uneaten, loaves sold out by hour, both shops still selling. Nobody may stand hungry in front of apples because the bread is gone: they then take the next most filling food.

## 8. Work

| Commit | Content | Test, and the fault it must catch |
| --- | --- | --- |
| C1 | `nourishing` in the view keeps the number; the four food entries order by it, then by the hash | T-GEN of §10, and in the reference town: bread before apple for buying, picking up and eating; the next one when bread is sold out or too dear; two equal foods by the hash, the same at any instant. Faults: the order turned; only `buy` ordered; an unaffordable food chosen |
| C2 | the free runs of §7, evidence | the table by the committed scripts |
| C3 | `ARC`, `MODULE_SPEC` §5.1, D-MT2-8's dated amendment, the ledger | the two document checks |

About 40 lines of code in one crate. No save break, no new record, no new word for anybody.

## 9. The operator's answer

**Q-FF-1** (the most filling food first): approved 2026-12-29, item 46. #1065's question, whether people read how filling a food is, is not answered by it.

## 10. Generic: the condition of the approval, point by point

| | |
| --- | --- |
| 1. Names | none. Foods are whatever kinds the person's own `needs` record lists; the bread and apples above are examples from one town |
| 2. Numbers | none is added. The order is by the number each food kind states about itself in its pack |
| 3. Kinds | anything that nourishes and is offered by an act the world's own list names (`choice.serves.food`). A new food pack needs no edit here |
| 4. Data | prices, energy and portions stay in the packs |
| 5. Proof | T-GEN: a made-up world with two foods of its own, other prices, and the more filling one second in every list. Person and shop have other names. It fails if a kind is named or if the order of the list decides |
| 6. No abstraction | no taste and no weighing of price: neither has a source or a user yet (§§3.2, 4) |
| 7. Changed by the condition | nothing |
