# PR FE-c — Residents' chance buying under a per-person daily cap

**Lifecycle:** `DESIGN FROZEN — 2026-11-28`. Operator ruling, 2026-11-28 (relayed by the coordinator), quoted: "4A".
This means FE-c freezes with Q-FEc-1 (b), the USD 7 rolling 7-day window, and every other §1 question answered as
recommended: Q-FEc-2 (a), Q-FEc-3 no chance food, Q-FEc-4 the min(50 %, 60 %) gate, Q-FEc-5 yes. Implementation
starts after FE-b merges, dispatched by the coordinator; the execution contract (§9) is filled at dispatch.

**Origin:** FE-b Q-FEb-1, ruled 2026-11-28 "A now, C next"
([`pr-fe-b-market-town-food-content.md`](pr-fe-b-market-town-food-content.md) §1, §5.5; red-team
`_reviews/design-fe-b.md` finding 1). Option A sets Market Town's `chance_spend_permille` to 0, so no resident buys
coffee, tea or a newspaper. This PR (option C) brings those impulse buys back. It keeps FE-b's 300-day money proof
(NE-9) by capping chance spending at **USD 1 per person per day**. The operator's reason, as relayed: keep the
300-day money proof and restore impulse coffee and newspaper buys.

**Depends on:** FE-b implemented and merged (its content, `decisions.yaml`, oracles `food_liquidity.rs` and FB-A1's
base numbers). Design may freeze before that; implementation starts from FE-b's merge commit.

**Design session:** worktree `/Users/yuema137/mineworld-worktrees/design-fe-c`, branch
`docs/pr-design-fe-c-chance-cap`, audit base `origin/main @ 392b3e99`. Docs only.

---

## 1. Freeze questions (plain language, each with a recommendation)

| # | Question | Recommendation |
| --- | --- | --- |
| **Q-FEc-1** | **What "USD 1 a day" means.** Every non-food item in Market Town costs more than USD 1: newspaper USD 2.00, tea USD 3.25, coffee USD 3.50. **(a)** A strict cap that resets each day and carries nothing over would allow **no** coffee, tea or newspaper, ever. **(b)** A **weekly allowance**: at most USD 7 of chance spending in any 7 days in a row, which averages USD 1 a day. A resident can then buy about 2 coffees, or 3 newspapers, a week. Town-wide, 11 residents give about 3 such buys a day. **(c)** Carry money over without limit. That would let a resident who bought nothing for a month spend USD 30 in one afternoon. | **(b), with a 7-day window.** The proof only needs the long-run average, which stays USD 1 a day (§5). The 7-day window limits bursts. |
| **Q-FEc-2** | **Where the cap lives.** Only the economy moves money. A controller only proposes a purchase. The controller cannot remember anything between decisions (`fetch.rs`: "No draw, no state", `ARC-27`). Choose: **(a)** the economy shows each person a short list of **their own recent purchases** (last 7 days, by kind; visible to that person only, like the wallet). The rule controller reads that list and does not propose a chance buy that would break its cap. **(b)** The economy **enforces** an allowance on everyone, players included. **(c)** The controller keeps its own memory. | **(a).** The cap is one controller's spending habit, not a law of the world, so a human player is not limited. The receipt list is ordinary information a player or agent can use too. (b) makes a world rule nobody asked for. (c) is lost on kill and resume and breaks determinism. |
| **Q-FEc-3** | **Chance buys of food.** Should the capped chance band still buy food (a croissant, an apple) on impulse? | **No: under the cap, chance buys are only of kinds that do not feed the person** (coffee, tea, newspaper). Food stays with the fetch band. FE-b's proof premises P1–P3 then hold unchanged. Impulse food would act like an unlimited stream of "gifts" in the P3 argument and weaken the bound. |
| **Q-FEc-4** | **How much life counts as "restored".** Purchases cannot return fully. Before FE-b, coffee cost 80 ¢ and every resident's chance limit was 200 ¢ from a USD 2,000 wallet. Now coffee costs 350 ¢ and the allowance is 100 ¢ a day. | **Gate on whichever is lower: 50 % of the pre-FE-b count, or 60 % of the most the cap allows.** Count resident non-food purchases per day for newspapers and for café drinks. The formula is fixed here; FE-b's FB-A1 base run supplies the baseline number before any FE-c run (§6 FC-A1). |
| **Q-FEc-5** | **Execution authority once frozen.** | A fresh Claude Opus 5.5 session implements up to READY FOR OPERATOR REVIEW. The coordinator runs the 300-day acceptance in a shared slot. No merge, no paid calls, no models. |

