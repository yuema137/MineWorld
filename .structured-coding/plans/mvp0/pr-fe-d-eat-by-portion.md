# PR FE-d — Food is eaten by the portion (amendment 1A to the FE-a food-energy engine)

**Lifecycle:** `DRAFT — freeze-ready, awaiting red-team review and the operator's answers to §1`. The direction is
already ruled (operator ruling 1A, 2026-11-29, quoted in §0). This document does not authorize implementation. The
implementation needs a `DESIGN FROZEN` header written by the primary after that ruling, and a fresh execution session.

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
edits. This PR changes the engine only.

## 1. Questions for the operator (plain language, each with a recommendation)

| # | Question | Recommendation |
| --- | --- | --- |
| **Q-FEd-1** | **How big is "one meal"?** We need a number for the most food energy one eat can take. The UK public-health guidance "400-600-600" (Public Health England, *One You*, 6 March 2018) suggests about 400 kcal for breakfast and 600 kcal each for lunch and dinner, inside the same 2 000 kcal day our default already uses. Choose: **(a)** 600 kcal, the main-meal figure, as the default, which any world can change in `configure/needs.yaml` (`meal_kcal`). **(b)** 667 kcal, a third of 2 000. **(c)** A different size for each meal of the day. | **(a) 600 kcal, configurable.** It is a published figure, not a value we made up. A third of the day is our own arithmetic. Meal-of-day sizes would make the server know about breakfast, which it should not. |
| **Q-FEd-2** | **How is food split?** **(a) Equal portions per food.** A food bigger than one meal is split into the fewest equal portions that each fit one meal. A 1 508 kcal loaf with 600 kcal meals becomes 3 portions of about 503 kcal. A sandwich (520 kcal) or anything smaller stays one portion and is eaten whole, exactly as today. **(b) "Eat until full, at most one meal."** Each eat takes whatever the person can still absorb, up to 600 kcal. That gives uneven leftovers, a kcal number stored on each held loaf, and tiny bites when someone is nearly full. | **(a).** No authored content changes. It is exact in whole kcal (the portions of a loaf add up to exactly 1 508). Small foods behave as today. Leftovers are counted in portions ("2 of 3 left"), which people read easily. A hungry rule resident eats at ≤ 800 kcal, so a ≤ 600 kcal portion never hits the full bar, and nothing is wasted. |
| **Q-FEd-3** | **Can a part-eaten loaf be given, sold or put down?** **(a)** No. The opened one stays with the eater until it is finished. Whole loaves still move as today. Shops never eat, so a shop never holds an opened unit. **(b)** Yes, with its leftovers. A receiver who already holds an opened loaf would then have two, and the rules get more complicated. | **(a).** It is simple, and it can never create or destroy food energy. Trying to give the only, opened loaf is refused with a named reason: `inventory-unit-opened`. |
| **Q-FEd-4** | **Old saves.** Leftovers are new saved state in `inventory`, so `inventory` and `needs` change version. **Every existing save of Lakeside and Market Town** (the two worlds with inventory) then stops loading in the new build, with an explicit error naming `inventory`. They still play in the old build. Market Town saves are already refused since FE-a (C-FE-2) and are replaced by FE-b's content anyway. Lakeside is the new loss. Social Café and Bodies Yard do not use inventory and are unaffected. | **Yes, accept it** (same policy as C-FE-2: no migration before a stable save contract, `CLAUDE.md` §4 rule 12). The CHANGELOG says so. |
| **Q-FEd-5** | **Show leftovers in the clients?** For example, the HUD reads "Bread ×1 (2 of 3 portions left)" in 2D and 3D, in English and Chinese, with the agent and LM views saying the same. | **Yes, in this PR.** Otherwise a player eats bread and sees it "still there" with no explanation. |
| **Q-FEd-6** | **Execution authority once frozen.** | A fresh Claude Opus 5.5 session implements up to READY FOR OPERATOR REVIEW. The coordinator runs the heavy Market Town acceptance (§5) in a shared slot. There is no merge, no paid call and no model. |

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
| Chance band | `cognition/rule-controller/src/offered.rs:52–83`; `needs.rs:686–692` | Attempts a random available complete affordance. `eat`/`drink` are feeding actions (`FEEDING`). |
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
  eater, so the actor-scoped daily use cannot set it.
- **Portions per kind.** For a food-energy kind of `K` kcal: `n(K) = max(1, ⌈K / M⌉)` portions, where `M` is the
  world's `meal_kcal`. `n = 1` for `K ≤ M` and for `K = 0`. In the unitless model, and in any world without `needs`,
  every kind has `n = 1`. `n` is never authored and is computed from `K` and `M` by `needs` (§3.3), so no item file
  changes.
