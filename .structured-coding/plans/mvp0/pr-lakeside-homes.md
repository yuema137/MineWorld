# PR LAKE-HOMES: people in Lakeside are at home in a house, not in its yard (#1172)

**Status: DRAFT, not frozen.** Nothing is built. It would change the operator's ruling Q-S33-5 (2026-10-15): "interiors only where the
world has an indoor place …; cottage doors closed."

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
| Helps `sleep`, privacy, visits | yes: one can knock, visit, be alone | no | no |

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
  (`depictions/lakeside.yaml`). No new client code is expected. 2D draws the rooms from what the server discloses.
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
  body, as the server says. This must be looked at: the doors should then be drawn closed.
- **Who meets whom changes.** Today the six are in one place all evening and all night and can talk. With rooms they are two and two
  behind doors, and meet in the yard, on the lane and by visiting. How much that matters is not known: in the scratch copy, rule-driven
  people made 7,734 events in two days instead of 7,565. Results of Lakeside runs before and after must not be compared.
- **Ways get longer** by one door and up to 14 m of yard. The bakery is three doors from bed, not two; `world.yaml` says "at most two
  doors" and is corrected.
- **Files:** three new `places/*.yaml`, `places/cottages.yaml`, `world.yaml`, six people files (`home`, `routine`, `location`),
  `depictions/lakeside.yaml`, the README, the recorded observations (`tests/fixtures/observations/{layout,items}/lakeside.json`), and
  the tests that name the place or count Lakeside's places.

## 5. Acceptance

- `mineworld validate worlds/lakeside` passes. A run of 30 days without a renderer ends with every one of the six at home in the
  evening, in their own room.
- With `sleep` added to a copy: all six sleep in their rooms, and sleeping in the yard is refused.
- A save made before the change resumes, runs a day and shows no error in 2D and 3D; its three doors are drawn closed.
- Geometry and props probes on Lakeside: all rooms reached on foot through their doors, nobody and nothing in a wall.
- Pictures from the yard, from inside each room, by day and at 19:00.

## 6. The operator decides

- **Q-LH-1** Should people in Lakeside have rooms in the cottages (A)? It changes the ruling of 2026-10-15 that these doors stay
  closed. **Recommended: yes.** Price: runs before and after cannot be compared, and old saves keep the yard.
- **Q-LH-2** Who lives with whom? **Recommended:** Greta, the oldest, with Ines, the nurse; Elin, the summer guest, as a lodger with
  Celia, the teacher; Alba, the baker, with Bruno, the carpenter, as house-mates. The files will say no more than that they share a
  house. Otherwise each may have a room alone; then six rooms are needed, and the village needs more houses.
- **Q-LH-3** The same for the boathouse and the town's Flats, where eleven people share one hall? **Recommended: later, as one design for
  houses with several homes.** Lakeside then serves as the first example.

The scratch copy passes `mineworld validate` and runs two days without a fault, so the content alone is enough on the world's side. Its
drawing was not tried.

Order: after the last paid run and after #1173. The world pack is content; no public format and no rule changes.
