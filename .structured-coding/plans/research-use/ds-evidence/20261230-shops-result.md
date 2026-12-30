# Item 28: what the 63 free runs show (2026-12-30)

Run 52706874546, revision `f67338c49`, no model. Market Town, two days from 07:00, seeds 7, 8 and 9; Erin and Felix on `drive`, the others on
`rule`. How each gate is read: [`20261229-readings.md`](20261229-readings.md). One line a run: [`20261230-shops-runs.jsonl`](20261230-shops-runs.jsonl).

**In short.** With the switch off, somebody who cannot buy food walks between the two shops all day. With it on they look once, stay away until
something has changed, and the report says for how many hours they had nowhere to buy food. They do not eat more: no money or no food stays no food.

Each cell: seed 7 / 8 / 9.

| Case | Walks for food, off | on | Walks while also wanting company, off | on | Erin's meals, off | on | Felix's meals, off | on | Erin with nowhere to buy, hours a day, on |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| as authored | 1 / 1 / 0 | 1 / 1 / 0 | 3 / 5 / 3 | 3 / 5 / 3 | 4 / 7 / 3 | 4 / 7 / 3 | 5 / 9 / 11 | 5 / 9 / 11 | 0.0 / 3.0 / 0.0 |
| hands full | 3 / 4 / 2 | 3 / 4 / 2 | 1 / 6 / 4 | 1 / 6 / 4 | 4 / 5 / 3 | 4 / 5 / 3 | 4 / 13 / 7 | 4 / 13 / 7 | 0.0 / 2.1 / 0.0 |
| café sold out | 7 / 3 / 4 | 6 / 3 / 4 | 0 / 1 / 7 | 0 / 1 / 7 | 6 / 6 / 5 | 5 / 6 / 5 | 6 / 10 / 9 | 6 / 10 / 9 | 1.1 / 0.0 / 0.0 |
| one cent | 509 / 33 / 142 | 4 / 4 / 3 | 3,247 / 3,575 / 3,392 | 3 / 5 / 4 | 0 / 1 / 0 | 0 / 1 / 0 | 4 / 10 / 10 | 4 / 10 / 11 | 13.0 / 12.8 / 5.7 |
| one dollar | 337 / 4 / 90 | 4 / 4 / 3 | 3,251 / 1,287 / 3,267 | 3 / 5 / 4 | 1 / 2 / 1 | 1 / 2 / 1 | 4 / 12 / 6 | 4 / 10 / 11 | 11.3 / 12.5 / 5.3 |
| both sold out | 725 / 493 / 740 | 7 / 7 / 6 | 6,746 / 6,296 / 5,773 | 4 / 8 / 4 | 0 / 1 / 0 | 0 / 1 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 13.3 / 13.5 / 8.6 |
| both empty, refilled at the shift's end | 5 / 3 / 4 | 5 / 3 / 4 | 1 / 1 / 3 | 1 / 1 / 3 | 6 / 6 / 6 | 6 / 6 / 6 | 6 / 6 / 6 | 6 / 6 / 6 | 0.9 / 0.0 / 0.0 |

| Gate | Result |
| --- | --- |
| G-1 the fact is there | PASS: 2,220 visits to an open shop, none without a `goods-seen`; 2,964 looks, each with the shelf worked out |
| G-2 no walk for nothing | PASS: 0 of 157 walks for food |
| G-3 no endless walk | PASS: nobody over the bound; at most 2 walks to one shop that fed nobody |
| G-4 people still go | PASS in every seed |
| G-5 nobody eats less | PASS: over as authored, hands full and café sold out the largest fall of a mean is a third of a meal (Erin, café sold out: 6 / 6 / 5 to 5 / 6 / 5), and nobody who ate now eats nothing |
| G-6 the poor stay visible | PASS: above 0 for Erin in all three cases and every seed; report and script differ by at most 0.2 hours a day |

G-1 to G-4 and G-6 hold in the 21 runs whose company list names no shop as well.

**What this does not say**
- Three seeds and two days a case: enough for a difference of hundreds of walks, not for one meal more or less. Where the walks differ, the
  days of the others differ too, so single meals move in both directions (one dollar: Felix 4 / 12 / 6 against 4 / 10 / 11).
- "Walks while also wanting company" cannot be told from walks for company. They fall from thousands to at most 8 a run.
- Only Erin and Felix are on `drive` here.

**Reading G-6.** The design asks for "above 0 for Erin" in the last three cases of its §2: one cent, one dollar, both sold out. My script
asked it of "café sold out" too, where Erin has 0 hours in three of the six runs. The store was open and she bought there, so 0 is right.
It now asks what the
design asks. For G-5 it had taken "one cent" in place of "café sold out"; both hold.

**Everybody on one model** (§7.1; reported, no gate). Run 52722484865, seed 7, two days, the town as authored, shelves full.

| Everybody on | Switch | Walks | Purchases of food | Meals | Longest with nowhere to buy, hours a day |
| --- | --- | --- | --- | --- | --- |
| `drive` | off | 63 | 69 | 61 | not known |
| `drive` | on | 63 | 69 | 61 | 2.9 (Wes, the visitor without a home) |
| `rule` | off | 608 | 30 | 70 | not known |
| `rule` | on | 608 | 30 | 70 | not measured: `rule` has no wish |

Where the shops have food the switch changes nothing anybody does: the same walks, purchases and meals, person by person. Wes is awake at night,
when both shops are shut; report and script agree on his hours.
