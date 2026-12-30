# PR LAKE-HOMES: people in Lakeside are at home in a house, not in its yard (#1172)

## DESIGN FROZEN (operator approved 2026-12-29, item 52)

The operator's words, about every item of the progress page: "全部同意", and "方向基本都同意，但是要注意generic 不要hardcode".
Approved as recommended: three cottages get a room each with a door to the yard, two people in each, and the fourth stays closed (52a); Greta with Ines, Celia with her lodger Elin, Alba with Bruno (52b). The same for the boathouse and the town's Flats comes later (52c) and is not done here.
**Earlier rulings this changes:** Q-S33-5 (2026-10-15), "interiors only where the world has an indoor place …; cottage doors closed": three cottages become indoor places and their doors stand open; `docs/MVP.md` §3 (2026-10-20), "every place some routine visits is at most two doors from every other such place": these rooms are three doors from the bakery.
Scope, invariants and acceptance are frozen. How the condition "generic, nothing hardcoded" is met stands in the section *Generic*.

Rooms, doors and who lives with whom are data of the World Pack only. The build's contract, plan and evidence are §§8-10.

## 1. What the world says today

- `worlds/lakeside/places/cottages.yaml`, "Pump Yard Cottages": "Four small cottages round a yard with a pump. Most of the village
  lives here." Tags `cottages`, `residential`.
- The place a person can be in is the **yard**: a floor of 6 by 14 m with the pump, and one gate to the lane. The world has no room in
  any cottage. The tags do not say `outdoor`.
- `home: { place: cottages }` is written for six people: Alba, Bruno, Celia, Elin, Greta, Ines. Their day ends there at 19:00, and
  they start there. So from evening to morning six people stand in an open yard.
- The 3D drawing has four cottages of 5 by 6 m around the yard, doors closed, windows dark, `depicts: null`: scenery.
- The other four, the fishermen, live in the boathouse: one room of 6 by 12 m with a roof and a stair that is closed off. Its note
  speaks of "rooms above the boats"; the world has none.
- **Nobody sleeps in Lakeside as it ships**: it has neither `sleep` nor `needs`. A test adds `sleep` to a copy of it. Then a place
  is fit for sleeping if it is tagged `residential` (`systems/sleep/src/place.rs`), so people would sleep in the yard.

**The town is no model for a room of one's own.** In Market Town eleven of twelve people have `home: { place: apartments }`, and that is
one entrance hall of 8 by 6 m with a stair that leads nowhere. They have a roof, but no room.

## 2. Three ways

| | A. Rooms in the cottages | B. A roof over part of the yard, drawn only | C. Leave it |
|---|---|---|---|
| At home means | in a house, behind a door | in the yard, under a roof | in the yard |
| Changes the world | yes: new places, doors, homes | no | no |
| Honest | yes | no: the picture says "indoors", the world says "yard" | the text says "cottages", the world says "yard" |
| Helps `sleep`, privacy, visits | partly: a roof to sleep under, and out of sight of the yard. No knock, no lock, no hours: anybody may walk in at any time | no | no |

**Recommended: A**, for Lakeside only. B breaks the rule that drawing only decorates (`ARC-52`).

## 3. A in detail

- **H-1 Three cottages become places**, one room of 5 by 6 m each, with one door to the yard. Three, not four, because of the plan as it
  is drawn:

  | Cottage | Its door today | Usable |
  |---|---|---|
  | west-south, west-north | in the yard's west edge | yes |
  | north-west | in line with the yard, 0.5 m behind its north edge | yes, once the house stands 0.5 m further south |
  | north-east | at x 6.5 to 7.45 m; the yard ends at 6.0 m | no: one would have to walk through the wall |

  The north-east cottage stays closed scenery. The yard's note keeps "four small cottages".
- **H-2 Two people in each.** 15 m² a person. The people files name no families, so any pairing is a new fact about them (Q-LH-2).
- **H-3 The yard becomes a yard.** It keeps its key, name, pump and gate, loses `residential` and gets `outdoor`. The rooms are tagged
  `residential` and `indoor`. So a sleeper is refused in the yard and accepted at home, without a new rule.
- **H-4 Each room has a name** in English and Chinese, a table and two chairs from the existing kinds, and room to stand. No beds: no
  world has a bed yet, and that is a design of its own.
- **H-5 The drawing** uses what exists: a building that `depicts` a place, `interior`, an open door `at_doorway`
  (`depictions/lakeside.yaml`). A building finds its place by tags, so each room gets one tag of its own. A door's `state` is a fixed
  word in that file: open is open in every save. No new client code. 2D draws the rooms from what the server discloses.
- **H-6 Not in it:** the boathouse's rooms above, and rooms in Market Town's Flats. Both need more than one storey or a second place
  per house, and are the same question on a larger scale (Q-LH-3).

## 4. What it changes

- **Old saves go on as they are.** A save does not read the world's content again when it is resumed; only the configuration is
  compared (`ARC-25`, `ARC-61`). So in an old save the six keep living in the yard, and the rooms do not exist. No save format changes
  and nothing is migrated: a home is set once, at the start of a world (`ARC-388`). Whoever wants the houses starts a new world.
  Tried on 2026-12-29 with a scratch copy that has the three rooms: a save of one day, run on to day 2 with the old and with the
  changed world, gives the same 7,565 events and the same fingerprint.
