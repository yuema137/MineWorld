# PR 3D-CEIL: a drawn room has a ceiling (#1150)

## DESIGN FROZEN (operator approved 2026-12-29, items 49 and 50)

The operator's words, about every item of the progress page: "全部同意", and "方向基本都同意，但是要注意generic 不要hardcode".
Approved as recommended: the brick is cut out of the rooms of all three houses (49, #1147); drawn rooms get a flat ceiling at 3 m with the brighter lamps, about 300 lux, always on, and the public format gains `ceiling` and `lamps` (50a); the house over the park is closed from below (50b).
**Earlier rulings this changes:** 3D-UP, correction C1 ("the frontage's slab, its architrave and its step are untouched"), in [`pr-3d-undrawn-seat-place.md`](pr-3d-undrawn-seat-place.md); `ARC-52`, points 3 and 4 and its note of 2026-12-25 (§3.3).
Scope, invariants and acceptance are frozen. How the condition "generic, nothing hardcoded" is met stands in the section *Generic*.

Nothing of this file is built. #1147 comes first and is built.

## 1. The gap

`SliceShells` draws a place no depiction draws: floor, walls, solids. It draws no ceiling. Measured over every bundled world
(400 points per place, straight up from 2.2 m):

| World | Place | Overhead now | Ceiling wanted |
|---|---|---|---|
| Social Café, Market Town | 1, apartments | the house's roof, median 12.8 m | yes |
| Social Café, Market Town | 9, office | the house's roof, median 7.45 m | yes |
| Social Café, Market Town | 3, park (tag `outdoor`) | sky over 61 % | no |
| bodies-yard | 2, hall | sky | yes |
| bodies-yard | 1, court (no `outdoor` tag) | sky | no |

The rooms that a depiction draws (café 3.30 m, shop 3.28 m, station, ticket offices, Lakeside's bakery, boathouse and halt) have
one. Lakeside's cottages (place 3) are a yard without a roof, not drawn by `SliceShells`; they are #1172.
House 1 gets an authored hall later (Q-UP-2, 3D-UP-2). Ceiling and lamps there are for the time until then.

## 2. Two ways

| | A. A slab from the place's own shape | B. Keep the house's mass above the room |
|---|---|---|
| Works for | every such room, with or without a house around it | only where a house is drawn; the hall in bodies-yard stays open |
| What one sees | a plain ceiling at the walls' height | the cut edge of a hollow mesh, 7 to 13 m of empty shaft |
| Work | one box and one collider per room | capping the cut in every mesh |

**Recommended: A.** It is what walls and floor already are: the disclosed shape, drawn by the pack's style.

## 3. The slab

- **C-1 The room's height** is the ceiling's own `height_m`, else the walls'. It is raised to the tallest solid the place discloses,
  furnished ones included, if that is higher. Walls and slab both go to it, also when the ceiling is asked for lower than the walls:
  the slab lies on the walls, `ceiling.thick_m` thick, over their thickness. A place without a ceiling keeps its walls' `height_m`. The walls
  become 3.0 m instead of 2.7 m, as the world's own walls are (`SliceClientBodies.WALL_TALL`), in all four places that say 2.7: the
  default pack, the greybox pack, the client's fallback (`SliceShells._plain` and `build`) and `PRESENTATION.md` §6. So house 1, with
  a solid of 3.0 m, gets 3.0 m. The café drawn plainly by the greybox pack has solids of 3.3 m and gets 3.3 m.
- **C-2 Two new parts of a style, only where a file asks for them.** `ceiling` and `lamps` stand beside `wall`, `floor`, `opening` and
  `solid` in `places/shells.yaml` (§3.1). **Without an entry there is no ceiling and there are no lamps**, so a place whose tags a
  pack does not know keeps its sky. For these two parts **`null` under any of the place's tags wins**, whichever tag gives the place
  the rest of its style: tags arrive in alphabetical order, and a terrace tagged `cafe` and `outdoor` must not get a roof.
- **C-3 The camera meets what is drawn: walls, lintels and slab.** `SliceShells` gives each a box collider on `Build.LAYER_ART`, open at
  the drawn doorways; the camera and the pointing ray meet that layer, the body does not. Today only a room cut out of a house front
  has wall colliders (`SliceShellDoors._room_walls`, #1025). The hall in bodies-yard has none: no level ray of 72 stops at its walls,
  the camera gets 3.10 m outside, and with a slab alone it would look at the ceiling from above (review of a84bf58b5). `_room_walls`
  goes; one place builds walls and colliders. From then on the camera could jump beside the passage between hall and court as it did
  beside a house door (#1143). The rule of #1165 reads the drawn doors (`SliceDoors.rows`), and such a passage is none. It gets a
  list of its own that the rule reads as well; not a row, because the layout matches places to rows (`SliceLayout`). The body needs no
  slab: a person of 1.77 m who jumps 0.45 m reaches 2.22 m.
- **C-4 The house is cut to the slab's top** (`SliceShells.interior` gives the room's height, not a constant), so none of
  its faces lies in the slab.
- **C-5 No slot between wall and house.** #1147 cuts the house up to 3.0 m over the room's floor (3.14 m in the scene), but the drawn
  walls end at 2.7 m (2.84 m). Through those 0.3 m one sees into the house: from the east of house 3 at 2.8 m, and from high
  behind it; not from the street (review of #1147). Walls of 3.0 m (C-1) close it. A place without a ceiling, such as the park
  behind house 3, needs the taller walls just the same, and its cut stays at their top.
- **C-6 The park runs under a house (Q-CEIL-2, approved as item 50b).** 39 % of the park lies under house 3's art. With #1147 the park is free of brick, but
  from behind, the house's back wall ends 3 m above the ground, and from inside the park one looks up into a hollow house. Before
  #1147 the wall stood there, and people walked through it. Recommended: where the art stands over a place without a ceiling, the
  cut is closed from below at the walls' height, over the house's own footprint. The house then stands over an open passage instead
  of a hole; seen from high behind, its wall still ends 3 m above the ground. Drawn in the trial (§7). Not recommended:
  leaving the brick in the park (people walk through it again), or moving the park (a change to the world, and to every record made
  in it).

### 3.1 The fields

| Field | Meaning | First version |
|---|---|---|
| `ceiling.material` | a slug under `materials`; absent: the plain grey | drawn |
| `ceiling.height_m` | own height, 2.3 to 20; absent: the walls' | drawn, by the rule of C-1 |
| `ceiling.thick_m` | thickness of the slab, 0.02 to 1; absent: 0.1 | drawn |
| `ceiling.form` | `flat` (the default); later `sloped`, with `pitch_deg` | only `flat` |
| `lamps.kind` | `ceiling` (the default); later `hanging`, `wall`, `standing` | only `ceiling` |
| `lamps.spacing_m` | wanted distance between lamps, 1 to 20 | drawn |
| `lamps.up_m` | height over the floor, at most 0.1 m under the ceiling; absent: 0.3 m under it | drawn |
| `lamps.colour`, `lamps.energy`, `lamps.range_m` | as the lamps of a drawn room have them (`depictions/<world>.yaml`) | drawn |
| `lamps.at_most` | lamps in one room, 1 to 32; absent: 8, authored, for the cost of their shadows (§6) | drawn |
| `lamps.clear_m` | distance kept from every solid, 0 to 5; absent: 0.3, authored | drawn |
| `lamps.fade_s`, `lamps.linger_s` | how long a lamp takes to come and go, 0 to 10, and how long it stays on out of sight, 0 to 60; absent: 0.5 and 1, authored | drawn |
| `lamps.shadow` | whether the lamp throws shadows; absent: `true` | drawn |
| `"ceiling": null`, `"lamps": null` | none; wins under any of the place's tags (C-2) | drawn |

- `spacing_m`, `colour`, `energy` and `range_m` must be given with `lamps`; every other field may be left out.
- `mineworld packs validate` checks each style as it is used, the default merged with the tag. Refused: a form or kind that is not drawn
  yet (the message names those that are); a ceiling over `"wall": null` (nothing carries it; the message names the
  tag, since a pack with a ceiling in its default must then write `"ceiling": null` there); a ceiling lower than 2.3 m by the
  walls' `height_m`; lamps of kind `ceiling` without a ceiling. The client draws none in these cases.
- Unknown keys are refused already, so an older `mineworld` refuses a file with the new parts. There is no stable version yet, so the
  format stays 1 (`ENGINEERING_STANDARDS.md`: no early compatibility debt).
- **How many lamps.** Along each side of the floor: its length divided by `spacing_m`, rounded, at least one; the lamps stand evenly.
  With 5 m: house 1 (8 by 6 m) and the office (9 by 7 m) get two, as in the trial, the hall (12 by 9 m) four. At most
  `at_most` in a room: in a larger one the spacing grows until the same rule gives no more. A lamp that would stand in a solid moves
  to the nearest point `clear_m` clear of every solid.

### 3.2 What the two shipped packs ask for

Both packs, `mineworld-default` and `mineworld-greybox`, bind the same tags:

| Tags | `ceiling` and `lamps` |
|---|---|
| `indoor`, `apartments`, `workplace`, `hall`, `cafe`, `store`, `station`, `ticket-office` | asked for |
| `outdoor`, `street` | `null` |

- They ask by tag, not in the default, for the reason of C-2. `indoor` is the word a world's author can use for any other room
  (Lakeside's bakery has it). `PRESENTATION.md` says so.
- The default pack has drawings of its own for some of these, but per world: a café in somebody's new world is drawn plainly with it
  too. A drawn café is not touched.
- `station` gives a hall its ceiling and leaves the platforms open: every platform of the bundled worlds is `outdoor` too.
- `residential` is not bound: Lakeside's yard has it.

### 3.3 `ARC-52` is amended

The build adds a dated note to `docs/decisions/ARC-52.md`, which changes three statements by name:
- point 3, "It draws only; the colliders stay `SliceClientBodies`'": still true for the body; for the camera, the pointing ray and the
  geometry probe a shell's walls, lintels and ceiling now collide on `Build.LAYER_ART`;
- point 4: a style has the parts `ceiling` and `lamps` as well;
- the note of 2026-12-25: its known limitation (#976) ended with #1025 for rooms behind a house front, and with this for every shell.

`PRESENTATION.md` §6 changes with it: "A shell builds no collider but its floor", and the table of fields. `MODULE_SPEC.md` §6.1 only
points there and stays as it is.

## 4. Camera

The third-person camera turns about a point 1.45 m up and is 3.4 m away, 0.55 m higher. Level, it stands at 2.0 m, under the
ceiling. Looking down, it now rises to 5.4 m; under the slab the boom shortens instead. Straight down it is left with
3.0 - 1.45 - 0.12 (its radius) - 0.30 (its margin) = 1.13 m, more than the 0.75 m below which the body is hidden; 1.06 m was measured
(review of a84bf58b5). So in the middle of a room the player stays visible at every angle. At 2.7 m it would be 0.83 m.
In a corner the wall is too near, with or without a ceiling: in houses 1 and 9 the body is hidden there in 5,974 of 9,504 views.

## 5. Light

The slab throws the sun's shadow, so by day only the sky's ambient light and the door light the room: readable, but blue and dark. By
night the client dims the sky to 3 % (`SliceSun.PHASE_SKY`), and the room is black: at 19:00 the mean brightness of the picture in
house 1 is 1 of 255. So the rooms need a light of their own.

- **C-7 Ceiling lamps and the interior probe** of the authored rooms (`SliceMain.INTERIOR_AMBIENT`). A lamp has a drawn shade under the
  slab and a shadow, so it does not shine through walls. Both packs: `spacing_m` 5, `range_m` 7, `colour` `#ffe0b0` (Lakeside's
  lamps), `energy` 2.7 for 300 lux (0.9 would be 100; Q-CEIL-1). A room with a ceiling has the probe.
- **C-8 Lamps never say anything about the world.** They burn day and night, as in the authored rooms. They never follow who is in,
  opening hours or sleep: the world knows no lamps, and a lamp that went out would show something it did not say. So people sleep in
  a lit house.
- **C-9 Only light that can be seen is lit.** A shell stays drawn until the world changes (`ARC-45` point 2), so thirty visited rooms
  would keep thirty probes and sixty shadow lamps. Lamps, shadows and probe are on for:
  - the room one is in;
  - every room into which the camera has a free line through a doorway, or through two in a row;
  - every room whose light on the ground before its doorway can be seen, that is, where the camera sees a point of that ground
    within the lamps' `range_m`. Otherwise the patch before a door would spring on when the door comes into view.
  This depends on the camera only. Lamps come and go over `fade_s`, and go only after `linger_s` out of sight, so that nothing
  flickers at the edge of the view.
- **Q-CEIL-1, the strength: 300 lux, approved as item 50a.** The reference: 10 to 20 foot-candles (108 to 215 lux) for living rooms, 20 to 50 (215 to 538 lux) for a
  home office, the Illuminating Engineering Society's figures as quoted by Penn State, EGEE 102, §8.3
  (<https://courses.ems.psu.edu/egee102/node/2363>). The trial compared 100 and 300 lux.
  The client has no lux: its exposure is fixed for a sunny street, where 300 lux would be black. So only the ratio 1 to 3 is real.
  **The anchor is our choice:** Lakeside's lamps, which light a floor of 8 by 5 m with 0.15 of the client's units on average, count
  as 100 lux. By the same computation 0.9 and 2.7 give the floors 0.9 to 1.1 and 2.7 to 3.3 times that (house 1, office, hall).

  | Mean brightness of the picture (0 to 255) | sky only | 100 lux | 300 lux |
  |---|---|---|---|
  | House 1, 08:00 | 50 | 71 | 97 |
  | House 1, 19:00 | 1 | 35 | 71 |
  | Office, 08:00 | 68 | 86 | 109 |
  | Office, 19:00 | 27 | 57 | 88 |

  "Sky only" is the room without lamps and without the probe; both other columns have both. The probe alone was not drawn, so its
  share is not known.

  Recommended: 300 lux. At 100 lux people with their back to the lamp are hard to read in the evening. For house 1 this is our choice
  for readable faces: the source gives a living room 108 to 215 lux.
- **C-10 Light through a neighbour's wall.** The office's wall has a bright spot on its inside without any of the new lamps. It comes
  from the lamp behind each closed shop window (`town.gd`: range 7.5 m, no shadow, 1.1 m inside). Its range becomes
  what the client computes for each window: up to the next drawn room behind it, and never more than today's; a shadow on each would cost more. The shop window itself must look as it did.

## 6. Cost

Per room: five boxes more on the collision layer (more where doorways split a wall), a probe that is rendered once, and its
lamps with a shadow each. Not measured; for scale, switching off the shadows of five such lamps saved 971 draw calls (E-B2-4). The
bounds are those in force: frame time p95 at most 16.7 ms, video memory at most 2,048 MB (`overall.md`, RL-b M-6). They are measured
before review in a test world of thirty such rooms on one street, all visited: from the street and from inside one, at 08:00 and
19:00. If a bound is broken, the rooms lit through a doorway are limited to the nearest ones first, and lose their shadows second.

## 7. Acceptance

- Every shell place whose style has a ceiling is covered at all 400 points at its room's height; the park, the court and streets at
  none. With the greybox pack the same, the café at 3.3 m and the station hall covered. A file without the two parts draws no ceiling
  and no lamp.
- Colliders of a shell: in every bundled world, with both packs, every level ray from the middle of a room ends at a wall or before
  it, except through a doorway. Wherever the player stands in the room, the camera never stands above the slab, and never outside the
  walls unless its boom runs through a doorway.
- Nothing pierces the slab: solids, furnishings, the house's art, loose objects at rest, and a person standing and at the top of a
  jump. This is checked by geometry, over every bundled world.
- The body: with the camera behind the player and in front, at every pitch in 5° steps, it is visible in the middle of each room. Near
  walls and in corners no view hides it that did not hide it with the walls' colliders alone, without the slab.
- `shell_door_walls_check` expects the slab's colliders and the higher cut.
- Around every cut room, seen from outside at 2.8 m and from above, no line of sight enters between the drawn wall and the house.
- From below, no line of sight enters the house over the park (C-6).
- `packages/tests/shells.rs`: one refused file for each case of §3.1, and one good file with every field. A place tagged
  `cafe` and `outdoor` gets no ceiling with either pack.
- Lamps: their number and places follow §3.1, none stands in a solid; none changes when people come, go or sleep, or a shop closes.
- Every room whose style has lamps is lit at 19:00 at the strength decided, also one entered at 08:00 (the probe is rendered once).
- No lamp lights the inside of a room next door, tried with every neighbour of every closed shop window (C-10).
- With thirty visited rooms, only the rooms of C-9 have lamps and probe on, and the bounds of §6 hold. Walking along the street at
  19:00, no patch of light before a door springs on. A room looks the same after its lamps and probe were off and on again.
- `camera_doorway_check` (#1165) also passes at the passage between hall and court in bodies-yard.
- T-GEN (§9, point 5).
- Pictures in the running game, before and after, from inside, from the street, from behind and from above.

**The trial, 2026-12-29** (running game, macOS, on #1147 with walls at 3.0 m; not committed). Rooms 1 and 9 with the slab, at 08:00 and
19:00, with the sky only and with lamps of two strengths; the park at 08:00 and 17:00 with the houses open and closed from below.
- Rooms 1 and 9 are closed, the slot between wall and house is gone, and from the street, from behind and from above the houses look
  as they do without the slab.
- From the yard and from below, house 3 closed reads as a house over a passage. From high behind there is no difference.
- Not tried: the camera against the slab, the cost in frame time, and a person who walks through while the lamps throw shadows.

## 8. Not known

- Whether a thrown thing's arc passes through a ceiling: the world decides the arc, and it knows none.
- What the lamps cost in frame time (§6).

## 9. Generic: the condition of the approval, point by point

| | |
| --- | --- |
| 1. Names | none in the code. Which rooms get a ceiling follows from tags in the pack's file and, for the closing from below, from "art stands over a place without a ceiling". House and park numbers in this text are places of two bundled worlds |
| 2. Numbers | all in `places/shells.yaml`: wall height, the ceiling's height and thickness, and every field of `lamps`. #1147's tolerances (0.5 mm, 2 mm, 2 cm) are geometry of the cut and no property of a world |
| 3. Kinds | any place no depiction draws, in any world, with any pack that asks for a ceiling. No edit for a new world |
| 4. Data | both shipped packs state their own values; a world's art stays in its depiction |
| 5. Proof | T-GEN: a made-up world with one room behind a house front, one hall and one open court, keys, names and tags of its own, and a small pack of its own: ceiling 4.2 m high and 0.2 m thick, `spacing_m` 3, `at_most` 3. The room is free of brick, the ceiling lies at 4.2 m, three lamps hang in the hall and none in the court. The first of these checks is added to #1147. It fails if a place number, 3 m or 8 is written into the code |
| 6. No abstraction | `form` and `kind` accept one value each today and refuse the others by name |
| 7. Changed by the condition | slab thickness, most lamps, clearance, fade and linger were fixed in the draft and are fields now; the shop window's lamp gets a computed range |
