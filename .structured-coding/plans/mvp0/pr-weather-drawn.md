# PR WX: a player sees the weather the world has (#1178)

**Status: DRAFT, not frozen.** Nothing is built and nothing was downloaded. It carries out TW-f of
[`step-19-time-weather.md`](step-19-time-weather.md) (§§3.4, 8.4, 11), whose survey is a year older than the options below.

## 1. The gap

Market Town replays San Diego's recorded weather. The record has fog on the very first morning (8 October) and the first rain on
18 October. In both clients the sky stays clear: neither reads the two weather records. Of the record's 3,653 days 1,127 have
fog and 284 at least 1 mm of rain. Only Market Town has weather; in the other worlds nothing changes.

## 2. What a client needs, and it already gets it

Every observation carries both records about the observer's own place, indoors as well (`systems/weather/src/system.rs`, `discloses`).
**No world, protocol or contract changes.**

| Record, field | Used for |
|---|---|
| `weather-now`: `condition` | whether rain or fog is drawn at all, and the word in the HUD |
| `weather-today`: `hours[h].cloud_oktas` | clouds, sun and shade |
| `hours[h].precipitation_tenth_mm` | how dense the rain is |
| `hours[h].wind_dms`, `wind_from_deg` | the slant of the rain |

Not used: temperature, and the day's sums. Missing in the record: how far one sees in fog. §4 sets one number for it.

- **D-1 One reader for both clients:** a new module `clients/shared/weather/`, beside `world_time/` and used like it. It takes
  observations and the shown world time and answers with the hour's values. Without a record it says "none", and the client draws exactly
  what it draws today. In transit it keeps the last record, as the clock does.
- **D-2 It decides nothing (`INV-TW-6`).** No chance, no forecast, no smoothing over the day. At a change the picture fades from the old
  hour's values to the new ones, *after* the change and for at most 3 seconds of the player's time, so nobody sees rain before it rains.
  Past midnight without a new record the last hour is held.
- **D-3 One mapping, two looks.** The shared module alone holds the borders: from how many oktas the sky is overcast, from how many
  millimetres rain is heavy. So 2D and 3D cannot disagree. The Presentation Pack holds only amounts and colours, in a `weather.json` for
  each client, as `daylight.json` is. A pack without it draws no weather; a missing or broken table is told in words, with the
  field that is wrong. `scripts/check_client_rules.py` checks it as it checks `daylight.json`, and `scripts/package.py` lists it and the
  skies in `PACK_2D_PARTS` and `PACK_3D_PARTS`; otherwise a released client would draw no weather.
- **D-4 The word.** The HUD shows the condition beside the clock ("Rain"), translated by the catalogs, indoors too. A person run by a
  model is to read it there as well; it is one decision with question 1 of #1176, to be asked once for both.

## 3. Ready-made solutions

Both clients run Godot 4.7.2 with the Forward+ renderer. A machine without Vulkan, Metal or Direct3D 12 falls back to Compatibility, and
the planned low tier uses Mobile (QRL-13), so each option was looked at for all three. The numbers are the authors' own; **none was
measured by us.**

