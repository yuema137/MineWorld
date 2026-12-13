# PR 3D-UP: every place a player can be in is drawn in 3D (The Flats first)

## DRAFT — not frozen

**Status:** DRAFT, 2026-12-13. Not approved. No implementation may start from this document until the operator
answers §7 and a `DESIGN FROZEN` header replaces this one.

**Branch / worktree:** `fix/3d-visitor-flats`, `/Users/yuema137/mineworld-worktrees/fix-3d-flats`, base
`origin/main` `d1d535bc0`.

**Origin:** the trial-bundle lane, 2026-12-13 (`pr-mvp0b-trial-bundle.md`, check 2 of `mvp-trial-checklist.md`,
"Market Town on foot"). Earlier sighting: `pr-slice-join-hosted.md` C-4 and D-SJ-8 (2026-11-29), recorded there
as out of scope and never picked up.

## 1. The defect, reproduced

### 1.1 What the trial saw

Packaged 3D Market Town (trial bundle of `25c92fe3`, `runtime/launch.toml` choosing `market-town` for 3D), fresh
save, seat `visitor`:

```text
[startup] 70373 ms: connecting to 127.0.0.1:61740 as visitor
[link] seated as visitor  [observer 20, world …]
[link] in the The Flats (not drawn by this slice)  [place 1]
… (voices heard; no "placed where the world says you are"; no "client scene visible" within 180 s)
```

Log: `/Users/yuema137/mineworld-worktrees/_trial-tb/local/20261213-25c92fe3/first-view-1797193105/logs/`.

The player sees the loading screen and nothing else, for as long as the visitor stays in The Flats:
`slice_main.gd` waits on `link.has_first_view()`, and `slice_link.gd` returns before the first-view placement
when `layout.is_drawn(place)` is false. This is worse than "opens in an undrawn place": the 3D client never
finishes loading.

### 1.2 Mechanism (server-side, correct by the world's rules)

1. The launcher starts the server `--town --solo` before the client (`tools/launch/src/hosting.rs`), so every seat
   nobody holds is driven by the world's decision model — the visitor's too (`LAUNCHER.md` §2, `INV-1`: a seat
   is a Person that whoever is present may drive; mixed control is normal).
2. Market Town begins at 07:00 (`ARC-371`). The visitor's routine part at 07:00 is still the previous evening's
   `{ from: "20:00", place: apartments, label: stay }` (it runs to 08:00), so the paced rule controller walks
   her from the café door to The Flats: she is inside by world 07:08 (about 25 s of wall time).
3. The packaged 3D client took 70 s to its join on this run (57 s of it before `Opening client pack`), so it
   joined after she had arrived. On 2026-11-28 the same trial joined at 16 s and found her on the street,
   mid-walk (`_trial/20261128-f0c06ae3/logs/first-view-4`). It is a race the 3D load time decides.
4. Market Town's 3D depiction (`presentation/mineworld-default/3D/depictions/market-town.yaml`) draws the street,
   the café and the store. The Flats' front door is part of the street's frontage asset as a closed door with no
   `depicts`; `SliceLayout` binds The Flats as `DOOR` ("nothing drawn behind it"), so `is_drawn` is false whether
   a seat starts there or walks in. A seat whose first place has no anchoring entry binds no anchor at all.

### 1.3 Bisect: HOME-b is not the cause

Headless reproduction, no client, 80 s of wall time, then `mineworld biography … --person visitor`:

| Binary | World content | Visitor's place by 07:09 |
| --- | --- | --- |
| trial bundle `25c92fe3` (after HOME-a/HOME-b) | bundle's `market-town` | apartments (`became-acquainted at apartments` 07:08:48) |
| `_targets/mvp0a-dryrun` (2026-12-08, before HOME-a `672c2003c`) | `git archive 672c2003c^ worlds` | apartments, identical times (07:08:48, 07:09:00, …) |
| trial bundle `25c92fe3` | bundle's `social-cafe` | apartments (07:08:48) |

The `home` System Pack records a home; it moves nobody, and the rule controller does not read it (no reference to
`home` in `cognition/rule-controller/src`). The routine line that sends her there dates from `069e9e435`
(2026-10-07); the 07:00 start from `4e0e7b1dc` (2026-11-27); the trial's 3D-on-Market-Town from `fd4858bfb`
(2026-11-28). There is no regressing merge: the gap has been latent since 3D first opened a `--town` world whose
player seat's 07:00 routine part is a place 3D does not draw. HOME-b and the drafted LT-s (sleep only at one's own
home) make it more pressing, not cause it: the player now has a home at The Flats and, under LT-s, must be there
to sleep, so a 2D-then-3D continuation (check 11) after a night lands in The Flats every time.

**Social Café, the shipped 3D default, has the same gap** (same routine, same depiction coverage); its faster
load usually joins before she reaches the door.

## 2. Decision on the three candidate fixes

| Option | Verdict | Reason |
| --- | --- | --- |
| (a) `visitor` gets no home at The Flats | **Rejected** | Not the cause (§1.3); removing the home leaves the routine walking her there. The home is the operator's Q5 ruling (`pr-home-pack.md` §12). |
| (c) another trial seat | **Rejected** | Every resident's 07:00 part is at home or on the way out of it (`wanderer`'s `stay` runs to 09:00); any seat can walk into The Flats through its door; a different seat hides the gap for one check. |
| change the visitor's routine or stop hosting her before the join | **Rejected** | A behavioural patch to dodge a presentation gap (`ENGINEERING_RULES.md` §23.2 (c)); the world is right to let her day continue (`INV-1`). |
| (b) 3D draws every place a player can be in | **Chosen** | The world legitimately puts the player in The Flats; a Presentation Pack that cannot draw a place a seat can stand in is the defect (`ENGINEERING_RULES.md` §§2–3, 10; `MVP.md` §7). No game logic moves into the client. |

