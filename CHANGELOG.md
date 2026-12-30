# Changelog

All notable changes to MineWorld are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Every entry cites the pull request that made it.
The version of each section is the workspace version (`Cargo.toml`), and `CITATION.cff` carries the same one.

## [0.1.0] — unreleased

First pre-alpha. Packaged clients for macOS, Windows and Linux are not yet published; see Known issues.

### Added

- Runtime foot grounding for 3D people: each foot finds its ground, and a two-bone IK solver places it (#407).
- A route step may name a point inside a place, so a probe walk can end at a named spot (#494).
- Food energy: a world may choose `hunger_model: food-energy`, so hunger is a kcal reserve (2000 kcal per world
  day by default, configurable per world and per actor class) that food refills by its kcal per serving
  (#555).
- A world may state the time of day it begins, `begins: "HH:MM"` in `world.yaml`; Market Town, Social Café and
  Lakeside now begin at 07:00, with residents rested and ready for breakfast. A save keeps the start it was
  created with (#564).
- Food is eaten by the portion: in a food-energy world a food bigger than one meal (`meal_kcal`, 600 kcal by
  default) is eaten over several meals, one equal portion per eat, and stays in your hands until the last
  portion. A part-eaten food cannot be given, put down or sold; the HUDs show how many portions are left
  (`ARC-375`).
- The rule controller's needs policy gains `wake_spread_minutes` (default 0): people wake across the morning
  instead of all at the night's end. Market Town sets 180 minutes, so its residents wake between 06:00 and
  09:00, as the American Time Use Survey shows people do.
- Provisions: a `governance` pack lets a world declare rules its residents vote into force or out of it
  (`configure/governance.yaml`), and a pack's Interaction List section may say what changes while one is in
  force (`while: <provision>`); `employment` answers it, so a vote can turn lateness fines on. Rule and motivated
  seats vote by a stance written as data (`ARC-380`). A save of a world that enables `employment` made by an
  earlier build needs that build (employment's version is now 3).

### Changed

- Rule-driven people no longer set out all at once: the commute policy has `departure_spread_minutes` (0 to 120,
  default 30), each person's own offset for each part of each day, which makes a punctual departure earlier and a
  departure for any other part later. Setting out for a part of the day is certain once that offset has passed,
  where it was a draw at every consult (`ARC-392`, #934).
- Market Town eats real food: hunger is a 2000 kcal/day reserve, each food carries its kcal per whole
  serving, and prices are dated US observations (a $8.00 grilled cheese of 520 kcal, a $2.67 loaf of
  1 508 kcal; black coffee and plain tea are 0 kcal). Residents buy food only when hungry and nothing by
  chance, so coffee, tea and newspapers are bought by players. The visitor starts with $10,000 and no
  income (about 325 days of café food); jobless residents have $25,000; Alice, Felix and Ivan earn $17.75 an
  hour. Market Town saves from before this change do not load; start a new world (FE-b, #597).
- Saves of Lakeside and Market Town made by an earlier build no longer load; play them with the build that
  made them (food eaten by the portion changes `inventory`, `consumption` and `needs`, `ARC-375`).
- On macOS the packaged clients render through Vulkan (MoltenVK) instead of Godot's Metal driver. A first
  launch with a cold shader cache now reaches the 3D first view in about 47 s instead of about 164 s; the
  picture is unchanged (`DEP-164`, #569).
- The packaged 2D launcher plays Market Town as the visitor instead of Carol. An existing 2D save resumes with
  Carol driven by the town; `seat = "carol"` in `runtime/launch.toml` keeps playing her. A packaged 2D or 3D
  run started alone is now a single-player (`--solo`) world. 2D + 3D and smoke runs are not. Smoke checks
  ignore `launch.toml`. 3D and 2D + 3D stay on Social Café until the packaged 3D Market Town timing passes
  (#561).
- Walkers plan their route round seated people instead of being stopped short at them stride after stride;
  saves of worlds with bodies made by earlier builds no longer load (bodies version 9) (S34-b A1).
- Saves of worlds with bodies made by earlier builds no longer load: bodies is now version 8, and a version-7 save is
  refused by name. Keep the previous build to play them (#557).
- Saves of worlds that enable `needs` made by earlier builds no longer load: keep the previous build to play
  them (#555).
- The MCP surface exposes one `act` tool instead of five, which halves the tool list size (#261).
- Cast base colours ship as Basis UASTC with RDO, and the release stays within its asset budget, with
  textures sized by role (#385, #401).

### Fixed

- A person shoved into a narrow gap (a desk 600 mm from a wall) is no longer stuck there unable to walk anywhere: a
  shove now lands its target only where a walk can start, shortening the shove or not moving them otherwise (bodies
  v10; ARC-330 note of 2026-11-29). Saves from before do not load.
- A person who steps aside for a walker, is nudged or is shoved is no longer sealed into a corner they cannot walk
  out of (Market Town's street, between a terrace table and a bollard, F-Ni-3 #692): they are moved only to a point
  from which a walk leads back to where they stood, and an arrival is placed only at such a point (bodies v11; ARC-330
  note F-Ni-3). A world that places a person where no walk leads to any door of their place, or a door where no
  walk can start, is refused at load, `bodies-sealed-in`. Saves from before do not load.
- A sleeper lying in the way out of a crowded room now steps aside even when the people asleep around them leave no
  free spot: one or two of them shift over to make room (Market Town, F-Ni-4; bodies v12; ARC-330 note F-Ni-4). Saves
  from before do not load.
- `uv sync` in a fresh clone no longer picks Python 3.15, for which `python-fcl` ships no build: the Python
  packages now require Python 3.12 to 3.14. Guide chapter 01 now gives the install commands for
  Git LFS and Rust and names the C compiler a build needs; the server lines shown in chapters 06 and 14 match the
  server again (#570).
- A person who steps aside for a walker, or is nudged, is never left in a gap too tight for the route planner, from
  which every later walk was refused `no-route` (#557).
- `run --save` and `server --save` create a new save only after the world has assembled and begun, so a world
  refused while loading no longer leaves an empty save that the next launch fails to resume (#555).
- The café's chairs, stools and ledge are solids; 3D people no longer walk through them (#292).
- `HostConfig.solo` is the single source of truth, and a start-time fast-forward is refused without it (#291).
- The 3D package no longer ships the `res://tools` folder (#512).
- A seat that stands in the street shows the street and its doorways (#496).
- A skin that does not read back whole is retried, then reported, and never indexed (#510).
- The S36 props' contact findings are fixed or recorded as by design (#320).
- Lakeside's variant bodies are created once, the 3D walk goes through intents, and the survey catalog has its
  entry (#465).

### Known issues

- Saves may not load across 0.x versions. Keep a copy of any save you care about.
- Packaged apps are unsigned. macOS asks you to open them with "Open Anyway", and Windows asks for "Run anyway"
  (see `packaging/PLAY.txt`).