## 2. Audit (base `392b3e99`; FE-b designed, not implemented)

| Area | Path | Finding |
| --- | --- | --- |
| Chance band | `cognition/rule-controller/src/offered.rs:57–83` `attempt` | On 20 of 100 consults it attempts a random complete, available affordance. Before choosing, it removes those that `excluded` rejects. `price::on_chosen_buy` runs only on the chosen one. |
| Chance budget today | `cognition/rule-controller/src/fetch.rs:405–426` `NeedsPolicy::beyond_chance_budget` | Only for a `buy` with a price, in a world where `needs` is disclosed to me and my wallet is disclosed. A buy is excluded when `price × 1000 > balance × chance_spend_permille`. The check is stateless. |
| Policy parameters | `cognition/rule-controller/src/needs.rs:249–286, 364` | `chance_spend_permille: u16` (default 1, range 0–1000) is read from a world's `decisions.yaml` `models.rule.parameters.needs`. |
| Statelessness | `fetch.rs:43` | The fetch band and the rule controller are "a pure function of the observation and the policy" (`ARC-27`). `PacedRuleController::decide(&self, …)` keeps no memory. |
| Food knowledge | `fetch.rs:7, 156–173` | `needs` discloses `kinds`: how much each kind nourishes me. "Nourishes me" means projected motivation > 0. FE-b makes coffee and tea 0 kcal (Q-FEb-2), and a newspaper is not food. |
| Full hands | `fetch.rs:19, 38` | When food is refused with `cannot-carry`, fetch frees a hand. It drinks the held kind that nourishes least, else puts down, else gives. A coffee bought on impulse therefore never blocks a meal. |
| Money | `systems/economy/src/lib.rs` header | Economy is the only mover of money and owns `buy`. A sale states `sold`, `money-transferred` and `items-transferred`. Wages arrive as `money-transferred` caused by `wage-due`. It discloses `Wallet` and `wealth` to the holder only (`ARC-114`). It keeps no purchase history. |
| Shop hours / day | `ARC-364` (shop `hours`) | Economy already reads the world's time of day for opening hours. The same calendar gives the day index used in §3.2. |
| Non-food stock | `worlds/market-town/organizations/station-news.yaml` | Newspaper 200 ¢, opening 12, Ivan produces 8 a shift. FE-b café: coffee 12 and tea 6 a shift (FE-b §4). |
| Decisions override | `tools/cli/src/decisions.rs:35` | `--decisions FILE` replaces the pack's file (FE-b §5.1). It stays outside the guarantee. |

## 3. Design

### 3.1 Economy: the holder's receipts (a disclosure; no rule)

- **Configuration** (`configure/economy.yaml`, optional): `receipts_days: <1..=31>`. Absent or 0 means economy keeps
  no receipts and discloses none. Worlds that do not set it are unchanged: no new state, fact or component, and no
  digest moves.
