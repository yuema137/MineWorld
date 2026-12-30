# A hungry person remembers what they found in a shop (#962)

## DESIGN FROZEN (operator approved 2026-12-29, item 28)

The operator's words, about every item of the progress page: "全部同意", and "方向基本都同意，但是要注意generic 不要hardcode".
Approved as recommended: a hungry person who found nothing in a shop looks there again when it opens again, when its sign says that new goods arrive, or when they have enough money for what they saw (28a); if no shop is left they live on hungry, and the report says for how many hours (28b); saves are refused once, together with the next such change (28c).
**Earlier rulings this changes:** `person-memory.md` §3.9 ("This setting alone switches `goods-seen` on"), by the note of §4.2, which this approval includes and which now stands there; D-MT2-8 and the shop filter of [`pr-mt2-drive-occasions.md`](pr-mt2-drive-occasions.md), by one more condition.
Scope, invariants and acceptance are frozen. How the condition "generic, nothing hardcoded" is met stands in the section *Generic*.

**Audit base:** `origin/main @ 68d6968f0` (#983 and #979 included). **Evidence date:** 2026-12-27. All figures are EXPLORATORY: one run per cell, no pre-registration.
**Revision:** 4, 2026-12-29: frozen; how many kinds a look states is a parameter (§4.2), §11 added.
**Closes when built:** #962 (gap G-MT2-5), for worlds that use it. **Then possible, under §8:** #1006 and its draft #1008.
**Builds on:** [`person-memory.md`](person-memory.md) (model of §3 frozen; pack `recollection`, `ARC-405`, #912), [`pr-mt2-drive-occasions.md`](pr-mt2-drive-occasions.md) (premises P1 to P6), `ARC-398`.
**Binding:** `ENGINEERING_RULES.md` §23 (E-1 to E-9); `CORE_CONCEPTS.md` §§4.6, 5.3, INV-4, INV-13; `ARC-43`.
**Decision record:** one new record, numbered when it is built. `ARC-398` gets a note.

---

## 1. The design in short

1. When somebody enters an open shop, the world states to that person alone what is on sale there and at what price. They remember it in the memory every person already has (`recollection`). `drive` keeps nothing itself.
2. A hungry `drive` person does not walk to a shop where, **as far as they know since its sign last gave a reason to look**, nothing would feed them that they could pay for.
3. They look again when the shop opens again, when its sign says new goods arrive, or when they have enough money for something they saw.
4. If no shop is left, food leads nowhere for now. They do the next thing they want, or stay. They are still hungry, and every record of hunger still says so.
5. No walk is counted, limited or forbidden, and no waiting time is chosen.

It is the first slice of MA-2b, in `economy`, behind a switch that is off by default: one fact, two slots of memory, a time on a shop's sign that everybody can read, and one condition in `drive`. It costs one save break for worlds with `economy`.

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
| `recollection` (#912) | merged; rows *subject, slot, key, value* with when and which fact; held 30 days or longer; disclosed to the holder only; in every snapshot. **No world may list it** until gate T-11 and G-PM-8 are settled (`person-memory.md` §11) | the memory itself, unchanged |
| `economy.price-at` | taught by a sale or a new price that somebody perceived. **Not** by looking at a shelf | not enough: a silent or empty shelf teaches nothing |
| MA-2b (planned in `person-memory.md` §§3.3, 4, no design yet) | a fact `goods-seen` on entering a shop; `rule` people shop by it; `employment` and `presence` teach | **this design is its first slice** |
| MA-1 (planned) | which acts a language model chose itself, and its exact words | **no overlap.** MA-1 is the language model's own store |
| The shop's sign | posted hours, known to everybody; their next change is already an occasion to think (`next_hours_change`) | the reason to look again |
| `shop-stock` | tells every Controller the stock of every shop | `drive` reads only its sign, and stays so (red team C1, E-9) |

**What stays for the rest of MA-2b:** `rule` people shopping by what they saw, hiding far shelves (`stock_known: where-seen`), `hours-of`, and what `employment` and `presence` teach.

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

`economy` states one new fact, to one person:

```text
goods-seen { place, on_sale: [(item, price)], more: n }        audience: that person only
```

- **When:** a person enters a shop that is open; and, for each person inside an open shop, when the set of kinds on sale or a price there changes (the last one is sold, goods are put on the shelf, a new price). Whether a sleeper perceives it is `presence`'s rule, as for every fact (known gap G-29).
- **What:** the kinds this person could buy there if they had the money and a free hand, at the price they would be asked. A keeper, who may not buy in their own shop, is told none, as `shop-stock` does today. At most `goods_seen_kinds` kinds in item order (default 32); `more` says how many were left out.
- **Entering prompts no second thought**, since the arrival already does. For `drive` a change of the shelf does prompt one, as every perceived fact.
- **Words:** `economy` words it ("On sale here: bread for $2.67, apple for $0.79."). It goes into `LEFT_OUT` of `controller/told.py` (#960), so a change of a shelf does not make every language-model person in the shop think, and the memory home files it as ambient.

It teaches two slots:

| Slot | Row | Meaning |
| --- | --- | --- |
| `economy.looked-at` | (shop) = **how many kinds** were on sale at this look, those in `more` included | my last look at this shelf |
| `economy.on-sale-at` | (item, shop) = price | I saw this on sale there |

A thing that is missing states nothing, so its old row stays. A row belongs to the last look when its newest fact is the same fact as that of `looked-at`. An older row says "it was there once", which stays true.

**A forgotten row must not make a full shop look empty (M1).** When a person holds more rows than `rows_max`, the most crowded slot gives up its oldest, and that is `on-sale-at`. So a look counts as complete only while the person holds **as many rows of that look as `looked-at` says there were**. If one is missing, or was never listed, they know that they do not know, and they go and look. An empty shelf is complete with zero rows.
The other side of this: a shop with more than `goods_seen_kinds` kinds is never ruled out, and with a very small `rows_max` people may walk again as in #962. Both err towards going. The largest shop today sells six kinds, and `walks` shows it.

**The switch.** `configure/economy.yaml` gains `goods_seen: on | off`, default `off`, and `goods_seen_kinds`, 1 to 63, default 32 (63, because one fact teaches at most 64 rows, `LESSONS_MAX` of `recollection`, and a look teaches one row for each kind and one for `looked-at`; a test ties the bound to that constant. The source of the 32: `person-memory.md` §3.3, authored; the largest bundled shop sells six). Off: no fact, no new field anywhere, the same facts and prompts as today. On without `recollection` in the world: refused by the loader, since nobody could keep it.

**The save break.** `economy` must hear arrivals and state a new fact, so its declaration changes and its version goes from 7 to 8. Every save of a world with `economy` made before is then refused once, by name (`kernel/src/world.rs`, `check_composition`). It is merged **in the one save window**, together with the other changes that break saves, and never between the arms of a study. A pack of its own would have spared these saves, and was declined: two owners for one shelf, for good (review of 2026-12-27, M5).

**The note this needs in `person-memory.md` §3.9**, which is frozen. Approved with item 28c, and added there:

> *Note (date):* `goods-seen` has a switch of its own, `goods_seen: on | off`, default `off`, so that it can be used before `rule` people shop by what they saw. `stock_known: where-seen` requires it to be on. "This setting alone switches `goods-seen` on" no longer holds. The owner, `economy`, and the names of the slots stay; `looked-at` is added.

### 4.3 D-DS-3 · When it stops counting

What a person saw is remembered for 30 days or more. How long they **act** on it is another question. It ends with something they can know:

| Event | How the person knows | Exact instant |
| --- | --- | --- |
| the shop opens again | its posted hours | published today |
| new goods are due | **new:** the shop's sign says "new goods at 14:00" | published by `economy`, beside the hours |
| they have enough money for something they saw | their own purse and their own memory | the fact of the payment |
| they see the shelf again, for whatever reason | `goods-seen` | the fact |

**The goods time is a sign everybody can read (M4).** It is authored where the hours are:

```yaml
# organizations/cafe-company.yaml
economy: { shop: { at: cafe, hours: [{ from: "05:30", until: "22:00" }], goods_at: ["14:00"] } }
```

- `economy` discloses what the sign **says**, the hours and the goods times, to every Controller, and words it once: "Open 05:30 to 22:00. New goods at 14:00." A language-model person reads the sentence at the shop and at its door. Today they are shown no opening hours at all; the door sign planned in FR-2 uses the same words. All of it only where `goods_seen` is on.
- It never says what is on the shelf.
- **"No new goods are expected."** A shop that no shift fills writes `goods_at: []`, and its sign says so in these words. A person who found nothing there goes back only for money, for the next opening if it has one, or when they see the shelf again (N1).
- **It is checked, a missing time too** (N2). In every world with `goods_seen: on`, `mineworld validate` compares **every** shop with the ends of the shifts that make goods for its organization. It refuses a time that is no shift's end, a shift's end that the sign leaves out, and a shop filled by a shift whose sign says nothing or `[]`. A world that wants a wrong sign writes `sign_may_be_wrong: true` at that shop. The check stands in the command, because `economy` does not know `employment`. `run` does not call `validate`; it prints one line for each shop whose sign and shifts differ, also where the wrong sign is declared.
- A true sign can still disappoint: if Alice leaves early, less arrives. Whoever comes sees that, and knows it.

**A shop that says nothing about when to look again is refused (M3).** With `goods_seen: on`, the loader refuses a shop that never closes and does not write `goods_at`. Having no hours is the default, so many authors will meet this. The message names the shop and both ways out: "write `hours`, or write `goods_at`: the times at which new goods arrive, or `[]` if none do." An earlier draft let such a shop "open at 00:00"; no sign says that, so it would have been a clock trigger. I chose the refusal over a setting of `drive` ("I look again after a day"), because that would be the waiting time this design avoids.

**Why the goods time is needed.** In Market Town the food reaches the shelf when a shift ends: at 14:00 in the café, at 13:00 in the store. With the opening alone, somebody who looks at 07:00 and finds nothing would look again only the next morning. They could stay hungry for days beside a full shelf.

**Options not taken.**

| Option | Why not now |
| --- | --- |
| "try again after N hours" | a waiting time we chose; the same for a kiosk and a bakery |
| learn each shop's rhythm from one's own visits, as hummingbirds do (§5) | the best model of a person, but it needs a history of visits; the memory keeps one step back. A later version, and it would replace the goods time |
| forget faster (a short `held_days`) | the person would also lose the price for every other use, and the number would again be ours |

### 4.4 D-DS-4 · What `drive` does with it

`drive`'s view gets one set, `nothing_for_me`: the shops of which **all** of this is true:

1. I hold a complete look at the shelf (§4.2);
2. no opening and no goods time on its sign has passed since that look;
3. nothing I saw at that look both nourishes me and costs no more than I have.

In a list that holds `buy`, a `walk-to` entry does not match a place in this set. That holds in all three places where the entry is asked: where to go, whether I am already where it leads, and whether my present walk serves this want. In other lists nothing changes: the café is still a place to find company.

- **It is the same kind of condition as "the shop is open".** The person does not go because of what they saw, not because a rule tells them not to.
- The rule "a weaker want does not walk me away from here" (#983) stays, and no longer holds in a shop of this set. So the 19 hours in the café end too.
- With hands full, #983 applies as before. `goods-seen` ignores full hands, so the two never contradict each other.
- **`drive` works out point 2 itself**, from the sign, the time of the look and the time now. The view keeps only the set: no instant, price or amount. One function in `view.rs` may read the instant for this, and the test that forbids it everywhere else (T-11 of MT-2) names that function. The set changes only with a fact the person perceives or at an instant `economy` publishes, so P2 and P3 hold and the rhythm of asking still changes nothing.
- No new parameter in `drive`. Where `goods_seen` is off the set is empty and every decision is as today.

### 4.5 D-DS-5 · What a person does when nothing can be had

The list for food offers nothing, so the next want is served: company, being alone, sleep. If there is none, the person stays where they are. When a reason of §4.3 comes, they are asked again and go.

**They stay visible as hungry.** Hunger and its bands belong to `needs` and `motivation`; nothing here writes them. `mineworld run` gets one more line beside `walks`, whose exact form may still change:

```text
no food    hours a day hungry with no shop that could help, as far as they knew: erin 9.5, felix 0.0
```

It counts the hours at a food band from which the person acts, while every open shop their list reaches is in the set. A study of poverty reads this line; `walks` alone would no longer show anything.

### 4.6 D-DS-6 · That this is no patch (§23.5)

| Part | Class | Why |
| --- | --- | --- |
| `goods-seen`, both slots, the goods time on the sign | (b) perceivable information | plain description of what the person sees or can read. **The same facts and rows for every Controller, but the rows have no words for a language model until G-PM-8 is settled** (below). The sign: `drive` reads every shop's from anywhere, a language-model person only at the shop and its door |
| not walking to a shop in the set | family M, a condition of `drive`'s policy | follows from what is remembered; names no number and no limit. Other Controllers may do otherwise |
| 30 days | `recollection`'s own ruled parameter | unchanged, and it decides nothing here |

The test: take the memory away and the walking is back; put bread on the shelf where the person sees it and they buy it. No rule mentions walking too often.

**What is not equal yet, and what follows (N3).** A language model reads words, so a row without words is withheld from it in effect. In the shop it reads the shelf; elsewhere `drive` knows what it saw and a language-model person is not reminded. Therefore:

- **Until both the rows and the sign have words everywhere, no study compares `drive` people with language-model people while the switch is on.** `run` prints this when a language-model person is in such a world.
- Settling G-PM-8 includes these words. One line for each shop is enough: "Corner Store, today 12:10: bread $2.67, apple $0.79.", about 250 bytes for Market Town's three shops, or only what the last look found, about 60 bytes a shop: "At the café, today 12:10: nothing on sale." (Estimates of the red team.)

## 5. How others do it

| Model | What it does | What we take |
| --- | --- | --- |
| **Needs-based agents (The Sims).** Zubek, *Needs-Based AI*, in *Game Programming Gems 8* ([author's draft](https://robert.zubek.net/publications/Needs-based-AI-draft.pdf), passages read) | Objects advertise what they would give; the agent takes the best offer. On an object that advertises food and gives none: the agent "would again likely pick, and then again, and again", and such "action loops ... are very difficult to tune" | **This is our defect, described exactly.** A sign "open, sells food" is an advertisement that can be false. The model has no memory for it; the cure is to let the person learn that it was false |
| **Foraging with memory of emptied patches.** Bracis, Gurarie, Van Moorter & Goodwin 2015, *PLoS ONE* 10:e0136057 ([full text](https://pmc.ncbi.nlm.nih.gov/articles/PMC4542208/), read) | Two memories: a slow one draws the animal to good places, a fast one repels it from places it has just emptied. In the best runs "the rate of forgetting ... tracked the rate of environmental change (the regeneration rate)" | Two parts: that a shop sells food (its public tag, lasting) and that it is empty now (short). The second should end **when the shelf is refilled**, not after a chosen time |
| **Capuchin monkeys.** Janson 2019, *Front. Ecol. Evol.* 7:125 ([full text](https://www.frontiersin.org/journals/ecology-and-evolution/articles/10.3389/fevo.2019.00125/full), read) | Choices in a field experiment fitted a model with elapsed time since the last visit best; it pays "primarily due to the fact that resources renew" | The same direction |
| **Hummingbirds.** Henderson, Hurly, Bateson & Healy 2006, *Curr. Biol.* 16:512 (summary only; the paper could not be opened) | Birds came back sooner to flowers refilled after 10 minutes than to those refilled after 20 | People could learn each shop's rhythm. Left for later (§4.3) |
| **BDI agents.** Meneguzzi & De Silva 2015, *Knowl. Eng. Rev.* 30:1 ([survey](https://doi.org/10.1017/S0269888913000337), passages read) | A failed plan makes a classic agent conclude "that the goal ... is not achievable"; JACK and Jason try other plans "until none of them achieve the goal". A plan is considered only while its context condition holds in the agent's **beliefs** | The food list is such a set of plans. What was missing is a belief for the condition. When none is left, the goal waits and the agent does something else |

**Reuse.** No library is adopted: the memory exists, and what is missing is one fact and one condition.

## 6. Cost, the page of 600 bytes, saves, language-model people, determinism

- **Facts:** one `goods-seen` for each visit to an open shop, and one for each person inside when the shelf changes. `person-memory.md` §3.3 counted 0.4 to 0.8 shop visits a person and day. Against it, one endless walker made 57,452 `arrived` facts in two days (#962).
- **Rows:** 14 in Market Town for somebody who has seen all three shops (11 kinds, 3 shops), of 128.
- **G-PM-8, the 600 bytes.** Worded, these 14 rows would take about 830 bytes (about 60 each, estimated from lines of the section's form), more than the whole section "What I did and know" holds. They are renewed at every visit and rank by age, so they would push out a rule in force even sooner than prices do today, and in a shop they would fill the 200 bytes kept for what is here, although the shelf is on the page already.
  **So in this slice both slots have no words, and a row without words is not shown on the page**: no byte of the 600 is used and G-PM-8 is not made worse. The rows are still held and disclosed for every Controller. The cost: away from the shop, a language-model person is not reminded what they saw there, while a `drive` person acts on it. How such rows are shown is decided when G-PM-8 is settled, with these rows counted; one line for each shop would need about 250 bytes, not 830 (§4.6).
- **Saves:** one break, §4.2. No change of format.
- **A restart** changes nothing: the rows are in the snapshot, and the set is worked out again from the rows, the sign and the purse.
- **Language-model people:** with `goods_seen` off their page is the same to the byte. With it on, they perceive `goods-seen` and read the sign, so their page changes. **A paid study leaves it off unless its registration says so.**
- **Determinism:** no draw. Ties are broken by the same hash as today.

## 7. The PR

**Not part of it:** the gap in `ARC-398` that this design's first draft named. Goods that arrive at a shift's end prompt nobody in the shop: in the test somebody starving bought 37 minutes after the food was there. #1011 has the failing test and the repair, for all worlds and built on its own. Where `goods_seen` is on, a change of the shelf is also a fact for everybody inside.

**Order of commits:** (1) `goods-seen`, its switch and two slots; (2) the goods time: sign, words, published instant, the check in `validate`; (3) the set and the condition in `drive`; (4) the `no food` line, documents, the acceptance runs.

**Files:** `systems/economy`; `cognition/drive/src/{view,door,choice}.rs`; `cognition/lm-controller/.../controller/told.py`; `tools/cli/src/run.rs` and the `validate` command; `docs/MODULE_SPEC.md`, `ARC-398` (note), the new record; in `person-memory.md` the note of §4.2, once approved.

| Test | Proves | Mutant that must fail it |
| --- | --- | --- |
| T-1 | entering an empty shop, a full one, one with one kind more than `goods_seen_kinds`, the same with the setting at its bound of 63, a closed one, one's own: the fact is as §4.2 says, and only the visitor hears it | the audience is the place |
| T-2 | somebody in the shop when goods arrive or the last one is sold is told, once | a change states no fact |
| T-3 | bread seen at noon and gone at one o'clock is known as gone, and its old row is still held | the row counts without the "same look" condition |
| T-4 | **`rows_max` small, bread in the shop, its row forgotten: the person goes** | complete without comparing the counts |
| T-5 | whenever a `drive` person is in an open shop, the set says the same as the offers there, unless their hands are full | prices compared without the shop's adjustment |
| T-6 | **goes back when something has changed**, four runs: the shop opens the next morning; the goods time comes; money arrives that is enough; a cheaper thing is put out while they stand there for company. In each they buy and eat | each reason removed in turn |
| T-7 | **does not go back when nothing has changed**: too little money arrives; another shop opens; an hour passes; midnight passes | the set is emptied by any payment; midnight counts |
| T-8 | hungry in the café with nothing for them: they go home to sleep, come for company, and the walk counts as one for company | the condition missing in one of its three places |
| T-9 | same facts at every rhythm of asking (the exactness test of MT-2, switch on); same bytes after a kill and resume between the look and the next decision | the set kept in the process |
| T-10 | the loader refuses a shop that never closes and does not write `goods_at`, naming both ways out, and the switch without `recollection`; it accepts `goods_at: []`, and somebody who found nothing there does not come back as time passes. `validate` refuses a time that is no shift's end, a shift's end left out, and no time or `[]` where a shift fills the shop; it runs over every bundled world with the switch on. `run` prints the difference | each check removed |
| T-11 | the sign's sentence stands on a language-model page and in `drive`'s Observation alike; `goods-seen` raises no language-model thought; no row of the two slots is on the page | the kind taken out of `LEFT_OUT` |
| T-12 | switch off: same facts, prompts and golden files as before | — |

### 7.1 Acceptance

Seven cases: the six of §2 with the new list, and **"sold out in the morning, refilled at the shift's end"** (both shelves empty at the start, both shifts as authored). A **test copy** of Market Town with `recollection` and the switch on; seeds 7, 8 and 9; two days; and the same runs with the switch off. With the repeat below that is 63 runs, no model.

**Everything below is worked out from other facts than `goods-seen`:** visits from arrivals and the posted hours; each shelf from what was stocked, made, sold and priced; each purse from payments; hunger from `needs`. The script shares no code with `economy` or `drive`.

A **walk for food** is a walk to a shop begun by somebody hungry enough to act. If they also wanted company, the walk could have been for that; such walks are counted apart. So that none is hidden there, all 21 switch-on runs are made once more with a company list that names no shop, and the gates must hold in those as well.

| Gate | Passes when |
| --- | --- |
| G-1 the fact is there | every visit to an open shop has at least one `goods-seen` for that visitor, with the shelf the script worked out |
| G-2 no walk for nothing | 0 walks for food to a shop that, at the person's last visit, had nothing for them that they could pay for, with no opening, no goods time and no sufficient payment since |
| G-3 no endless walk | walks for food by one person to one shop that then feed nobody: at most one for each posted instant of that shop, and one for each payment that made something they had seen affordable |
| G-4 people still go | in **every** seed: with one dollar Erin buys at the store; with the café sold out Erin buys at the store; with both refilled at the shift's end, Erin and Felix come back afterwards, buy and eat |
| G-5 nobody eats less | first three cases, meals of Erin and Felix in two days, switch on against off: a **loss** if the mean of the three seeds falls by 1 meal or more for either, or if somebody who ate now eats nothing. Two days hold 3 to 7 meals. The limit is chosen, before any run |
| G-6 the poor stay visible | in the last three cases of §2, `no food` is above 0 for Erin and agrees with the script |

G-3 is a check on the result, not a limit in the model. Everybody on `drive`, and everybody on `rule`, once each: reported. No gate or number changes after the first run.

**Stop and come back if** a System would have to read `recollection`; if premise P3 cannot be kept; or if a gate fails and only a limit on walks would repair it.

## 8. What this does not do

- **It does not repair worlds without it.** There `drive` walks on as today. So #1008 becomes safe only for worlds that have `recollection` and the switch on; in Market Town as shipped, its new default would still walk. `run` prints a warning when `drive` buys food in a world without them. When Market Town itself gets them is a separate decision, with new golden files.
- **Nobody can use it before two decisions:** the size limit of `recollection` (T-11) and how long people remember a rule in force (G-PM-8). Code and tests can be built before.
- **Left out of this version:** asking somebody for food or money, buying on credit, selling one's things, eating at a friend's, picking food up (#936); hearing from others that a shop is empty; announced sales (`prices-adjusted`); learning a shop's rhythm; `rule` people; showing remembered shelves to language-model people (§6).
- **A known simplification:** what somebody saw stops counting as a whole. A person with one cent looks again after every opening and goods time, although prices rarely fall. That is a few walks a day.

## 9. The operator's answers, 2026-12-29 (item 28)

| ID | Answer |
| --- | --- |
| Q-DS-1 (28a) | they look again when the shop opens again, when its sign says new goods arrive, or when they have enough money for what they saw. A sign is checked against the shifts; whoever builds a world keeps it true |
| Q-DS-2 (28b) | they go on with their day and stay hungry, and the report says for how many hours. Asking others for food or money comes later, as a design of its own |
| Q-DS-3 (28c) | saves with shops are refused once, together with the next change of that kind and never in the middle of a study; the note in `person-memory.md` §3.9 is approved |

**For now only rule-driven people act on this memory. People driven by a language model see the shelf in the shop, but are not reminded of it elsewhere until the memory page is settled.**

None of this can be used before the decisions on the memory's size limit and on how long people remember a rule in force.

## 10. Ledger (live)

| Item | State |
| --- | --- |
| Draft | [x] 2026-12-27 |
| Red-team review of the first draft | [x] 2026-12-27: right direction, not ready (M1 to M5) |
| Revision 2: M1 to M5, `LEFT_OUT`, G-PM-8 | [x] §§4.2, 4.3, 4.4, 6, 7 |
| Agreement with the lane of MA-2b on §§3, 4.2 | [ ] |
| Second red-team reading | [x] 2026-12-27: ready for the operator; N1 to N3 before the freeze |
| Revision 3: N1 to N3, the sentence and Q-DS-3 in §9 | [x] §§4.3, 4.6, 6, 7, 9 |
| Operator's rulings Q-DS-1 to Q-DS-3 | [x] 2026-12-29, item 28 |
| Freeze | [x] 2026-12-29, revision 4 |
| Found while building, 2026-12-29 | A look is also stated to people inside when the shop opens and when its sign's goods time comes. Without it somebody waiting inside an empty shop would never learn that nothing came, and would count as not knowing. The first look is one second after the world begins, when everybody is in place |
| Left as designed | `make-room` still counts every open shop as one that could feed the person, also one of the set |

## 11. Generic: the condition of the approval, point by point

| | |
| --- | --- |
| 1. Names | none. Shops, goods and people in this text are examples from one town. A shop is a place where something is on sale; food is what nourishes |
| 2. Numbers | `goods_seen_kinds` (kinds, 32) in `configure/economy.yaml`. The goods times stand at each shop. How long a row is held and how many a person holds are parameters of `recollection`. There is no waiting time and no limit on walks |
| 3. Kinds | any place that sells and any thing that nourishes, from any pack. One list in code names fact kinds: `LEFT_OUT` of `controller/told.py` (#960) gets `goods-seen`. That list exists; letting a pack declare such facts itself would be a contract of its own and is not proposed here |
| 4. Data | hours, goods times and what a shift makes stay in the World Pack |
| 5. Proof | T-GEN: a made-up world with two shops of other names, one that never closes and has goods times, one filled by nobody, other foods and prices, and `goods_seen_kinds: 2` with three kinds on sale. The person goes back at the authored time and not before, and the shop with three kinds is never ruled out. It fails if 32, 14:00 or a shop's key is written into the code |
| 6. No abstraction | no general "places that disappointed me": food is the only want with this fault today |
| 7. Changed by the condition | the 32 of the draft is a parameter now |