- **Exact energy per portion.** Portion `j` (j = 1 … n, eaten in order) carries
  `k_j = ⌊K·j/n⌋ − ⌊K·(j−1)/n⌋` kcal. With `left` portions remaining before an eat, `j = n − left + 1`. Each
  `k_j ≤ ⌈K/n⌉ ≤ M`, and `Σ k_j = K` exactly. Examples with M = 600:

  | Kind | K | n | portions (kcal) |
  | --- | --- | --- | --- |
  | loaf | 1 508 | 3 | 502, 503, 503 |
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
  - `Portions(NonZeroU32)`: a count of portions, ≥ 1.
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
  `PreconditionFailed` otherwise. That covers give, put-down, pick-up (places never hold opened units), and sale
  (shops never eat). No mover pack changes its own rules. The item-transfer offers that are built from `Holdings`
  (`item-transfer/src/offer.rs:36`) mark such a give/put-down unavailable with that code (audited in C2), so a
  controller is never offered an action that must fail.
- **Consumption decides the bite.** `resolve` asks `mineworld_needs::portions(world, item) -> Portions`. When it is
  1 (also when `needs` is not installed, unitless, or the kind has no nourishment), it states `items-consumed` count
  1 exactly as today. Otherwise it states `portion-used` with `of = n`. Exactly **one fact per eat**, never both.
  `validate` runs the same check (`admit_consumption` or `admit_portion`), so validation and resolution cannot
  disagree.
  - Dependency: consumption gains a **Cargo** dependency on `mineworld-needs` to read its published function. It has
    **no registry dependency** (`ARC-28` item 3), so a world without `needs` installs and behaves as today.
    `mineworld_needs::portions` reads only `needs`' own `Nourishment` and base `meal_kcal`. Needs gains no
    dependency, and there is no cycle (needs → inventory, sleep; consumption → inventory, item, needs).
- **Needs folds `portion-used`.** It subscribes to the new published type and credits
  `k_j = ⌊K·(left+1)/of⌋ − ⌊K·left/of⌋` with `K` from the kind's `Nourishment`. If `of ≠ portions(world, item)`, it
  refuses with `FactRefusedByOwner` (`needs-portion-mismatch`). `items-consumed` keeps its FE-a fold unchanged.
- **Conservation invariant (I-FEd-1).** For every person and kind, the kcal credited from all `portion-used` facts
  of one unit sum to exactly `K`, and an opened unit can be neither transferred nor wholly consumed. So food energy
  enters a reserve only by eating, at most `K` per unit, the same bound FE-a had, now without the cap waste.

### 3.4 Version table

| Contract | Before | After |
| --- | --- | --- |
| `InventorySystem` system version | 1 | **2** (new owned component, new fact). Old saves get `PersistedSystemOutdated { inventory }` |
| `holdings`, `stocked`, `items-transferred`, `items-produced`, `items-consumed` | 1 | 1, unchanged shape |
| `opened-units` component and its holder record; `portion-used` event | — | 1 (new) |
| `NeedsSystem` system version | 2 | **3** (new subscription, new parameter) |
| `needs-interactions-configured`, `needs-interactions` | 2 | **3** (adds `meal_kcal`) |
| `Needs`, `Nourishment`, `needs-assigned`, `nourishment-assigned`, the `needs` record | 2 | 2. The record gains optional `portions` on `kinds[]`/`nourishment[]` entries (§3.5). If the reviewer rules an added field needs a bump, it is 3 (bounded, C3) |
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
  waste: ≈ 13.6 loaves/day (−1.6 purchases ≈ −4.8 facts/day, since a sale states `sold`, `money-transferred`,
  `items-transferred`) and ≈ 41 portion eats/day (+25 eat facts/day). The net is ≈ **+20 facts/day town-wide** versus
  the FE-b head, ≈ 6 000 facts over 300 days.
- **Against the bound.** The 95.40 MiB measurement is main's pre-FE-b content, which states 69.5 consumptions and
  69.8 purchases a day (FB-A1 base). That is ≈ 279 food facts/day, against ≈ 41 + 3 + 3 × 15.3 ≈ 90/day with FE-b +
  FE-d. Food facts stay at about a third of the volume that measured 95.40 MiB. So the bound is not expected to be at
  risk from this change. That is an estimate, not evidence, and the 300-day ASRB-1/ASRB-2 run on the FE-b + FE-d head
  is a **gated** acceptance (§5 D-S1). If it FAILs, the change returns to the operator with the measured bytes per
  fact type. Operator ruling 3A's redundant-fact lane is not relied on.
- Kill/resume and close/reopen reproduce `OpenedUnits` from facts and snapshots like any component (E4 pattern).
  Replay of a `portion-used` fact uses only the fact and owner state, with no clock and no draw.