- **State** (economy-owned, derived only from economy's own facts): for each Person, a ring of the last
  `receipts_days` world days. Each day holds `spent` (the sum per item kind of that Person's purchases, from `sold`
  with that Person as buyer) and `received` (the sum of `money-transferred` to that Person caused by `wage-due`). It is
  bounded by days × kinds. It is in the snapshot. Replay rebuilds it from the same facts, so kill and resume give
  equal state.
- **Day index:** the world day of the fact's instant, on the same calendar as shop `hours` (`ARC-364`). A day ends at
  local midnight. The ring drops days older than the window when it advances.
- **Disclosure:** a holder-only component `receipts`: `{ schema: 1, window_days, today: <day>, days: [{ day, spent:
  [{ kind, amount }], received }] }`. Days come in ascending order, and empty days are omitted. Kinds come in
  `ItemId` order. Amounts are minor units. Like the wallet, it is disclosed to the holder only.
- **Not done:** economy does not know which purchase was "chance", limits nothing and refuses nothing new. It holds
  no controller concept.

### 3.2 Rule controller: the cap (`decisions.yaml`)

A new optional block in `models.rule.parameters.needs`:

```yaml
chance_budget:          # absent: today's behaviour (chance_spend_permille only)
  per_day: 100          # minor units; the long-run average allowance
  window_days: 7        # must be ≤ the world's receipts_days
  of_income_permille: 0 # share of wages received in the window added to the allowance (§3.4); 0..=1000
```

With `chance_budget` set, `beyond_chance_budget` also excludes a `buy` (before the choice, like today) when any of
these holds:

1. **The kind nourishes me** (`needs` `kinds` > 0): food stays with the fetch band (Q-FEc-3).
2. **No `receipts` is disclosed to me, or its `window_days` < `window_days`:** fail closed, so no chance buy happens.
   `mineworld decisions <world>` reports the mismatch as a warning naming both numbers.
3. **The allowance would be exceeded.** Let `S` be the sum of `spent` over the window's days (today and the
   `window_days − 1` before it), counting only kinds that do not nourish me. Let `I` be the sum of `received` over
   the same days. The buy is excluded when `S + price > per_day × window_days + ⌊I × of_income_permille / 1000⌋`.

`chance_spend_permille` still applies as well. FE-c sets it back to 1 for Market Town. The check stays a pure
function of the observation and the policy. A fetch buy never counts against the allowance, because it is always of
a nourishing kind (FE-b P1). Every non-nourishing purchase a rule seat makes is therefore a chance buy, so `S` is
exactly that seat's chance spending.

### 3.3 Market Town content

`worlds/market-town/configure/economy.yaml` gains `receipts_days: 7`. `decisions.yaml` sets
`needs: { chance_spend_permille: 1, chance_budget: { per_day: 100, window_days: 7, of_income_permille: 0 } }`. The
`world.yaml` header and README say again that residents buy coffee, tea and newspapers now and then, up to about
USD 1 a day each.

### 3.4 Raising the cap later (M2)

- `per_day` is data. Raising it re-runs the fast bound test (§5.4), which recomputes the margin from genesis facts
  and refuses a value that breaks it.
- `of_income_permille` ties extra allowance to wages. A share `s ≤ 1000 ‰` of income spent by chance leaves the
  balance at or above the balance with no income and no such spending. The FE-b bound therefore holds unchanged for
  any `s` (§5.3). When M2 gives jobless residents part-time wages, raising `s` (recommended 200 ‰) brings livelier
  buying in exact proportion to income, with no proof change. FE-c ships `s = 0`, because today only Alice, Felix and
  Ivan earn wages.

### 3.5 Alternatives rejected

- Economy-enforced allowance for everyone (Q-FEc-2 b). It is a world rule, it limits human players, and the economy
  would have to know a purchase's intent.
- Controller memory (Q-FEc-2 c). It is lost on resume and violates `ARC-27`.
- A stateless "treat-day" schedule, derived from the seed and day. It needs no contract, but it cannot bound the
  number of buys inside a treat window without knowing what was already bought.
- A reserve line ("chance-spend only above what food needs until day H"). It is provable, but it is not the
  operator's daily cap: savers would get about USD 1,500 of unbounded impulse money, and the visitor almost none.
- Mature libraries. This is a ledger summary and a comparison of integers; no dependency applies (`REUSE_POLICY.md`;
  nothing is reinvented).

## 4. Invariants

- I-c-1 Economy remains the only mover of money; `receipts` is derived from its own facts and decides nothing.
- I-c-2 No world without `receipts_days` changes state, facts, components or digests.
- I-c-3 With `chance_budget`, every chance buy of a rule seat is of a non-nourishing kind, and its window spending
  never exceeds the allowance.
- I-c-4 The controller stays stateless and deterministic; kill and resume reproduce the same decisions.
- I-c-5 Human players, agents and `motivated` seats are unaffected (outside the guarantee, as in FE-b §5.1).

## 5. Money and stock proof under the cap

### 5.1 Chance term

The rolling constraint holds for every window of `W = 7` consecutive days: chance spend ≤ `B·W` with `B = 100`.
Split days `0..d` into `⌈(d+1)/W⌉` blocks; then

