# PR design: hands and feet of somebody who sits at a table

## PROPOSED (2026-12-30), not approved, nothing built. No freeze is asked for before the operator has answered on the table of #1217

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
| the same | a hand | 96 of 138 (18 of 23 bodies) | 13 mm |
| the same | an arm, upper and lower together | 68 of 138 | 13 mm |

Sources: `seated-space.json` of #1256, and the recount for #1238 with the rule of #1243 (run 52697564511), each at one moment, right after somebody has settled. A thin board hides depth: the new top is 25 mm thick, so 13 mm is the most that can be read there, and those hands go right through.

**Outcome.** At any drawn table a hand lies on the leg or on the top and a foot stands beside the table's foot, or the case is named in the list of #1256 with its depth. At a seat with nothing in front, not one bone moves.

## 2. Decisions

**D1. The client looks at what is drawn, not at what it is called.** Around the seat it takes the things that are drawn there and asks `SliceDrawnInside` (#1243), the rule the checks use. No kind, model or place is named, so a new table in any world gets the same treatment.

**D2. Feet: the nearest free place, back or to the side.** Each foot tries places in steps of 30 mm, the nearest first, and takes the first one where
- the foot is in nothing by more than the overlap the checks allow, and
- no part of the leg is deeper in the chair or the table than it was.

The hip stays, the leg follows with the two-bone solve, the toes stay level and the heel may rise a little. If no place is free, the least deep one is taken.
Measured with places to the back alone, at the new table and at one moment, right after somebody has settled: 78 cases become **25**, the deepest 19 mm instead of 38, and shin and thigh get no more than 0.5 mm deeper in chair or table. Places to the side are being tried for those 25.

**D3. Hands: three places, in this order.**
1. As recorded, if hand and forearm are free.
2. On the leg, below the top: the place that #1280 has already baked for each body, if the hand, the forearm and the thigh fit under the top.
3. On the top: the hand raised until the palm rests on it, the elbow following.

At the new table there is room for the second: the highest point of the thigh is at 675 mm in the middle case and the top's underside at 755 mm, so half the bodies have about 8 cm or more. No height of the top between 68 and 85 cm frees all hands.

Each place has to hold over the whole seated loop. An arm that #1280 brings in for a neighbour is on the leg already; both rules ask for the same place, so they cannot pull against each other. If the leg is not free under a low top, the top wins and the neighbour's rule keeps only its elbow turn.

**D4. Chosen once, while somebody sits down.** The search runs when the seat is taken, and again only if something is drawn or removed there. It is not run per frame. The limbs go to the place with the limit #1280 uses for arms, 30 degrees a second, after the body is low enough, and return before it rises. Somebody placed on the seat in one frame has them in place in that frame.
- **A foot stays where it was put.** Its place is fixed in the room, so the shoe does not slide with the loop. It is back at its recorded place before the weight goes onto it.
- **The 30 degrees a second are the arms' limit.** For legs it is tried in C2 and what comes out is written down here.

**D5. The numbers are data.** `assets/characters/seated_limbs.json`, read as `foot_grounding.json` is, each with unit and reason:

| Key | Default | Source |
| --- | --- | --- |
| `foot_step_m` | 0.03 | how fine the measured search was |
| `foot_back_most_m`, `foot_side_most_m` | 0.24; the side to be measured | at 0.24 the shin meets the chair in nearly every case |
| `palm_over_top_m` | to be measured | from the hands' surface |

The ankle's 12.7 degrees, above which the heel rises, and the knee's 135 are the limits `sit_gates.py` already cites (CDC's reference values for men; AAOS). They are read from one place and not written twice.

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
| C2 | Feet: D2, D4, the data file (built by the owner of #1217) | AC-1, AC-3 to AC-5 |
| C3 | Hands: D3 (built by the owner of #1159) | AC-2 to AC-6 |
| C4 | Pictures before and after, the list of #1256 made shorter | AC-7 |

C1 needs #1243. C2 needs #1238, C3 needs #1280.

## 5. Acceptance

| | What must hold | Mistake to catch |
| --- | --- | --- |
| AC-1 | New round table, all six seats, 23 bodies: over the whole loop, feet inside at most in the cases C2 lists by name; no leg deeper in the chair than before. A number becomes the bound once the loop has been measured | the chair left out of the search |
| AC-2 | Long table and round table: no hand or forearm inside the top over the whole loop, or the case is listed with its depth | one moment of the loop only |
| AC-3 | At a bench or chair with nothing in front, every bone is where it was | the rule always on |
| AC-4 | A made-up room, no shipped names: a table 0.70 m high on four legs and one 0.78 m high on a column, another `foot_step_m`. Hands and feet are free at both | a kind's name, a height or a step written into the code |
| AC-5 | Compared frame by frame with today's recorded movement, over sitting down, one loop and getting up: nothing deeper than today at the same moment by more than the 2 mm allowed; no joint faster than its limit; knee and ankle in range; the foot still while the person sits still; the hand off the top before the body rises. Also when somebody gets up while still going down (after 0, 0.05, 0.6 and 1.5 s, as `sit_jumps_check` has it), when placed in one frame, at 30, 60 and 144 frames a second and with one long frame | the limb set in one frame; the return left out or too late; the chair left out; the limit per frame, not per second |
| AC-6 | Two neighbours at the long table: the arms between them keep what #1280 gives | the two rules switched on together |
| AC-7 | `seated-space.json` only gets shorter | |

## 6. Not covered

- Thighs and skirts in the table (6 cases), and rucksacks in backrests: other causes.
- Holding a cup or eating: an act with an animation of its own.
- The 2D client draws no limbs.
- Two people opposite each other whose feet want the same free place: C2 counts them and names them.
