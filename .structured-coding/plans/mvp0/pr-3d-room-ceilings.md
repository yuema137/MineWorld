# PR 3D-CEIL: a drawn room has a ceiling (#1150)

**Status: DRAFT, not frozen.** Nothing is built. It follows #1147, which takes the house's brick out of these rooms.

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
one. Lakeside's cottages (place 3) are drawn as a yard, not by `SliceShells`; they are not part of this.

## 2. Two ways

| | A. A slab from the place's own shape | B. Keep the house's mass above the room |
|---|---|---|
| Works for | every such room, with or without a house around it | only where a house is drawn; the hall in bodies-yard stays open |
| What one sees | a plain ceiling at the walls' height | the cut edge of a hollow mesh, 7 to 13 m of empty shaft |
| Work | one box and one collider per room | capping the cut in every mesh |

**Recommended: A.** It is what walls and floor already are: the disclosed shape, drawn by the pack's style.

## 3. The slab

- **C-1 Height 3.0 m, walls too.** The pack draws these walls 2.7 m high; the world's own walls are 3.0 m
  (`SliceClientBodies.WALL_TALL`). House 1 and the court have a solid 3.0 m high, which a ceiling at 2.7 m would cut. So the
  pack's `height_m` becomes 3.0 and the slab lies on the walls: from 3.0 to 3.1 m, over the walls' thickness.
- **C-2 A part of the style.** `places/shells.yaml` gets a part `ceiling` beside `wall`, `floor`, `opening` and `solid`, with a
  material; `null` draws none. The default draws one; the tags `street`, `outdoor` and `court` have `null`. A file without the part
  draws the default's. This adds to a public format, so `mineworld packs validate` and `MODULE_SPEC.md` §6.1 change with it.
- **C-3 The camera stops under it.** One collider on the layer the camera and the pointing ray meet, as the room's walls have. The
  body needs none: a person of 1.77 m who jumps 0.45 m reaches 2.22 m.