**chance(t) ≤ B·W·⌈(d+1)/W⌉ ≤ B·(d + W)**, where `d` is the day index of `t` (genesis day 0).

With `of_income_permille = s`, add `s·Inc(t)/1000`. Income adds `Inc(t)` to the wallet, so the net effect is ≥ 0
(§3.4).

### 5.2 Liquidity, per autonomous seat, every prefix (extends FE-b §5.2)

FE-b's premises P1–P4 hold unchanged, because chance buys are of non-nourishing kinds only (§3.2 rule 1):

- A chance-bought item adds no energy.
- It never satisfies the fetch band's "nothing nourishing held".
- At most, the fetch band drinks or puts down a chance-bought item to free a hand (`fetch.rs` row 3). That only
  happens before a food buy and does not change P3.

So:

**spend(t) ≤ ρ_max·(D·t + C − R₀) + p_max·(1 + G(t)) + B·W·⌈(d+1)/W⌉**

At `t` = 300 days from genesis at 07:00, `d` = 300, so there are 301 days and `⌈301/7⌉ = 43` blocks, giving a
chance term of 43 × 700 = **30 100 ¢**. The bound is 961 600 + 30 100 = **991 700 ¢ < 1 000 000 ¢**. The visitor
keeps **≥ 8 300 ¢** at every prefix to day 300. FE-b's estimate of USD 84 used `B·t`; the block count is exact.

**Worst case per person per day:** food ≤ ρ_max·D = 1.6 × 2000 = 3 200 ¢. Chance is ≤ 700 ¢ on any one day, but
≤ 700 ¢ per 7-day window overall. The long-run worst is 3 300 ¢ a day; the single-day worst is 3 900 ¢.

**Horizons, worst case:** the visitor is solvent to day ≈ (1 000 000 − 800 − 800 − 700) / 3 300 ≈ **302**. Savers
(2 500 000) last to day ≈ **756**. Workers are never insolvent while paid. These replace FE-b §5.2a's 312 and 780 in
the README.

**Margin rule:** the bound closes when `B·W·⌈301/W⌉ > 38 400 ¢`, i.e. at `B` ≥ 128 ¢/day with `W` = 7 (127 × 301 = 38 227 still fits). Any raise of
`per_day` above that, without income, fails the fast bound test.

### 5.3 Employers and conservation

Unchanged (FE-b §5.2). Chance buys move money from residents to shops; they never create it. FC-C1 extends FB-C1.

### 5.4 Stock

Food stock is unchanged: chance buys take no food (FE-b §5.3 holds). Non-food stock is not part of the guarantee.
Town-wide chance demand is ≤ 11 × 100 = 1 100 ¢ a day on average, at most ≈ 5.5 newspapers or ≈ 3.1 coffees. The
single-day burst bound is 11 × 700 = 7 700 ¢ (≤ 38 newspapers), against 8 produced a shift plus a 12-copy opening
shelf. When a kind is out, the affordance is unavailable and nothing happens: no starvation, no money effect. FC-S1
records sell-outs.

## 6. Acceptance (thresholds fixed here, before any run; never retuned after a failure)

The coordinator runs these under `/Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh` (R-LOAD-1). CI on the
exact head is the gate.

