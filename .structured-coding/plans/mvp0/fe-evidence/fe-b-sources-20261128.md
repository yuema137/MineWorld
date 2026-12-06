# FE-b C0 — source pinning and premise re-audit (2026-11-28)

Evidence for [`pr-fe-b-market-town-food-content.md`](../pr-fe-b-market-town-food-content.md) §6 C0. Extracted facts
only; no copyrighted copies are stored. Execution session: worktree `impl-fe-b`, branch `mvp0/pr-fe-b`, base
`origin/main` `7cd6c728` (the design's audit base was `c373b802`).

## 1. Base and changed seams

`git diff --stat c373b802 7cd6c728 -- worlds/market-town cognition/rule-controller systems/needs systems/economy
systems/employment tools/cli/src/decisions.rs tools/cli/tests/market tools/cli/tests/market_town.rs
tools/cli/tests/needs_town.rs` is empty: none of design §2's paths changed between the audit base and the
implementation base, so §2 stands as audited.

## 2. Sources re-read (public web, no personal data sent)

| Row | Source | Read 2026-11-28 | Result |
| --- | --- | --- | --- |
| coffee, tea | Palomar College Comet Café Starbucks menu board PDF (URL in design §3) | PDF fetched; sha256 `6614c03a49f70ac3d2c4e10cd583baf127486ac97737bf2f7f7bef7e1ff5486a` (equal to the design's); text extracted with `pdftotext`: "Freshly Brewed Coffee … 3.50", "Hot Brewed Tea Filterbags … 3.25", footer "© 2025 Starbucks Corporation. 1/25"; PDF metadata 2025-09-22 | **Confirmed**: 350 ¢, 325 ¢ |
| bread | BLS Average Retail Food Prices, US and West table (URL in design §3) | "Bread, white, pan, per lb. (453.6 gm)", West, Oct. 2026: 2.135 | **Confirmed**: $2.135 × 1.25 lb → 267 ¢ |
| apple | Target "Gala Apple – each" A-15014055 | $0.79 shown (national online page, no store selected) | **Confirmed**: 79 ¢ |
| soup | Target search, "Campbell's Chunky Classic Chicken Noodle Soup - 18.6oz" | $2.49 ($0.13/oz) | **Confirmed**: 249 ¢ |
| milk | Target search, "Horizon Organic Whole Milk - 6pk/8 fl oz Boxes" | $9.29 ($0.19/fl oz); the listing does not say shelf-stable | **Confirmed**: 929 / 6 → 155 ¢ |
| juice | Target search, "Mott's 100% Original Apple Juice - 6pk/8 fl oz Bottles" | $4.99 | **Confirmed**: 499 / 6 → 83 ¢ |
| croissant, sandwich | San Diego café asks seen via a search index (Toast pages) | Not re-read: the design records direct reads refused (HTTP 403); not retried | **Unchanged** (Contextual); within the ceilings 415 / 865 |
| cake | authored | — | **Unchanged** (Authored estimate) |
| wage | City of San Diego notice PDF (URL in design §4) | sha256 `0f69a7f731f54f93008fced719f68b38a59e94227ca6eeadcdc76a2d4d3f11a0`; text: "Effective Jan. 1, 2026 … minimum wage increase from $17.25 to $17.75 an hour" | **Confirmed**: 1775 ¢/h |

No price changed; ρ_max stays 400 / min(250, 1 200) = 1.600 ¢/kcal ≤ 1.6636.

## 3. Premises P1–P4 in code (at `7cd6c728`)

- **P1** `cognition/rule-controller/src/paced.rs::decide`: the only band that submits an arbitrary offered
  affordance is `offered::attempt`, which filters with `excluded` = `NeedsPolicy::beyond_chance_budget`
  (`fetch.rs:405`): a `buy` with a price is excluded when `price × 1000 > balance × chance_spend_permille`; at
  `0` every positive-price buy is excluded before the choice (`offered.rs:57–83`). The only other band that
  buys is `fetch_within` (food only, `best` over kinds "worth" by projected nourishment). `price::seller_band`
  prices a seller's asks (no keepers in Market Town; no person asks for food). Holds.
- **P2** `fetch.rs::fetch_within`: returns early unless `felt.hunger ≥ fetch_from` (600) and nothing nourishing
  is held; it submits one offer's request (one unit, `sales_are_atomic` checks count 1). Holds.
- **P3** `paced.rs::decide` order: asleep → due commute (first precedence) → **eat** → invitation/reply →
  commute → boss → seller → bed → **fetch** → agenda → social → **offered (chance)**. The asleep and commute
  bands give nothing away. The gift case (another seat's chance `give` of a more nourishing kind before the
  bought unit is eaten) is real; the design's restated bound counts it as G(t). Holds as restated.
- **P4** No organization names `keepers`; no person authors `asks` for food; `configure/economy.yaml`'s only
  modifier is the store's 900 ‰ market-day discount, which only lowers prices. Holds.

## 4. Literal Market Town content in tests and clients (grep, all updated in C1)

- `tools/cli/tests/client_3d_market.rs` (visitor's wallet literal), `tools/cli/tests/client_trade.rs` (grace,
  ivan, visitor wallet literals), `clients/agent/tests/test_play_market_mcp.py` (grace's wallet, the store's
  price line, the café coffee's name) — each `replacen`/`_edit` helper asserts its literal is present, so a
  stale literal fails loudly rather than silently; updated anyway.
- `tools/cli/tests/town_bodies.rs` (the item catalogue's names: "Coffee (black)", "Tea (plain)").
- `tools/cli/tests/save_creation.rs` and `tools/cli/tests/fixture/needs.rs` rewrite lines starting `needs:`, so
  every Market Town `needs:` section stays one line (the item files' food-energy form is one flow mapping).
- `tools/cli/tests/fixture/needs.rs::food_energy` matched only `needs: {}` person lines, which Market Town has
  not carried since #564 (`needs: { hunger: 510, tiredness: 0 }`); it now restates any person `needs:` line and
  keeps an item line already in kcal (FE-b makes Market Town food-energy).
- `tools/cli/tests/food_energy.rs` E5 read Market Town as the unitless reference; it now reads Commute Town as
  unitless and Market Town as food-energy.
- `tests/acceptance/tests/ac1_composability.rs` check 3 refused the new `decisions:` key and file (see the
  ledger's deviation D-FEb-1).

## 5. Market Town tests that pass `--decisions` (FB-M1; outside the guarantee)

| Test | Decision file | Expected effect of FE-b |
| --- | --- | --- |
| `needs_town.rs` AC-Nc3-1…3 (ignored) | `cognition/motivated/examples/social-cafe-all-motivated.yaml` | Every seat motivated; food now in kcal and dearer; motivated may buy 0-kcal items when hungry. Thresholds unchanged; recorded by `food_liquidity::all_motivated_market_town_is_recorded`. |
| `needs_controllers.rs` AC-Nc3-4 | same file | as above |
| `lateness.rs`, `punctuality.rs` | `tests/fixtures/decisions/rule-at-boundary*.yaml` | Replaces the pack's list: chance buying back at 1 ‰ for rule seats (1 ‰ of 1 000 000 ¢ = 1 000 ¢, so coffee and newspapers can be bought by chance). Their thresholds concern punctuality, not money. |
| `price_reporter_lm.rs` | its own generated files | as above; LM seats outside the guarantee |
| `motivated.rs` | its own list (alice and bob motivated) | as above |