- **C-4 The house is cut to the slab's top**, so none of its faces lies in the slab.
- **C-5 No slot between wall and house.** #1147 cuts the house up to 3.0 m over the room's floor (3.14 m in the scene), but the drawn
  walls end at 2.7 m (2.84 m). Through those 0.3 m one sees into the house: from the east of house 3 at 2.8 m, and from high
  behind it; not from the street (review of #1147). Walls of 3.0 m (C-1) close it. A place without a ceiling, such as the park
  behind house 3, needs the taller walls just the same, and its cut stays at their top.
- **C-6 The park runs under a house (Q-CEIL-2).** 39 % of the park lies under house 3's art. With #1147 the park is free of brick, but
  from behind, the house's back wall ends 3 m above the ground, and from inside the park one looks up into a hollow house. Before
  #1147 the wall stood there, and people walked through it. Recommended: where the art stands over a place without a ceiling, the
  cut is closed from below at the walls' height, over the house's own footprint. The house then stands over an open passage instead
  of a hole; seen from high behind, its wall still ends 3 m above the ground. Drawn in the trial (§7). Not recommended:
  leaving the brick in the park (people walk through it again), or moving the park (a change to the world, and to every record made
  in it).

## 4. Camera

The third-person camera turns about a point 1.45 m up and is 3.4 m away, 0.55 m higher. Level, it stands at 2.0 m, under the
ceiling. Looking down, it now rises to 5.4 m; under the slab the boom shortens instead. Straight down it is left with
3.0 - 1.45 - 0.12 (its radius) - 0.30 (its margin) = 1.13 m, more than the 0.75 m below which the body is hidden. So the player
stays visible at every angle. At 2.7 m it would be 0.83 m.

## 5. Light

The slab throws the sun's shadow, so by day only the sky's ambient light and the door light the room: readable, but blue and dark. By
night the client dims the sky to 3 % (`SliceSun.PHASE_SKY`), and the room is black: at 19:00 the mean brightness of the picture in
house 1 is 1 of 255. So the rooms need a light of their own.

- **C-7 Two ceiling lamps per room and the interior probe** of the authored rooms (`SliceMain.INTERIOR_AMBIENT`). A lamp has a drawn
  shade under the slab, the colour of Lakeside's lamps (`#ffe0b0`) and a shadow, so it does not shine through walls. They burn all
  day, as the lamps of the authored rooms do: the world knows no lamps, and a client must not invent that somebody switched one.
  A part `lamps` in `places/shells.yaml`, with `null` for none, as `ceiling` (C-2).
- **Q-CEIL-1, the strength.** The reference: 10 to 20 foot-candles (108 to 215 lux) for living rooms, 20 to 50 (215 to 538 lux) for a
  home office, the Illuminating Engineering Society's figures as quoted by Penn State, EGEE 102, §8.3
  (<https://courses.ems.psu.edu/egee102/node/2363>). The trial compared 100 and 300 lux.
  The client has no lux: its exposure is fixed for a sunny street, where 300 lux would be black. So only the ratio 1 to 3 is real.
  **The anchor is our choice:** Lakeside's lamps, which light a floor of 8 by 5 m with 0.15 of the client's units on average, count
  as 100 lux.

  | Mean brightness of the picture (0 to 255) | sky only | 100 lux | 300 lux |
  |---|---|---|---|
  | House 1, 08:00 | 50 | 71 | 97 |
  | House 1, 19:00 | 1 | 35 | 71 |
  | Office, 08:00 | 68 | 86 | 109 |
  | Office, 19:00 | 27 | 57 | 88 |

  "Sky only" is the room without lamps and without the probe; both other columns have both. The probe alone was not drawn, so its
  share is not known.

  Recommended: 300 lux. At 100 lux people with their back to the lamp are hard to read in the evening.
- **Seen beside it:** a bright spot on the inside of the office's wall, without any of the new lamps. It comes through the wall, so
  from a lamp without a shadow next door; most likely the one behind a shop window (`town.gd`, range 7.5 m, no shadow). The build
  finds the lamp and keeps it out of the room.

## 6. Cost

Per room: one box, one collider, a probe that is rendered once, and two lamps with a shadow each. Not measured. The build measures the
frame time in rooms 1 and 9 with and without the lamps, before it goes to review.

## 7. Acceptance

- Every shell place whose style has a ceiling is covered at all 400 points at 3.0 m; the park, the court and streets at none.
- Nothing pierces the slab: solids, furnishings, the house's art, loose objects at rest, and a person standing and at the top of a
  jump. This is checked by geometry, over every bundled world.
- With the camera behind the player and in front, at every pitch in 5° steps, in the middle and in a corner of each room, the camera
  stays under the slab and the body stays visible.
- `shell_door_walls_check` expects the slab's colliders and the higher cut.
- Around every cut room, seen from outside at 2.8 m and from above, no line of sight enters between the drawn wall and the house.
- From below, no line of sight enters the house over the park (C-6).
- Every room whose style has lamps is lit at 19:00 as at the strength decided, and no lamp lights the far side of a wall.
- Pictures in the running game, before and after, from inside, from the street, from behind and from above.

**The trial, 2026-12-29** (running game, macOS, on #1147 with walls at 3.0 m; not committed). Rooms 1 and 9 with the slab, at 08:00 and
19:00, with the sky only and with lamps of two strengths; the park at 08:00 and 17:00 with the houses open and closed from below.
- Rooms 1 and 9 are closed, the slot between wall and house is gone, and from the street, from behind and from above the houses look
  as they do without the slab.
- From the yard and from below, house 3 closed reads as a house over a passage. From high behind there is no difference.
- Not tried: the camera against the slab, the cost in frame time, and a person who walks through while the lamps throw shadows.

## 8. Not known

- Whether a thrown thing's arc passes 3.0 m inside a room: the world decides the arc, and it knows no ceiling.
- What two shadow lamps per room cost in frame time (§6).
