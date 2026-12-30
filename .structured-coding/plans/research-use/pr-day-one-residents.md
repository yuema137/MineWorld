# PR D1: what a resident has and knows on day 1

## DESIGN FROZEN (operator approved 2026-12-29, item 7)

**Lifecycle:** the header above, relayed by the coordinator. The operator's words, in this order: "全部同意", and "我看了 … 方向基本都同意，但是要注意generic 不要hardcode". The page's recommendations for 7a to 7e are Q-1, Q-2, Q-3, Q-5 and Q-6 of §12, all "yes".
**The condition "generic, nothing hardcoded"** is met by §2.1 (r4). **Earlier rulings this changes:** that of 2026-12-22, people know the *kind* of a place, "not its name" (widened by 7c for a town's own residents and its public places), with it `ARC-363` item 3 and the note on
`ARC-281`; and what `FE-b` wrote about Market Town's food (7e).
r4, 2026-12-29. Four PRs (D1-a to D1-d), each with its own ledger here, and one finding (§8). Nothing is implemented.
**Audit base:** `origin/main @ 70be0c839`; what other work it waited for was read again on 2026-12-29 at `6e4af7c40`: #871, RI-a (#979), #912 and #909's design are on main, `drive` picks up food (#936), and the LM seat shows a place's kind beside its name
(`controller/situation.py`). So no slice waits for another lane. Where the text below says "after #871" or "once RI-a is merged", that is done.
**Relates to:** `pr-large-towns.md` (I-LT-1, 3, 4; F-LT-5; G-LT-9), `pr-relationships-initial.md` (RI, frozen), `person-memory.md`, `pr-kb1-archive.md`; `ARC-37`, `75`, `281`, `282`, `360`, `363`, `388`.
**Binding:** `ENGINEERING_RULES.md` §23 (E-1, E-3, E-5, E-7, E-8, E-9); `CORE_CONCEPTS.md` INV-4, 13; `ENGINEERING_STANDARDS.md`.

---

## 1. Problem and outcome

In two exploratory three-day sessions of the generated 30-person town (seeds 101 and 102, language-model (LM) people), 13 of 60 person-sessions neither ate nor
spoke. In five sessions of Market Town, none of 55. Reading all 278 of their decisions points to causes in the world:

| What was missing | Evidence (two seeds; an explanation from reading, not a test) |
| --- | --- |
| Food | Nobody in the generated town starts with any. Their prompts say `Offers: none` while they are hungry at home |
| Knowledge of the town | 256 of 278 prompts name no place with food; far places read `somewhere (n)`. All 12 person-sessions (of the 60) that never learned a food shop's name ate nothing; 38 of the other 48 ate. This runs both ways: people who go out learn names |
| Knowledge of housemates | People meet those they live with "on day 1", with 0 exchanges |
| A way to somebody in the same room | Counted over all 30 residents of both sessions, once for each thought at home and each other person awake there: in 240 of 689 such cases the other was out of talking reach, at a middle distance of 7.6 m. Talk reaches 3 m, and an LM person can choose to walk only to a *place* |

**What #871 already repairs.** These sessions were recorded before it. With it, everybody reads the kind of each place in `ways`: `cafe, public`, `store, shop, public`, `bakery, shop, public`. The knowledge
needed to go and eat is then there *without* names. Slice b is therefore not offered as a cure for hunger; §5 says what names add.

**Outcome.** On the first morning a resident has some food, knows their own town's public places by name, knows the people they live with, and can walk up
to somebody they see. Nothing tells them to use any of it.

**Not promised.** That people then eat. One of the 13 stood on the main street, famished, with the shops' names in his prompt, and chose nothing. Knowing a
name may be necessary there; it was not enough.

## 2. The measure every slice is judged by

- **J-1 Valid without models.** It holds for `rule`, `motivated`, `drive`, a player and an outside agent. A world without the packs it uses stays valid and unchanged.
- **J-2 No reminder.** It is something a person has, perceives or knows. No prompt line says what to do with it (E-5), and no occasion to think is added for a wanted behaviour (E-4).
- **J-3 One rule for all towns.** Hand-made and generated towns pass the same check with the same numbers.
- **J-4 A free check.** Without a model, a tool names every resident who starts without food, or without a known place to get it. It judges a town's starting conditions. It does not pick out the 13: on
  the old town it fails all 30, and most of them ate all the same. Having nobody in talking reach has no row; only the scenario of D1-d covers it.

**Who is a resident.** A Person who carries the tag the town uses for its residents (`resident` in every town today). The rule of §5 and the check of §4.2 use this one definition, and no code names the tag. Having a
`home:` is not enough: Market Town's visitor lodges in the Flats and is no resident. Today only Carol, Dev, Erin and Otto carry the tag there; Alice, Bob, Felix, Grace, Hana and Ivan live in the Flats without it and are given
it by D1-a C3 (Q-6). No rule or decision list of that town reads the tag today. The generator already tags everybody.

### 2.1 Settings, not constants (r4)

No code names a person, place, town, item or shop. What a town could want otherwise is a setting, and the generator's own text has none of these numbers in it.

| Setting | Default | Unit | Where | Basis |
| --- | --- | --- | --- | --- |
| `first_food.at_home` | 0.66 | share of a day's energy | `tools/worldgen/data/groceries.yaml` | USDA ERS, EIB-196 (§4.1) |
| `first_food.days_least`, `days_most` | 1.0, 2.5 | days | the same; a town's spec may state others | R-1; 7 ÷ 2.8 food trips a week |
| `first_food.items_most` | 4 | items a person | the same | modelling choice: two of the six a person can hold stay free |
| energy a day | none here | kcal | the world's `needs` configuration | the world's own |
| kinds, energy, prices, proportions | none here | | the town's shops and item kinds | the World Pack |
| the residents' tag | none here | | argument of the check, `actor:` of the rule | the world's own word |
| `known_names_at_most` | 64 | places | `naming`'s configuration | a bound on one record; twice today's 32 `ways` |
| `walk_to_people` | `off` | | the LM seat's configuration | Q-5 |

R-1's 1 320 kcal and R-3's 2 000 kcal below are what these come to in today's towns. The check takes each person's own energy a day from the world, and `at_home` and `days_least` from the same file as the generator, named by `--first-food FILE`.
`--residents` without it is refused, so the numbers stand in one place only.

**Proof (one per slice).** A made-up town that is not shipped, *Saltmarsh*: residents tagged `villager`, its one shop a `chandlery` tagged `provisions` that sells hardtack (900 kcal), dried fish (250 kcal) and cider (180 kcal), a day of 1 800 kcal, `days` 0.5 to 1.5, `items_most` 3,
`known_names_at_most` 2. Each slice's tests run there too and fail if a default or a word of the shipped towns stands in the code.

## 3. Audit

| Question | Finding | Source |
| --- | --- | --- |
| Food at the start, generated town | 0 kcal for 30 of 30; no place holds goods | `tools/worldgen/town.py`: `_person` writes no `holdings` |
| Food at the start, Market Town | 0 kcal for 3 of 12 people (Carol, Dev, Grace); under 1 320 kcal for 11 of 12, and for 9 of its 10 residents (all but Hana) | `worlds/market-town/people/`, `items/` |
| Can a place hold stock? | Yes: `holdings:` on a place, unbounded, seen by everybody who perceives the place | `ARC-360` item 1; `MODULE_SPEC.md` §4.1 |
| Who can use food lying in a place? | `rule` and `motivated` pick it up. `drive` does not: a missing entry in its food list, an issue of its own (#936). An LM person is offered `pick-up`; having picked something up makes them think again (Q-DA-3, `pr-da-words-and-act.md` D-DA-3), so eating follows from a second thought that does come | `rule-controller/src/fetch.rs`; `cognition/drive/src/parameters.rs`, `serves.rs` (#871) |
| How much can a person hold? | Six items, all kinds together; an opened loaf counts as one | `inventory/src/admit.rs`; `ARC-375` |
| Does money differ between households? | Hardly: USD 10 000 of savings with a wage, 25 000 without | `town.py`, `WALLET_*` |
| Who knows a place's name and kind today? | Name: whoever stands in it or beside its doorway. Kind: the same, and with #871 every place in `ways` (operator, 2026-12-22: the kind, "not its name") | `ARC-363` item 3; `ARC-281` note |
| **Does the LM seat keep the kind once it knows the name?** | **No.** "A name always wins over a tag label": `store/shop/public` becomes `Larkfield Market`, and what it is disappears. With #871 this harms anybody who has once passed a shop. **Repaired in a lane of its own** right after #871, whatever Q-3's answer; this design only relies on it | `controller/situation.py`, `learn_from`, `_places` (#871) |
| Does `ways` cover a larger town? | At most 32 places, nearest by doors. The 30-person town already has 29; a street of homes can push shops off the list | `movement/src/component.rs`, `DISCLOSED_WAYS` |
| Who can walk up to a person? | A player's click, an outside agent, `rule` and `motivated`, and `drive` (#871): all send `walk-to { person }`. **Only the LM seat cannot** | `movement/src/action.rs`, `Destination::Person`; `clients/agent/.../models.py`; `paced.rs`; `motivated/src/options.rs`; `controller/choice.py` |
| Housemates | Derived: the people who name the same home. No household entity | F-LT-5, `ARC-388` |

## 4. D1-a: food on the first morning

### 4.1 Decision

**D-a1. The first groceries are in the residents' hands, as `holdings:` in their person files**, which is what the hand-made towns already do. The generator works
the amount out per household and deals it among its adults. No new contract, no Controller change.

| Option | For | Against |
| --- | --- | --- |
| **Hands (recommended)** | Whose it is, is clear: the server shows what a person carries to that person alone, and nobody can take it. `eat` is on offer to every Controller at once | People carry their groceries about, unseen by others. A household shares only by giving |
| Lying in the home (`holdings:` on the place) | Truer to a kitchen; shared; visible | **Nothing in the world says whose food in a home is, so anyone who comes in may take it.** An opened loaf cannot be put back. In Market Town eleven people share one building and so one pile |
| A pantry pack | Right in the long run | Needs a household entity and ownership; neither exists |

Hands is an honest first step and not a way around a Controller's gap: `drive` learning to pick up food (#936) is needed anyway, since food also lies about after `put-down`, and would not change this choice.
A real store of food at home is gap **G-D1-1**.

**D-a2. How much.**

```text
energy eaten at home, per adult and day  = that person's `energy_kcal_per_day` × at_home       (today 2 000 kcal × 0.66 = 1 320 kcal)
days until the next shopping, per household = drawn evenly from days_least … days_most with the town's seed
the household's target                   = the sum of that over its adults × days
main food     = of the foods on sale whose energy covers `days_least` at home for its hungriest adult, the one with the least energy;
                if none does, the one with the most
how many      = target ÷ its energy, to the nearest whole item; for each adult at least as many as cover `days_least`
small things  = the other foods on sale, drawn in the shop's proportions, each only while it brings the household's total nearer to the target
dealt in turn, at most `items_most` a person   (the hands stay free for what they buy)
and never more than the household's money buys at the town's prices
```

- **Which limit wins.** Money, then `items_most`, then `days_least`, then the drawn days. A household too poor for `days_least` gets what its money buys; the town is made, the generator names the household, and R-1 names the person. That is a fact about the town, for its author to change.
- **Food too small.** Where `items_most` of the main food cannot cover `days_least`, the town is refused. The message names the food and its energy, the days, the cap, and the settings to change (`days_least`, `items_most`, or what the shop sells). `items_most` above what a person can hold is refused too. Where the cap
  covers `days_least` and not the drawn days, the household gets the cap, and the generator prints how many households that was.
- **One main food a town**, a modelling choice: if two foods cover `days_least`, everybody gets the smaller one.
- In today's towns the main food is the loaf (1 508 kcal). With 1.0 to 2.5 days it comes to one or two for each adult in households of one or two, and rarely to a third loaf in one person's hands in households of three (1.7 % of draws) or four (5.0 %).

**Whole items are lumpy, so the rounding is part of the rule.** In today's towns the loaf is the only item on sale that covers a day at home; an apple, a juice and a milk are 77, 120 and 150 kcal. Dealing whole items until the
target is reached (r1) gave somebody living alone 2.05 days on average and up to 3.5, for a draw that averages 1.75 and ends at 2.5. The rule above, tried on 20 000 drawn households of each size in a throwaway script, and again by the red team:

| Adults | Days dealt: least / middle / mean / most | Distance from the days drawn: middle / 95 % / most |
| --- | --- | --- |
| 1 | 1.14 / 2.28 / 1.84 / 2.51 | 0.09 / 0.50 / 0.57 |
| 2 | 1.14 / 1.77 / 1.82 / 2.51 | 0.02 / 0.25 / 0.29 |
| 3 | 1.14 / 1.90 / 1.80 / 2.67 | 0.01 / 0.17 / 0.19 |
| 4 | 1.14 / 1.75 / 1.79 / 2.57 | 0.01 / 0.13 / 0.14 |
| Saltmarsh, 1 | 0.76 / 0.97 / 1.11 / 1.52 | 0.08 / 0.33 / 0.38 |

Somebody living alone has about 1.1 to 1.5 days (one loaf) or about 2.3 to 2.5 (two loaves), and nothing between. Nobody gets less than 1.14 days, the one loaf.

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

**D-a3. The hand-made town obeys the same check.** A Market Town resident whose hands hold less than R-1 asks (there 1 320 kcal) gets one main food (there, a loaf) in their person file; their other belongings stay. This moves Market Town's
fingerprint and goldens. I-LT-1 protects them within the large-towns step only, so this is a change of its own. It lands after the paid comparison of #891, or that comparison keeps its own copy of the world.
It changes what `FE-b` (Market Town's food content) wrote, which is why it is asked (Q-6).

### 4.2 The free check

**D-a4.** `mineworld validate WORLD --residents TAG --first-food FILE` prints one row for each Person who carries the tag TAG, and exits 1 naming those who fail. It builds the world at genesis and asks the installed providers
for each person's Observation, so it judges what a person *has and knows* and not what the files intend. A Person with a home and without the tag is listed as `not a resident`, without a verdict, so that a forgotten tag is seen.
A town in which nobody carries the tag is refused, never passed. Plain `validate` is unchanged: a world without food is a valid world.

```text
resident          food in hand   known places with food            can pay a day   housemates known
ernest-patel      1 585 kcal     The Lark Café, Larkfield Market   yes             1 of 1
```

| | Passes when | Added by |
| --- | --- | --- |
| R-1 | food in hand ≥ their own energy a day × `at_home` × `days_least` (today 1 320 kcal; Saltmarsh 594) | D1-a |
| R-2 | the **kind** of at least one reachable place that sells food is known. Where the world's rule gives residents names (§5), its **name** too, and those the rule permits are exactly those with the tag | D1-b |
| R-3 | their money buys their own energy a day at one reachable shop | D1-a |
| R-4 | they know everybody with whom they share a place tagged `home` | D1-c |

A row whose pack is not in the world reads `not in this world`, never PASS. The energy use comes from the world's configuration, the share and the least days from the file; the tool holds none of them.

### 4.3 Commits

| Commit | Work | Validation | Review |
| --- | --- | --- | --- |
| C1 | [ ] `tools/worldgen/data/groceries.yaml` (the settings of §2.1, each with its source); the check with R-1 and R-3, a module of its own in `tools/cli/src/` | [ ] `tools/cli/tests/residents.rs`: a fed and an unfed resident, one with a home and no tag, one without money, a tag nobody carries, a world without `needs`; Saltmarsh, with its own tag, energy and file: 594 kcal pass and 593 do not; somebody of a class with another energy a day; no file is refused. On today's towns R-1 names 30 of 30, and all 4 whom Market Town tags today | [ ] |
| C2 | [ ] `tools/worldgen/town_food.py`; `town.py` calls it; README line | [ ] `tests/test_town_food.py`: Saltmarsh (its main food is hardtack, by energy; other days and another cap); Saltmarsh without hardtack (no food covers the least days: fish, three an adult, and the cap reached); with `items_most` 2 there, refused by name with the settings to change; `items_most` above what a person holds, refused; a household too poor for the least days, dealt what it can buy and named; households of 1, 2 and 4; the cap; the money ceiling; a grocery that sells no food is refused by name; same seed, same bytes. **The distribution:** over 1 000 drawn households of each size, the days dealt average within 0.1 of the days drawn, and no household is further from its draw than 0.6 day (1 adult), 0.3 (2) or 0.15 (4). R-1 and R-3 pass for all at 30 and 100 residents, seeds 1 to 5 | [ ] |
| C3 (Q-6) | [ ] Market Town's person files: food, and the tag `resident` for the six who live there without it. **The same six person files of Social Café get the tag too**, because `ARC-35` check 3 demands equal values in both; nobody there gets food (`holdings` is a market section). Fingerprints, `scripts/baselines.txt` and recordings of both towns by their documented writers | [ ] R-1 and R-3 for its 10 residents, the visitor listed as `not a resident`; `tests/acceptance/tests/ac1_composability.rs`; both towns' existing suites | [ ] |

**Ledger, D1-a (live; started 2026-12-29 on main `d53e97741`, branch `impl/d1a-first-food`)**

| Commit | Implementation | Validation | Review |
| --- | --- | --- | --- |
| C1 | [x] `tools/cli/src/residents.rs`; `MODULE_SPEC.md` §8.1 | [x] `tools/cli/tests/residents.rs`, 8 tests on Saltmarsh, PASS; 8 planted mistakes, 8 caught. Market Town today: Carol, Dev, Erin and Otto fail R-1, nobody fails R-3, as planned | [ ] |
| C2 | [x] `town_food.py`, `data/groceries.yaml`, Larkfield's spec | [x] `tests/test_town_food.py`, 18 PASS. Real program: R-1 and R-3 hold for every resident at 30 and 100 residents, seeds 1 to 5, and a resident whose food is taken away is named. 11 planted mistakes, 11 caught | [ ] |
| C3 | waits for the paid comparison (D-a3) | | |

- **A key the design did not name.** The spec says in `first_food.shops` where the first groceries are bought (Larkfield: `store`). Without it the generator would have to know which kind of shop is a grocery.
- **The 34 %** was read at USDA ERS, Charts of Note 79054; the EIB-196 PDF does not show it in that form. `groceries.yaml` cites what was read.
- **Corrected in review (a town with its own numbers failed its own check).** The check takes the generator's table and, after it, the town's spec, whose numbers win one by one as they do in the generator. It has no default for either number.
- **The generator gives everybody the same energy a day**, the first entry of the world's `needs` parameters. Only the check looks at each person's own; it names somebody of a hungrier class whom the generator did not deal enough.
- A world without `needs` or without an economy gets rows that say so. If nothing at all could be judged, that is refused with status 1, as a tag nobody carries is: it must not read as passed.

**Mutants to catch:** a kind named in the code; a default used where the town states another value; the whole household's food to one adult; days drawn from 0; coffee counted as food; another person's hands counted; a refill after genesis; whole items dealt until the target is passed; a resident without the tag left out silently.

## 5. D1-b: the names of one's own town

**What names add once #871 is in.** The kind of a place is enough to find food. A name lets people say where to meet, understand a place that somebody mentions, and tell two places of one kind apart. Nothing here is expected to feed anybody.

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

`resident` and `public` are the world's own tags; no code names them. The tag is the definition of §2, so the rule and the check speak of the same people. Somebody without it, a visitor or a player in a visitor's seat, knows what they see. A player who takes over a resident reads what that resident knows. A home is not `public`, so nobody learns by this route where others live.

**D-b2.** To each person about themself, `naming` discloses `known-names { places: [{ place, name, forms }] }`: the permitted places that have a name, in `PlaceId` order, computed and never stored, like
`door-names`. It says nothing of who is there, of stock or of opening hours. A world that permits somebody more places than `known_names_at_most` (default 64) is refused at load, naming the person's file and the setting, so the list is never cut silently.

This **widens the operator's ruling of 2026-12-22** (the kind of a place, "not its name") and amends `ARC-363` item 3 and the note on `ARC-281`. The operator approved it on 2026-12-29 (item 7c).

**A name must not be how the archive becomes known.** By the operator's ruling on KB-1, people find the archive by going there, by hearing of it or by reading a notice. A public place *named* as an archive would tell everybody on day 1.
A town with such a place therefore adds a line that forbids `know-name` for it, and C3 checks that no archive's name is in anybody's `known-names`.

**Beside memory (#912).** `known-names` is a record and not a remembered event: it is not forgotten after 30 days, and prices and stock stay memories. A biography must not report these names as learned.

**D-b3. Kind.** Roughly what is sold or done in a place comes from the tags in `ways` (#871), already ruled. That the LM seat drops the kind once it knows the name is repaired in a lane of its own (§3); slice b lands after that repair,
because it would otherwise hide the kind of every named shop. One gap is closed here: `store` does not say *food*. These shops get a content tag:

| Shop | Sells | Tags today | Gets |
| --- | --- | --- | --- |
| Larkfield Market (`store`) | bread, apples, juice, milk | `store, shop, public` | `grocery` |
| Main Street Bakery (`bakery`) | bread, cake, croissants | `bakery, shop, public` | `grocery`: it sells bread to take home |
| Corner Diner (`diner`, from 60 residents) | coffee, tea, sandwiches, soup | `diner, public` | `cafe`: it sells what a café sells, and is no grocery |
| Market Town's and Social Café's `store` (Q-6) | groceries | `store, shop, public` | `grocery` |

No other place gets one. Of the shipped
readers only `drive`'s default food list names it (`cafe`, `grocery`), so `drive` then finds these shops without a list written for the town. Social Café shares its place files with Market Town (`ARC-363`, `ARC-35` check 3), so its `store` changes with it;
Lakeside and Bodies Yard do not change.

What a shop has *today*, and its prices, stays unknown until one has been there or been told (E-9).

**D-b4. Readers.** The LM seat's name book, the agent adapter, and the clients' lists of ways. `rule`, `motivated` and `drive` do not decide by names and do not change.

**D-b5. Larger towns.** R-2 fails where a resident's shops fall off the 32 places of `ways`, and so stops a 100-person town before it is run. The repair is movement's and is not designed here (G-D1-4).

### 5.3 Commits (after #871)

| Commit | Work | Validation | Review |
| --- | --- | --- | --- |
| C1 | [ ] `systems/naming`: action, provider, refusal at load; `MODULE_SPEC.md`; notes on `ARC-363` and `ARC-281`; a new ARC record | [ ] resident and visitor; a private place absent; localised form; world without the line byte-identical; one place more than `known_names_at_most` refused, at the default and at Saltmarsh's 2; Saltmarsh's own tags in the rule | [ ] |
| C2 | [ ] LM reader and labels; agent adapter; clients | [ ] a far, never visited shop shows its name with its kind; two places of one name keep ` (n)`; in a world without the line, prompts are byte-identical to those of the base | [ ] |
| C3 | [ ] the line and the tags of D-b3 in the generator; R-2. With Q-6: the tag on the `store` of both towns, and `configure/naming.yaml` **in Market Town only**. `ARC-35` check 3 refuses that file today in either town, since `naming` is neither a market pack nor in `GENERIC_PACKS`. A note on `ARC-35` and the check admit it for Market Town alone; `naming` does not become a generic pack, and in Social Café the file stays refused | [ ] the check: `configure/naming.yaml` accepted in Market Town, refused in Social Café, another pack's file refused in both. Saltmarsh passes R-2. R-2 for all residents: Market Town, and 30 residents, seeds 1 to 5; the visitor gets no `known-names`; no archive's name in anybody's. At 100 residents the result is recorded; a FAIL is G-D1-4 and blocks 100-person runs, not this PR | [ ] |

**Mutants:** the tags `resident` or `public`, or the number 64, written in the code; the default permits; homes disclosed; the list given to somebody else; a visitor permitted; the archive's name given.

## 6. D1-c: the people they live with

`knows:` belongs to RI and is built by RI-a. This slice writes content only and **waits for RI-a**.

**D-c1.** For each household the generator writes both directions into the person files, at the levels **the operator ruled on 2026-12-22** (Q-RI-2): a couple `close`, adult relatives `friend`, roommates `friendly`. `pr-relationships-initial.md` §3.5
gives the basis for each and assigns the writing to the generator. The sources support the *order* of the three; none measures this pack's scale. The kind of household is the plan's (`town_plan.Household.kind`, from the census table). Where it
does not say which relative somebody is, that person is `friend` with each other adult there. Pre-registrations state these starts (I-LT-4), and anything measured about friendship leaves these pairs out.

**D-c2. One rule for both towns:** people who name the same place tagged `home` know each other. Market Town's Flats, tagged `apartments`, are one building for eleven: neighbours, about whom the rule says
nothing. Its author may write `knows:` by hand.

**D-c3.** Nothing enters the persona. "Shares a house with 1 other adult" stays as it is; who that is, the person reads in their own relation record.

| Commit | Work | Validation | Review |
| --- | --- | --- | --- |
| C1 | [ ] `town_people.py` writes `knows:`; R-4 | [ ] both directions; a single writes none; nobody outside the household; level by pair; same seed, same bytes; Saltmarsh. R-4 for all at 30 and 100 residents, seeds 1 to 5 | [ ] |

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
| C2 | [ ] scenario with the real binary and canned answers: two housemates 7.6 m apart, in Saltmarsh | [ ] the walk ends ≤ 2 100 mm away; then talk is offered; the first line is heard; the same after a restart in mid-walk | [ ] |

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

1. `validate --residents resident --first-food tools/worldgen/data/groceries.yaml`: **0 residents fail R-1 to R-4**, in Market Town (10 residents) and in the generated town at 30 residents, seeds 1 to 5. At 100 residents R-1, R-3 and R-4 hold, and R-2 is recorded (§5.3). Today R-1 fails for
   30 of 30, and for 9 of Market Town's 10 residents.
2. Free runs: 30 residents, **7 days**, 5 seeds, `rule` people. **0** food that no shift produced after genesis; money and goods conserved; **0** people who never ate. The last is easy, since everybody starts with a loaf: it would pass in a
   town where nobody ever shops. So each seed is also compared with the same run on today's town, recorded first:
   - people who bought or were given food **on days 4 to 7**, when the first food is gone: **no fewer than on today's town**;
   - people who ate on days 4 to 7: **no fewer than on today's town**;
   - food energy left in each person at the end of day 7, as a spread and not only a mean: **the lowest quarter no lower than on today's town**;
   - the first two for days 1 to 3, **without a bar**: somebody well supplied may rightly not shop yet.
   `drive` people the same way once #871 is merged, reported without a bar.
3. Every world that uses none of it keeps byte-identical goldens.
4. Order: a; c when RI-a is merged; b when #871 is merged; d. Each PR stands alone.

**Not acceptance.** Whether LM people then eat and talk needs paid sessions. **No paid 30-person run starts before #871 is merged and items 1 and 2 hold.** Proposed then, under its own registration and budget: seeds 101 and 102
again, reporting the share of person-sessions that neither ate nor spoke (13 of 60 before), and beside it how many got food after the start, how many ate on day 3 and the food energy at the end, since a loaf in hand alone lowers the first number. All four slices, walking speed (#845) and much other work differ from the old runs, so a fall would show that the town
as a whole works better and not which slice did it.

## 11. Invariants

- **I-D1-1** No kernel change, and nothing new that a person can ask the server to do. `know-name` is an entry of the Interaction List and not an act, as `acquaint` is in `relationships`.
- **I-D1-2** Every generated number has a cited cell or is named here as a modelling choice: the least days, the even draw, the cap on items. Each is a setting (§2.1), none a constant. The levels of §6 are the operator's ruling.
- **I-D1-3** Nothing is written into a persona, and no prompt line recommends an act.
- **I-D1-4** No refill after genesis.
- **I-D1-5** Defaults leave every other world byte-identical, prompts included. The repair of the hidden kind does change prompts; it is not part of this design, and lands outside #891's paid comparison.

## 12. Questions for the operator (all answered "yes" on 2026-12-29, items 7a to 7e)

*In two three-day trials of the generated 30-person town, 13 of 60 residents neither ate nor spoke. (Each trial counts its 30 residents once.) They began with no food, did not know where food was sold, and could not walk over to a housemate across the room.*

- **Q-1. Where should a resident's first food be: with the person, or lying in their home?**
  Recommended: with the person. The world cannot yet say whose food in a home is, so anyone could take it. Cost: people carry their groceries around, although others do not see them, and a household shares only by giving.
- **Q-2. Should each adult start with roughly one to two and a half days of food, the same for rich and poor?**
  Recommended: yes. After that nothing is refilled; people must shop. Cost: poverty does not show in the first days.
- **Q-3. You ruled that people know what *kind* of place each place is. May residents also know the *names* of their town's public places from the start?**
  Recommended: yes, residents only, and never private homes. The kind is already enough to find food; names let people arrange where to meet. They still do not know who is there or what is in stock. Cost: residents no longer discover the names of their own town.
- **Q-4.** Not asked: ruled on 2026-12-22 (Q-RI-2). Couples start close, adult relatives as friends and roommates as friendly.
- **Q-5. Residents run by a language model cannot walk up to a person in the same room; everybody else can. May we build this now, and keep it switched off until the paid comparison you approved (about 14 dollars) is finished?**
  Recommended: yes. Switching it on earlier would mix two changes in one comparison. Cost: until then these residents still cannot do it.
- **Q-6. Should Market Town, our hand-made 12-person town, follow the same starting rules, after that comparison is finished?**
  Recommended: yes. Nine of its ten residents start with less than a day's food. Cost: its reference recordings are made again, and later runs cannot be compared directly with earlier ones. Social Café, the smaller version of the same town, changes slightly too, because the two share their people and places; nobody there gets food.

### 12.1 Rulings this design touches

| Ruling | Here |
| --- | --- |
| 2026-12-22, the kind of a place and not its name; `ARC-363` item 3, the note on `ARC-281` | **widened** by Q-3, approved 2026-12-29 (item 7c) |
| Q-RI-1 to Q-RI-6 (2026-12-22), among them no line in the persona | kept |
| Q-DA-3: getting an item makes a person think again | kept |
| KB-1: the archive is found by going, hearing or reading a notice | kept, by the forbidding line of §5.2 |
| Realism: nothing put into the persona; I-LT-4 | kept |
| Market Town's food content (`FE-b`); I-LT-1 | **changed** by Q-6, approved 2026-12-29 (item 7e) |

**What moves with Q-6:** Market Town's person and place files and its new `configure/naming.yaml`; Social Café's **person files (the tag on six people) and its `store`**; the fingerprints, `scripts/baselines.txt` entries and recordings of both; `ARC-35`, by a note, and its check 3. Old saves keep their old start.

## 13. Gaps

- **G-D1-1** A shared kitchen: household, ownership, eating from a store.
- **G-D1-2** Poorer and richer households.
- **G-D1-3** Newcomers who know only a few places.
- **G-D1-4** `ways` ends at 32 places.
- **G-D1-5** Coworkers and neighbours start as strangers (`pr-large-towns.md` M4, by design).
- **G-D1-6** The generated town's grocery has four kinds.
- **G-D1-7** Somebody who works in a place that is not `public` (the office, the garage) does not get the name of their own workplace.
- **G-D1-8** A name can be known for a place beyond the 32 of `ways`, where it cannot be chosen. R-2 finds a resident whose food shops are all beyond it.

## 14. Red team, r1 (2026-12-24, NOT YET, eight changes)

| # | Change | Where |
| --- | --- | --- |
| 1 | One definition of resident, for the rule and the check | §2, D-a4, R-2, D-b1, D1-a C3 |
| 2 | Levels between housemates are already ruled | D-c1, §12 |
| 3 | "Hands" rests on ownership, not on a Controller's gap | §3, D-a1 |
| 4 | What #871 already repairs; the hidden kind goes to a lane of its own; R-2 asks for a name only where names are given | §1, §3, §5, D-b3, I-D1-5 |
| 5 | What the evidence counts; what the check does not find | §1, §2 |
| 6 | Dealt food follows the drawn days, and the distribution is tested | D-a2, D1-a C2 |
| 7 | "0 who never ate" is too easy | §10 |
| 8 | `know-name` is no act | I-D1-1 |

**r2 (2026-12-24, NOT YET, two changes and three wordings):** what `ARC-35` check 3 refuses (D1-a C3, D1-b C3, §12.1); seven free days, with the bar on days 4 to 7 (§10); how the dealt days fall (D-a2); which shops get a tag (D-b3); the words of Q-6.

**r4 (2026-12-29, after the operator's approval and its condition):** the amount told by kinds and energy instead of loaves; the numbers of §2.1 as settings; a town that is not shipped in every slice's tests; the two rulings that 7c and 7e change, by name; what is on main by now.

**r5 (2026-12-29, red team, four changes):** the check reads the same file as the generator, so it knows `days_least`; what comes out for three and four adults; which limit wins; energy by person. Found while trying it: the cap also bounds the drawn days where food is small.