Recorded here and, at freeze, as a note on `ARC-52` (a place no depiction entry draws is drawn plainly) and
`ARC-177` (depictions as data).

## 3. Proposed design (two layers)

### 3.1 Layer 1 — framework guarantee in `SliceLayout` (client presentation, generic)

A place a seat can be in is never left unbound. Two binding rules change, both inside the existing `ARC-52`
shell mechanism (`SliceShells` already draws a place plainly from its disclosed `place-shape`):

- **R-1 closed door with a disclosed shape.** A doorway that lands on a drawn closed door (`volume == ""`) binds
  its place as a `SHELL` glued at the door's in-point (`in_point(door) − here(there)`), instead of `DOOR` with no
  origin. The door stays drawn; the shell is drawn once the place is stood in (as today for shells). Walking in
  through a closed door the world says is a passage becomes possible because the world says so.
- **R-2 a seat that starts in an unanchored place.** When the first observed place has no anchoring candidate,
  and one of its passages leads to a place the depiction's STREET entry draws, the street binds through the
  depiction's frame (the street frame is the depiction's plan frame, `PRESENTATION.md` §7 "Frame and units") and
  the place is glued as a `SHELL` at `origin(street) + there − here`. Otherwise, as in a plain depiction, the place
  anchors at the scene origin as a `SHELL`. "Not drawn by this slice" remains only for a place with no
  disclosed shape.

Whether a closed-door shell collides visually with the frontage asset's own walls is measured (§5 T-3); a shell
that pierces the asset's façade is a `misses` entry with its distance, never widened (`R-16c-1`).

### 3.2 Layer 2 — authored depiction of The Flats (content, Presentation Pack)

The Flats' hall (8 m × 6 m, stairs 2.4 m × 1.8 m × 3 m in its north-west corner, `worlds/market-town/places/apartments.yaml`)
gets an authored place asset in `presentation/mineworld-default/3D/` through the same pipeline and quality bar as
the café and the florist (`models` entry `depicts: [apartments]`, anchored `at_doorway`, its front door the
frontage's door made enterable), for Market Town and Social Café. The hall's solids remain the world's; the asset
draws them where the server has them (geometry probe).

## 4. Invariants

- I-1 No game rule in the client: where the player is remains the server's answer; layout only decides where it is
  drawn (`SliceLayout` header, `ENGINEERING_RULES.md` §§4, 7–9).
- I-2 No world content changes: routines, homes, seats and decision models are untouched; baselines unchanged.
- I-3 Nothing guessed: a binding is by declared frame, doorway coincidence or a disclosed shape; ties and misses
  are reported (`R-16c-1`, `D-16c-3`).
- I-4 The far field stays drawn from inside a shell (`always far field`; the existing far-field checks).
- I-5 Every bundled world's 3D launch reaches `client scene visible` whatever place its seat is in.

## 5. Tests and acceptance

- **T-1 (the defect's check).** A 3D launch on `market-town` (and `social-cafe`) for seat `visitor` whose seat
  stands in The Flats at the join — a save fixture made by a headless `--town` run past 07:09, or the hosted run
  with a join delay — reaches `[startup] … client scene visible` (or `client scene ready (window not drawing)`
  headless), prints `in the The Flats` without `(not drawn by this slice)`, and `placed where the world says you
  are`. Runs under `cast-slots/with-slot.sh`. Fails on `main` today.
- **T-2 walk-in.** From the street, walk through The Flats' door; the layout reports `apartments` bound (`SHELL`
  under layer 1, `ROOM` under layer 2) and the body is placed inside.
- **T-3 geometry.** The geometry probe finds the hall's solids where the server has them; no shell wall pierces
  the frontage asset.
- **T-4 coverage audit.** For each bundled world, every place in `places/` is reported bound when stood in (park,
  workplace, station rooms, Lakeside's places): a table in the evidence, any gap listed.
- Mutants: R-1 reverted (T-2 fails), R-2 reverted (T-1 fails), shell origin off by the door depth (T-3 fails).

## 6. Not in scope

The 3D load time (57 s before `Opening client pack` on the trial run; the Q-LS7 gate's concern), the join screen
(`ARC-345`), and any change to how unheld seats are hosted.

## 7. Operator questions

- **Q-UP-1 (scope).** Layer 1 (generic shells: a place a player can be in is always drawn, plainly if not
  authored) **and** layer 2 (an authored Flats hall) — *recommended*, layer 1 first as its own PR because it fixes
  the hang for every world; or layer 2 only (authored Flats, other undrawn places stay a gap); or layer 1 only
  (plain hall, no authored art yet)?
- **Q-UP-2 (layer 2 art).** An authored hall asset through the cast/place-asset pipeline for both Market Town and
  Social Café (*recommended*, same standard as the café and florist), or a data `building` with an `interior`
  (`PRESENTATION.md` §7, S33-f) inside the existing frontage?
- **Q-UP-3 (trial interim).** Until layer 1 lands, record trial check 2 as `NOT RUN — known gap 3D-UP` when the
  first view hangs in The Flats (*recommended*), or have the trial lane retry the launch until the join beats her
  walk (hides the defect)?
- **Q-UP-4 (loading hang).** Independently of drawing, should the 3D loading screen finish with a worded
  "you are in <place>, which this client does not draw" state rather than waiting forever (*recommended*, a
  one-line presentation change bundled into layer 1), or keep waiting?

## 8. Execution contract

To be filled at freeze.
