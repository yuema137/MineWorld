# PR FE-d — Food is eaten by the portion (amendment 1A to the FE-a food-energy engine)

**Lifecycle:** `DESIGN FROZEN 2026-11-29 (operator approved in the primary session: every question answered as recommended)`. Revision 2, red-team findings applied (FREEZE-AFTER-FIXES, _reviews/fe-d-606.md).
Q-FEd-1 … Q-FEd-8 ruled as recommended (operator, 2026-11-29: "几个问题都按照你的推荐来就行了"), including the
recommended Q-FEd-7 variant and the Q-FEd-8 counting reading, and accepting that existing Lakeside saves will not
load in the new version. The direction was already ruled (operator ruling 1A, 2026-11-29, quoted in §0).
Implementation requires a fresh execution session. Review disposition: §10.

**Amends:** [`pr-fe-a-food-energy-engine.md`](pr-fe-a-food-energy-engine.md) (DESIGN FROZEN 2026-11-27, merged as #555)
§3.1 and §3.2. Its §3.2 bullet "**One inventory unit = one whole serving.** No fractional inventory, unpacking or
recipes" is replaced as §3 states. A dated note in FE-a §3 points here. `ARC-370`'s "Serving" bullet is amended by
a new ARC record written in C0.
**Step:** [`step-fe-food-energy.md`](step-fe-food-energy.md) (STEP DESIGN FROZEN 2026-11-27). This PR is FE-d in §3
of the step.
**Unblocks:** [`pr-fe-b-market-town-food-content.md`](pr-fe-b-market-town-food-content.md) (DESIGN FROZEN
2026-11-28; draft PR #597). FE-b's S35 AC-Nd-2 FAIL (§10.3 on the FE-b branch) is the reason for this amendment.
**Interacts with:** [`pr-fe-c-chance-cap.md`](pr-fe-c-chance-cap.md) (DESIGN FROZEN 2026-11-28; §3.7 here).

**Design session:** worktree `/Users/yuema137/mineworld-worktrees/fe-portion-design`, branch
`docs/pr-design-fe-portion`, audit base `origin/main @ 407369f6`, with the FE-b branch `origin/mvp0/pr-fe-b @ ec488286`
read for its evidence. Docs only. No build, test, model or heavy job was run.

---

## 0. The ruling and the problem

**Operator ruling 1A, 2026-11-29 (relayed by the coordinator):** food is eaten by the portion. One eat consumes at
most about one meal's worth of a food item. The remainder stays in the person's holdings for later meals, the way
people eat a loaf of bread over several meals. The ruling amends the frozen FE-a engine. FE-b's content does not
change, and the AC-Nd-2 rerun waits for this amendment (FE-b §10.7).

**The problem, measured.** FE-b's Market Town has realistic whole servings. A loaf is 1 508 kcal for 267 ¢, and a
sandwich is 520 kcal. Today one `eat` uses one whole inventory unit
(`systems/consumption/src/system.rs:69,79`, count 1). A hungry resident eats at reserve ≤ 800 kcal, so a loaf
refills them to the cap and wastes up to ~300 kcal. That loaf then covers most of a day. On FE-b's head, 8 of 11
seats ate only once on day 2 or 3, so AC-Nd-2 ("eats ≥ 2 nourishing items on each of days 2–3",
`tools/cli/tests/needs_town.rs:7–9`) FAILs. Residents also buy mostly bread: in FB-A1, seed 7, there were 15.2 loaves
and 2.9 sandwiches a day.

**Forbidden fixes (FE-b §5.4, the ruling).** Retuning thresholds such as `eat_from`, `fetch_from`, the AC-Nd-2 count
or the daily use is forbidden. Changing content is also forbidden: no half-loaf item, no new kinds, no price or kcal
edits. This PR changes the engine only. What AC-Nd-2 *counts* once eating is by the portion is not decided here. It
is put to the operator as Q-FEd-8.

## 1. Questions for the operator (plain language, each with a recommendation)

**Ruled 2026-11-29 (operator, primary session):** every question below is answered as recommended.

Every row is **pending operator** (revision 2). The red team accepted each recommendation (`_reviews/fe-d-606.md`,
"The operator questions, ready to answer").

| # | Question | Recommendation |
| --- | --- | --- |
| **Q-FEd-1** | **How big is "one meal"?** We need a number for the most food energy one eat can take. The UK public-health guidance "400-600-600" (Public Health England, *One You*, 6 March 2018) suggests about 400 kcal for breakfast and 600 kcal each for lunch and dinner, inside the same 2 000 kcal day our default already uses. Choose: **(a)** 600 kcal, the main-meal figure, as the default, which any world can change in `configure/needs.yaml` (`meal_kcal`). **(b)** 667 kcal, a third of 2 000. **(c)** A different size for each meal of the day. | **(a) 600 kcal, configurable.** It is a published figure, not a value we made up. A third of the day is our own arithmetic. Meal-of-day sizes would make the server know about breakfast, which it should not. |
| **Q-FEd-2** | **How is food split?** **(a) Equal portions per food.** A food bigger than one meal is split into the fewest equal portions that each fit one meal. A 1 508 kcal loaf with 600 kcal meals becomes 3 portions of about 503 kcal. A sandwich (520 kcal) or anything smaller stays one portion and is eaten whole, exactly as today. **(b) "Eat until full, at most one meal."** Each eat takes whatever the person can still absorb, up to 600 kcal. That gives uneven leftovers, a kcal number stored on each held loaf, and tiny bites when someone is nearly full. | **(a).** No authored content changes. It is exact in whole kcal (the portions of a loaf add up to exactly 1 508). Small foods behave as today. Leftovers are counted in portions ("2 of 3 left"), which people read easily. When the *hunger rule* makes a resident eat (at ≤ 800 kcal), a ≤ 600 kcal portion never hits the full bar, so nothing is wasted. That holds only for hunger-driven eating; random snacking is Q-FEd-7. For Market Town, 600 or 667 gives the same result: the loaf is 3 portions either way and every other food is ≤ 520 kcal. |
| **Q-FEd-3** | **Can a part-eaten loaf be given, sold or put down?** **(a)** No. The opened one stays with the eater until it is finished. Whole loaves still move as today. Shops never eat, so a shop never holds an opened unit. A *person* who sells things never advertises an opened unit as for sale (§3.3). **(b)** Yes, with its leftovers. A receiver who already holds an opened loaf would then have two, and the rules get more complicated. | **(a).** It is simple, and it can never create or destroy food energy. Trying to give the only, opened loaf is refused with a named reason: `inventory-unit-opened`. |
| **Q-FEd-4** | **Old saves.** Leftovers are new saved state in `inventory`, so `inventory` and `needs` change version. **Every existing save of Lakeside and Market Town** (the two worlds with inventory) then stops loading in the new build, with an explicit error naming `inventory`. They still play in the old build. Market Town saves are already refused since FE-a (C-FE-2) and are replaced by FE-b's content anyway. Lakeside is the new loss. Social Café and Bodies Yard do not use inventory and are unaffected. | **Yes, accept it** (same policy as C-FE-2: no migration before a stable save contract, `CLAUDE.md` §4 rule 12). The CHANGELOG says so. |
| **Q-FEd-5** | **Show leftovers in the clients?** For example, the HUD reads "Bread ×1 (2 of 3 portions left)" in 2D and 3D, in English and Chinese, with the agent and LM views saying the same. | **Yes, in this PR.** Otherwise a player eats bread and sees it "still there" with no explanation. |
| **Q-FEd-6** | **Execution authority once frozen.** | A fresh Claude Opus 5.5 session implements up to READY FOR OPERATOR REVIEW. The coordinator runs the heavy Market Town acceptance (§5) in a shared slot. There is no merge, no paid call and no model. |
| **Q-FEd-7** | **Snacking by chance.** Residents now carry an opened loaf for hours between meals. Besides the hunger rule, residents have a "try something on offer" habit (20 of 100 decisions), and it can pick *eat* even when they are not hungry. Under FE-b food was eaten as soon as it was bought, so this rarely mattered. Now it can nibble the loaf near a full bar and waste most of a portion. Choose: **(a)** residents who have a hunger bar eat only when the hunger rule decides. The random habit no longer picks food that feeds them (any food or drink with more than 0 kcal for them). Zero-kcal coffee and tea stay pickable: FE-c's chance buys of them must still be drunk, or they would pile up toward the 6-item hand limit. People without a hunger bar (Lakeside, where the random habit is the only eater) are unchanged. This is a small change to the rule controller. **(b)** keep random snacking. Food is then still conserved, but the guarantee that the store's bread alone can feed everyone is no longer proven. It becomes a measured check (FB-S1), and the waste shows up in the numbers. | **(a).** It keeps the "no waste" and stock proofs, keeps meals meal-shaped (which AC-Nd-2 and the eating-hour check measure), and touches only residents with a hunger bar. Its precedent is FE-c, an operator-approved controller change. §3.7 gives both variants in full. |
| **Q-FEd-8** | **What "eats twice a day" counts.** The check (AC-Nd-2) counts how many times each resident eats nourishing food on days 2 and 3, and needs at least 2. It was written when each eat used up a whole item. With portions, eating a third of a loaf is an eat that uses no whole item. Should each **portion eaten count as one eat**, with the threshold of 2 unchanged? The report would also split the counted eats into "while hungry" (reserve ≤ 800 kcal) and "not hungry", so you can see whether meals or nibbles produced the pass. | **Yes, count portions, threshold unchanged, with the hungry/not-hungry split reported but not gated.** This is the faithful reading of "eats" once the unit of eating is the portion. It still changes what a gated check measures, so it needs your explicit yes. |

## 2. Source audit (base `origin/main @ 407369f6`)

| Area | Path | Finding |
| --- | --- | --- |
| Eat/drink interaction | `systems/consumption/src/system.rs:60–82` | `validate` checks the category and then `mineworld_inventory::admit_consumption(world, eater, item, 1)`. `resolve` states `mineworld_inventory::consume(.., item, 1)`, one whole unit, and nothing else. Consumption owns nothing and depends on inventory (registry) and item (crate). It has no needs dependency (`Cargo.toml`). |
| Offers | `systems/consumption/src/offer.rs:31–53` | One complete `eat`/`drink` per edible/drinkable kind in `Holdings::held()`. |
| Holdings | `systems/inventory/src/component.rs` | `Holdings { held: Vec<Held { item, count }> }`, sorted, no zero entry, component `holdings` schema 1. Disclosed with `capacity` to the holder and, for a Place, to anyone perceiving it (`system.rs:144–170`). |
| Inventory facts | `systems/inventory/src/event.rs` | `stocked`, `items-transferred`, `items-produced`, `items-consumed`, all schema 1, each with a `count`. `InventorySystem::VERSION` 1 (`system.rs:51`). |
| Inventory rules | `systems/inventory/src/admit.rs:51,78,166,220` | `can_take` (Person capacity 6 via `Holdings::total`), `admit_transfer`, `admit_production`, `admit_consumption`. Every mover asks `admit_transfer`: item-transfer give (`item-transfer/src/system.rs:96,127`), put-down/pick-up (`hands.rs:119,138`), economy sale (`economy/src/sale.rs:156`). It is the single choke point for units moving. |
| Needs fold | `systems/needs/src/system.rs:110–113, 243–272`; `food_energy.rs:87–93` | On `items-consumed` by a person with a reserve: `Reserve::fed(at, D, K, count)` = `min(C·86 400, N(t) + K·count·86 400)`. `needs` subscribes to inventory's published type (no registry dependency, `ARC-28`). `NeedsSystem::VERSION` 2. |
| Needs parameters | `systems/needs/src/interactions.rs:12–13, 221–226, 272–273` | `hunger_model` (base only) and `energy_kcal_per_day` (actor-scoped, default 2 000). No meal size. |
| Needs disclosure | `systems/needs/src/disclose.rs:27–80` | `nourishment[]` (held kinds) and `kinds[]` (every food kind) carry the motivation score `hunger`, `energy_kcal` and `serving`. |
| Rule controller | `cognition/rule-controller/src/needs.rs:13,18,255,263,599–606`; `fetch.rs:264` | Eat band at hunger ≥ `eat_from` 600, i.e. reserve ≤ 800 kcal at D = 2 000. It picks the held kind that nourishes most. The fetch band runs at hunger ≥ 600 **and nothing nourishing held**. The controller reads `needs` by slug and JSON, never through the crate (`ARC-35` check 2). |
| Chance band | `cognition/rule-controller/src/offered.rs:51–83`; `paced.rs:118–135` (`DECIDED_BY_NAME`); `fetch.rs:405–425` (`beyond_chance_budget`); `needs.rs:686–692` | On 20 of 100 consults it attempts a random available complete affordance whose type is not in `DECIDED_BY_NAME`. That list does **not** contain `eat`/`drink`, and `beyond_chance_budget` excludes only `buy`. So any held food or drink is a chance pick, at any reserve. This matters under FE-d: an opened loaf is held between meals (Q-FEd-7, §3.7). |
| Person sellers | `systems/economy/src/sale.rs:32–37` (`Seller::Person`), `:146–151` (`judge_goods` → `OUT_OF_STOCK`); `offer.rs:51–64` (`asks_view`), `:66–80` (`wealth`) | A living Person with `Asks` sells for itself. Its asks view and the out-of-stock check read `Holdings.count`. `wealth()` values each held unit at its kind's reference value. |
| AC-1 check 2 | `tests/acceptance/tests/ac1_composability.rs:68–75` (the six market packs, consumption among them), `:651–659` (`FRAMEWORK`), `:884–915` (check 2), `:1044` (`GENERIC_PACKS`, needs among them) | (i) every direct dependent of a market pack lives under `systems/`; (ii) no normal/build path from `FRAMEWORK` (kernel, contracts, persistence, server, authoring, sdk, rule-controller) to a market pack; (iii) no code outside `systems/`, `worlds/`, `tests/acceptance/` names a market crate. A consumption → needs edge is a market pack depending on a generic pack, inside `systems/`. No `FRAMEWORK` crate depends on `mineworld-needs` (only `tools/cli`, `systems/needs`, `systems/installed` name it). **The edge violates none of the three rules** (red-team point 1). |
| Needs ↔ consumption crates | `systems/needs/Cargo.toml` | Needs has a **dev-dependency** on `mineworld-consumption`, used only by integration tests (`systems/needs/tests/{reactions,lazy,food_energy}.rs`, `support/mod.rs`), not by any `src` unit test. Cargo permits the dev-dependency cycle that consumption → needs creates. Integration tests link the single normal `mineworld-needs` library, so no duplicate-type problem arises. C0 confirms it builds. |
| Configuration drift | `docs/decisions/ARC-63.md:90–94`; `systems/needs/src/system.rs:104–108` | `needs-interactions-configured` is a genesis fact, and an edited section is refused at resume. `Nourishment` is inserted only by the genesis `nourishment-assigned`. So `meal_kcal` and every kind's `K` are fixed for a save's whole life. |
| Motivated | `cognition/motivated/src/considerations.rs:66,185,219–221` | `FOOD_OFFERS = ["eat","drink","buy"]`. "Carries food" reads `nourishment[]`. |
| Oracles | `tools/cli/tests/needs_town.rs:7–30, 378–434`; `tools/cli/tests/market/mod.rs` (Ledger); FE-b branch `tools/cli/tests/food_liquidity.rs` | AC-Nd-2 counts a person's nourishing `items-consumed` per day ("meals"). CP-4 and FE-b's ledgers replay holdings from the four inventory facts. |
| Save bound | `tools/cli/tests/market_town.rs:157–181` | ASRB-1 ≤ 96 MiB at 300 days. ASRB-2 ≤ 0.28 MiB/day from day 30 to 300. Last measured on main's (pre-FE-b) content: 100 036 608 B = 95.40 MiB, seed 7 (`_reviews/s34d1-551.md`). Operator ruling 3A: the bound stays. |
| Persistence | `persistence/src/replay.rs:126–160` | A saved composition whose declarations differ is refused. The same system with a different version gives `PersistedSystemOutdated`/`TooNew`; otherwise it gives `CompositionDiffers`. Any new owned component, fact or subscription changes a declaration. |
| Worlds with inventory | `worlds/lakeside/world.yaml` (inventory, consumption, item-transfer; no needs); `worlds/market-town/world.yaml` (all, with needs); `tools/cli/tests/worlds/commute-town` (test world) | Social Café and Bodies Yard compose no inventory. Lakeside also installs the third-party `fishing` pack, which depends on inventory's crate (`ARC-77`). Inventory's public API must therefore change additively only. |

## 3. Contracts and invariants (frozen at freeze)

### 3.1 The portion rule

- **Meal size.** `configure/needs.yaml` gains `meal_kcal`: base only, 1 … 100 000, default **600**, legal only in
  food-energy mode. In unitless mode it is refused wherever written, with the existing code
  `needs-model-parameter-conflict`. Reference: Public Health England, "Plans to cut excess calorie consumption
  unveiled", gov.uk news, 6 March 2018
  (https://www.gov.uk/government/news/plans-to-cut-excess-calorie-consumption-unveiled, read 2026-11-29: "Aim for 400
  calories at breakfast, and 600 for lunch and dinner"), the *One You* "400-600-600" tip. It suggests about 400 kcal at breakfast and
  600 kcal at lunch and at dinner, inside the 2 000 kcal reference day that FE-a already cites (21 CFR 101.9(c)(9)).
  It is a game default, not personal advice. It is base only because a kind's portions must be the same for every
  eater, so the actor-scoped daily use cannot set it. An actor class whose daily use (its capacity C) is below
  `meal_kcal` may meet a portion larger than its capacity. FE-a's cap clamps the fold, so this is harmless, and it
  is allowed: no refusal.
- **Portions per kind.** For a food-energy kind of `K` kcal: `n(K) = max(1, ⌈K / M⌉)` portions, where `M` is the
  world's `meal_kcal`. `n = 1` for `K ≤ M` and for `K = 0`. In the unitless model, and in any world without `needs`,
  every kind has `n = 1`. `n` is never authored and is computed from `K` and `M` by `needs` (§3.3), so no item file
  changes. `n` is a property of the **kind**, the same for every eater. It does not depend on whether the eater has
  `Needs`. **Bound:** `K ≤ 100 000` (FE-a `MAX_KCAL`) and `M ≥ 1`, so `1 ≤ n ≤ 100 000`. `Portions` is validated to
  `1 … 100 000` wherever it is decoded (§3.2).
- **Exact energy per portion, in one order.** Portions are numbered `j = 1 … n` in the order they are eaten.
  Portion `j` carries `k_j = ⌊K·j/n⌋ − ⌊K·(j−1)/n⌋` kcal. The fact (§3.3) records `left`, the portions remaining
  **after** the eat, so **`j = of − left`**; this is the only formula the fold, the oracles and the tests use. Each
  `k_j ≤ ⌈K/n⌉ ≤ M`, and `Σ k_j = ⌊K·n/n⌋ = K` exactly. **Width:** `K·j` reaches `100 000 × 100 000 = 10¹⁰ > u32::MAX`,
  so `n` and every `k_j` are computed in `u64` (each product ≤ 10¹⁰), then narrowed to `u32` (each `k_j ≤ M ≤ 100 000`).
  The reserve fold keeps FE-a's `i128`. Examples with M = 600:

  | Kind | K | n | portions (kcal) |
  | --- | --- | --- | --- |
  | loaf | 1 508 | 3 | j = 1, 2, 3: 502, 503, 503 (⌊1 508/3⌋ = 502, ⌊3 016/3⌋ − 502 = 503, 1 508 − 1 005 = 503) |
  | sandwich | 520 | 1 | 520 (unchanged) |
  | cake, soup, croissant, milk, juice, apple | ≤ 410 | 1 | whole (unchanged) |
  | coffee, tea | 0 | 1 | 0, no fold (unchanged) |

- **One eat, one portion.** An `eat` or `drink` of a kind with `n = 1` is exactly today's whole-unit consumption.
  For `n ≥ 2`, it uses one portion of the holder's opened unit of that kind. If none is open, it opens one whole unit
  first. The unit leaves holdings with its last portion. The reserve fold is FE-a's
  `min(C·86 400, N(t) + k_j·86 400)`, so the cap, zero and `i128` arithmetic are unchanged.
- Nothing else changes in FE-a §3.1: one hunger state, the same rate asleep and awake, no Process, no runtime fact
  from `needs`, no draw. The motivation projection stays `⌈1 000·min(K, C)/C⌉` on the whole kind. It ranks kinds for
  fetch and eat, and FE-b's proof uses it (bread 754 > milk 75 …). An opened kind keeps its kind's score.

### 3.2 Representation (strong types, no blob)

- **Inventory owns partly used units, in a domain-neutral vocabulary.** A portion is "one of `n` equal shares of a
  unit". Inventory never sees kcal.
  - `Portions(NonZeroU32)`: a count of portions, `1 … 100 000` (`MAX_PORTIONS`, an inventory constant equal to
    the largest `n`, §3.1). It is checked at construction and when a fact or component is decoded. A value outside
    the range is refused by the owner as a fault, never clamped.
  - New owned component **`OpenedUnits`** (`opened-units`, schema 1) on a holder. It is a sorted list of
    `Opened { item: ItemId, left: Portions, of: Portions }` with invariants `1 ≤ left < of`, `of ≥ 2`, and **at most
    one opened unit per kind per holder**. It is absent when nothing is open and is built only through checked
    methods, like `Holdings`.
  - **`Holdings.count(item)` keeps counting units held, whole or opened.** An opened unit is one of them, so
    `count ≥ 1` whenever an `Opened` entry exists. `holdings` stays schema 1 with an unchanged JSON shape. Every
    existing reader (clients, oracles, economy listings, the third-party fishing pack) keeps reading a truthful count
    of units held, and capacity (`can_take`, 6 per Person) is unchanged: an opened loaf still takes a hand.
  - New helper `mineworld_inventory::intact(world, holder, item) -> u32` = `count − (1 if opened)`. This is additive
    public API.
- **Needs** stores nothing new per bite. The portion's kcal is computed from the fact (§3.3) and the kind's existing
  `Nourishment::FoodEnergy { energy_kcal }`. `Nourishment` keeps schema 2 and its shape.
- Rejected: an `f32`/`f64` fraction, remaining kcal stored on inventory (a domain unit in a domain-neutral pack), a
  JSON `metadata` field on `Held`, and a leftover store in `needs` (§3.8).

### 3.3 Facts, ownership and the eat flow

- **New inventory fact `portion-used { holder, item, of: Portions, left: u32 }`** (schema 1, visible to the holder,
  like `items-consumed`). It says one portion of a unit of `item` divided into `of` was used up, and `left` portions
  of that unit remain (`0` means the unit is gone). Its only constructor is
  `mineworld_inventory::use_portion(world, holder, item, of) -> Result<Emission, Rejection>`, which asks the new
  `admit_portion` first (`ARC-26` item 3: the owner decides).
  - `admit_portion` admits a living Person holder with `count(item) ≥ 1`, a declared kind and `of ≥ 2`. If an opened
    unit of `item` exists, its `of` must equal the argument. `left` is computed by the constructor: `opened.left − 1`,
    or `of − 1` when it opens a unit. Otherwise it refuses with `Rejection::PreconditionFailed`.
  - Reduction, by inventory alone: it re-checks `admit_portion` and that the fact's `left` equals what it computes.
    If `left > 0` it writes `OpenedUnits` (opens or decrements the unit). If `left = 0` it removes the opened entry
    and the unit from `Holdings` in the **same reduction**. A mismatch is `FactRefusedByOwner`.
- **Units that move or are used whole are intact units only.** `admit_transfer` and `admit_consumption` compare
  `count` with `intact(...)` instead of `count(...)`. Asking to move or wholly consume more than the intact units
  refuses with `Rejection::System { code: "inventory-unit-opened" }` when the shortfall is only the opened unit, and
  `PreconditionFailed` otherwise. That covers give, put-down, pick-up (places never hold opened units), and every
  sale: a shop sells from its operator Organization, which never eats; a person seller is the case below. No mover
  pack changes its own *rules*: inventory decides. The item-transfer offers that are built from `Holdings`
  (`item-transfer/src/offer.rs:36`) mark such a give/put-down unavailable with that code (audited in C2), so a
  controller is never offered an action that must fail.
- **Person sellers (`Seller::Person`, `economy/src/sale.rs:32–37`).** A living Person with `Asks` sells its own
  holdings. In C2, economy's `asks_view` (`offer.rs:51–64`, "holds one now") and `judge_goods`'s `OUT_OF_STOCK`
  check (`sale.rs:146–151`) read `mineworld_inventory::intact(...)` instead of `Holdings.count`. A person whose only
  unit of a kind is opened then neither advertises it nor gets a `buy` that inventory must refuse: the buyer sees
  the existing `out-of-stock` refusal. C2 audits the haggle/proposal paths (`haggle.rs`, `proposal.rs`) for the same
  read and changes any it finds. Test: a person seller holding one opened loaf shows no available bread ask, and a
  `buy` is refused `out-of-stock` with nothing moving; with one opened and one whole loaf it sells the whole one.
  Market Town has no person asks for food (FE-b P4), so this guards other worlds and players.
- **`wealth()` is unchanged, and recorded as accepted.** `economy/src/offer.rs:66–80` values a holder's units at
  `count × reference value`, so an opened loaf counts at its full reference value. Wealth is a disclosed estimate
  (`ARC-114`), not a price or a money movement, and no rule or proof reads it. Valuing a part-eaten unit pro rata
  would put portion arithmetic into economy for no consumer.
- **Consumption decides the bite.** `resolve` asks `mineworld_needs::portions(world, item) -> Portions`. When it is
  1 (also when `needs` is not installed, unitless, or the kind has no nourishment), it states `items-consumed` count
  1 exactly as today. Otherwise it states `portion-used` with `of = n`. Exactly **one fact per eat**, never both.
  `validate` runs the same check (`admit_consumption` or `admit_portion`), so validation and resolution cannot
  disagree.
  - Dependency: consumption gains a **Cargo** dependency on `mineworld-needs`, a sibling pack named by path
    (`docs/MODULE_SPEC.md` §3.1), to read its published function. It adds **no registry dependency**, so a world
    without `needs` installs and behaves as today. The precedent is a sibling pack reading another's published
    *state* through its crate: needs reads inventory's `Holdings` (`systems/needs/Cargo.toml`: "Types only, never a
    system dependency … decoded and read through their published types"), economy reads `Holdings`, and consumption
    reads item's `ItemKind`. `mineworld_needs::portions` reads only `needs`' own `Nourishment` and base `meal_kcal`.
    Needs gains no normal dependency. The only crate cycle is needs' existing *dev*-dependency on consumption, which
    Cargo permits (§2). AC-1 check 2 is not affected (§2 row, red-team point 1).
  - **What `portions(world, item)` returns.** It returns `n(K)` from §3.1 for a kind with
    `Nourishment::FoodEnergy { energy_kcal: K }` in a food-energy world. It returns `1` when `needs` is not installed,
    the world is unitless, or the kind has no `Nourishment`. It depends on the kind only, never on the eater: a
    person without `Needs` eats the same portions (and its fold writes nothing, as FE-a).
- **Needs folds `portion-used`.** It subscribes to the new published type and computes `j = of − left` and
  `k_j = ⌊K·j/of⌋ − ⌊K·(j−1)/of⌋` (§3.1, `u64`), with `K` from the kind's `Nourishment`. For the loaf that is 502
  when `left = 2`, then 503 and 503, the same order as §3.1 and D-E1. If `of ≠ portions(world, item)`, needs refuses
  the fold through its own subscriber-refusal path, the same one as `needs-reserve-read-before-stored`
  (`systems/needs/src/system.rs::refused`/`backward`), with code **`needs-portion-count-differs`**. It is a bug guard:
  a `portion-used` that needs cannot fold. `items-consumed` keeps its FE-a fold unchanged.
- **A unit can never be stranded by a configuration change.** An opened unit's `of` is fixed when it is opened.
  `meal_kcal` and every kind's `K` are genesis facts (`needs-interactions-configured`, `nourishment-assigned`). A
  save whose `configure/needs.yaml` was edited is refused at resume as configuration drift (`ARC-63.md:90–94`), and
  `Nourishment` is never written after genesis (§2). So `portions(world, item)` equals every opened unit's `of` for
  the save's whole life: an opened unit can always be eaten to the end. The `of` checks in `admit_portion` and in the
  needs fold are bug guards, not reachable states.
- **Conservation invariant (I-FEd-1).** For every person and kind, the kcal credited from all `portion-used` facts
  of one unit sum to exactly `K`, and an opened unit can be neither transferred nor wholly consumed. So food energy
  enters a reserve only by eating, at most `K` per unit, the same bound FE-a had. Whether every unit also gives its
  full `K` (no cap waste) depends on who eats the later portions: §3.7, Q-FEd-7.

### 3.4 Version table

| Contract | Before | After |
| --- | --- | --- |
| `InventorySystem` system version | 1 | **2** (new owned component, new fact). Old saves get `PersistedSystemOutdated { inventory }` |
| `holdings`, `stocked`, `items-transferred`, `items-produced`, `items-consumed` | 1 | 1, unchanged shape |
| `opened-units` component and its holder record; `portion-used` event | — | 1 (new) |
| `NeedsSystem` system version | 2 | **3** (new subscription, new parameter) |
| `needs-interactions-configured`, `needs-interactions` | 2 | **3** (adds `meal_kcal`) |
| `Needs`, `Nourishment`, `needs-assigned`, `nourishment-assigned` | 2 | 2, unchanged shape |
| The holder-disclosed `needs` record | 2 | **3** (red-team F7). It gains `portions` on `kinds[]`/`nourishment[]` entries (§3.5). Readers select by schema (FE-a §3.8): the rule controller's and motivated's `NEEDS_SCHEMAS`, `needs.gd`, the agent's `food_energy.py` and the LM `situation.py` each accept 3 in C3/C4, with 3 read as 2 plus `portions`. Before accepting, C3 audits each for `deny_unknown_fields`-style strictness |
| `ConsumptionSystem` | 1 | 2 (declaration adds `.emitting::<PortionUsed>()`) |
| Every other pack; save container format | — | unchanged |

### 3.5 Disclosure and views

- Inventory discloses `opened-units` to the holder only (a Person's own record, beside `holdings`):
  `{ opened: [{ item, left, of }] }`, in `ItemId` order, absent when empty.
- `needs`' `kinds[]` and `nourishment[]` entries gain `portions` (integer ≥ 2) only when `n ≥ 2`, so a reader can say
  "a loaf feeds 3 meals" without computing it. No client, agent or prompt computes `n`, `k_j` or kcal (FE-a §3.8
  rule kept).
- Clients (Q-FEd-5): the shared holdings reader shows an opened kind as
  `"<name> ×<count> (<left> of <of> portions left)"` in en and zh_Hans, through new gettext keys in
  `clients/shared/settings/locale/{en,zh_Hans}.po`. The agent view's held line gains optional
  `opened: { left, of }`, and the LM gets one bounded line. A malformed `opened-units` record shows no suffix and
  never alters the count (strict read, as FE-a C4).
- No `needs` reading or rule enters a client. `scripts/check_client_rules.py` passes unmodified.

### 3.6 Persistence and save size

- **No fact per bite beyond the eat itself.** One eat writes one fact, `items-consumed` or `portion-used`, exactly as
  one eat does today. Needs still writes no runtime fact, and no snapshot-only state is added except `OpenedUnits`:
  at most one entry per kind a person has started, in practice ≤ 1–2 per seat, a few dozen bytes per snapshot.
- **What grows is the number of eats**, because a loaf is now three meals instead of one. Estimate from FE-b's FB-A1
  (seed 7, 30 days, FE-b head): consumptions 18.5/day and purchases 18.1/day (bread 15.2, sandwich 2.9). The town
  needs ≈ 11 × 2 000 = 22 000 kcal/day. Sandwiches give ≈ 1 500, so bread supplies ≈ 20 500 kcal/day, now with no cap
  waste: ≈ 13.6 loaves/day. Purchases fall to ≈ 16.5/day (13.6 loaves + 2.9 sandwiches), −1.6/day ≈ −4.8 facts/day,
  since a sale states `sold`, `money-transferred`, `items-transferred`. Eats rise to ≈ 44/day (≈ 41 portion eats +
  2.9 sandwiches), +25 eat facts/day. The net is ≈ **+20 facts/day town-wide** versus the FE-b head, ≈ 6 000 facts
  over 300 days. This assumes Q-FEd-7 (a). Under (b), chance nibbles add eats, and possibly purchases, beyond it.
- **Against the bound.** The 95.40 MiB measurement is main's pre-FE-b content, which states 69.5 consumptions and
  69.8 purchases a day (FB-A1 base). That is ≈ 279 food facts/day, against ≈ 44 + 3 × 16.5 ≈ **94/day** with FE-b +
  FE-d. Food facts would stay at about a third of the volume that measured 95.40 MiB. **What this does not show**
  (red-team F6):
  - Bytes per fact are unknown. ASRB-2's real headroom is 0.28 − 0.270 = 0.010 MiB/day ≈ 10.5 KB/day
    (`_reviews/s34d1-551.md:118`), and +20 facts at a few hundred bytes each is the same order.
  - The protection comes entirely from FE-b's fact reduction, which no ASRB run on the FE-b head has measured yet.
  - Other lanes (nightlife N1/N2, dialogue memory DM-3) draw on the same 0.6 MiB margin.
- **So the estimate is a direction, not evidence.** C4 **first** records the FE-b head's ASRB-1/2/3 bytes and its
  bytes per fact type (journal rows by event type × mean encoded size) as the baseline, before any FE-d run. The
  FE-d run then reports the same table. The 300-day ASRB-1/ASRB-2 run on the FE-b + FE-d head is a **gated**
  acceptance (§5 D-S1). If it FAILs, the change returns to the operator with both tables. Operator ruling 3A's
  redundant-fact lane is not relied on.
- Kill/resume and close/reopen reproduce `OpenedUnits` from facts and snapshots like any component (E4 pattern).
  Replay of a `portion-used` fact uses only the fact and owner state, with no clock and no draw.
- Old saves: Q-FEd-4. Refusals keep logically committed contents unchanged (FE-a §3.7 policy), proven on a scratch
  copy of a pre-FE-d Lakeside save.

### 3.7 Interaction with buy, stock, FE-b's proof, FE-c and the controllers

- **Buy / economy.** Shop sales are unchanged: a shop sells from its operator Organization, which never eats, so it
  never holds an opened unit. Person sellers read intact units (§3.3). Prices remain per unit, and a loaf still costs
  267 ¢ for its three meals.
- **The chance band and opened units (red-team F1).** Under FE-a/FE-b food was eaten soon after it was bought.
  Under FE-d an opened loaf is held for hours between meals, at a reserve above the eat band's line. The chance band
  (§2 row) can pick `eat` then, and a portion eaten near the cap is mostly wasted. Per *eat* the waste is at most one
  portion (≤ M). Per *unit*, all `n − 1` later portions can be wasted. So "a unit gives its full `K`" holds only if
  every portion is eaten by the eat band. The design gives two variants, chosen by **Q-FEd-7** (pending operator).

  **Variant (a), recommended: residents with a food-energy hunger bar no longer pick food that feeds them by chance.**
  - *Change (rule controller, one predicate).* The chance band's exclusion (`offered::attempt`'s `excluded`
    closure, built in `paced.rs` beside `NeedsPolicy::beyond_chance_budget`, `fetch.rs:405–425`) also excludes
    an `eat`/`drink` (`needs::FEEDING`, item from `needs::fed_item`) **of a kind that nourishes me** (my disclosed
    `kinds[]` motivation score > 0, i.e. kcal > 0) when my disclosed `needs` record is **food-energy**. A zero-kcal
    `drink` (Coffee (black), Tea (plain)) stays a chance pick, so FE-c's chance-bought drinks are still drunk and
    do not pile up toward the 6-item hand limit (verification item R2-1). It is conditional, like
    `beyond_chance_budget`. Unitless needs worlds (Commute Town; S35's evidence) and worlds without needs (Lakeside,
    where the chance band is the only eater) keep exactly today's draws. It is not added to `DECIDED_BY_NAME`,
    which is unconditional (`paced.rs:118–135`). The eat band still builds `eat` by name, which is `ARC-151`'s
    criterion; free-hand's `Eat`/`Drink` steps are unaffected (they run only inside fetch).
  - *Owner and record.* The change is in `cognition/rule-controller` (`needs.rs`/`paced.rs`), with tests in
    `needs_tests.rs`: a food-energy seat holding an opened loaf at reserve 1 500 never gets a chance `eat`; the same seat holding a zero-kcal coffee **still drinks it by chance** (the
    chance band can pick that `drink`, and over a seeded run of consults it does); a unitless or needs-less seat's chance draws are byte-identical. It is a controller change approved by the
    operator, recorded in the new ARC (precedent: FE-c, a frozen operator-approved controller change; `ARC-35`
    I-9 keeps Market Town remedies out of controllers *unless* the operator rules otherwise).
  - *P3 restated.* Every nourishing eat of a food-energy seat is an eat-band eat at reserve ≤ 800 (zero-kcal drinks change no reserve), so headroom ≥ 1 200 ≥ M, and
    a portion is never capped. A bought unit therefore gives exactly `K` once all its portions are eaten. Fetch
    needs "nothing nourishing held" and an opened unit is nourishing, so at most one unit per seat is bought and not
    yet fully eaten (the theorem's `p_max·1` term), plus one per gift episode (`G(t)`), as in FE-b.
  - *Money (FE-b §5.2).* `ρ = price ÷ K` replaces `price ÷ min(K, 1 200)`. Bread goes from 0.223 to 0.177 ¢/kcal;
    `ρ_max` stays croissant 1.600. The bound `ρ_max·(D·t + C − R₀) + p_max·(1 + G(t))` is unchanged.
  - *Stock (FE-b §5.3).* `u(K) = ⌊2 800 / K⌋ + 1` for every kind (formerly with `min(K, 1 200)`): bread 2 (was 3),
    the sandwich and smaller kinds unchanged. FE-b's production (sandwich 66, bread 33 per shift) covers `11·u`
    with more margin, so "each shop's top kind alone feeds every autonomous seat" stays **proven**.

  **Variant (b): keep chance snacking; the stock guarantee becomes measured.**
  - *Change.* None in the controller.
  - *P3 restated.* Only the opening portion is guaranteed eat-band (fetch → eat band at reserve ≤ 800), so the
    useful energy a unit is guaranteed to give is its smallest portion, `⌊K/n⌋` (j = 1). Later portions may be
    chance-eaten and capped.
  - *Money.* `ρ = price ÷ ⌊K/n⌋` for kinds with `n ≥ 2` (bread 267 / 502 = 0.532 ¢/kcal) and `price ÷ min(K, 1 200)`
    for `n = 1` as in FE-b. `ρ_max` stays croissant 1.600, so the visitor's 300-day bound (961 600 ¢ ≤ 1 000 000 ¢)
    and every other FE-b money figure **still hold**.
  - *Stock.* `u(K) = ⌊2 800 / ⌊K/n⌋⌋ + 1`: bread `⌊2 800/502⌋ + 1 = 6`, so 11 seats need 66 loaves a day against
    FE-b's 33 per shift. **FE-b §5.3's "the store's top kind alone feeds everyone" is no longer proven.** The café
    argument (sandwich, `n = 1`) is unchanged. FB-S1 stays gated as a *measured* shelf check, and the guarantee
    wording in FE-b's README/§5.3 is weakened to "measured" by FE-b C4.
  - *Side effects.* AC-Nd-2 can be met by nibbles (Q-FEd-8's split shows it), the ATUS eating-hour shape (AC-S35-8)
    spreads out, and the §3.6 fact estimate grows by the nibbles.

  In both variants FB-L1, FB-C1, FB-L2 and FB-S1 are re-run with their thresholds unchanged (§5). FE-b's document is
  edited on its own branch, and its §5.2/§5.3 restatement, for whichever variant is chosen, is owned by FE-b C4 after
  this merges. This document is the authority for the restated P3, `ρ` and `u(K)`.
- **FE-c (weekly chance cap).** It is unaffected in both variants. FE-c caps chance *buys* of kinds that do not
  nourish (Q-FEc-3), and its receipts read `sold` facts, which portions do not change. FE-c's premise "food stays
  with the fetch band" holds. Variant (a) additionally keeps chance *eats* of food out of food-energy seats.
- **Rule controller, apart from variant (a)'s predicate: no policy change, no parameter change.**
  - Eat band: an opened kind is held and keeps its score, so it is picked like any held food. Consumption offers
    `eat` for it because it is in `Holdings`.
  - Fetch band: it does not fire while an opened unit is held. This is wanted: finish the loaf before buying another.
  - Free-hand: it runs only inside fetch, i.e. when nothing nourishing is held, so it never meets an opened food unit.
  - The controller reads `needs` by slug, so it needs no decode change beyond accepting record schema 3 (§3.4).
    `needs_tests.rs` gains a case that an `opened-units` record and a `portions` field change no decision.
- **Motivated controller.** "Carries food" reads `nourishment[]`, which lists the opened kind. There is no change
  (FB-M1 gap #600 is pre-existing and not touched).

### 3.8 Rejected alternatives

| Option | Why rejected |
| --- | --- |
| Author `portions` per item kind (a content field) | The ruling keeps FE-b content unchanged. Every world would have to author it, and a missed kind would silently stay whole. A derived rule guarantees "at most one meal" everywhere. |
| Deficit-driven bites, `min(remaining, M, deficit)` | Remaining kcal would be stored per held unit, a domain unit inside inventory or a second store in needs. It also gives uneven, tiny bites near full, more eats per kcal, and harder proofs (FE-b P3, `u(K)`). |
| A leftover kcal store in `needs` (the unit leaves holdings at the first bite) | It contradicts the ruling ("the remainder stays in the person's holdings"), hides the loaf from holdings and every client, and is a second, non-ticking food store beside the reserve (FE-a §3.1). |
| Opened state in consumption (which owns nothing today) | Inventory moves units without knowing it, so a give of the opened loaf would duplicate energy (it violates I-FEd-1). Only the holdings owner can keep "opened" and "moved" consistent. |
| Extend `items-consumed` with a portion field (schema 2) | It changes every `items-consumed` reader (oracles, needs, ledgers) for a case most facts do not have. A separate fact keeps the whole-unit path byte-identical. |
| Count opened units outside `Holdings.count` | Every count reader would stop seeing the loaf (clients show nothing, and CP-4's "six items" check undercounts). Including it, plus one `intact` check at inventory's single choke point, changes fewer places. |
| Inventory owns a generic "portions declared" fact that needs states at genesis | Needs would gain a registry dependency on inventory (a needs-only world would be refused) and a genesis fact per kind. Reading needs' published function from consumption costs one Cargo edge. |
| Retune `eat_from`, the AC-Nd-2 count, or daily use; a half-loaf item | Forbidden (FE-b §5.4, ruling 1A). |

## 4. Caller and consumer map

| Boundary | Path / symbol | Disposition |
| --- | --- | --- |
| Inventory | `systems/inventory/src/{component,event,admit,system,lib,codec}.rs` (+ new `opened.rs`) | `Portions`, `OpenedUnits`, `PortionUsed`, `use_portion`/`admit_portion`, `intact`. `admit_transfer`/`admit_consumption` use intact. Disclosure `opened-units`. VERSION 2. Public API additive only (fishing pack). |
| Inventory tests | `systems/inventory/tests/*` | Opening, last portion removes the unit, opened unit refused for give/put-down/sale/whole consume, intact units still move, capacity unchanged, reduction mismatch refused. |
| Consumption | `systems/consumption/src/{system,offer}.rs`, `Cargo.toml` (+ `mineworld-needs`) | Bite decision via `mineworld_needs::portions`. One fact per eat. VERSION 2. Tests `systems/consumption/tests/{eat,removable}.rs`: without needs, today's facts byte-identical. |
| Needs | `systems/needs/src/{interactions,system,food_energy,disclose,lib}.rs` | `meal_kcal`, `portions()` (u64), `portion-used` fold (`j = of − left`), `portions` on record entries, record schema 3, `needs-portion-count-differs`. VERSION 3. Tests: the D-E1 literal oracle, unitless n = 1, conflict code in unitless. |
| Mover packs | `systems/item-transfer/src/{offer,hands,system}.rs`, `systems/economy/src/{sale,offer,haggle,proposal}.rs` | No rule change (inventory decides). C2: item-transfer offer availability for an opened-only kind; economy's person-seller `asks_view` and `judge_goods` `OUT_OF_STOCK` read `intact` (§3.3), with the haggle/proposal reads audited; `wealth()` unchanged (recorded). Tests: give/put-down of an opened-only loaf refused `inventory-unit-opened`; the person-seller test of §3.3. Shop sales unchanged. |
| Rule controller | `cognition/rule-controller/src/{needs,paced,fetch,needs_tests,fetch_tests}.rs` | Accept needs record schema 3. **Variant (a) only:** the chance band's exclusion also excludes a chance `eat`/`drink` of a nourishing kind (kcal > 0) for a food-energy seat; zero-kcal drinks stay pickable (§3.7). Tests include a seat that still drinks coffee by chance. Variant (b): no decision change. |
| Motivated controller | `cognition/motivated` | Accepts record schema 3 through the rule controller's reader. No decision change. |
| CLI oracles | `tools/cli/tests/needs_town.rs` (meals and kcal replay), `tools/cli/tests/market/mod.rs` (Ledger), FE-b's `food_liquidity.rs`, `food_energy.rs` | Replays add `portion-used`: holdings −1 only at `left = 0`, kcal `k_j` with `j = of − left`. AC-Nd-2's counted set is **pending operator (Q-FEd-8)**. If the answer is yes, a nourishing `portion-used` counts as an eat beside nourishing `items-consumed`, the threshold of 2 is unchanged, and each counted eat is reported (not gated) as hungry (replayed reserve ≤ 800 kcal) or not hungry. |
| Clients | `clients/shared/trade/trade.gd`, `clients/2d/scripts/hud/readers.gd`, `clients/3d-spike/scripts/slice/things.gd`, `clients/protocol/checks/*`, `clients/shared/settings/locale/*` | Q-FEd-5 suffix. Strict read. |
| Agent / LM | `clients/agent/src/mineworld_agent/{disclosed,view}.py` (new code outside `models.py`), `cognition/lm-controller/.../situation.py, prompt.py` | Optional `opened`. The reference `docs/reference/agent-tools.{json,md}` is regenerated. |
| Generated docs | `docs/reference/{sections,interaction-list,configure}.md`, `docs/reference/schema/*needs*` | Regenerated (`meal_kcal`). |
| Specs | `docs/MODULE_SPEC.md` (inventory, consumption, needs), new ARC record (next free id at C0), notes on `ARC-370`, `ARC-38` | C0. |
| CHANGELOG | `CHANGELOG.md` | Added: eating by the portion. Changed: Lakeside and Market Town saves from earlier builds need that build (Q-FEd-4). |
| Worlds | `worlds/*` | **No file changes.** Market Town takes the default 600. |

## 5. Acceptance

All **NOT RUN**. Thresholds are fixed here, before any run, and are never retuned after a failure.

| ID | Run | Gate |
| --- | --- | --- |
| D-E1 | `systems/needs`, `inventory`, `consumption` tests | Literal oracle: loaf 1 508 at M 600 gives 3 portions in order `j = of − left` = 1, 2, 3 → 502, 503, 503. At one instant (no drain), reserve 500 → 1 002 → 1 505 → 2 000 (capped at 2 000; 8 kcal discarded). Σ credited = 1 508 at a low enough start. **Extreme:** K = 100 000, M = 1 → n = 100 000; `k_j` computed in `u64` is 1 for every j; Σ over all j = 100 000; no overflow; `Portions` 100 000 accepted and 100 001 refused at decode. K = M + 1 → n = 2, portions ⌊(M+1)/2⌋ then ⌈(M+1)/2⌉. `K ≤ M` and unitless give one `items-consumed`, byte-identical to today. `meal_kcal` in unitless is refused by name. A `portion-used` with a wrong `of` is refused (`needs-portion-count-differs`; inventory's own `PreconditionFailed`). Zero-kcal is unchanged. |
| D-E2 | inventory/item-transfer/economy tests | An opened unit is never transferred or wholly consumed; intact units still move; capacity unchanged; the last portion removes the unit in the same reduction. Person seller: an opened-only kind is not advertised and a `buy` is refused `out-of-stock` with nothing moving. I-FEd-1: Σ credited kcal per unit = K. |
| D-E3 | `tools/cli --test food_energy` (synthetic + real town) | Buy a loaf → eat ×3 across a save/close/reopen and a kill/resume between bites: resumed = straight; `opened-units` equal; no duplicate fact. |
| D-E4 | pre-FE-d Lakeside save (scratch copy) | Refused by the new build with `PersistedSystemOutdated` naming `inventory` (or the first applicable explicit error, pinned), with logically unchanged contents. Lakeside new-run baselines (`scripts/baselines.txt`) are recorded with a reason line only if they move. They should not, since Lakeside has no needs and every kind has `n = 1`. |
| **D-Nd2** | **S35 AC-Nd-2 on Market Town with FE-b content, seed 7, 3 days** | **Every seated person eats ≥ 2 nourishing eats on each of days 2–3; no `buy` refused; no `deduction-unpaid`; asleep at 03:00.** Thresholds unchanged. Commute Town still PASS. What counts as an eat is the Q-FEd-8 answer. **Reported, not gated:** each counted eat split by replayed reserve at the eat, ≤ 800 kcal (hungry) or > 800 (not hungry), per seat per day. |
| D-S35 | AC-S35-5, AC-S35-8 (incl. ATUS eating TV ≤ 350 ‰, famished > 24 h), AC-S35-1, AC-Nc3 | Unchanged thresholds. A FAIL returns to the operator. |
| D-FB | FE-b FB-L1, FB-C1, FB-L2, FB-S1, FB-N1 (3 seeds × 300 days), CP-4 | Unchanged thresholds. FB-L1 uses `ρ` from the Q-FEd-7 variant (§3.7). FB-S1 is gated in both variants; under (b) it is the *only* stock evidence (no proof). Variant (a) adds a gated check: **no nourishing eat** (kcal > 0) by a food-energy seat happens at replayed reserve > 800. Zero-kcal drinks are not counted by this check. FB-N1 seed 1 depends on the bodies shove fix (FE-b §10.7) and is reported, not gated, if that fix has not merged. |
| **D-S1** | `market_town.rs` ASRB-1/2/3, seed 7 | **≤ 96 MiB at 300 days; ≤ 0.28 MiB/day; 30-day ≤ 48 MiB**, unchanged. **Before** the FE-d run, record the FE-b head's ASRB-1/2/3 bytes and its bytes per fact type (journal rows per event type × mean encoded size) as the baseline; then the same table for FE-d. |
| D-V | 2D and 3D, en and zh_Hans, real Market Town | Stills: a loaf bought, "(2 of 3 portions left)", then "(1 of 3)", then gone; the reserve row rises by the portion. Agent/LM rows show the same. Missing Godot is INCONCLUSIVE. |
| D-R | Independent red-team review | Ownership (inventory alone writes opened state), no kcal in inventory, no client rule, no world switch, size growth, proof restatement. |

## 6. Commit plan

Each commit has separate `[ ]` Implementation, `[ ]` Validation and `[ ]` Independent LLM review items, each ticked
only with evidence. Heavy cargo jobs go through `/Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh` with
the session's own `CARGO_TARGET_DIR`, one test target at a time (R-LOAD-1), never a full-workspace run.
**Base:** FE-b merged on `main` (preferred). Otherwise the PR is based on main and D-Nd2/D-FB/D-S1/D-V run on a
local merge of the FE-b head, recorded as such.

- **C0 — Contracts first (docs).** New ARC record (portion rule, representation, rejected alternatives, Q-FEd-4
  consequence), with notes on `ARC-370` (Serving bullet) and `ARC-38`. Add `MODULE_SPEC` inventory, consumption and
  needs sections. Re-audit §2 paths at the dispatch base. **The AC-1 check-2 question is closed in advance** (§2
  row, red-team point 1): consumption → needs is a market pack depending on a generic pack (`GENERIC_PACKS`,
  `ac1_composability.rs:1044`) inside `systems/`, and no `FRAMEWORK` crate (`:651–659`) reaches it, so rules (i)–(iii)
  of check 2 (`:884–915`) hold. C0 only re-confirms these lines at the dispatch base. **Stop** only if they changed
  so that the edge now violates a rule (material). C0 also confirms that the pinned third-party `acme-fishing` pack
  (Lakeside `requires`) builds against the additive inventory API, and that needs' dev-dependency cycle on
  consumption builds (§2). Validation: `check_doc_headings.py`, `check_decision_ids.py`.
- **C1 — Inventory: opened units and `portion-used`.** Types (`Portions` bounded 1 … 100 000), constructor,
  reduction, `intact`, refusal code `inventory-unit-opened`, disclosure, VERSION 2. Tests D-E2 (inventory part). Run
  `cargo test -p mineworld-inventory` per target, clippy and fmt.
- **C2 — Movers respect intact units.** Item-transfer offer availability; economy person sellers (`asks_view`,
  `OUT_OF_STOCK`, haggle/proposal audit) with the §3.3 test; `wealth()` note in the code comment. Tests in
  item-transfer and economy (D-E2). Lakeside D-E4.
- **C3 — Needs, consumption and the controller.** `meal_kcal`, `portions()` (u64), fold (`j = of − left`), record
  schema 3 and its readers, VERSION 3; consumption bite decision, VERSION 2; references regenerated; CHANGELOG. If
  Q-FEd-7 is (a), add the rule controller's food-energy chance-eat exclusion and its tests. Tests D-E1, D-E3.
- **C4 — Oracles, views, acceptance.** First, request the FE-b-head baseline run (ASRB bytes and bytes per fact
  type, D-S1) and record it. Then: `needs_town.rs`/`market/mod.rs`/`food_liquidity.rs` replay `portion-used`; the
  AC-Nd-2 counting per Q-FEd-8 with the hungry/not-hungry report; clients, agent, LM (D-V). Request the coordinator's
  slot runs D-Nd2, D-S35, D-FB, D-S1. Record per ID. Independent review D-R; findings disposition.

READY FOR OPERATOR REVIEW requires C0–C4 with evidence, every gated ID PASS (or returned to the operator), required
CI green on the exact head (recorded separately from local results), and no merge.

## 7. Risks

- **Save size (D-S1).** The estimate says food facts stay far below main's pre-FE-b volume. But the bound is
  0.6 MiB from main's last measurement, ASRB-2 has ≈ 10.5 KB/day of headroom, bytes per fact are unmeasured, and
  other lanes share the margin. So the 300-day run is the gate, not the estimate, and the FE-b baseline comes first.
- **ATUS eating distribution (AC-S35-8).** More, smaller meals change the hourly eating shape, and more so under
  Q-FEd-7 (b). The threshold is unchanged, and a FAIL goes to the operator.
- **Chance snacking (Q-FEd-7).** Under (b) the store-stock guarantee is measured, not proven.
- **AC-Nd-2 counting (Q-FEd-8).** It changes what a gated check measures. The operator's yes is required.
- **Consumption → needs Cargo edge.** AC-1 check 2 is pre-cleared (§2, C0). The remaining risk is a dev-dependency
  cycle build surprise, which C0 checks.
- **Lakeside saves stop loading** (Q-FEd-4).
- **Opened units do not move** (Q-FEd-3). A player cannot hand over half a loaf. The refusal is named.

## 8. Size estimate

Inventory ≈ +250 lines (new `opened.rs` with tests), consumption ≈ +60, needs ≈ +120, movers ≈ +30, oracles ≈ +150,
clients/agent/LM ≈ +150, docs ≈ +200. Five commits. No change under `worlds/`.

## 9. Evidence ledger

- 2026-11-29, design session: read-only audit at `origin/main @ 407369f6` and the FE-b branch at `ec488286`. Meal
  reference checked on gov.uk (PHE news story, 6 March 2018). No build, test, Godot or model run. All C0–C4 items
  `[ ]`.
- 2026-11-29, revision 2: the red-team findings were applied (§10). The cited lines (`offered.rs`, `paced.rs:118–135`,
  `economy/src/offer.rs:43–80`, `sale.rs:140–152`, `systems/needs/Cargo.toml`) were re-read at `407369f6`. The audit
  found a dev-dependency cycle needs ↔ consumption (integration tests only), recorded in §2. Docs only: no build, test,
  heavy slot or model run (operator deprioritised food for tonight).
- 2026-11-29, execution session (worktree `/Users/yuema137/mineworld-worktrees/impl-fe-d`, branch `mvp0/pr-fe-d`,
  base `origin/main @ ef370b48`; FE-b not merged, so the PR is based on main). Local results only, macOS arm64,
  heavy jobs through the cast slots at priority:
  - [x] C0 implementation: `ARC-375` (next free id after the in-flight 372–374), notes on `ARC-370` and `ARC-38`,
    `MODULE_SPEC` (§4.1 holdings, the item form, the published crate list, §4.2 `meal_kcal` and the portion
    rule), the FE-a §3 note marked frozen. AC-1 check 2 re-confirmed at the base (`FRAMEWORK` and
    `GENERIC_PACKS` unchanged). Validation: `check_doc_headings.py` PASS, `check_decision_ids.py` PASS.
  - [x] C1 inventory: `Portions`, `OpenedUnits`, `portion-used`, `admit_portion`/`use_portion`, `intact`,
    `inventory-unit-opened`, disclosure, VERSION 2. `cargo test -p mineworld-inventory` PASS (new
    `tests/portions.rs` 3 tests; `persisted.rs` adds the D-E3 save-between-portions test, PASS).
  - [x] C2 movers: item-transfer give offers refused with the code; economy `asks_view`, `judge_goods`
    `out-of-stock`, listing and the list offer read `intact`; haggle/proposal audited (they reach stock only
    through `judge_goods`); `wealth()` comment. `item-transfer --test opened/give/hands` PASS, `economy
    --test opened/sale` PASS (the person-seller test of §3.3).
  - [x] C3 needs/consumption/controller: D-E1 literal oracle (unit and through the owners, `needs --test
    portions`), the extreme case, unitless and needs-less whole units, the forged wrong `of` refused
    `needs-portion-count-differs`; consumption VERSION 2; rule controller schema 3 and Q-FEd-7 (a), with a
    mutation check (predicate disabled → the new test FAILs). `cargo test -p mineworld-needs -p
    mineworld-consumption -p mineworld-rule-controller --lib` PASS; clippy `-D warnings` on the six crates
    PASS; fmt PASS. References regenerated (`mineworld reference`, `mineworld-agent schema`).
  - [x] C4 views and oracles: agent `ItemCount.opened` and needs schema 3; LM situation `opened` and one bounded
    line, schema 3 reserve; Godot `MineWorldTrade.opened_of`/`holding_words`, `ui.row.holding.opened` en and
    zh_Hans, `needs.gd` schema 3. Python: ruff PASS, pyright strict PASS, `test_needs_view.py` 29 PASS,
    `test_needs_prompt.py` + `test_controller_choice.py` 17 PASS. Godot 4.7.2: `trade_check` PASS, protocol
    `needs_check` PASS, `ci_gdparse.py` PASS (shared, 2D, 3D), `check_client_rules.py` PASS. CLI oracles:
    `market/mod.rs` replays `portion-used`; `needs_town.rs` counts a nourishing portion as an eat (Q-FEd-8) and
    reports each day's eats made hungry. `cli --test food_energy` 7 PASS, `--test needs_town` 2 PASS (AC-Nd-2 on
    main's unitless content), `--test market_town` PASS (300 days, 879 s).
  - [x] D-E4: a Lakeside save written by the base build (ef370b48, 1 day, seed 7) is refused by this build with
    "system 'inventory' is v2 here, but the save was written by the older v1"; the file's SHA-1 is unchanged.
    Lakeside baselines will move in `sealed-300s` (the genesis composition carries inventory v2 and the new
    declarations); re-recorded in the baseline queue, not here.
  - Bounded discovery, resolved: the `needs` record's schema label comes from its component
    (`ComponentRecord::new`), so record schema 3 needs `Needs` at schema 3 with an unchanged stored shape; §3.4's
    "Needs 2" row is corrected by `ARC-375`. No contract, ownership or scope change.
  - NOT RUN here (the coordinator's slot runs, on a local merge of the FE-b head, which needs its own oracles
    (`energy/mod.rs`, `food_liquidity.rs`) taught `portion-used` at the FE-b rebase): D-Nd2 on FE-b content,
    D-S35, D-FB, D-S1 (FE-b-head byte baseline first), D-V stills. D-R independent review: pending.
  - Red-team review of #620 (`_reviews/620-20261129.md`, PASS-WITH-NITS; both reviewer mutations killed),
    fixes at the coordinator's request: (1) MEDIUM, the consumption ↔ needs crate cycle is gone. Needs'
    integration tests moved to `systems/consumption/tests/needs_*.rs` and `needs_world/` (`git mv`), and needs
    has no dev-dependencies. `tests/acceptance` and `tools/cli` were ruled out, since AC-1 check 2 bullet 1
    allows only `systems/` to depend on a market pack. `cargo tree -p mineworld-needs -e normal,dev` names
    no consumption; `ac1_composability check_2` PASS; all moved tests PASS (31 + 1 ignored). (2) LOW,
    `OpenedUnits` decodes through `try_from`, refusing an unsorted or duplicated list by name; a unit test
    covers it. (3) An inventory-level test, `admit_transfer_refuses_to_move_an_opened_unit`: the rule
    asked directly, through the constructors, and at reduction. Mutation (the intact check disabled) →
    the test FAILs. The remaining debt (consumption's code edge, the coupled record version) is recorded
    in `ARC-375`.
  - Size: `rule-controller/src/needs.rs` 782 → 806 lines and `tools/cli/tests/needs_town.rs` 779 → 816 (existing
    files past the 800 trigger; growth only in the reader and the meal recording, recorded as existing debt).

## 10. Review disposition (red team, `_reviews/fe-d-606.md`, head `4fa76908`, FREEZE-AFTER-FIXES)

| # | Finding | Disposition in revision 2 |
| --- | --- | --- |
| Point 1 | Ownership, dependency direction and AC-1 check 2 pass; ARC-28 is the wrong citation; `meal_kcal` cannot drift | AC-1 check-2 evidence in §2 and C0 (the stop condition closed in advance). Citation is MODULE_SPEC §3.1 plus the `Holdings` precedent (§3.3). "No stranding" stated (§3.3). |
| F1 | The chance band eats opened portions; the P3/`u(K)` restatement was wrong | Q-FEd-7 (pending operator). §3.7 now gives variant (a) (a food-energy chance-eat exclusion, proofs kept) and variant (b) (no change, `ρ = price ÷ ⌊K/n⌋`, the store stock guarantee measured). The Q-FEd-2 rationale is qualified. D-FB, §3.6, §4 and C3 follow the variant. |
| F2 | Two portion orders | One order: `j = of − left` everywhere (§3.1, §3.3, D-E1; 502, 503, 503). |
| F3 | Person sellers | §3.3: `asks_view` and `OUT_OF_STOCK` read `intact`, haggle/proposal are audited, with a test (D-E2, C2). `wealth()` values an opened unit in full, recorded as accepted. |
| F4 | Arithmetic width | `u64` for `n` and `k_j`; `Portions` bounded to 1 … 100 000 (§3.1, §3.2). The extreme case K = 100 000, M = 1 is in D-E1. |
| F5 | The AC-Nd-2 counted fact changes | It is now an operator question, Q-FEd-8 (pending), with the hungry/not-hungry split reported (D-Nd2, §4). §0 no longer asserts the reading. |
| F6 | Save-size arithmetic and missing evidence | 3 × 16.5 ≈ 94/day corrected. ASRB-2 headroom, unmeasured bytes per fact, the unmeasured FE-b head and other lanes stated. C4 records the FE-b-head baseline (bytes and bytes per fact type) first. |
| F7 | `needs` record version | Bumped to 3; each reader accepts 3 after a strictness audit (§3.4). |
| F8 | Refusal naming | `needs-portion-count-differs` uses needs' own subscriber-refusal path, like `needs-reserve-read-before-stored`. It is a bug guard, unreachable because of genesis-fixed configuration (§3.3). |
| F9 | Citations and wording | ARC-28 replaced (§3.3). Capacity below `meal_kcal` stated (§3.1). What `portions()` returns without `Nourishment` or `Needs` stated (§3.3). |
| Point 7 | Q-FEd-4 is unavoidable; check the fishing pack builds | C0 checks that `acme-fishing` builds against the additive API. |
| R2-1 (verification at `c508c01f`) | Variant (a) must exclude only food that feeds the seat; zero-kcal coffee and tea must stay pickable, or FE-c's chance buys pile up toward the 6-item hand limit | Q-FEd-7 (a) is reworded to "no longer picks food that feeds them". §3.7 (a) excludes only a chance `eat`/`drink` of a kind with motivation > 0. The D-FB gate reads "no nourishing eat above 800". The test list adds a seat that still drinks coffee by chance. §4 rule-controller row and P3 updated. |