| For | Option | Licence | Renderers | What speaks for and against it | Verdict |
|---|---|---|---|---|---|
| Sky | **More photographed skies** (Poly Haven), faded by cloud cover | CC0 | all | Same kind of sky as the accepted one, which stays pixel for pixel in clear weather. An overcast 2k file is 4.3 MB. The clouds stand still. Godot cannot fade between two: a sky shader of about 30 lines is ours. | **Recommended** |
| Sky | [Sky3D](https://github.com/TokisanGames/Sky3D) 2.1.0 | MIT; its star map has its own | all | Mature (1,021 stars, pushed this month). Moving clouds, moon, stars; no rain. Clouds cost its author 1.3 to 1.5 ms. Step 19 already meant to drive it from outside, its clock off. Its light would have to be matched to the accepted golden hour: work, and a risk to a look already accepted. The far view, built after step 19, takes its hills' colour from the photographed sky (`ARC-102`, `ARC-290`). | Kept for the night sky; see §6 |
| All | [Overcast](https://github.com/alanfischer/overcast) | MIT | all | Closest to the whole wish: clouds, fog by visibility, rain kept from under roofs, wet ground. But eight weeks old, 2 stars, one human author, no release. Wet ground needs every material swapped; it brings its own sun, and parts that call weather services on the net if switched on. Its rain floor is measured from *colliders*; ours are not all that is drawn. | Not now; the one to look at again |
| All | [GameSpice Weather](https://github.com/gamespice-platform/weather) | MIT | all for snow; rest not stated | Weather as a document, near to our table. Drawing rain and fog needs three more addons of the same author. Ten weeks old, one contributor. | No |
| All | [TCA Weather System](https://github.com/kS222138/TCA_Weather_System) | MIT | not stated | Own day and night, own weather changes; 41 stars, quiet since April. | No: it decides weather |
| Clouds | [SunshineClouds2](https://github.com/Bonkahe/SunshineClouds2) 2.7 | MIT | compute shaders, so not Compatibility | Fine volumetric clouds, 677 stars. A cost in every frame for something seen between house fronts. | No |
| Rain | **Godot's own** `GPUParticles3D` with `GPUParticlesCollisionHeightField3D` | with the engine | the manual excludes Compatibility only for another kind of collider; to be tried | Reads the drawn meshes from above, see §5. About 100 lines of ours to place and tune it. | **Recommended** |
| Fog | **Godot's own fog** | with the engine | all | Built in. Fog hours use its exponential mode, not the depth mode the client is set to (§4). | **Recommended** |
| Fog | Godot's volumetric fog | with the engine | Forward+ only | Ends at a set distance, so the far view needs the other one anyway. | No |
| 2D rain, fog | [environment_fx](https://github.com/zhouyao/godot4-environment-fx-addon) | MIT | made for Compatibility | A shader with three layers of streaks, masked to one rectangle or ellipse. We need "everywhere but the rooms". | Read as a model |
| 2D rain, fog | **A canvas shader of our own** | ours | all | About 60 lines, masked by the rooms the client draws. | **Recommended** |

## 4. What is drawn

- **Clouds, 3D.** Clear up to 2 oktas (today's sky), partly cloudy at 3 to 6, overcast at 7 and 8: the pack's own three words for them.
  The sun weakens with the cloud cover and is gone at 8 oktas, the light from the sky takes over, and shadows go with the sun. The
  factors follow Kasten and Czeplak (1980), *Solar Energy* 24, 177: `(1 - 0.75 n^3.4)` for all light, and `(0.3 + 0.7 n^2)` for the
  sky's share, `n` = oktas / 8. **Their numbers still have to be checked in the paper**; web pages confirm only the form.
  `SliceSun` applies them, as it already does the clear sky's beam.
- **Each photograph has a brightness of its own**, so the pack's table holds one factor per sky. Measured (mean of the upper half, the
  sun's disc cut at 4): clear 0.157, partly cloudy 0.448, overcast 1.281. By the formula alone the three factors would be 0.80 (today's),
  0.45 and 0.08, and the overcast horizon would be about six times darker than the clear one, since the client's exposure is fixed.
  Whether that looks right or needs a brighter value is seen on the trial's pictures.
- **Clouds, 2D.** The same two factors darken and grey the tint of `daylight.json`.
- **Fog, 3D: how thick is a question (Q-WX-2).** The record says only that there was fog, any fog: NOAA's marks for fog, heavy fog and
  ground fog are taken together, without a distance. So how far one sees is our choice. What is left of a thing at distance `d` is
  `exp(-3 d / V)`, the formula the far view already uses:

  | Sight `V` | in a room, 10 m | street, 100 m | nearest hills, 1.7 km |
  |---|---|---|---|
  | 800 m | 96 % | 69 % | 0.2 %: the horizon is closed |
  | 4 km | 99 % | 93 % | 28 %: the hills stay as a pale shape |

  With either, **a room needs no rule against fog**: there is too little air in it. Fog is on 31 % of the days, from the hour of civil
  dawn to 10:00.
- **The engine's fog mode changes in fog hours.** Today's depth mode cannot give that curve; the exponential mode can, with density
  `3 / V` (0.00375 or 0.00075). Changing over is not seen, because today's density is 0.0: today's depth fog draws nothing, although
  comments in the far view reckon with it. In clear weather it stays so.
- **The fog's colour follows the light.** Fog begins half in the dark. Its colour is that of the sky's horizon, and its energy is scaled
  by the same factor `SliceSun` gives the far view, so the street does not glow white before sunrise.
- **The far view stays.** Fog lies over it by the same formula: the mountains by their own `visibility_m`, the near town by the
  engine's fog, the sky down to the horizon in the fog's colour. Nothing of it is switched off, and when the fog lifts it is there. The
  mountains' colours are mixed from the sky's horizon **once, at the start** (`far_field_view.gd`, `_haze`). With another sky they would
  stand out against it, so they must be mixed anew when the sky changes, off the main thread or in the shader.
- **Fog, 2D.** A pale veil over everything but the rooms, and over the far view by the formula.
  It lies under names and signs, as the rain does.
- **Rain.** Streaks round the player, three densities (drizzle, rain, heavy rain), slanting with the recorded wind. A thunderstorm
  looks like heavy rain. **Not in this plan:** lightning (flashes can harm people), sound and wet ground. Wet ground was part of the
  approved TW-f; it is put off, not dropped, because it needs every material changed.

## 5. Rain stays out of rooms without a rule about rooms

**3D.** The engine looks straight down on the drawn meshes round the player and remembers the highest point of each spot. A drop
that reaches it ends there. So rain stops at what is drawn above: a roof, the platform's canopy, a café's awning. The client asks no
place whether it is a room.

A tag could not answer it: Market Town's street is tagged `street, public`, without `outdoor`.

- **R-1 Drops start above the highest thing drawn round the player.** Started at 5 m, they would begin inside a house and fall into its
  room.
- **R-2 The look from above is renewed when the player has gone 8 m, not every frame.** It covers more than the rain does. The engine
  redraws it on each move of its node, which is the main cost.
  Trees count as well: under a crown it is dry.
- **R-3 Every room must have something drawn over it.** In Market Town it has: measured for #1152, the only room under open sky in any
  bundled world is the hall of bodies-yard, which has no weather. With #1152 that hall gets a ceiling too. The check of §7 keeps it so.
  In the park, 39 % lies under a drawn house (Q-CEIL-2 there): that part stays dry.
- Looking out of a window or a door one sees the rain, because it falls round the player outside the walls.

**2D.** There are no roofs: an open room shows its floor. The client already draws the ground, then rooms on it. Rain and veil leave out the
shapes of the rooms that are drawn open, up to the tops of their far walls. Closed house fronts get rain before them.
**A known difference:** under the platform's canopy or an awning one stays dry in 3D, while in 2D it rains there, because 2D draws neither.

## 6. Earlier rulings and public parts it touches

| What | How |
|---|---|
| Step 19 §3.4, "Adopt Sky3D for the 3D client" | **Changed**, if Q-WX-1 is answered as recommended, to spare the accepted golden hour and because the far view, built later, takes its colours from the photographed sky: photographed skies now, Sky3D again for the moon and stars. Rain by the engine's own means stays as ruled there. |
| "Always a far view", `ART_DIRECTION.md` | Touched by thick fog: Q-WX-2. |
| Step 19 §8.4 and TW-f | Kept: one mapping for both clients, content in the pack. Put off: wet ground and the comparison of light methods (`VOXEL`, `SDFGI`). |
| `ARC-270` point 3 | Its "until TW-f" ends: the sky changes with clouds. Clear weather keeps every value. |
| `ARC-13`, the golden hour | Unchanged in clear weather: AC-1. |
| `INV-WC-2`, the harness keeps the fixed light | Extended: every scripted or picture mode draws no weather, unless it names a recorded observation to draw. |
| `DEP-8` | New rows for the two skies (CC0). |
| `PRESENTATION.md` | New section for `weather.json`: every pack may bring one. This is the only public part that changes. |
| World, server, saves, agents | Nothing. |

## 7. Trial before the freeze, then acceptance

**The trial** (needs a window and about 10 MB of skies; for the comparison Sky3D and Overcast as well, 15 and 20 MB, in a scratch
folder). Pictures for the operator, of Market Town's street: at 15:45 clear, partly cloudy, overcast and in rain; fog at 09:00 with 800 m
and with 4 km of sight, once towards the hills; the first fog hour, at civil dawn. It also answers two open points: whether a drop
started below a roof is stopped, and what the look from above costs with our meshes.

| | Acceptance |
|---|---|
| AC-1 | Without a weather record, and with 0 to 2 oktas, both clients draw the same pixels as before. |
| AC-2 | For one recorded day both clients report the same hour's values and the same class of cloud and rain, and at no moment rain, fog or cloud that the record does not have. Planted: a change drawn one minute early fails. |
| AC-3 | In every world, every point of a room's floor has something drawn above it, by the drawn meshes; the hall of bodies-yard is named until #1152 is built. Planted: a café without its ceiling mesh fails. |
| AC-4 | In a window: pictures from inside each room of Market Town in heavy rain, no streak between camera and walls; the same from under the platform's canopy. One picture through a window: the rain outside is seen, in front of the street and behind the pane. |
| AC-5 | At 0, 90, 180 and 270 degrees, in fog and under clouds, no gap or edge between hills and sky (`slice_far_field_check` with both). |
| AC-6 | Every name and sign that can be read in clear weather can be read in fog and in heavy rain, in 2D and 3D. |
| AC-7 | Cost: every view of `--perf` in heavy rain stays at or under 16.7 ms (p95, 1920 by 1080) and 2,048 MB, on the operator's machine. If rain costs more than 1 ms in the street, there are fewer drops, not a slower picture. The seconds in which the sky fades are measured apart, under the same limit: the engine works out the reflected light anew. |
| AC-8 | A table with a wrong field is refused by name, and a packaged client holds table and skies. Planted: each missing from the package list. |

**The slowest machine.** The ruled low tier is an M1 or an Iris Xe at 30 frames a second (QRL-6), but it is not built and no such machine
is measured today. So AC-7 speaks for the default tier only. For the low tier the table gets its own number of drops, and zero is allowed:
clouds, fog and the word then still tell the weather.

## 8. Three pull requests

1. **WX-a** the shared reader, the word in the HUD, 2D clouds, rain and fog.
2. **WX-b** 3D clouds, light, fog and far view.
3. **WX-c** 3D rain. After #1147; it does not wait for #1152.

## 9. Questions

- **Q-WX-1** Clouds in 3D: photographed skies that stand still, so that the accepted golden hour stays as it is; or Sky3D with moving
  clouds, and a new look for the light? Recommended: the photographs, decided on the pictures of the trial.
- **Q-WX-2** How thick is the fog, and may it hide the hills? With 800 m of sight it feels like fog in the street, but on three mornings
  in ten the horizon is closed. With 4 km the street is hazy and the hills remain. Recommended: 4 km, since the record does
  not say how thick it was and a far view belongs to every world; decided on the pictures.

Asked together with question 1 of #1176, once its text names it: the word beside the clock. Not asked: lightning, sound and wet
ground come later (§4); weather in the other worlds is #1182, since it changes their records.