- Old saves: Q-FEd-4. Refusals keep logically committed contents unchanged (FE-a §3.7 policy), proven on a scratch
  copy of a pre-FE-d Lakeside save.

### 3.7 Interaction with buy, stock, FE-b's proof, FE-c and the controllers

- **Buy / economy.** There is no change. A sale moves an intact unit from a shop, which never has an opened one
  because only Persons eat. Prices remain per unit, and a loaf still costs 267 ¢ for its three meals.
- **Stock (FE-b §5.3).** With portions there is no cap waste. Each portion `≤ M = 600` and a rule seat eats at
  reserve ≤ 800, so the headroom is ≥ 1 200. A unit therefore gives its full `K`. The per-seat daily bound becomes
  `u(K) = ⌊2 800 / K⌋ + 1` for every kind (formerly `min(K, 1 200)`): bread 2 (was 3), the sandwich and smaller kinds
  unchanged. FE-b's production (sandwich 66, bread 33 per shift) still covers `11·u`, with more margin.
- **Money (FE-b §5.2).** `ρ = price ÷ K` replaces `price ÷ min(K, 1 200)`. Bread goes from 0.223 to 0.177 ¢/kcal;
  `ρ_max` stays croissant 1.600. The theorem's "one unit possibly bought and not yet eaten" term is now the opened
  unit. Fetch needs "nothing nourishing held" and an opened unit is nourishing, so at most one unit is in flight per
  seat, as before. **P3 is restated:** a bought unit is eaten portion by portion and gives exactly `K` when every
  portion is eaten by the eat band. A portion eaten by the chance band or at high reserve can waste at most one
  portion (≤ M), never more than the whole unit FE-a could waste. The bound
  `ρ_max·(D·t + C − R₀) + p_max·(1 + G(t))` is therefore unchanged or looser for the seats. FB-L1, FB-C1, FB-L2 and
  FB-S1 are re-run unchanged (§5). FE-b's document is edited on its own branch, and its §5.2/§5.3 restatement is
  owned by FE-b C4 after this merges. This document is the authority for the restated P3 and `u(K)`.
- **FE-c (weekly chance cap).** It is unaffected. FE-c caps chance buys of kinds that do not nourish (Q-FEc-3), and
  its receipts read `sold` facts, which portions do not change. FE-c's premise "food stays with the fetch band"
  holds.
- **Rule controller (no policy change, no parameter change).**
  - Eat band: an opened kind is held and keeps its score, so it is picked like any held food. Consumption offers
    `eat` for it because it is in `Holdings`.
  - Fetch band: it does not fire while an opened unit is held. This is wanted: finish the loaf before buying another.
  - Free-hand: it runs only inside fetch, i.e. when nothing nourishing is held, so it never meets an opened food unit.
  - The chance band may still attempt a feeding affordance as today.
  - The controller reads `needs` by slug, so it needs no code change. `needs_tests.rs` gains a case that an
    `opened-units` record and a `portions` field change no decision.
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
| Needs | `systems/needs/src/{interactions,system,food_energy,disclose,lib}.rs` | `meal_kcal`, `portions()`, `portion-used` fold, `portions` on record entries. VERSION 3. Tests: NE-2 style literal oracle for portions (502/503/503, Σ = K), unitless n = 1, conflict code in unitless. |
| Mover packs | `systems/item-transfer/src/{offer,hands,system}.rs`, `systems/economy/src/{sale,listing,offer}.rs` | No rule change (inventory decides). Item-transfer offer availability for an opened-only kind audited and fixed in C2. Economy unchanged (shops never open units). Tests: give/put-down of an opened-only loaf refused `inventory-unit-opened`. |
| Rule / motivated controllers | `cognition/rule-controller/src/{needs,fetch,needs_tests,fetch_tests}.rs`; `cognition/motivated` | No decision change. Tests for the new optional fields. |
| CLI oracles | `tools/cli/tests/needs_town.rs` (meals and kcal replay), `tools/cli/tests/market/mod.rs` (Ledger), FE-b's `food_liquidity.rs`, `food_energy.rs` | Replays add `portion-used`: holdings −1 only at `left = 0`, kcal `k_j`. **AC-Nd-2 counts a nourishing eat (`items-consumed` or `portion-used`) as a meal.** The count of ≥ 2 is unchanged. This is the measurement of the new eat fact, recorded explicitly for the red team, not a threshold change. |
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
| D-E1 | `systems/needs`, `inventory`, `consumption` tests | Literal oracle: loaf 1 508 at M 600 gives 3 portions 502/503/503, reserve 500 → 1 002 → 1 505 (+ drain between), Σ = 1 508. `K ≤ M` and unitless give one `items-consumed`, byte-identical to today. `meal_kcal` in unitless is refused by name. `of` mismatch is refused. Zero-kcal is unchanged. |
| D-E2 | inventory/item-transfer/economy tests | An opened unit is never transferred or wholly consumed; intact units still move; capacity unchanged; the last portion removes the unit in the same reduction. I-FEd-1: Σ credited kcal per unit = K. |
| D-E3 | `tools/cli --test food_energy` (synthetic + real town) | Buy a loaf → eat ×3 across a save/close/reopen and a kill/resume between bites: resumed = straight; `opened-units` equal; no duplicate fact. |
| D-E4 | pre-FE-d Lakeside save (scratch copy) | Refused by the new build with `PersistedSystemOutdated` naming `inventory` (or the first applicable explicit error, pinned), with logically unchanged contents. Lakeside new-run baselines (`scripts/baselines.txt`) are recorded with a reason line only if they move. They should not, since Lakeside has no needs and every kind has `n = 1`. |
| **D-Nd2** | **S35 AC-Nd-2 on Market Town with FE-b content, seed 7, 3 days** | **Every seated person eats ≥ 2 nourishing eats on each of days 2–3; no `buy` refused; no `deduction-unpaid`; asleep at 03:00.** Thresholds unchanged. Commute Town still PASS. |
| D-S35 | AC-S35-5, AC-S35-8 (incl. ATUS eating TV ≤ 350 ‰, famished > 24 h), AC-S35-1, AC-Nc3 | Unchanged thresholds. A FAIL returns to the operator. |
| D-FB | FE-b FB-L1, FB-C1, FB-L2, FB-S1, FB-N1 (3 seeds × 300 days), CP-4 | Unchanged thresholds. They use the restated P3/`u(K)` (§3.7). FB-N1 seed 1 depends on the bodies shove fix (FE-b §10.7) and is reported, not gated, if that fix has not merged. |
| **D-S1** | `market_town.rs` ASRB-1/2/3, seed 7 | **≤ 96 MiB at 300 days; ≤ 0.28 MiB/day; 30-day ≤ 48 MiB**, unchanged. Record bytes and fact counts by type against the FE-b head. |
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
  needs sections. Re-audit §2 paths at the dispatch base. Check whether `ac1_composability`/ARC-35 accepts the
  consumption → needs Cargo edge; if a check forbids it, **stop**: that is material. Validation:
  `check_doc_headings.py`, `check_decision_ids.py`.