| ID | Run | Invariant |
| --- | --- | --- |
| FC-L1 | 300 days × seeds **7 and 42** | **Gated.** FB-L1's per-seat bound with the chance term `B·W·⌈(d+1)/W⌉`, at every purchase. No wallet goes below 79 ¢. Zero `wage-unpaid`. |
| FC-L2 | same | **Gated.** Every buy by an autonomous seat is either of a nourishing kind at replayed R ≤ 800 (FB-L2 P1), or of a non-nourishing kind whose replayed window spending, including it, is ≤ `per_day × window_days`. Zero rule-seat chance buys of food. |
| FC-C1 | same | **Gated.** The sum of all wallets equals the genesis sum after every fact (FB-C1). |
| FC-R1 | same, and a kill/resume at day 150 | **Gated.** Replayed `receipts` equal the snapshot's and the disclosed component at sampled instants. A resumed run's decisions and facts equal the uninterrupted run's (CP-4's equality). |
| FC-A1 | seed 7, 30 days, FE-b head vs FE-c head; baseline = FE-b's FB-A1 base run (pre-FE-b content) | **Gated (Q-FEc-4).** For each group, newspapers and café drinks (coffee + tea): resident purchases per day at the FE-c head ≥ **min(50 % × baseline, 60 % × cap-max)**. cap-max for a group = 1 100 ¢/day ÷ the group's lowest price (newspaper 5.5/day; café drinks 3.38/day). Each group must also have ≥ 1 resident purchase in every 7-day bucket. The numbers are printed with the formula. |
| FC-N1 | same as FC-L1 | **Gated.** FB-N1 unchanged: nobody autonomous at hunger ≥ 900 for > 24 h. |
| FC-S1 | same | **Gated:** FB-S1 food shelves unchanged. **Recorded:** non-food sell-out minutes per day. |
| FC-W0 | Commute Town, Social Café and every world without `receipts_days` | **Gated.** Genesis and 30-day `facts`, `journal` and `sealed` byte-identical to the FE-b head (I-c-2). |
| FC-U | `decisions` CLI | **Gated.** A `chance_budget` whose `window_days` exceeds the world's `receipts_days` is reported; a world without receipts makes no chance buy (fail closed). |
| CP-4, S35 | existing | Unchanged thresholds. A FAIL returns to the operator. |

## 7. Commit plan

### C0 — Base and audit (docs)

Record the FE-b merge base. Re-audit §2 against it: band order, `beyond_chance_budget`, `sold` payload (buyer, kind),
wage `money-transferred` cause, and the calendar used by `hours`. Read FE-b's FB-A1 base numbers into §6's FC-A1
baseline. Stop if a premise is false in code.

### C1 — Economy receipts

**Files:** `systems/economy/src/{receipts.rs (new), lib.rs, config}`, economy tests (`tests/receipts.rs`, new),
`docs/MODULE_SPEC.md` economy row, `docs/decisions/ARC-<next>.md` (receipts disclosure).

**Validation:** unit and integration tests for windows across midnight, expiry, wages counted, resume equality, and
`receipts_days` absent meaning nothing changes. Clippy and fmt.

### C2 — Rule-controller cap

**Files:** `cognition/rule-controller/src/{needs.rs, fetch.rs, offered_tests.rs, fetch_tests.rs}`,
`tools/cli/src/decisions.rs` (the warning), `docs/reference` (regenerated decisions schema).

**Validation:**
- Golden cases: food excluded; fail closed without receipts; exact-boundary allowance; income share.
- Mutation: the window sum ignoring older days must turn a test red.

### C3 — Market Town content

**Files:** `configure/economy.yaml`, `decisions.yaml`, `world.yaml` header, README, and the CHANGELOG.

**Validation:** `mineworld decisions worlds/market-town --json` shows the block on every seat.

### C4 — Oracles and the fast bound test

**Files:** extend FE-b's `food_liquidity.rs` and the fast bound test with the chance term; add the FC-* checks.

**Validation:** a negative case with `per_day: 130` must fail the bound test.

### C5 — Acceptance runs and review

The coordinator runs §6. An independent red-team review covers ownership, statelessness, digest neutrality and
size. Then the ledger.

## 8. Risks

- The visitor's margin at day 300 is 8 300 ¢ (0.8 %). Any food price raise or `per_day` raise must pass the fast
  bound test first.
- FC-A1 may fail if the chance band rarely picks a buy among many affordances. The remedy is a design question for
  the operator (for example, a separate impulse draw). It is never solved by lowering the threshold after the fact.
- `receipts` is a new holder-visible component. Clients ignore unknown components today; showing it in a panel is
  outside FE-c.
- Bursts: up to 38 newspapers wanted on one day can empty the newsstand. This is allowed and recorded.

## 9. Execution contract (to fill at freeze)

PROJECT / PR: MineWorld mvp0, FE-c. BASE: FE-b merge commit. WORKTREE: one, fresh. SCOPE: §3, §7. STOP: READY FOR
OPERATOR REVIEW; no merge. HEAVY RUNS: the coordinator, through the slot wrapper. MATERIAL STOP: any §4 invariant or
§6 threshold change, a premise false in code, a new dependency.
