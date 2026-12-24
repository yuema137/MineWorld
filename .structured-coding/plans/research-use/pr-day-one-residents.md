# PR D1: what a resident has and knows on day 1

**Lifecycle:** `DRAFT` (r1, 2026-12-24). Not frozen, not reviewed. Nothing is implemented. Four PRs (D1-a to D1-d), each with its own ledger here, and one finding (§8).
**Audit base:** `origin/main @ 70be0c839`. Open work read at: #871 `impl/mt2-drive-occasions`, #912 `feat/recollection`, #896 (KB-1 design), #921 (DA-1), RI-a (`impl/ri-a-initial-acquaintance`, in progress).
**Relates to:** `pr-large-towns.md` (I-LT-1, 3, 4; F-LT-5; G-LT-9), `pr-relationships-initial.md` (RI, frozen), `person-memory.md`, `pr-kb1-archive.md`; `ARC-37`, `75`, `281`, `282`, `360`, `363`, `388`.
**Binding:** `ENGINEERING_RULES.md` §23 (E-1, E-3, E-5, E-7, E-8, E-9); `CORE_CONCEPTS.md` INV-4, 13; `ENGINEERING_STANDARDS.md`.

---

## 1. Problem and outcome

In two exploratory three-day sessions of the generated 30-person town (seeds 101 and 102, language-model (LM) people), 13 of 60 person-sessions neither ate nor
spoke. In five sessions of Market Town, none of 55. Reading all 278 of their decisions points to causes in the world:

| What was missing | Evidence (two seeds; an explanation from reading, not a test) |
| --- | --- |
| Food | Nobody in the generated town starts with any. Their prompts say `Offers: none` while they are hungry at home |
| Knowledge of the town | 256 of 278 prompts name no place with food; far places read `somewhere (n)`. All 12 person-sessions (of the 60) that never learned a food shop's name ate nothing; 38 of the other 48 ate |
| Knowledge of housemates | People meet those they live with "on day 1", with 0 exchanges |
| A way to somebody in the same room | Pairs awake together at home but out of reach: 240, at a middle distance of 7.6 m. Talk reaches 3 m, and an LM person can choose to walk only to a *place* |

**Outcome.** On the first morning a resident has some food, knows their own town's public places by name and kind, knows the people they live with, and can walk up
to somebody they see. Nothing tells them to use any of it.

**Not promised.** That people then eat. One of the 13 stood on the main street, famished, with the shops' names in his prompt, and chose nothing. Knowing a
name may be necessary there; it was not enough.

## 2. The measure every slice is judged by

- **J-1 Valid without models.** It holds for `rule`, `motivated`, `drive`, a player and an outside agent. A world without the packs it uses stays valid and unchanged.
- **J-2 No reminder.** It is something a person has, perceives or knows. No prompt line says what to do with it (E-5), and no occasion to think is added for a wanted behaviour (E-4).
- **J-3 One rule for all towns.** Hand-made and generated towns pass the same check with the same numbers.
- **J-4 A free check.** Without a model, a tool names every resident who starts without food, or without a known place to get it.

## 3. Audit