- **Ids move in new worlds.** Ids are given in the order of the keys, places first (`ARC-36`), so three new places shift the id of
  every person and thing by three. That concerns recorded observations and evidence that name ids, not saves.
- **Old saves in the new drawing.** The three doors are drawn open, but the old world has no room there. The wall of the yard stops the
  body, as the server says: an open door one cannot go through. That is accepted for saves made before. Doors that open only where
  the world has a room would need new client code, which is not planned here.
- **Who meets whom changes.** Today the six are in one place all evening and all night and can talk. With rooms they are two and two
  behind open doors, and meet in the yard, on the lane and by visiting. How much that matters is not known: in the scratch copy, rule-driven
  people made 7,734 events in two days instead of 7,565. Results of Lakeside runs before and after must not be compared.
- **Ways get longer** by one door and up to 14 m of yard. The rooms are in six routines and three doors from the bakery, which
  the ruling in `docs/MVP.md` §3 does not allow. Its reason was a controller that finds only what is two doors away; since `ARC-75`
  people find their way over any number of doors. `MVP.md` and `world.yaml` ("at most two doors") are corrected with the ruling.
- **Who may sleep where, once a world has `sleep`.** Without the rule of #977 (`own_home_only`, a draft) anybody may sleep in any of the
  three rooms, as in every `residential` place today. With it, each room is the home of two, and either of them may ask a guest to stay.
  In both cases the yard no longer counts, so with the rule on a person without a home has no bed in the village.
- **Files:** three new `places/*.yaml`, `places/cottages.yaml`, `world.yaml`, six people files (`home`, `routine`, `location`),
  `depictions/lakeside.yaml`, the README, the recorded observations (`tests/fixtures/observations/{layout,items}/lakeside.json`), and
  the tests that name the place or count Lakeside's places.

## 5. Acceptance

- T-GEN (§7, point 5).
- `mineworld validate worlds/lakeside` passes. A run of 30 days without a renderer ends with every one of the six at home in the
  evening, in their own room.
- With `sleep` added to a copy: all six sleep in their rooms, and sleeping in the yard is refused.
- A save made before the change resumes, runs a day and shows no error in 2D and 3D; the walls of the yard still stop the
  body at the three doors.
- `things_on_ground_check.gd` passes: the rooms' floors are ground, and the slope under the cottages does not come up through them.
  With each floor at the lowest corner of its cottage, the highest ground inside the room would stand 0.26 m over the floor in west-south,
  0.46 m in west-north and 0.31 m in north-west after its move (0.21 m where it stands today). So the terrain is made level under the
  three rooms in `depictions/lakeside.yaml`, as it is under the square.
- Geometry and props probes on Lakeside: all rooms reached on foot through their doors, nobody and nothing in a wall.
- Pictures in 3D from the yard, from inside each room, by day and at 19:00; in 2D of the yard and of one room.

## 6. The operator's answers, 2026-12-29 (item 52)

- **Q-LH-1 (52a):** yes, rooms in three cottages. What it does not give: a door one can knock at or lock. Price: runs before and after
  cannot be compared, and old saves keep the yard.
- **Q-LH-2 (52b):** Greta, the oldest, with Ines, the nurse; Elin, the summer guest, as a lodger with Celia, the teacher; Alba, the
  baker, with Bruno, the carpenter, as house-mates. The files say no more than that they share a house.
- **Q-LH-3 (52c):** later, as one design for houses with several homes.

The scratch copy passes `mineworld validate` and runs two days without a fault, so the content alone is enough on the world's side. Its
drawing was not tried.

Order: #1173 is merged, so nothing else has to come first. The world pack is content; no public format and no rule changes.

## 7. Generic: the condition of the approval, point by point

| | |
| --- | --- |
| 1. Names | only in the World Pack and its depiction. No code learns a cottage, a yard or a person |
| 2. Numbers | sizes, places of doors and the levelled ground stand in `places/*.yaml` and `depictions/lakeside.yaml` |
| 3. Kinds | existing ones: a place, a door, a home, a building that `depicts` a place, the tags `residential`, `indoor`, `outdoor` |
| 4. Data | everything. **If the build finds that a line of code is needed, it stops and asks** |
| 5. Proof | T-GEN: a made-up world of three homes with other names and sizes round a court, one of them with three people, with `sleep`. It validates, everybody is at home at night in their own room, nobody can sleep in the court, and the 3D client draws the rooms and lets a body in. It fails if a key, two people a room or 5 by 6 m is expected by any code |
| 6. No abstraction | no general kind of a house with several homes: that is Q-LH-3 |
| 7. Changed by the condition | nothing |

## 8. Execution contract (filled 2026-12-30)