- **C1 — Inventory: opened units and `portion-used`.** Types, constructor, reduction, `intact`, refusal code,
  disclosure, VERSION 2. Tests D-E2 (inventory part). Run `cargo test -p mineworld-inventory` per target, clippy and
  fmt.
- **C2 — Movers respect intact units.** Item-transfer offer availability; tests in item-transfer and economy (D-E2).
  Lakeside D-E4.
- **C3 — Needs and consumption.** `meal_kcal`, `portions()`, fold, record fields, VERSION 3; consumption bite
  decision, VERSION 2; references regenerated; CHANGELOG. Tests D-E1, D-E3. Controller tests for the new fields.
- **C4 — Oracles, views, acceptance.** `needs_town.rs`/`market/mod.rs`/`food_liquidity.rs` replay `portion-used`;
  clients, agent, LM (D-V). Request the coordinator's slot runs D-Nd2, D-S35, D-FB, D-S1. Record per ID. Independent
  review D-R; findings disposition.

READY FOR OPERATOR REVIEW requires C0–C4 with evidence, every gated ID PASS (or returned to the operator), required
CI green on the exact head (recorded separately from local results), and no merge.

## 7. Risks

- **Save size (D-S1).** The estimate says food facts stay far below main's pre-FE-b volume. The bound is 0.6 MiB
  from main's last measurement, so the 300-day run is the gate, not the estimate.
- **ATUS eating distribution (AC-S35-8).** More, smaller meals change the hourly eating shape. The threshold is
  unchanged, and a FAIL goes to the operator.
- **Consumption → needs Cargo edge.** It is acceptable under `ARC-28` item 3, but an acceptance check may forbid
  it. C0 checks first.
- **Lakeside saves stop loading** (Q-FEd-4).
- **Opened units do not move** (Q-FEd-3). A player cannot hand over half a loaf. The refusal is named.

## 8. Size estimate

Inventory ≈ +250 lines (new `opened.rs` with tests), consumption ≈ +60, needs ≈ +120, movers ≈ +30, oracles ≈ +150,
clients/agent/LM ≈ +150, docs ≈ +200. Five commits. No change under `worlds/`.

## 9. Evidence ledger

- 2026-11-29, design session: read-only audit at `origin/main @ 407369f6` and the FE-b branch at `ec488286`. Meal
  reference checked on gov.uk (PHE news story, 6 March 2018). No build, test, Godot or model run. All C0–C4 items
  `[ ]`.
