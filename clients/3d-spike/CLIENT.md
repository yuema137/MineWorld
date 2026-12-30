# MineWorld 3D client: operational reference

**Audience:** coding agents and contributors working on `clients/3d-spike`. The human introduction is
[`README.md`](README.md). The format of a 3D Presentation Pack is [`PRESENTATION.md`](PRESENTATION.md), and
third-party files are recorded in [`ASSETS.md`](ASSETS.md). Until 2026-12-08 this text was the README; it moved
here unchanged when the README was rewritten for humans (CLAUDE.md §2.1). The launcher scripts'
header comments (`./mineworld-slice`, `./mineworld-3d`) are the complete list of modes. Two corrections
to the text below: the folder holds the real connected 3D client, not only a spike; and, despite the
spike's "no jump" row, the slice jumps with Space.

> **Two scenes live in this project.** `./mineworld-slice` is the current 3D client
> and the visual standard (`VIS-3D-GODOT-2`). `./mineworld-3d` is the movement and
> camera spike (accepted 2026-09): not the world, and not the visual standard.
> Frame cost: `./mineworld-slice --perf` (three runs, the Default tier's verdict)
> and `--perf --breakdown`; the far field: `./mineworld-slice --farfield` (the rendered
> check) and `--farfield-shots` (the regression views).
> The protocol is `.structured-coding/plans/mvp1/pr-rl-b-3d-budget.md` §3.
> Trying a frame-cost lever: `--trial=shadow60` (any mode; `+` joins levers) applies it at load;
> `--perf --trials=none,shadow60,lod2` measures each in turn, and `tools/perf_compare.py` prints
> the comparison and the one pass/fail verdict. `./mineworld-slice --texel-density` checks that the
> props imported at 512 px still meet their texel-density floor
> (`.structured-coding/plans/mvp1/pr-rl-b2-two-views-and-textures.md`).

The spike was a runnable walking demo, built to answer one question: **does this feel like the
walking, travel and life-simulation experience we want?** Three camera modes,
one movement controller. It has no far field, so since 2026-10-15 it is no longer walked (operator
ruling Q-FF-3; every walkable scene closes every view on a far field, `docs/MODULE_SPEC.md` §6.1.1):
`./mineworld-3d` alone says so and points at `./mineworld-slice`. Its harness modes stay:

```sh
./mineworld-3d --drive    # from the repository root -- the movement and collision test
./mineworld-3d --shots    # its reference screenshots
./mineworld-3d --portrait # the default character's review frames
```

Needs **Godot 4.7** on `PATH` (`brew install godot`). Nothing else. The first
run builds Godot's resource cache automatically and takes about 30 s extra.

**Renderer on macOS.** Run from this checkout (the slice, its probes, `--perf`, `--shots`), the client uses
Godot's Metal driver, this project's default. Packaged bundles render through Vulkan (MoltenVK), set in
`clients/runtime/project.godot` (`DEP-164`). So macOS timings and stills taken from source are Metal's;
add `--rendering-driver vulkan` before `--` to match a bundle.

| Control | |
| --- | --- |
| `W` / `S` | walk forward / back |
| `A` / `D` | strafe |
| mouse | look (X turns, Y looks up/down) |
| `Shift` | jog |
| `F5` | cycle the camera: first person -> third rear -> third front |
| `Esc` | release / recapture the mouse (in the slice, `./mineworld-slice`: open the settings menu) |
| — | **no jump.** This is a walking simulator. |

In the slice (`./mineworld-slice`), Esc opens the settings menu: language (English or 简体中文), 12- or
24-hour clock, window mode and size, render scale, VSync and frame cap, mouse sensitivity and invert vertical
look (the Controls tab, which also shows the key map read-only); Quit is there too. Settings stay
on your machine and are shared with the 2D client. On Windows, clone with `git config core.symlinks
true` (Developer Mode): `mineworld`, `mineworld_settings` and `mineworld_environment` here are symlinks to the
shared modules.

## Playing the world in 3D

```sh
./mineworld-slice --world               # host worlds/social-cafe locally and play it (needs cargo)
./mineworld-slice --world=market-town   # the same town with a market: buy, hand over, eat, drink
./mineworld-slice                       # the slice alone: a showcase, not the world
# join a world someone else runs: the same line as ./mineworld-2d, with the invite its server printed
./mineworld-slice --server 127.0.0.1:7979 --invite TOKEN --world-key=market-town --seat visitor
```

Connected, everything you see of the world comes from the server: walk out of the café and the
town's people walk the street and go into doors; The Flower Room is the world's store.
The café's furniture is the world's too: tables, chairs, stools, shelves and plants stand where
the world's `places/cafe.yaml` says (`furnishings`, `ARC-307`), drawn by the models
`presentation/mineworld-default/3D/furniture/furnishings.yaml` binds. Offline, the
street's townspeople are scenery.

| Key (connected) | |
| --- | --- |
| `E` | talk to the person under the dot in the middle of the screen; on a seat, sit down (walking there if it is far); seated, stand up (or just move) |
| `Tab` | that person's menu: give them something, talk, and what this client cannot do yet, greyed |
| `B` | your menu: buy what the shop you stand in sells, eat or drink what you carry; beside it your money, what you carry and what is for sale |
| `N` | the notice board: the current notices on the topics you follow, and every topic with a button to follow it or stop; the HUD counts new ones |
| `Esc` | close an open menu; with none open, the settings menu |

The board, the menus, the shop panel and the inspect panel are all `SliceHudPanel`
(`scripts/slice/hud_panel.gd`), with one look, `scripts/slice/hud_panels.tres`. Text in them has at least the
4.5:1 contrast of WCAG 2.2 over the brightest view, and a panel stands where it covers no status line and no
other open panel (`SliceMain.arrange` says which makes way for which). `scripts/checks/hud_panels_check.gd` computes both; a new panel uses the same class.
The message at the bottom centre (`scripts/slice/hud_message.gd`) gives way to all of them and to the typed line: while
one is in its place it stands at the free place nearest to it.
A status line wider than the view wraps, and the ones below it make room; `scripts/checks/connection_end_check.gd` checks it with
the longest line there is, the one that says what the end of the connection left open.

A menu, what you have, the shop panel, the board and the inspect panel scroll when they are taller than the view
(`SliceHudPanel.scrolls`), and a line wider than 480 pixels wraps. The wheel scrolls all of them; the arrow keys go from
entry to entry, so they scroll a menu, the shop panel and the board, and not what you have and the inspect panel, which
have none. While you look around, the wheel scrolls the inspect panel.

A menu shows exactly what the world offers, greyed with the world's reason when it says no. Greyed entries that read
the same, such as nine seats too far away, are one line (`MineWorldMenuLines`, both clients). You can still
choose an entry the world refuses now: the world answers. An invitation and how long to sleep are typed in the
same line as talk. Entries this client cannot send, or that are done elsewhere, say so and cannot be chosen.

Where people trade, a panel opens beside the menu: on `Tab`, what that person sells, with *Buy*; on `B`,
what the shop here sells and your stall, where you put what you carry up for sale, change a price (type it
and press Enter; `Esc` cancels) or withdraw it. Prices are in the world's own money; the money line on the
HUD shows what you have, sellers wear a price tag, and a shop's board hangs over its door.

People, boxes and balls have bodies: you stop at someone's shoulder, and keep pushing to nudge them
aside. Look at a person and press **R** to shove; at a box or ball, **F** to kick, **G G** to throw,
or **G**, aim, **G** to throw it there (**Esc** cancels the aim). The `looking at` line shows what
you can do with these keys and what the world says to it; everything else is in the menus. The keys send
whatever you press, and the world answers.

Scripted checks, each against its own local server: `--world --link`, `--world --target`,
`--world --layout` (every doorway on a drawn door), `--world --street` (people walk, into doors),
`--world --geometry` (the scene's walls against the world's), `--world --bodies` (nudge, crowd, box,
kick, throw, shove), `--world --rules` (the same requests with and without bodies) and
`--world=market-town --market --steps=<file>` (the menus played; `tools/cli/tests/client_3d_market.rs`
writes the steps). What each one checks: `.structured-coding/plans/mvp0/step-15-demo-3d.md` §§19–20, 22
and `step-11-bodies.md` §22. `--server ADDR --invite TOKEN --world-key=KEY --join-check` joins a running
world headless, prints one `JOIN-CHECK` line and leaves without acting: exit 0 seated, 3 refused, 1
failed (`.structured-coding/plans/mvp0/pr-slice-join-hosted.md` §3.2).

The current mode is named in the corner of the screen. `F5` is free here: it is
the Godot *editor's* run shortcut, not a game binding, and the running game has
focus when you press it. Rebind it in `project.godot` under `camera_cycle` if it
clashes with anything on your machine.

## The three cameras

| Mode | |
| --- | --- |
| 1 first person | the eye, at 1.66 m. No visible body -- see below. |
| 2 third person rear | behind and above: the character, where they are going, and the street. Minecraft's rear view in feel. |
| 3 third person front | ahead, looking back: for inspecting the character and taking pictures of them. |

**One movement controller, three cameras observing it.** `scripts/player.gd`
decides where the body is; `scripts/camera_rig.gd` only reads it. Switching mode
calls `make_current()` on one of three cameras that already exist and are
already in position -- nothing is created, freed or reset, so position,
velocity, orientation and collision state carry straight across a switch.
`--drive` measures exactly that (see below) rather than asserting it.

Both third-person cameras ride a boom from a pivot at the character's
shoulders, along the view axis, so looking up swings the camera down and
vice versa. A small sphere is swept from the pivot to where the camera wants to
be and the camera is pulled in to the first thing it hits, which keeps it out of
walls, buildings and terrain. The sweep is repeated where the boom will be in the
next half second if the player goes on moving and turning as now, so the camera
starts to come in before it meets an edge instead of jumping. Standing still, or
walking straight through a door, it changes nothing. The boom lengthens only to
what this has allowed for 0.15 s, so an uneven hand or a low frame rate does not
make the camera tremble. Beside a doorway the opening counts as closed for the
camera, so it stays on the player's side of the wall; in front of it the camera
looks through freely, and through a gate in a low fence it always does.

**Known limitations**, stated plainly:

- First person shows **no body**. That is on purpose. A first-person body is its
  own problem -- mesh culling, animation clipping, the camera inside the head --
  and was explicitly out of scope for this spike.
- Backed hard against a wall, the rear camera pulls in to about 0.6 m and you
  get the back of the character's head filling the frame (screenshot 15). That
  is what a boom without a shoulder offset buys you, and it is honest.
- The character is the NPC mannequin: right proportions, ordinary clothes,
  minimal face. Not a character pipeline. A consequence worth knowing before
  you judge the front view: at full-frame scale the face is too small to read,
  so modes 2 and 3 look alike until you crop in or turn the character. The
  `12b`/`13b` crops and the facing block in `--drive` both exist so that this
  is decidable rather than arguable.
- The mannequin is authored facing its local **+Z**, which is npc.gd's
  convention and the opposite of Godot's. The player controller turns the body
  180 degrees when it attaches it. That compensation is at one call site and
  documented at both ends, but it is a trap for the next consumer.
- Camera distance, height, FOV and mouse sensitivity are first-guess defaults in
  `camera_rig.gd` and `player.gd`, left deliberately untuned.

Two scripted modes, both of which exit on their own:

```sh
./mineworld-3d --drive    # headless movement + collision test, prints results
./mineworld-3d --shots    # re-capture clients/3d-spike/shots/*.png
```

`--drive` walks the real controller through the real input path and prints what
the body actually did: gravity, speeds, strafe, mouse look, walls -- and, for
the cameras, four camera switches mid-stride each measured against an adjacent
identical window with no switch, a switch mid-fall, and the rear boom length
with and without a building behind the player.

## What is here

With a server, the slice's HUD shows how you feel, whether you are asleep and your next part of the day, and
it shows a sleeper with a Zz (S35 N-e; the words come from the shared catalog, the rows from `needs_hud.gd`).

One lakeside promenade: a nine-unit shop row, a plaza with a fountain on a
promontory, a side street receding south, and a stretch of shore trail with a
jetty. Deliberately compact -- it exists to be judged at three distances, not
to be a town.

- **near** — doors, glazing, stone stallrisers, awnings, planters, sandwich boards
- **medium** — the street, the buildings, NPCs moving through it
- **far** — lake, far shore, treeline, snow-capped ridges

`screenshots/` holds fifteen captured viewpoints: ten of the town (1-10), the
same standing position in each of the three camera modes (11-13), the character
in a wide scenic view (14), and the rear camera pulled in by a wall (15). Two
head-and-shoulders crops (`12b`, `13b`) are cut from frames 12 and 13 by the
same `--shots` run and shown at 2x: the mannequin's face is deliberately
minimal, so at 1600x900 the head is about 60 px and mode 2 and mode 3 are not
reliably distinguishable at a glance. In `12b` the head is featureless; in
`13b` you can see brows, eyes and a nose. `ASSETS.md` records every third-party
file and its licence.

## Shape of the code

The whole scene is built from script at startup, so the look lives in readable
code rather than a `.tscn` blob.

| File | |
| --- | --- |
| `scripts/main.gd` | lighting rig, then the town, then the player |
| `scripts/town.gd` | the scene layout and the buildings |
| `scripts/props.gd` | street furniture and vegetation |
| `scripts/npc.gd` | people, at real proportions |
| `scripts/player.gd` | the walking controller -- the only one -- and the player character |
| `scripts/camera_rig.gd` | the three cameras, and their wall collision |
| `scripts/mats.gd` | the material library |
| `scripts/procgen.gd` | generated leaf / flower / grass cut-outs |
| `scripts/build.gd` | geometry and collision helpers |
| `scripts/shots.gd` | the scripted capture and drive test |

**Presentation only.** No networking, no ActionIntent, no conversation, no
semantics. An NPC here knows where it walks and nothing whatsoever about what
is allowed in the world.