| Question | Finding | Source |
| --- | --- | --- |
| Food at the start, generated town | 0 kcal for 30 of 30; no place holds goods | `tools/worldgen/town.py`: `_person` writes no `holdings` |
| Food at the start, Market Town | 0 kcal for 3 of 12 (Carol, Dev, Grace); under 1 320 kcal for 11 of 12 | `worlds/market-town/people/`, `items/` |
| Can a place hold stock? | Yes: `holdings:` on a place, unbounded, seen by everybody who perceives the place | `ARC-360` item 1; `MODULE_SPEC.md` §4.1 |
| Who can use food lying in a place? | `rule` and `motivated` pick it up. **`drive` cannot**: its food list is eat, drink, buy, walk to a shop. An LM person is offered `pick-up` and then needs a *second* decision to eat | `rule-controller/src/fetch.rs`; `cognition/drive/src/parameters.rs`, `serves.rs` (#871) |
| How much can a person hold? | Six items, all kinds together; an opened loaf counts as one | `inventory/src/admit.rs`; `ARC-375` |
| Does money differ between households? | Hardly: USD 10 000 of savings with a wage, 25 000 without | `town.py`, `WALLET_*` |
| Who knows a place's name and kind today? | Name: whoever stands in it or beside its doorway. Kind: the same, and with #871 every place in `ways` (operator, 2026-12-22: the kind, "not its name") | `ARC-363` item 3; `ARC-281` note |
| **Does the LM seat keep the kind once it knows the name?** | **No.** "A name always wins over a tag label": `store/shop/public` becomes `Larkfield Market`, and what it is disappears | `controller/situation.py`, `learn_from`, `_places` (#871) |
| Does `ways` cover a larger town? | At most 32 places, nearest by doors. The 30-person town already has 29; a street of homes can push shops off the list | `movement/src/component.rs`, `DISCLOSED_WAYS` |
| Who can walk up to a person? | A player's click, an outside agent, `rule` and `motivated`, and `drive` (#871): all send `walk-to { person }`. **Only the LM seat cannot** | `movement/src/action.rs`, `Destination::Person`; `clients/agent/.../models.py`; `paced.rs`; `motivated/src/options.rs`; `controller/choice.py` |
| Housemates | Derived: the people who name the same home. No household entity | F-LT-5, `ARC-388` |

## 4. D1-a: food on the first morning

### 4.1 Decision

**D-a1. The first groceries are in the residents' hands, as `holdings:` in their person files**, which is what the hand-made towns already do. The generator works
the amount out per household and deals it among its adults. No new contract, no Controller change.

| Option | For | Against |
| --- | --- | --- |
| **Hands (recommended)** | `eat` is offered at once, to every Controller, at the moment hunger is felt. In earlier Market Town sessions very hungry LM people with food on offer bought, ate or drank in 59 % of the thoughts that hunger prompted and in 2.1 % of the others, so a second decision may never come | People carry a loaf about. A household shares only by giving |
| Lying in the home (`holdings:` on the place) | Truer to a kitchen; shared; visible | `drive` people would go hungry beside it, and LM people need two decisions. In Market Town eleven people share one building and so one pile. Any visitor may take it, since nothing says whose it is. An opened loaf cannot be put back |
| A pantry pack | Right in the long run | Needs a household entity and ownership; neither exists |

A real store of food at home is gap **G-D1-1**.

**D-a2. How much.**

```text
energy eaten at home, per adult and day  = 2 000 kcal × 0.66 = 1 320 kcal
days until the next shopping, per household = drawn evenly from 1.0 … 2.5 with the town's seed
the household's groceries                = adults × 1 320 × days, and never more than its money buys at the town's prices
each adult first gets one loaf           (1 508 kcal; the only item on sale at the grocery that covers a day)
the rest follows the kinds the grocery makes, in its proportions, dealt in turn
at most four items a person              so two hands stay free for what they buy
```

| Input | Value | Source |
| --- | --- | --- |
| use per day | 2 000 kcal | the world's `configure/needs.yaml` |
| energy from food away from home | 34 % in 2011–12, so 66 % at home | USDA ERS, EIB-196. Seen as quoted by a search of the publisher's pages; the PDF was not opened. **C1 reads it and corrects the cell if needed** |
| food trips to large grocery stores | 2.8 a week per household that went; 7 ÷ 2.8 = 2.5 days | USDA ERS, *Amber Waves*, August 2017 (FoodAPS), read 2026-12-24 |
| kinds, energy, prices, proportions | the town's own | the World Pack |

- The lower end, one day, is this design's requirement (R-1), not data. An even draw is a modelling choice.
- **Money is a ceiling and nothing else.** With today's two sums it binds nobody. Scaling the amount by income is not proposed, because nothing in the world would explain the difference to the person (G-D1-2).
- **Not modelled:** dry goods, cooking, children, taste. The grocery sells bread, apples, milk and juice, so that is what people have.
- **No refill.** After genesis food appears only through a shift's production, as today. People buy again themselves, or do not.

**D-a3. The hand-made town obeys the same check.** A Market Town resident whose hands hold less than 1 320 kcal gets a loaf in their person file; their other belongings stay. This moves Market Town's
fingerprint and goldens. I-LT-1 protects them within the large-towns step only, so this is a change of its own. It lands after the paid comparison of #891, or that comparison keeps its own copy of the world.

### 4.2 The free check

**D-a4.** `mineworld validate WORLD --residents` prints one row for each Person with a `home:`, and exits 1 naming those who fail. It builds the world at genesis and asks the installed providers
for each person's Observation, so it judges what a person *has and knows* and not what the files intend. Plain `validate` is unchanged: a world without food is a valid world.

```text
resident          food in hand   known places with food            can pay a day   housemates known
ernest-patel      1 585 kcal     The Lark Café, Larkfield Market   yes             1 of 1
```

| | Passes when | Added by |
| --- | --- | --- |
| R-1 | food in hand ≥ one adult's day at home, 1 320 kcal | D1-a |
| R-2 | at least one reachable place that sells food is known **by name and kind** | D1-b |
| R-3 | their money buys 2 000 kcal at one reachable shop | D1-a |
| R-4 | they know everybody with whom they share a place tagged `home` | D1-c |

A row whose pack is not in the world reads `not in this world`, never PASS. The energy use comes from the world's configuration and the 66 % from the cited table; the tool holds neither.

### 4.3 Commits

| Commit | Work | Validation | Review |
| --- | --- | --- | --- |
| C1 | [ ] `tools/worldgen/data/groceries.yaml` (two cited cells); the check with R-1 and R-3, a module of its own in `tools/cli/src/` | [ ] `tools/cli/tests/residents.rs`: a fed and an unfed person, one without a home, one without money, a world without `needs`. On today's towns it names 30 of 30, and 10 of Market Town's 11 residents with a home | [ ] |
| C2 | [ ] `tools/worldgen/town_food.py`; `town.py` calls it; README line | [ ] `tests/test_town_food.py`: households of 1, 2 and 4; the cap; the money ceiling; a grocery that sells no food is refused by name; same seed, same bytes. R-1 and R-3 pass for all at 30 and 100 residents, seeds 1 to 5 | [ ] |
| C3 | [ ] Market Town's person files; goldens by their documented writers | [ ] R-1 and R-3; the town's existing suites | [ ] |

**Mutants to catch:** the whole household's food to one adult; days drawn from 0; coffee counted as food; another person's hands counted; a refill after genesis.

## 5. D1-b: the names of one's own town

### 5.1 One owner

| Candidate | Verdict |
| --- | --- |
| **`naming`** | **Chosen.** It owns every name and already decides who is told one. What is missing is a third route: a resident |
| `movement` (`ways` carries names) | No. Movement would depend on names, which `ARC-363` item 3 rejected, and everybody would learn the name of every home |
| `recollection` (#912) | Not as the source. It learns only from perceived facts, forgets ordinary things after 30 days and is in no world yet. It stays the owner of what is learned *there*: prices, what was on sale |
| KB-1 archive | Not as the source. Records are looked up at a place one must first know |
| biography or persona | Refused. The realism ruling forbids knowledge put in as text, and no other Controller could read it |
| `knows_places:` in every person file | Equal in effect, but thirty copies of one list, which drift apart. Kept for a later need such as a newcomer (G-D1-3) |

### 5.2 Contract

**D-b1.** `naming` gains one Interaction List action, `know-name`, with roles `actor` and `place`. The compiled default forbids, so a world that says nothing keeps today's bytes. A town writes one line:

```yaml
# configure/naming.yaml
rules:
  - { action: know-name, actor: resident, place: public, effect: permit }
```

`resident` and `public` are the world's own tags; no code names them. Somebody without the tag `resident` knows what they see. A home is not `public`, so nobody learns by this route where others live.

**D-b2.** To each person about themself, `naming` discloses `known-names { places: [{ place, name, forms }] }`: the permitted places that have a name, in `PlaceId` order, computed and never stored, like
`door-names`. It says nothing of who is there, of stock or of opening hours. A world that permits somebody more than 64 places is refused at load, so the list is never cut silently.

This **widens the operator's ruling of 2026-12-22** (the kind of a place, "not its name") and amends `ARC-363` item 3. It needs the operator (Q-3).

**D-b3. Kind.** Roughly what is sold or done in a place comes from the tags in `ways` (#871), already ruled. Two gaps are closed:
1. the LM seat shows both: `Larkfield Market (store, shop, public)`. An answer may give the name alone or with the bracket;
2. `store` does not say *food*. Shops that sell groceries get the content tag `grocery`, in the generator's spec and in the hand-made towns. No code reads it.

What a shop has *today*, and its prices, stays unknown until one has been there or been told (E-9).

**D-b4. Readers.** The LM seat's name book, the agent adapter, and the clients' lists of ways. `rule`, `motivated` and `drive` do not decide by names and do not change.

**D-b5. Larger towns.** R-2 fails where a resident's shops fall off the 32 places of `ways`, and so stops a 100-person town before it is run. The repair is movement's and is not designed here (G-D1-4).

### 5.3 Commits (after #871)

| Commit | Work | Validation | Review |
| --- | --- | --- | --- |
| C1 | [ ] `systems/naming`: action, provider, refusal at load; `MODULE_SPEC.md`; notes on `ARC-363` and `ARC-281`; a new ARC record | [ ] resident and visitor; a private place absent; localised form; world without the line byte-identical; 65 places refused | [ ] |
| C2 | [ ] LM reader and labels; agent adapter; clients | [ ] a far, never visited shop shows name and kind; an answer with the bracket is accepted; two places of one name keep ` (n)`; prompts of a world without the line keep their names and gain only the kind | [ ] |
| C3 | [ ] the line and the tag, in the generator and in Market Town; R-2 | [ ] R-2 for all residents: Market Town, and 30 residents, seeds 1 to 5. At 100 residents the result is recorded; a FAIL is G-D1-4 and blocks 100-person runs, not this PR | [ ] |

**Mutants:** the default permits; homes disclosed; the list given to somebody else; the name still hides the kind.

## 6. D1-c: the people they live with

`knows:` belongs to RI and is built by RI-a. This slice writes content only and **waits for RI-a**.

**D-c1.** For each household the generator writes both directions into the person files. The kind of household is the plan's (`town_plan.Household.kind`, from the census table):

| Pair | Level | Reason |
| --- | --- | --- |
| the two of a couple | `close` | |
| an adult relative of a couple, with each other adult there | `friend` | the plan does not say which relative, so nothing stronger |
| roommates | `friendly` | people who share a flat |

These are the pack's own words. No source gives numbers for them: they are a **modelling choice**, stated in every pre-registration (I-LT-4 allows a start between housemates and nobody else). Anything
measured about friendship leaves these pairs out.

**D-c2. One rule for both towns:** people who name the same place tagged `home` know each other. Market Town's Flats, tagged `apartments`, are one building for eleven: neighbours, about whom the rule says
nothing. Its author may write `knows:` by hand.

**D-c3.** Nothing enters the persona. "Shares a house with 1 other adult" stays as it is; who that is, the person reads in their own relation record.

| Commit | Work | Validation | Review |
| --- | --- | --- | --- |
| C1 | [ ] `town_people.py` writes `knows:`; R-4 | [ ] both directions; a single writes none; nobody outside the household; level by pair; same seed, same bytes. R-4 for all at 30 and 100 residents, seeds 1 to 5 | [ ] |

**Mutants:** one direction missing; a neighbour added; roommates written as `close`.

## 7. D1-d: walking up to somebody

**D-d1. The smallest change: the LM seat may use the act that everybody else has.** No new action, no server rule. `go` takes *either* `place` *or* `to`, somebody on a new line under `WHERE I AM`:

```text
I can talk to: nobody
Others here I can walk up to: Rebecca Patel
```

- The line lists people in the same place who are out of talking reach, only while `walk-to` is offered, a sleeper marked as elsewhere. No distance, no advice.
- The answer becomes `walk-to { to: { person } }`, the same request as a player's click. **The rules are the same as for a player:** the server follows somebody who moves, stops within 1 200 mm where the way is free and never
  beyond 2 100 mm, and refuses for the same reasons.
- Both `place` and `to`, or a name that is not listed, is an unusable answer and is asked again, as today.
- The end of one's own walk is already an occasion to think (E-4, item 3). It gets a true sentence: `I have walked up to Rebecca Patel.` or `I did not reach Rebecca Patel.`
- With DA-1, words in the same decision go to those in reach *now*. They are not kept for the arrival.
- A setting `walk_to_people`, default `off`, keeps sessions comparable until the operator switches it on (Q-5). While it is off, LM people lack an act that all others have.

| Alternative | Why not |
| --- | --- |
| Talk reaches the whole home (`range` by place class; a world can write this today) | People do call across a flat. But then every conversation at home is held from any corner, for every Controller |
| Start housemates side by side | Repairs the first minute only |
| `say` walks up first | One answer, two acts, and words spoken long after they were chosen |

| Commit | Work | Validation | Review |
| --- | --- | --- | --- |
| C1 | [ ] `controller/choice.py`, `validate.py`, `intent.py`, `prompt.py`, `situation.py`, `daily.py`; note on `ARC-282`; configuration reference | [ ] off: prompt and schema byte-identical. On: the line, both unusable answers, a sleeper, somebody who leaves before the answer or walks away, a blocked way | [ ] |
| C2 | [ ] scenario with the real binary and canned answers: two housemates 7.6 m apart | [ ] the walk ends ≤ 2 100 mm away; then talk is offered; the first line is heard; the same after a restart in mid-walk | [ ] |

**Mutants:** people in other rooms listed; the setting ignored; an arrival reported when the walk stalled.

## 8. (e) Sixteen hours of sleep: a finding, no repair here

**What happens.** The 13 slept about 16 hours a day. A typical day (Ernest, seed 101): asleep 18:00 to 02:00, again 02:00 to 07:00; up; at 07:04 "Sleepiness: drowsy"; asleep to 15:04; at 18:00 again.

**Cause.** Three rules, each reasonable alone, and an empty day:

1. **Grogginess after waking is not told apart from the need for sleep.** The three-process model adds sleep inertia, which fades over the first hours. A *fully rested* person stands at 6.4 on the sleepiness scale
   four minutes after waking at 07:00; without inertia it would be 3.3. The word `drowsy` starts at 5.5. So even the best rested person feels drowsy for 18 minutes after waking at 07:00 and for 33 minutes after waking at
   02:00, and the word is an occasion to think. 27 such thoughts came within 15 minutes of waking; after 24 the person lay down again.
2. **Sleep lasts as long as was asked, however rested one is.** All 85 sleeps of the 13 that ended were ended by the alarm. The prompt says "480 for a night", and 8 hours is what they mostly take, in the morning too.
3. **Nothing says that one has slept enough.** From day 2 on, somebody lying down had already slept about 21 of the last 24 hours (the middle case in both sessions).
4. Nothing else was on offer: no food, nobody in reach, no work.

Slices a to d remove the fourth cause. How much long sleep then remains is not known.

**Questions for a design of its own** (owners of `needs` and `sleep`; see also #730, where `motivated` people sleep 9.6 to 9.8 hours, and #905 and #909):
- Should inertia have its own word, such as "still waking up"? Should it prompt a thought at all, since it passes by itself?
- Should a rested sleeper wake before the alarm, players included? The two-process model has such a lower threshold.
- Can a rested person fall asleep at 07:04 at all, or do they lie awake and notice it?
- Should people perceive how long they have slept, as anyone with a clock does?

Method: the model's published parameters (`pr-ps1-sleep-pressure.md` D-PS1-1) and the sessions' `fell-asleep` and `woke` facts. The scripts and outputs are kept with the session evidence, outside the repository.

## 9. The slices against the measure

| | J-1 without models | J-2 no reminder | J-3 one rule | J-4 check |
| --- | --- | --- | --- | --- |
| a food | the same `holdings:` for every Controller; worlds without `needs` untouched | an item in one's hands | same check, same numbers; Market Town changes too | R-1, R-3 |
| b names | a record for every Controller kind; default as today | names and kinds, no sentence | one line in either town | R-2 |
| c housemates | `motivated` reads the same record | the person's own relation record | same rule on places tagged `home` | R-4 |
| d walking up | the act exists for all others | a list, like the list of places | the LM seat, in any town | scenario C2 |

## 10. Acceptance of the whole

1. `validate --residents`: **0 residents fail R-1 to R-4**, in Market Town and in the generated town at 30 residents, seeds 1 to 5. At 100 residents R-1, R-3 and R-4 hold, and R-2 is recorded (§5.3). Today R-1 fails for 30 of 30, and for
   10 of Market Town's 11 residents with a home.
2. Free runs: 30 residents, 3 days, 5 seeds, `rule` people. **0** people who never ate; **0** food that no shift produced after genesis; money and goods conserved. The same runs on today's town are recorded first, as the
   baseline. `drive` people the same way once #871 is merged, reported without a bar.
3. Every world that uses none of it keeps byte-identical goldens.
4. Order: a; c when RI-a is merged; b when #871 is merged; d. Each PR stands alone.

**Not acceptance.** Whether LM people then eat and talk needs paid sessions. **No paid 30-person run starts before #871 is merged and items 1 and 2 hold.** Proposed then, under its own registration and budget: seeds 101 and 102
again, reporting the share of person-sessions that neither ate nor spoke (13 of 60 before). All four slices, walking speed (#845) and much other work differ from the old runs, so a fall would show that the town
as a whole works better and not which slice did it.

## 11. Invariants

- **I-D1-1** No kernel change, and no action the server does not already have.
- **I-D1-2** Every generated number has a cited cell or is named here as a modelling choice: the one-day floor, the even draw, the cap of four, the levels of §6.
- **I-D1-3** Nothing is written into a persona, and no prompt line recommends an act.
- **I-D1-4** No refill after genesis.
- **I-D1-5** Defaults leave every other world byte-identical.

## 12. Questions for the operator

| | Question | Recommendation and cost |
| --- | --- | --- |
| Q-1 | Is the first food in people's hands, or lying in the home? | **Hands.** Everybody can eat it at once. Cost: people carry groceries about, and a household has no shared kitchen |
| Q-2 | One to two and a half days of food by household size, with money only as a ceiling? | **Yes.** Cost: rich and poor start alike, as their savings nearly do |
| Q-3 | May residents know the *names* of their town's public places from the start? The ruling of 2026-12-22 gave the kind only | **Yes: residents only, and never private homes.** Cost: nobody has to discover their town |
| Q-4 | Couples start as `close`, relatives as `friend`, roommates as `friendly`? | **Yes, as a stated choice.** Cost: these pairs are left out of anything measured about friendship |
| Q-5 | Walking up to a person: built, but off until the comparison of #891 is finished? | **Yes.** Cost: LM people lack the act until then |
| Q-6 | Does Market Town get the same food rule? | **Yes, after #891.** Cost: its reference recordings are made again, and later runs of it cannot be compared with earlier ones |

## 13. Gaps

- **G-D1-1** A shared kitchen: household, ownership, eating from a store.
- **G-D1-2** Poorer and richer households.
- **G-D1-3** Newcomers who know only a few places.
- **G-D1-4** `ways` ends at 32 places.
- **G-D1-5** Coworkers and neighbours start as strangers (`pr-large-towns.md` M4, by design).
- **G-D1-6** The generated town's grocery has four kinds.
