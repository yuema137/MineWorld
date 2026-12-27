# A hungry person remembers what they found in a shop (#962)

## DRAFT. Not frozen; nothing here is implemented

**Audit base:** `origin/main @ 68d6968f0` (#983 and #979 included). **Evidence date:** 2026-12-27. All figures are EXPLORATORY: one run per cell, no pre-registration.
**Closes when built:** #962 (gap G-MT2-5). **Then possible, under §8:** #1006 and its draft #1008.
**Builds on:** [`person-memory.md`](person-memory.md) (model of §3 frozen; pack `recollection`, `ARC-405`, #912), [`pr-mt2-drive-occasions.md`](pr-mt2-drive-occasions.md) (premises P1 to P6), `ARC-398`.
**Binding:** `ENGINEERING_RULES.md` §23 (E-1 to E-9); `CORE_CONCEPTS.md` §§4.6, 5.3, INV-4, INV-13; `ARC-43`.
**Decision record:** one new record, numbered when the design is frozen. `ARC-398` gets a note.

---

## 1. The design in short

1. When somebody enters an open shop, the world states to that person alone what is on sale there and at what price. They remember it in the memory every person already has (`recollection`). `drive` keeps nothing itself.
2. A hungry `drive` person does not walk to a shop where, **as far as they know**, nothing would feed them that they could pay for.
3. What they saw stops counting when the world gives them a reason to look again: the shop opens again, the time comes at which the shop says new goods arrive, or they have enough money for something they saw.
4. If no shop is left, food leads nowhere for now. They do the next thing they want, or stay. They are still hungry, and every record of hunger still says so.
5. No walk is counted, limited or forbidden, and no waiting time is chosen.

The smallest version is one small new System Pack, one new condition in `drive`, and no change to `economy`'s state, to any existing save or to a world that does not list the new pack.

## 2. The problem

`drive` decides from what it perceives now. In a shop with nothing for them, a hungry person walks to the next shop. There the first shop is again "an open shop that sells food", because nobody remembers what they found. The walk takes about 20 seconds, so it repeats.

Market Town, seed 7, two days, Erin and Felix on `drive`, the others on `rule`, on #983. "Old list" is the present default (`cafe`, `grocery`), which never reaches the store. "New list" is that of #1008 (`cafe`, `shop`).

| Case | Walks, old list (Erin / Felix) | New list | Meals, old | Meals, new |
| --- | --- | --- | --- | --- |
| town as it is | 4 / 7 | 6 / 3 | 5 / 7 | 4 / 5 |
| hands full | 13 / 5 | 9 / 5 | 7 / 3 | 5 / 4 |
| café sold out | 5 / 5 | 7 / 7 | 0 / 3 | 4 / 5 |
| one cent | 6 / 6 | **3,526** / 5 | 1 / 5 | 1 / 5 |
| one dollar | 6 / 6 | **3,370** / 5 | 1 / 5 | 1 / 5 |
| both sold out | 5 / 6 | **3,424 / 3,555** | 0 / 0 | 0 / 0 |

The old list is no better, only quieter: in the last four cases Erin stands 19.0 of 48 hours in the café, for the same reason.

## 3. What exists already

| Piece | State | Use here |
| --- | --- | --- |
| `recollection` (#912) | merged; rows *subject, slot, key, value* with when and which fact; held 30 days or longer; shown to the holder only; in every snapshot. **No world may list it** until gate T-11 and G-PM-8 are settled (`person-memory.md` §11) | the memory itself, unchanged |
| `economy.price-at` | taught by a sale or a new price that somebody perceived. **Not** by looking at a shelf | not enough: a silent shelf teaches nothing, and an old price says nothing about today's stock |
| MA-2b (planned in `person-memory.md` §§3.3, 4, no design yet) | a fact `goods-seen` on entering a shop; `rule` people shop by it; `employment` and `presence` teach | **this design takes `goods-seen` out of MA-2b and builds it first** (§4.2) |
| MA-1 (planned) | which acts a language model chose itself, and its exact words | **no overlap.** MA-1 is the language model's own store; nothing here touches it |
| The shop's sign | posted hours, known to everybody; their next change is already an occasion to think (`next_hours_change`) | the reason to look again |
| `shop-stock` | tells every Controller the stock of every shop | `drive` reads only its `open` sign, and stays so (red team C1, E-9) |

**The border with MA-2b.** After this PR, MA-2b keeps: `rule` people shopping by what they saw, hiding far shelves from them, `hours-of`, and what `employment` and `presence` teach. It reuses `goods-seen` and both slots.

## 4. Decisions

### 4.1 D-DS-1 · Who remembers

The person, in `recollection`. Options:

| Option | Verdict |
| --- | --- |
| **A. `recollection` holds it** | **chosen.** It survives a restart and a change of Controller, is in the replay, and every Controller can use it |
| B. `drive` holds it in its own process | declined. The rulings Q-MA-8 and Q-12 allow a Controller only what it can rebuild from its own Observations on replay, and never a store. No host replays them to `drive`, so a resumed run would differ from one that ran through |
| C. `economy` keeps "shops this person found empty" | declined by `ARC-405`, option (d): a small memory in every pack |
| D. `drive` reads the stock of far shops | declined: it would know what the person cannot (E-9) |

### 4.2 D-DS-2 · What the person perceives: `goods-seen`

A new optional System Pack, working name `shelves`, states one fact to one person:

```text
goods-seen { place, on_sale: [(item, price)], more: n }        audience: that person only
```

- **When:** a person enters a shop that is open; and, for each person inside an open shop, when the set of kinds on sale or a price there changes (the last one is sold, goods are put on the shelf, a new price).
- **What:** the kinds this person could buy there if they had the money and a free hand, at the price they would be asked. A keeper, who may not buy in their own shop, is told none, as `shop-stock` does today. At most 32 kinds in item order; `more` says how many were left out.
- **It prompts no new thought on entering**, since the arrival already does. A change of the shelf while somebody stands there does prompt one, because they perceive it. Whether a sleeper perceives it is `presence`'s rule, as for every fact (known gap G-29).

It teaches two slots:

| Slot | Row | Meaning |
| --- | --- | --- |
| `shelves.looked-at` | (shop) = `more` | I looked at this shop's shelf. The row's newest fact is the last look |
| `shelves.on-sale-at` | (item, shop) = price | I saw this on sale there |

**How "not there" is remembered.** A thing that is missing states nothing, so its old row stays. It counts only if its newest fact is the same fact as that of `looked-at`: "at my last look it was there". An older row says "it was there once", and that is true as well. No row is ever false, as `ARC-405` requires.

**Why a pack of its own, and not `economy` as MA-2b's sketch says.** The composition in a save is compared declaration by declaration (`kernel/src/world.rs`, `check_composition`). If `economy` heard arrivals and stated a new fact, its declaration would change, and **every existing save of a world with `economy` would be refused**. A separate pack leaves them alone, needs no world setting to switch it on, and is removed by not listing it (E-7). `economy` only offers one read function for "what is on sale here for this person", so the price is worked out in one place. This changes the frozen model's §3.9 (where `stock_known` switches `goods-seen` on) and the slot's name in §3.3; both need the lead's agreement and a dated note there.

**A gap this closes (found by reading the code, not by a run).** `items-produced` is heard only by the employer (`inventory/src/admit.rs`, `produce`). So when a shift ends and food reaches the shelf, a hungry person who stands in the shop is offered it but not asked again until something else happens. `ARC-398`'s premise P3 says this cannot be. The first commit tests it.

### 4.3 D-DS-3 · When it stops counting

What a person saw is remembered for 30 days or more. How long they **act** on it is another question. It ends with an event in their world:

| Event | How the person knows | Exact instant |
| --- | --- | --- |
| the shop opens again | its posted hours | published today |
| new goods are due | **new:** the shop's sign may say when, for instance "new goods at 14:00" | published by `shelves` |
| they have more money | their own purse | the fact of the payment |
| they see the shelf again, for whatever reason | `goods-seen` | the fact |

- `shelves` tells each person, for each shop, the last of these posted instants (`since`). It is public knowledge, worked out from the sign and never from the stock.
- A shop that never closes and posts no goods time counts as opening at 00:00. This is a convention: hours and shifts repeat daily in this world. A world that wants something else writes a goods time.
- The sign is authored, so it can be wrong. If Alice leaves early, someone comes at 14:00 for nothing, sees that, and knows it.

**Why the goods time is needed.** In Market Town the food reaches the shelf when a shift ends: at 14:00 in the café, at 13:00 in the store. With the opening alone, somebody who looks at 07:00 and finds nothing would look again only the next morning, before the next delivery. They could stay hungry for days beside a full shelf. That would be an artefact as bad as the endless walk.

**Options not taken.**

| Option | Why not now |
| --- | --- |
| "try again after N hours" | a waiting time we chose; the same for a kiosk and a bakery |
| learn each shop's rhythm from one's own visits, as hummingbirds do (§5) | the best model of a person, but it needs a history of visits; the memory keeps one step back. A later version, and it would replace the goods time |
| forget faster (a short `held_days`) | the person would also lose the price for every other use, and the number would again be ours |

### 4.4 D-DS-4 · What `drive` does with it

`drive`'s view gets one set, `nothing_for_me`: the shops of which **all** of this is true:

1. I looked at the shelf, and not before `since`;
2. `more` is 0, so I saw all of it;
3. nothing I saw at that look both nourishes me and costs no more than I have.

In a list that holds `buy`, a `walk-to` entry does not match a place in this set. That holds in all three places where the entry is asked: where to go, whether I am already where it leads, and whether my present walk serves this want. In other lists nothing changes: the café is still a place to find company.

- **It is the same kind of condition as "the shop is open".** The person does not go because they know something, not because a rule tells them not to.
- The rule "a weaker want does not walk me away from here" (#983) stays, and no longer holds in a shop of this set. So the 19 hours in the café end too.
- With hands full, #983 applies as before. `goods-seen` ignores full hands, so the two never contradict each other.
- The view holds no instant, price or amount, only the set. The set changes only with a fact the person perceives or at a published instant, so premises P2 and P3 hold and the rhythm of asking still changes nothing.
- There is no new parameter in `drive`. Without `shelves` and `recollection` the set is empty and every decision is as today.

### 4.5 D-DS-5 · What a person does when nothing can be had

The list for food offers nothing, so the next want is served: company, being alone, sleep. If there is none, the person stays where they are. When a reason of §4.3 comes, they are asked again and go.

**They stay visible as hungry.** Hunger and its bands belong to `needs` and `motivation`; nothing here writes them. `mineworld run` gets one more line beside `walks`:

```text
no food    hours a day hungry with no shop that could help, as far as they knew: erin 9.5, felix 0.0
```

It counts the hours at a food band from which the person acts, while every open shop their list reaches is in the set. A study of poverty reads this line; `walks` alone would no longer show anything.

### 4.6 D-DS-6 · That this is no patch (§23.5)

| Part | Class | Why |
| --- | --- | --- |
| `goods-seen`, both slots, the goods time on the sign | (b) perceivable information | plain description of what the person sees or can read; the same for every Controller |
| not walking to a shop in the set | family M, a condition of `drive`'s policy | follows from what is remembered; names no number and no limit |
| 30 days | `recollection`'s own ruled parameter | unchanged, and it decides nothing here |

The test: take the memory away and the walking is back; put bread on the shelf where the person sees it and they buy it. No rule mentions walking too often.

## 5. How others do it

| Model | What it does | What we take |
| --- | --- | --- |
| **Needs-based agents (The Sims).** Zubek, *Needs-Based AI*, in *Game Programming Gems 8* ([author's draft](https://robert.zubek.net/publications/Needs-based-AI-draft.pdf), passages read) | Objects advertise what they would give; the agent takes the best offer. On an object that advertises food and gives none: the agent "would again likely pick, and then again, and again", and such "action loops ... are very difficult to tune" | **This is our defect, described exactly.** A sign "open, sells food" is an advertisement that can be false. The model has no memory for it; the cure is to let the person learn that it was false |
| **Foraging with memory of emptied patches.** Bracis, Gurarie, Van Moorter & Goodwin 2015, *PLoS ONE* 10:e0136057 ([full text](https://pmc.ncbi.nlm.nih.gov/articles/PMC4542208/), read) | Two memories: a slow one draws the animal to good places, a fast one repels it from places it has just emptied. In the best runs "the rate of forgetting ... tracked the rate of environmental change (the regeneration rate)" | Two parts: that a shop sells food (its public tag, lasting) and that it is empty now (short). The second should end **when the shelf is refilled**, not after a chosen time |
| **Capuchin monkeys.** Janson 2019, *Front. Ecol. Evol.* 7:125 ([full text](https://www.frontiersin.org/journals/ecology-and-evolution/articles/10.3389/fevo.2019.00125/full), read) | Choices in a field experiment fitted a model with elapsed time since the last visit best; it pays "primarily due to the fact that resources renew" | The same direction |
| **Hummingbirds.** Henderson, Hurly, Bateson & Healy 2006, *Curr. Biol.* 16:512 (summary only; the paper could not be opened) | Birds came back sooner to flowers refilled after 10 minutes than to those refilled after 20 | People could learn each shop's rhythm. Left for later (§4.3) |
| **BDI agents.** Meneguzzi & De Silva 2015, *Knowl. Eng. Rev.* 30:1 ([survey](https://doi.org/10.1017/S0269888913000337), passages read) | A failed plan makes a classic agent conclude "that the goal ... is not achievable"; JACK and Jason try other plans "until none of them achieve the goal". A plan is considered only while its context condition holds in the agent's **beliefs** | The food list is such a set of plans. What was missing is a belief for the condition. When none is left, the goal waits and the agent does something else |

**Reuse.** No library is adopted: the memory exists, and what is missing is one fact and one condition.

## 6. Cost, saves, language-model people, determinism

- **Facts:** one `goods-seen` for each visit to an open shop, and one for each person inside when the shelf changes. `person-memory.md` §3.3 counted 0.4 to 0.8 shop visits a person and day. Against it, one endless walker made 57,452 `arrived` facts in two days (#962).
- **Rows:** at most one for each kind and shop, and one for each shop: about 15 in Market Town, of 128. In a large town the limit could matter; then the most crowded slot gives up its oldest rows, and a person looks again in a shop they had forgotten.
- **Saves:** no existing save is refused and no format changes. Adding the pack to a world changes that world's composition, so its older saves are refused by name, as for any added pack.
- **A restart** changes nothing: the rows are in the snapshot, and the set is worked out again from the rows, the sign and the purse.
- **Language-model people:** in a world without `shelves`, their page is the same to the byte. In a world **with** it, they perceive the same fact and hold the same rows as everybody (E-8), so their page changes. The home files `goods-seen` as ambient, as `person-memory.md` §3.3 says. **A paid study does not list the pack unless its registration says so.**
- **Determinism:** no draw and no clock. Ties are broken by the same hash as today.

## 7. The PR

**Order of commits:** (1) the test for the gap of §4.2 and the pack with `goods-seen` and its two slots; (2) the sign's goods time and its published instant; (3) the set and the condition in `drive`; (4) the `no food` line, documents, the six cases.

**Files:** new `systems/shelves/`; one read function in `systems/economy`; registration in `systems/installed`; `cognition/drive/src/{view,door,choice}.rs`; `tools/cli/src/run.rs`; `docs/MODULE_SPEC.md`, `ARC-398` (note), the new record, dated notes in `person-memory.md` §§3.3, 3.9, 4.

**Configuration:** `configure/shelves.yaml`, `goods_at: { <organization>: ["14:00"] }`, optional. A test compares the test town's times with the shifts that make the goods.

| Test | Proves | Mutant that must fail it |
| --- | --- | --- |
| T-1 | entering an empty shop, a full one, one with 33 kinds, a closed one, one's own: the fact is as §4.2 says, and only the visitor hears it | the audience is the place |
| T-2 | somebody in the shop when a shift's goods arrive is asked at once and buys | the change states no fact |
| T-3 | bread seen at noon and gone at one o'clock is known as gone, and its old row is still held | the row counts without the "same look" condition |
| T-4 | whenever a `drive` person is in an open shop they have looked at, the set says the same as the offers there, unless their hands are full | prices compared without the shop's adjustment |
| T-5 | **goes back when something has changed**, four runs: the shop opens the next morning; the goods time comes; money arrives that is enough; a cheaper thing is put out while they stand there for company. In each they go or buy, and eat | each reason removed in turn |
| T-6 | **does not go back when nothing has changed**: too little money arrives; another shop opens; an hour passes | the set is emptied by any payment |
| T-7 | hungry in the café with nothing for them: they go home to sleep, come for company, and the walk counts as one for company | the condition missing in one of its three places |
| T-8 | same facts at every rhythm of asking (the exactness test of MT-2, with the pack); same bytes after a kill and resume between the look and the next decision | the set kept in the process |
| T-9 | a world without the pack: same facts, prompts and golden files as before | — |

**Acceptance: the six cases of §2 again**, new list, with `recollection` and `shelves` added to a **test copy** of Market Town; seeds 7, 8 and 9, two days, `walks` and `no food` printed.

1. **No walk without a reason.** For every walk to a shop that served hunger, worked out from the save with no code of `drive`: the person had not looked there since the sign's last instant, or knew of something there they could pay for. Violations: 0 in all 18 runs. This is the gate. It is not a limit on walks.
2. **Expected, not required:** a sold-out or too dear shop is visited for food once for each posted instant, so at most about five times in two days, and all walks of a person stay in the tens. Anything else is explained before the PR is ready.
3. **Nobody eats less:** meals in the first three cases, mean over the seeds, not below the same runs without the packs by more than their spread between seeds. Otherwise the result is reported as a loss.
4. **The poor stay visible:** in the last three cases Erin's `no food` hours are above 0. Her hours at the highest hunger band are printed beside those of the same run without the packs.
5. Everybody on `drive`, and all on `rule`, once each: reported.

**Stop and come back if** a System would have to read `recollection`; if premise P3 cannot be kept; or if existing saves would be refused after all.

## 8. What this does not do

- **It does not repair worlds without the packs.** There `drive` walks on as today. So #1008 becomes safe only for worlds that list both; in Market Town as shipped, its new default would still walk. `run` prints a warning when `drive` buys food in a world without them. When Market Town itself lists them is a separate decision, with new golden files.
- **It waits for a ruling that is already with the operator:** no world may list `recollection` before its size limit (T-11) and G-PM-8 are settled. Code and tests can be built before; no study can use it.
- **Left out of this version:** asking somebody for food or money, buying on credit, selling one's things, eating at a friend's, picking food up (#936); hearing from others that a shop is empty; announced sales (`prices-adjusted`); learning a shop's rhythm; `rule` people (MA-2b); a wording of the goods time for language-model people.
- **A known simplification:** what somebody saw stops counting as a whole. A person with one cent looks again after every opening and goods time, although prices rarely fall. That is a few walks a day. They err on the side of looking.

## 9. Questions for the operator

| ID | Question | Recommendation |
| --- | --- | --- |
| Q-DS-1 | When somebody has found a shop empty or too expensive, when should they try again? | **When the shop opens again, when the time comes at which it says new goods arrive, or when they have enough money for what they saw.** Towns can then write "new goods at 14:00" on a shop's sign, and everybody can read it. Without that sign, people who look in the morning would miss what arrives at noon |
| Q-DS-2 | When no shop can feed them, what should a hungry person do? | **Go on with their day and stay hungry, and the report says for how many hours.** Asking others for food or money is a real answer too, and deserves a design of its own |

## 10. Ledger (live)

| Item | State |
| --- | --- |
| Draft | [x] 2026-12-27 |
| Agreement with the lane of MA-2b on §§3, 4.2 | [ ] |
| Red-team review | [ ] |
| Operator's rulings Q-DS-1, Q-DS-2 | [ ] |
| Freeze | [ ] |