| | |
| --- | --- |
| Authority | the operator's approval of 2026-12-29 in the header, dispatched by the coordinator on the same day: "52a (three lodges get one room each, door to the yard, two people each; the fourth stays shut) and 52b (Greta and Ines, Celia and Elin, Alba and Bruno); 52c is NOT in it" |
| Base, branch | `main` a003fc3d0, `impl/lakeside-homes`, one worktree, one owner (lane RP-a) |
| May change | `worlds/lakeside/`, Lakeside's rows in the default Presentation Pack, `docs/MVP.md` §3, tests and checks, this file. Lakeside's records are made in the save window by their owner |
| May not change | any crate, the 2D or 3D client outside `scripts/checks/`, a schema, another world, the boathouse, Market Town |
| Stop and ask | a line of code outside tests is needed; a save format or a public contract would move; an old save does not open |
| Done | §5 and §7 point 5 with evidence in §10; the coordinator's planted fault, a yard tagged `residential`, is caught; draft PR; review by a1bd |

**Audited on a003fc3d0, and what it changed in the plan:**

- **Deviation: the yard is drawn level.** §5 levels the terrain under the three rooms; the build also levels the yard. It was drawn
  rising 0.60 m from the gate to its north end, while the server's floor is flat. A terrain region blends into its neighbours over
  2 m, and the cottages stand 1 m and 0 m apart, so rooms at different heights would push the ground up through each
  other's floors; and a level room beside a rising yard would have a step of up to 0.60 m at its door. The yard is now level with
  the lane, as the square already is, and so are the rooms. The hillside begins behind the cottages. It is data only. The
  coordinator agreed on 2026-12-30 and shows the operator the yard before and after, from one place.
- **The yard's low wall ends at each house.** Drawn along the whole edge, 25 cm thick, it would stand 2.5 cm inside the rooms.
- **One more tag, `cottage`, on each room, and one 2D binding for it.** By `residential` alone the 2D map draws a home as a block of flats.
- **Each chair has a sit point**, as every chair in Lakeside has. H-4 names the chairs and is silent on sitting.
- **Each room has a second window**, in its back wall, so that daylight comes from two sides.
- `player_placed_check` tried the yard as "the place people live in" because it was the sloping one. It now tries the shore, which falls a
  metre, and the rooms.

## 9. Commit plan

Each item is three things: made, checked by a program, read through.

1. The three rooms, the yard's tags, six homes, `world.yaml`, README, `MVP.md`.
2. The drawing: depiction, sit points, the 2D binding.
3. The proof: `ropewalk-homes`, `homes_round_a_yard` (Rust), `homes_round_a_yard_check` (3D), and the tests that count places.
4. Lakeside's records are **not** made here. They are recorded once, together with other changes, in the next save window: the layout and item
   observations, `doorways-only-30d-seed7.txt` and `[world lakeside]` in `scripts/baselines.txt`. Until then the tests that read them fail on
   this branch, and the pull request names them.

## 10. Evidence

| What | Result |
| --- | --- |
| `mineworld validate worlds/lakeside` | PASS, 2026-12-30 |
| 30 days headless, seed 7 | PASS, no fault |
| A save of one day made with the world of a003fc3d0, run on to day 2 with the old and with the changed files | PASS: 7,668 facts and fingerprint 427cea0df19670ab both times |
| Every one of the 13 places reached on foot from Alba's start | PASS |
| The same old save on a server with the changed files, walking at each of the three new doors | PASS: a stride stops 260 mm before the wall and stays in the yard; the old world has no doors there |
| `homes_round_a_yard` (both worlds) | PASS, 2026-12-30: `ropewalk-homes` for 5 days, Lakeside for 30; everybody at home at 22:30; `sleep` refused to everybody in the yard and accepted at home |
| Planted: both yards tagged `residential` | caught in both worlds: "nobody lives in the yard" |
| Planted: one cottage without `residential` | caught: "is a room to live in" |
| Planted: one villager's evening in the yard | caught: "at 22:30 on day 30, ines is at home" |
| `things_on_ground_check`, `player_placed_check`, `same_places_check`, `depiction_check`, `furniture_runs_check` | PASS, with provisional records of the two worlds' places |

`camera_doorway_check` was corrected. It says that the camera sees as freely through the yard's gate as over its fence. Just inside the
gate one now stands across from an open house door, which is closed to the camera by itself, as every house door is. Each gate is
therefore judged with its own door only.

The first pictures of the rooms, 2026-12-30, showed three faults that no check knew. All three are repaired in the drawing's data:

- The meadow's flowers grew through the floors of two cottages. They did before, behind closed doors. The meadow now ends at the houses,
  and `homes_round_a_yard_check` counts what grows in a home (planted: the old meadow, 9 and 1 plants, caught).
- The box in which indirect light is worked out ended 1 m inside the rooms and showed as a lighter strip. It now covers the houses.
- The client writes a place's name 2.75 m up, inside the wall, and its letters stood out above the cottages' walls. Their storey is now
  3.0 m, the upper end of the reviewed 2.8 to 3.0 m. That no such name can be read on a drawn house is older than this change
  (the boathouse has it too) and needs client code.

Also planted, and caught by the 3D check: the ground 0.4 m up under one room; a house tied to no place; a house 2.5 m off its place.
