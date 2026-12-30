# PR design: hands and feet of somebody who sits at a table

## PROPOSED (2026-12-30), not approved, nothing built

**Second step of #1159.** The first, #1280, brings in the arms of neighbours on a bench. This one is about the furniture in front of a seat.
**Relates to:** #1217 and #1238 (the new round table), #1243 (what "inside" means), #1256 (the check of drawn seats and its list of known faults), `DEP-144` (feet on their ground), `ENGINEERING_RULES.md` §23.
**Changes:** the 3D client only. No System, contract, save, world file or pack format changes, and nobody sits elsewhere.

---

## 1. Problem and outcome

The seated clips were recorded on a chair with nothing in front of it. At a table the hands hang at the height of the top and the shoes stand where the table's foot is.

| Where | What is inside the table | Bodies or cases | Deepest |
| --- | --- | --- | --- |
| Lakeside, long table | a hand | 21 of 23 bodies | 25 mm |
| the same | an arm, a foot | 7 and 2 of 23 | 31 mm (the foot) |
| the new round table (#1238), six café seats | a foot | 78 of 138 cases | 38 mm |
| the same | a thigh, a shin | 6 and 1 of 138 | 13 mm |
| the same | a hand | **not known**: the old counts came from a wrong test and were withdrawn | |

Sources: `seated-space.json` of #1256, and the recount of the feet for #1238 with the rule of #1243. A thin board hides depth: a hand right through a board of 2 cm reads as at most 10 mm.

**Outcome.** At any drawn table a hand lies on the leg or on the top and a foot stands beside the table's foot, or the case is named in the list of #1256 with its depth. At a seat with nothing in front, not one bone moves.

## 2. Decisions

**D1. The client looks at what is drawn, not at what it is called.** Around the seat it takes the things that are drawn there and asks `SliceDrawnInside` (#1243), the rule the checks use. No kind, model or place is named, so a new table in any world gets the same treatment.

**D2. Feet: the nearest free place, back or to the side.** Each foot tries places in steps of 30 mm, the nearest first, and takes the first one where
- the foot is in nothing by more than the overlap the checks allow, and
- no part of the leg is deeper in the chair or the table than it was.

The hip stays, the leg follows with the two-bone solve, the toes stay level and the heel may rise a little. If no place is free, the least deep one is taken.
Measured with places to the back alone, at the new table: 78 cases become **25**, and nothing else gets deeper by more than 0.5 mm. Places to the side are being tried for those 25.

**D3. Hands: three places, in this order.**
1. As recorded, if hand and forearm are free.
2. On the leg, below the top: the place that #1280 has already baked for each body, if the hand, the forearm and the thigh fit under the top.
3. On the top: the hand raised until the palm rests on it, the elbow following.

Each place has to hold over the whole seated loop. An arm that #1280 brings in for a neighbour is on the leg already; both rules ask for the same place, so they cannot pull against each other. If the leg is not free under a low top, the top wins and the neighbour's rule keeps only its elbow turn.

**D4. Chosen once, while somebody sits down.** The search runs when the seat is taken, and again only if something is drawn or removed there. It is not run per frame. The limbs go to the place with the limit #1280 uses for arms, 30 degrees a second, after the body is low enough, and return before it rises. Somebody placed on the seat in one frame has them in place in that frame.

**D5. The numbers are data.** `assets/characters/seated_limbs.json`, read as `foot_grounding.json` is, each with unit and reason:

| Key | Default | Source |
| --- | --- | --- |
| `foot_step_m` | 0.03 | how fine the measured search was |
| `foot_back_most_m`, `foot_side_most_m` | 0.24; the side to be measured | at 0.24 the shin meets the chair in nearly every case |
| `heel_ankle_most_deg` | 12.7 | the ankle bend the measured search allowed before the heel rises; its source is to be written down in C2 |
| `palm_over_top_m` | to be measured | from the hands' surface |

## 3. Ways compared

| Way | For | Against |
| --- | --- | --- |
| **A. Search at the seat, from what is drawn** (chosen) | Holds for every table, also in a world we have not seen | A search when somebody sits down; its time has to be measured |
| B. Bake a pose per body and table | No search | 23 bodies times every table; a new table needs a bake, so a world's author could not simply use one |
| C. Turn or move the furniture | No pose work | The new table is already turned the best way found (210 degrees), and 78 cases are left. Moving seats changes the world |
| D. Other clips, hands on a table | Real motion | They fit one height. No other free sitting set was found (`DEP-166`) |
| E. Collision while playing | No search | Known to tremble at the contact |

## 4. Commits

| | Work | Validation |
| --- | --- | --- |
| C1 | **Measure first, nothing drawn changes.** Hands and forearms at both kinds of table with the rule of #1243: as recorded, on the leg, on the top. Room between thigh and top per body. Time of the search | a table in this document; **if the leg is free for fewer than half of the bodies, D3's order is turned round and this design comes back for review** |
| C2 | Feet: D2, D4, the data file | AC-1, AC-3 to AC-5 |
| C3 | Hands: D3 | AC-2 to AC-6 |
| C4 | Pictures before and after, the list of #1256 made shorter | AC-7 |

C1 needs #1243. C2 needs #1238, C3 needs #1280.

## 5. Acceptance

| | What must hold | Mistake to catch |
| --- | --- | --- |
| AC-1 | New round table, all six seats, 23 bodies: feet inside at most in the cases C2 lists by name, never more than 25 of 138; no leg deeper in the chair than before | the chair left out of the search |
| AC-2 | Long table and round table: no hand or forearm inside the top over the whole loop, or the case is listed with its depth | one moment of the loop only |
| AC-3 | At a bench or chair with nothing in front, every bone is where it was | the rule always on |
| AC-4 | A made-up room, no shipped names: a table 0.70 m high on four legs and one 0.78 m high on a column, another `foot_step_m`. Hands and feet are free at both | a kind's name, a height or a step written into the code |
| AC-5 | Sitting down and getting up: no limb faster than 30 degrees a second, no foot through the floor, the hand off the top before the body rises | the limb set in one frame |
| AC-6 | Two neighbours at the long table: the arms between them keep what #1280 gives | the two rules switched on together |
| AC-7 | `seated-space.json` only gets shorter | |

## 6. Not covered

- Thighs and skirts in the table (6 cases), and rucksacks in backrests: other causes.
- Holding a cup or eating: an act with an animation of its own.
- The 2D client draws no limbs.
- Two people opposite each other whose feet want the same free place: C2 counts them and names them.
