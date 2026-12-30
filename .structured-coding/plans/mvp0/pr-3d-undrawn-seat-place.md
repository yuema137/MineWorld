# PR 3D-UP: every place a player can be in is drawn in 3D (The Flats first)

## DESIGN FROZEN

**Design revision:** r2. r1 (head `5336a1c72`) passed red-team review with nits
(`/Users/yuema137/mineworld-worktrees/_reviews/843-20261213.md`: "PASS-WITH-NITS. C1 to C3 must be folded in
before freeze"). r2 folds in C1–C3, N1–N5 and mutants M-4 to M-7.

**Approved by / evidence:** the operator, 2026-12-13, relayed by the coordinator: "全部照建议" ("everything as
recommended"). Every question in §7 was answered as recommended:

| Question | Ruling |
| --- | --- |
| Q-UP-1 | Both layers. Layer 1 (generic shells, the worded loading state) comes first, as its own PR; layer 2 (the authored Flats hall) follows |
| Q-UP-2 | An authored hall asset through the cast/place-asset pipeline, for Market Town and Social Café |
| Q-UP-3 | Until layer 1 lands, trial check 2 is recorded `NOT RUN — known gap 3D-UP` when the first view hangs in The Flats |
| Q-UP-4 | The loading layer finishes on a worded "in an undrawn place" state instead of waiting forever; this is part of layer 1 |

**Implementation base:** `origin/main` at the start of each PR, recorded in its handoff.

**Lifecycle:** FROZEN. Scope (§3, §6), invariants (§4), tests, mutants and acceptance (§5) are frozen. Progress,
evidence and bounded discoveries stay writable in §8.

**Revision r2 (2026-12-13), on review #843:**
- C1: R-1 makes the drawn closed door passable for collision and occlusion, and T-2 asserts the body crosses it.
- C2: the worded loading state's mechanism is defined: `has_first_view` becomes *known* and *placed*.
- C3: T-1 uses a save fixture only, and T-4 names its mechanism (a layout-level test on recorded observations).
- N1: R-1's formula is written in the code's own form. N2: R-2's fallback is stated. N3: 2D parity evidence and
  a 2D column in T-4. N4: I-5 reworded. N5: the gates for layer 2.
- Mutants M-4 to M-7 added.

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

Sign convention, as in `slice_layout.gd`: for a passage disclosed while standing in `from`, `here` is the
doorway in `from`'s frame and `there` is the same doorway in `to`'s frame, both flattened by `_flat`. So
`origin(to) = origin(from) + here − there`, or, at a drawn door `d`, `origin(to) = in_point(d) − there` (the
`ROOM` branch, `slice_layout.gd` l.414).

- **R-1 closed door with a disclosed shape.**
  - A doorway that lands on a drawn closed door (`volume == ""`) binds its place as a `SHELL` with
    `origin(to) = in_point(d) − _flat(p["there"])`, instead of `DOOR` with `Vector3.INF`. The shell is drawn
    once the place is stood in, as for shells today.
  - **(C1) The door is made passable.** A closed door bound as `SHELL` is treated for collision and occlusion
    exactly as an enterable door: its collider and its occluder, and any frontage collider spanning its opening,
    are disabled (or the door is drawn `open`). Otherwise the local body is pressed against a door the world
    says is a passage, and the occluders fed by the door rows (`depiction.gd` l.53–54) hide the shell.
  - This is presentation only. The world's disclosed passage is the permission; the client still reports the
    volume it stands in as an intent, and `movement` decides the crossing.
- **R-2 a seat that starts in an unanchored place.**
  - When the first observed place has no anchoring candidate, and one of its passages leads to a place the
    depiction's STREET entry draws, the street binds through the depiction's frame. The street frame is the
    depiction's plan frame (`PRESENTATION.md` §7 "Frame and units"), placed at `frame_origin()`. The place is
    then glued as a `SHELL` at `origin(place) = origin(street) + there − here`, with `here` and `there` read from
    the street side. When standing in the place, `here` is in its own frame and `there` in the street's, so this
    is `origin(street) + _flat(p["there"]) − _flat(p["here"])`.
  - **(N2) Fallback.** When the depiction declares no street frame (no STREET entry, or two), or no passage
    leads to the street's place, the place anchors at the scene origin as a `SHELL`, as in a plain depiction.
    That is a declared rule, not a guess (I-3). T-1's "placed where the world says" and T-3's geometry prove
    the street-frame branch.
- "Not drawn by this slice" remains only for a place with no disclosed `place-shape`.

**(C2) The worded loading state (Q-UP-4).**
- `SliceLink.has_first_view()` is split into two predicates:
  - `is_known()`: seated, `here` named, and an observation of it received.
  - `is_placed()`: `_reconcile` cleared, which is today's `has_first_view()`.
- The player's loading layer (`slice_main.gd` l.127) waits on `is_known()`.
  - If the place is undrawn, the HUD keeps the existing `link.in_place_undrawn` wording, input and Quit work,
    and the far field is drawn (I-4).
  - `_reconcile` stays set. The first observation the link receives in a drawn place runs the existing
    first-view placement (`slice_link.gd` l.389–401). That is driven by events, not a timer.
- Every scripted probe keeps waiting on `is_placed()`, so a scripted run still fails by name.
- With R-1 and R-2 in place, the worded state is reachable only for a place with no disclosed shape, which
  M-5's test exercises.

**(N3) 2D parity.** The 2D client draws every place from its disclosed `place-shape` (`clients/2d/scripts/town.gd`).
The Flats is drawn there, so the defect is 3D-only, and layer 1 adds no 3D-only rule. T-4 carries a 2D column
to show parity rather than assume it.

Whether a closed-door shell collides visually with the frontage asset's own walls is measured (§5 T-3); a shell
that pierces the asset's façade is a `misses` entry with its distance, never widened (`R-16c-1`).

### 3.2 Layer 2 — authored depiction of The Flats (content, Presentation Pack)

The Flats' hall (8 m × 6 m, stairs 2.4 m × 1.8 m × 3 m in its north-west corner, `worlds/market-town/places/apartments.yaml`)
gets an authored place asset in `presentation/mineworld-default/3D/` through the same pipeline and quality bar as
the café and the florist (`models` entry `depicts: [apartments]`, anchored `at_doorway`, its front door the
frontage's door made enterable), for Market Town and Social Café. The hall's solids remain the world's; the asset
draws them where the server has them (geometry probe).

(N5) Layer 2 is content under the same quality bar as the protagonist and every NPC, and it is gated like the
café: the geometry probe (T-3), the far-field checks, and the layer-2 variant of T-1 (`ROOM`, not `SHELL`).

## 4. Invariants

- I-1 No game rule in the client: where the player is remains the server's answer; layout only decides where it is
  drawn (`SliceLayout` header, `ENGINEERING_RULES.md` §§4, 7–9).
- I-2 No world content changes: routines, homes, seats and decision models are untouched; baselines unchanged.
- I-3 Nothing guessed: a binding is by declared frame, doorway coincidence or a disclosed shape; ties and misses
  are reported (`R-16c-1`, `D-16c-3`).
- I-4 The far field stays drawn from inside a shell (`always far field`; the existing far-field checks).
- I-5 (N4) Every bundled world's 3D launch reaches its first view, drawn or worded, whatever place its seat is in.
  It is drawn whenever the place has a disclosed shape.

## 5. Tests and acceptance

- **T-1 (the defect's check), save fixture only (C3).**
  - Fixture: a save for `market-town`, and one for `social-cafe`, made by a headless `--town` run past world 07:09,
    in which `visitor` stands in `apartments`. It is checked into the test fixtures with its `SOURCE.md`, which
    gives the command, seed and binary revision.
  - Run: a 3D launch on that save for seat `visitor`, under `cast-slots/with-slot.sh`.
  - Pass: it reaches `[startup] … client scene visible` (or `client scene ready (window not drawing)` headless);
    it prints `in the The Flats` without `(not drawn by this slice)`; and it prints `placed where the world says
    you are`.
  - It fails on `main` today.
  - A hosted run with a join delay is not an acceptance test: it reintroduces the race it pins.
- **T-2 walk-in.**
  - From the street, the body walks through The Flats' door. The layout reports `apartments` bound (`SHELL` under
    layer 1, `ROOM` under layer 2).
  - The server's place for the seat becomes `apartments`, and the body stands inside.
  - (C1) The test asserts that the body crossed the door plane. A body stopped against the door is a FAIL.
- **T-3 geometry.** The geometry probe finds the hall's solids where the server has them, and no shell wall
  pierces the frontage asset.
- **T-4 coverage audit (C3: the mechanism is named).**
  - A layout-level presentation test feeds each place's **recorded** disclosed observations (passages,
    `place-shape`, tags) into `SliceLayout`, both as the seat's first place (R-2) and by entering from a
    neighbour (R-1, doorway coincidence). It asserts `is_drawn` for each.
  - Worlds: Market Town, Social Café, Lakeside, and every CLI fixture town 3D can open.
  - The evidence table has a 3D column (bound as) and a 2D column (drawn from `place-shape`; expected: every
    place), so parity is shown (N3). Any gap is listed.
  - T-1's real launch is the integration check beside it.
- **Mutants:**

  | Mutant | Change | Caught by |
  | --- | --- | --- |
  | M-1 | R-1 reverted | T-2 |
  | M-2 | R-2 reverted | T-1 |
  | M-3 | shell origin off by the door depth | T-3 |
  | M-4 | the door stays solid or occluding after R-1 binds it as a shell | T-2's crossing assertion |
  | M-5 | the loading layer still waits on `is_placed()` | a T-1 variant whose place has no disclosed shape: it must reach the worded state, not wait forever |
  | M-6 | R-2 takes the scene-origin fallback although a street passage exists | T-1's "placed where the world says" and T-3 |
  | M-7 | R-1's origin sign flipped (`there` added) | T-3 |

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

Two PRs, in order (Q-UP-1). Each starts in a fresh session on its own worktree and branch, with `origin/main`
as its base.

**3D-UP-1 (layer 1).**
- Affected paths: `clients/3d-spike/scripts/slice/slice_layout.gd` (R-1, R-2); the door collision and occlusion
  switch for a shell-bound closed door (in the door registry's consumers); `slice_link.gd` (`is_known`,
  `is_placed`); `slice_main.gd` (the loading wait); the probes that wait on `is_placed`; the T-1 save fixtures;
  the T-4 layout test and its recorded observations; `clients/3d-spike/PRESENTATION.md` (the binding rules) and
  the `ARC-52` note.
- Commits, each with implementation, deterministic validation and LLM logic review as separate items:
  1. R-1 with C1, and T-2.
  2. R-2, with T-1's fixtures and T-1.
  3. *known* and *placed*, with M-5's variant.
  4. The T-4 audit table.
- Validation: local, under `cast-slots/with-slot.sh`, with the 3D checks this change reaches (impact selection).
  Mutants M-1 to M-7 are each run and recorded.

**3D-UP-2 (layer 2).**
- An authored Flats hall asset for Market Town and Social Café through the place-asset pipeline.
- Gates: T-1 (layer-2 variant), T-2, T-3 and the far-field checks.
- Spending: only within the generation budget, and asked for before any paid generation.

### 8.1 Progress and evidence: 3D-UP-1

Implementation session 2026-12-13. Branch `impl/3d-undrawn-shell`, worktree
`/Users/yuema137/mineworld-worktrees/impl-3d-shell`, base `origin/main` `a11ce4e4e`. Handoff:
`handoff-3d-shell.md`. Evidence logs: `/Users/yuema137/mineworld-worktrees/_evidence/3d-shell/` (not tracked).
Every Godot run went through `cast-slots/with-slot.sh`. The local driver hosts the world with the branch's
`mineworld server … --packs entities --packs presentation/mineworld-default` on `127.0.0.1:0`. It then runs
`godot --headless --path clients/3d-spike res://scenes/slice.tscn -- --server=… --invite=… --world-key=…
--settings=none <mode flags>`, which is how `mineworld-slice --world=<pack>` runs it.

#### Commit 1: R-1 with C1, and T-2 (and T-3's door rows)

- [x] **Implementation.**
  - `slice_layout.gd`: `_bind_doorways` binds a doorway that lands on a closed drawn door through
    `_bind_behind_door(place, door, there)`. That gives `ROOM` for an enterable door and `SHELL` for a closed
    one, at `in_point(d) − _flat(there)` with the door index kept. The nearest-door search is factored into
    `_nearest_door` (R-2 reuses it). The header gains the closed-door rule. `DOOR` stays in the vocabulary
    because depiction entries may still use it, but no binding produces it any more.
  - New `scripts/places/shell_doors.gd` (`SliceShellDoors`), owned by `SliceLink` (`shell_doors`). It is called
    after `shells.observe` and forgotten with the layout. For every SHELL bound behind a drawn door, it switches
    off the art colliders (`Build.LAYER_ART` shapes disabled) and the occluders (hidden) that meet the passage
    box. That box runs from the sill to the in-point, `DOOR_GAP` wide and `WALL_TALL` high. Once the shell is
    drawn, the same is done for the shell's room box (`SliceShells.interior`).
  - The same file draws a threshold through the door's reveal. It is a `Build.step` from the sill to the
    room's inner face (the door's depth), `DOOR_GAP` wide, with its top at the drawn ground just outside the
    sill (a ray down on `LAYER_WORLD`). It is walked onto from the room by the step's own walk aid and drawn
    in the shell's floor style (`SliceShells.floor_material`).
  - New probe `scripts/slice/slice_probe_shell.gd` (`--slice-shell-door`, also `mineworld-slice --shell-door`),
    registered in `slice_main.gd`. It names no place. From the street, it walks into and out of every place
    the layout bound as a SHELL behind a closed door. In each place it checks C1/M-4 (no art collider or
    occluder in the passage, then in the passage and the room), T-2 (the server's place, and the body more
    than the door's depth behind its plane) and T-3. T-3 has four rows:
    - the shell's doorway by the plan's 0.40 m rule, held as a literal;
    - no drawn piece of the shell in front of the façade's plane;
    - each disclosed solid drawn where disclosed;
    - the far field drawn (I-4).
- [x] **Deterministic validation.**
  - `python3 scripts/ci_gdparse.py clients/3d-spike`: PASS. Run 1 failed on the probe's `_verdict`, which
    shadowed the parent's signature, so it was renamed `_shell_verdict`.
  - `check_client_rules.py`, `check_quit_paths.py` and `check_test_hooks.py`: PASS.
  - T-2/T-3 on Market Town, seat `visitor`, a still world (no `--town`): **PASS** (`c1-base`, 95 s). Three
    places are bound behind closed drawn doors: 1 (The Flats), 3 and 9 (the park and the office house doors).
    For each place:
    - C1 finds 0 colliders and 0 occluders in the passage, before walking in and after.
    - The server's place changes street → place → street.
    - The body stands 1.61 m behind the door's plane (the skin is 0.35 m).
    - The doorway is 0.000 m from the plan's point.
    - The shell's nearest piece is 0.150 m behind the façade.
    - Each solid is drawn within 0.000 m.
    - The far field is visible.
- [x] **Mutants**, each run against the full probe and restored afterwards (`cmp`-checked). Every one was
  caught:
  - **M-1** (R-1 reverted to `DOOR`, `Vector3.INF`) fails "no closed drawn door has a place bound behind it as
    a shell" (`c1-m1`).
  - **M-3** (origin moved toward the street by the door's depth) fails T-3 in each place: the doorway is
    0.350 m off and a piece stands 0.200 m in front of the façade (`c1-m3`).
  - **M-7** (`+ there`) fails T-2 in each place: the server never puts the player in the place (`c1-m7`).
  - **M-4** (`_switch_off` skipped) fails C1 in each place: 10/8 art colliders in the passage and 15/12 in the
    passage and room (`c1-m4`).
- [x] **LLM logic review.**
  - The body already ignored art where a place discloses its walls (`Player.set_art_blocks`). C1's colliders
    therefore matter for the camera boom, the targeting ray and the geometry probe. They also matter for any
    frame in which `bodies.node` is null.
  - Every region is a size the client already declares. No art is moved. Nothing outside the boxes is touched.
  - `forget()` re-enables the switched-off art and drops the threshold floors when the world instance changes.
  - `figures.gd` `_leave` indexes `SliceDoors.rows[layout.doors[place]]` for every bound place. Before this
    change a glued shell had `doors = -1`, so that line wrapped to the last row (an existing defect, recorded
    here, not fixed in this PR). A shell bound behind a door now holds a real index.
  - The `--layout` probe's L-1 reads `lay.doors.has(to)`, which still holds for a SHELL.

Discoveries and bounded deviations (commit 1):

- **D-UP-1, the closed door's reveal has no floor.** In runs `t2-a` … `t2-e`, walking in passed, but walking
  out failed. The body stopped in the reveal, 0.21 m behind the façade, against
  `Model_social-cafe-north-frontage/…/node_98ac0752778c_184`. That is the drawn door step in front of the
  house door, which is walked onto from the street only (its walk aid faces the street). The body's last
  report was still inside the shell's floor, so the server held it a radius inside the floor
  (`stopped short … reached y 260`).
  - The design's C1 says the door is "treated … exactly as an enterable door". An enterable door's art draws
    its threshold and steps (`Profile._open_door`), so drawing a threshold is within C1.
  - It is drawn with the existing `Build.step` (a drawn box, a `LAYER_WORLD` collider and a walk aid), not an
    invisible floor. Run `t2-f` and every later run walk out on the first attempt.
  - The probe still walks out up to twice, as a player walks on after a correction. That is not a weakened
    assertion: a body that never leaves is still a FAIL.
- **D-UP-2, no occluders in pack art at run time.** `presentation/mineworld-default/3D/materials/material_rules.yaml`
  has no `OccluderInstance3D` recipe, and no client script builds one outside the authoring tool. So C1's
  occluder branch switches off 0 in every world drawn today, and M-4's occluder half cannot be shown failing.
  The branch is kept because C1 requires it for a depiction that carries occluders. It is a limitation for
  the reviewer, not a claim.
- **D-UP-3, the leaf stays drawn.** Layer 1 draws no door of its own, so a body walks through the closed
  leaf's mesh, which has no collider. Hiding art meshes was rejected because the residential frontage is a
  unit-wide slab behind the door, and hiding that hollows the building in aerial views. An authored hall with
  its door made enterable is 3D-UP-2's work (Q-UP-2). This is a visual limitation for the operator's review
  under `no-interpenetration`.

#### Commit 2: R-2, with T-1's fixtures and T-1

- [x] **Implementation.**
  - `slice_layout.gd`: `learn` passes whether the place disclosed a `place-shape`. `_bind_anchor` calls
    `_bind_unanchored(place)` when no entry is a candidate, there is no tie, and the place has a shape. A
    place without a shape stays unbound, which is C2's worded state.
  - `_bind_unanchored` takes the depiction's one STREET entry with a declared frame (`_street_entry("")`
    with an `origin`). The first passage whose `to_tags` make that entry the candidate binds the street at
    the frame. The place is then bound from the street side:
    - behind the drawn door its doorway lands on (R-1, `_bind_behind_door`, with `here` from the place's
      own frame);
    - glued at `origin(street) + there − here` with no drawn door there;
    - not at all, as a miss, on a door another entry claims.
  - N2's fallback anchors the place at the scene origin as a SHELL.
  - Fixtures: `tools/cli/tests/fixtures/visitor-in-flats/{market-town,social-cafe}/world.sqlite`, with
    `SOURCE.md` giving the command, seed, base and hashes.
  - Test: `tools/cli/tests/client_3d_undrawn.rs`. Its two ignored T-1 tests run the join check on a copy of
    each save.
- [x] **Deterministic validation.** `ci_gdparse` PASS. T-1 was run with the join check (`--slice-join-check
  --join-wait=60`, seat `visitor`) on a fresh copy of each save, through the local driver:
  - **Market Town: PASS** (`t1-r2-market-town`, 20 s): `in the The Flats` (no "not drawn"), `placed where the
    world says you are` `{2200, 350}`, and `JOIN-CHECK {"drawn":"shell",…}`.
  - **Social Café: PASS** (`t1-r2-social-cafe`, 30 s): the same rows, placed at `{1850, 350}`.
  - **T-2/T-3 from the save: PASS** (`c2-door`, 91 s). `--slice-shell-door` on the Market Town save starts in
    The Flats as bound by R-2, walks out onto the street, and then in and out of all three doors. In The
    Flats the doorway is 0.000 m from the plan's point and the shell's nearest piece is 0.150 m behind the
    façade, the same as the R-1 binding.
- [x] **Mutants**, each restored afterwards (`cmp`):
  - **M-2** (R-2 reverted, the commit-1 layout) on T-1 Market Town: **caught**. The client prints `in the The
    Flats (not drawn by this slice)` and fails "not seated after 60 s (seated, but no place disclosed)"
    (`c2-m2`). This is also the defect as it stands on `main`.
  - **M-6** (scene-origin fallback taken although a street passage exists) on the probe from the save:
    **caught**. It fails "could not step out onto the street (1 (shell))", because no street is bound
    (`c2-m6`).
- [x] **LLM logic review.**
  - R-2 runs only when no entry is a candidate (`why` is empty, so not a tie) and the place has a shape.
  - A claimed door is a miss that leaves the street unbound, so the next observation retries cleanly.
  - `_street_entry("")` refuses two STREET entries.
  - The street entry's `origin` is the depiction's declared frame (`SliceBoxDepiction.register`: the STREET
    entry carries `frame_origin()`). `to_scene(street, there)` is therefore `origin + _flat(there)`, which
    is used before the street is bound.
  - No place key, tag or world is named.

Discoveries and bounded deviations (commit 2):

- **D-UP-4, R-2 binds through the drawn door, not by plain gluing.**
  - Previous assumption: §3.1 R-2 says the place "is then glued as a SHELL at `origin(street) + there − here`".
  - Audit evidence: glued frames overlap by the two doorway insets (`ARC-45`, `SliceShells.keep`). In Market
    Town that puts The Flats' south wall 0.8 m in front of the façade. T-3 (no shell piece in front of the
    façade) would then fail for every seat that starts there. It would also disagree with R-1's placement of
    the same place (D-UP-1's door geometry).
  - Decision: from the street side, the doorway is bound by doorway coincidence, which I-3 lists as a
    declared binding. It lands behind a drawn door when there is one (R-1's formula) and is glued as written
    when there is none. The result is the same as R-1, and T-3's rows are identical (`c2-door`).
- **D-UP-5, what catches M-6.** §5 says T-1's "placed where the world says" and T-3 catch M-6. In the event,
  the join check under M-6 still prints `placed where the world says you are`, because a body placed at the
  scene origin is still placed. The run that catches M-6 is the shell-door probe started from the T-1 save:
  it needs the street bound to walk out. The evidence names that run, not T-1's lines.

#### Commit 3: *known* and *placed* (C2), with M-5's variant

- [x] **Implementation.**
  - `slice_link.gd`: `has_first_view()` is split into two predicates. `is_known()` means seated, `here`
    named, and an observation at hand. `is_placed()` means `is_known()` and `_reconcile` cleared.
  - `slice_main.gd`: the player's loading layer waits on `is_known()`. In an undrawn place, the HUD keeps the
    `link.in_place_undrawn` wording already said by `_on_observed`. `_reconcile` stays set, so the first
    observation of a drawn place runs the existing placement.
  - Every probe that waited on `has_first_view()` now waits on `is_placed()`. That covers the market, town
    (2), world (6), geometry, join (2) and shell (2) waits.
  - `clients/shared/LOADING.md` names the two predicates.
  - `tools/cli/tests/client_3d_undrawn.rs` gains `m5_a_place_with_no_shape_ends_loading_on_the_worded_state`.
    It copies Market Town with apartments' `body:` removed (its last section, checked) and `visitor` starting
    there. It then makes the player's launch, with no probe flag, and reads until a `[startup] … client scene`
    line or the 300 s limit.
  - Bounded fix to commit 2's test: the T-1 test copied its fixture into a `SaveDir` path that did not exist
    yet. Commit 2's T-1 evidence came from the driver runs, not this test, so that evidence stands; the test
    now creates the directory first.
- [x] **Deterministic validation.**
  - `ci_gdparse` PASS.
  - `cargo test -p mineworld-cli --test client_3d_undrawn -- --ignored --test-threads=1`: **3 passed**, 42.5 s
    (`c3-rust-2.log`).
    - M-5: `in the The Flats (not drawn by this slice)`, then `[startup] 15106 ms: client scene visible`.
    - T-1 Market Town: placed `{2200, 350}`, drawn `shell`.
    - T-1 Social Café: placed `{1850, 350}`, drawn `shell`.
- [x] **Mutant M-5** (the loading layer waits on `is_placed()`), restored (`cmp`): **caught**. The client
  prints `in the The Flats (not drawn by this slice)` and then never leaves its loading layer. The test fails
  "the 3D launch did not finish in 300s" (`c3-m5.log`, 302.8 s).
- [x] **LLM logic review.**
  - Only the player path changed which predicate it waits on, and scripted runs never wait there (`_scripted()`).
  - Within the predicates, the only change is the split: `is_placed()` is exactly the old `has_first_view()`.
  - Inside an undrawn place, `_physics_process` reports nothing (`not layout.is_drawn(here)`), so the released
    input moves a body the server never hears of. That is the existing offline behaviour, and the HUD says
    where the seat is.

Discoveries (commit 3):

- **D-UP-6, scripted runs print `client scene visible` before the join.** A scripted run never waits on the
  link, so `[startup] … client scene visible` is not evidence of a join in a scripted run. T-1's discriminating
  lines are therefore `placed where the world says you are` and the absence of `(not drawn by this slice)`.
  Only M-5's player launch uses the startup line as its verdict.

#### Commit 4: the T-4 coverage audit, and the docs

- [x] **Implementation.**
  - **Recorder.** `tools/cli/tests/layout_coverage.rs`, run with `MINEWORLD_WRITE_FIXTURES=1`, hosts each world
    of `worlds/` and the CLI's `commute-town` with the real server. It walks the first seat into every place by
    `walk-to` and paced `walk-step`s, and keeps each arrival observation as the server sent it. The output is
    `tests/fixtures/observations/layout/<world>.json`, described in that directory's `SOURCE.md`.
  - **Completeness check.** Without the variable, the same test checks that every place has a recorded
    observation. It reads only the files and starts no server.
  - **3D audit.** `--slice-layout-audit` (`scripts/slice/slice_probe_layout_audit.gd`, registered in
    `slice_main.gd`) runs offline, in the scene the world's depiction builds. It feeds each place to a fresh
    `SliceLayout` twice: as the seat's first place, and after a neighbour's observation. The ignored test
    `every_recorded_place_is_drawn_by_the_3d_layout_both_ways` runs it for every world the 3D client can open.
    A world without a 3D far field (commute-town) is skipped, and the test says so on stderr.
  - **2D column.** `clients/2d/scripts/harness/layout_audit.gd` feeds the same observations to the 2D town
    layout.
  - **Docs.** `clients/3d-spike/PRESENTATION.md` gains §6.1, the binding rules. `docs/decisions/ARC-52.md` and
    `ARC-177.md` each gain a note dated 2026-12-13.
- [x] **Deterministic validation.**
  - Run `t4-a` found a gap. A seat whose first place is the station hall was not drawn in Market Town
    (place 4), Social Café (place 4) or Lakeside (place 8). The rule-2 anchor refused a drawn room that
    discloses several passages ("the anchor discloses 3 passages; its drawn room has one door").
  - Fix (D-UP-7, below): the anchor keeps the one passage whose door sign names the street.
  - Run `t4-b`: every world the 3D client opens **PASSES** both ways (`all layout-audit checks pass` for
    market-town 9/9, social-cafe 9/9, lakeside 10/10 and bodies-yard 2/2). The 2D column also passes
    (`all 2d layout-audit checks pass`, 36/36). The commute-town row is FAR_FIELD_MISSING by name, not a pass.
  - Other checks:
    - `cargo test -p mineworld-acceptance --test client_rules`: 13 passed.
    - `cargo test -p mineworld-cli --test layout_coverage`: 1 passed, 1 ignored.
    - `cargo clippy -p mineworld-cli --tests -- -D warnings`: clean, after one `let_and_return` fix in
      `client_3d_undrawn.rs`.
    - `cargo fmt`: applied.
    - `ci_gdparse` on both clients: PASS.

T-4's table, from run `t4-b`. The 3D columns give how `SliceLayout` binds the place (`drawn_as`). The 2D column
gives how the 2D town layout places it: `shape` means placed and drawn from its disclosed `place-shape`, and
`placed` means placed at the pack's size.

| World | Place | Tags | 3D: first place (R-2) | 3D: entered (R-1), from | 2D: first / entered |
| --- | --- | --- | --- | --- | --- |
| market-town | 2 | cafe,public | room | room, from 8 | shape / shape |
| market-town | 1 | apartments,residential | shell | shell, from 8 | shape / shape |
| market-town | 3 | outdoor,park,public | shell | shell, from 8 | shape / shape |
| market-town | 4 | landmark,public,station | room | street, from 5 | shape / shape |
| market-town | 5 | outdoor,platform,public,station,stop | room | room, from 4 | shape / shape |
| market-town | 6 | public,station,ticket-office | room | room, from 4 | shape / shape |
| market-town | 7 | public,shop,store | room | room, from 8 | shape / shape |
| market-town | 8 | public,street | street | street, from 1 | shape / shape |
| market-town | 9 | office,workplace | shell | shell, from 8 | shape / shape |
| social-cafe | 2 | cafe,public | room | room, from 8 | shape / shape |
| social-cafe | 1 | apartments,residential | shell | shell, from 8 | shape / shape |
| social-cafe | 3 | outdoor,park,public | shell | shell, from 8 | shape / shape |
| social-cafe | 4 | landmark,public,station | room | street, from 5 | shape / shape |
| social-cafe | 5 | outdoor,platform,public,station,stop | room | room, from 4 | shape / shape |
| social-cafe | 6 | public,station,ticket-office | room | room, from 4 | shape / shape |
| social-cafe | 7 | public,shop,store | room | room, from 8 | shape / shape |
| social-cafe | 8 | public,street | street | street, from 1 | shape / shape |
| social-cafe | 9 | office,workplace | shell | shell, from 8 | shape / shape |
| lakeside | 3 | cottages,residential | room | room, from 4 | shape / shape |
| lakeside | 1 | bakery,indoor | room | room, from 4 | shape / shape |
| lakeside | 2 | boathouse,residential | room | room, from 4 | shape / shape |
| lakeside | 4 | outdoor,public,street | street | street, from 1 | shape / shape |
| lakeside | 5 | landmark,outdoor,pier,public,water | room | room, from 4 | shape / shape |
| lakeside | 6 | outdoor,public,shore,water | room | room, from 4 | shape / shape |
| lakeside | 7 | outdoor,public,square | room | room, from 4 | shape / shape |
| lakeside | 8 | public,station | room | room, from 4 | shape / shape |
| lakeside | 9 | outdoor,platform,public,station,stop | room | room, from 8 | shape / shape |
| lakeside | 10 | public,station,ticket-office | room | room, from 8 | shape / shape |
| bodies-yard | 2 | hall | shell | shell, from 1 | shape / shape |
| bodies-yard | 1 | court | shell | shell, from 2 | shape / shape |
| commute-town | 1 | - | not opened by 3D (FAR_FIELD_MISSING) | - | placed / placed |
| commute-town | 2 | - | not opened by 3D (FAR_FIELD_MISSING) | - | placed / placed |
| commute-town | 3 | - | not opened by 3D (FAR_FIELD_MISSING) | - | placed / placed |
| commute-town | 4 | - | not opened by 3D (FAR_FIELD_MISSING) | - | placed / placed |
| commute-town | 5 | - | not opened by 3D (FAR_FIELD_MISSING) | - | placed / placed |
| commute-town | 6 | - | not opened by 3D (FAR_FIELD_MISSING) | - | placed / placed |

Every place a seat can stand in, in every world the 3D client can open, is drawn by the 3D layout both as the
first place and walking in. 2D parity holds for every recorded place. **No gap remains** in the five worlds.
commute-town is a CLI test world with no 3D far field, so the 3D client refuses it by name
(`FAR_FIELD_MISSING`, the `always far field` rule). That refusal is a launch refusal, not an undrawn place.

- [x] **LLM logic review.**
  - The D-UP-7 filter applies only when the anchor discloses more than one passage. A one-door room behaves
    as before.
  - The filter reads the declared door signs (`ARC-82`). With none or several, the place is still a miss
    with its reason.
  - The audit holds no expected value of its own. Each row is the layout's own answer on recorded server
    output, and the verdict is only "bound or not".

Discoveries (commit 4):

- **D-UP-7, a multi-door room as the first place.**
  - Previous behaviour: `_bind_anchor` refused a candidate room with several passages, so a seat starting in
    a station hall could never be drawn.
  - Corrected rule: keep the one passage whose door sign makes a STREET entry the candidate. That is the
    side its drawn door opens onto, the same declared sign `_bind_street_anchor` reads.
  - Validation: T-4 `t4-b`.
  - This is bounded by I-5 ("every bundled world's 3D launch reaches its first view … drawn whenever the
    place has a disclosed shape").
- **F-UP-8 (existing behaviour, recorded, not changed).** A seat whose first place is the station
  **platform** anchors on the platform's door. Rule 3 then binds the place that door opens onto, the station
  hall, as the depiction's STREET, because the hall's tags are not yet known there. So the hall is drawn in
  the street's frame (`entered: street, from 5` in the table). It is drawn, so T-4 passes. Whether the hall
  should then rebind to its kit room is a question for the station lane. It predates this PR and is not in
  3D-UP's scope.

#### Final head: regressions and readiness

These runs are on the commit-4 head `c54e02dcc`, through `with-slot.sh`:

| Run | Result |
| --- | --- |
| `--slice-shell-door`, Market Town, seat `visitor` (`fin-shell`, 94 s) | **PASS** |
| `--slice-link`, Social Café, seat `visitor` (`fin-link`, 46 s) | **PASS** |
| `--slice-layout`, Market Town, seat `visitor` (`fin-layout`, 35 s) | **FAIL**, on `L-4` only |

`L-4` is the same failure on base `a11ce4e4e` in the base worktree `impl-3d-shell-base`, with the same
binary and world (`base-layout`, 37 s): `L-4 FAIL in the café: 6 figures drawn, 3 not the world's` and the
same on the street. So it was already failing before this PR and is not caused by it. The figures it names
are `Measure_<id>` nodes. That failure is outside this PR's scope and is recorded for the 3D lane. L-1 (every
street doorway on a distinct drawn door) passes with the closed doors now bound as shells.

**Lifecycle: READY FOR OPERATOR REVIEW.** The PR is #854, branch `impl/3d-undrawn-shell`. The merge gate is
operator-defined for 2026-12-13: local relevant tests, the red team, and the primary's mutant. GitHub CI does not
gate it. The implementation context is CLOSED / AWAITING OPERATOR ACTION.

The parent step and overall documents are synchronized by the planning session after merge.

#### Red-team round (`_reviews/854-20261213.md`: PASS-WITH-NITS, condition C1)

**C1 / D-UP-3: the leaf is hidden now, not deferred.**

- **Implementation.**
  - `SliceShellDoors._hide_leaf` runs in the same opening pass as the collider switch-off. It hides every
    `MeshInstance3D` of the depiction's own art (`SliceDepiction.art`: the built node's children, recorded in
    `SliceMain` right after `build`) whose world AABB is **contained in** the passage box.
  - Containment, never intersection, so the frontage's slab, its architrave and its step are untouched.
  - **Amendment, 2026-12-29 (operator, item 49; #1146, #1147).** The leaf is still hidden by containment. The frontage's mass is no
    longer untouched: what of the depiction's art lies inside a drawn room is cut out of its meshes, since it stood across the
    room and through whoever was there. Outside the room nothing changes, and `forget()` gives the meshes back. See
    [`pr-3d-room-ceilings.md`](pr-3d-room-ceilings.md).
  - People, shells, furniture and objects are never looked at, because they are not in `art`.
  - `forget()` shows the meshes again.
  - D-UP-3 is withdrawn: the leaf is its own mesh, so the deferral did not stand.
- **T-3 row (M-10).** `_no_art_in` asserts that no art mesh is drawn inside the passage box. It also names the
  hidden meshes with their sizes, so a leaf merged into a larger mesh would show in the evidence.
- **Evidence (`rt-base`, 94 s): PASS.** Every door hides 3 meshes: `0.98×2.10×0.05` (the leaf), `1.04×2.10×0.15`
  (the reveal linings) and `1.00×0.26×0.01` (the fanlight glazing). The leaf is **not** merged into the slab
  mesh, so the stop condition does not apply. All shell-door checks pass.

**N2.** After loading, the player's launch now prints `[startup] … in an undrawn place, worded; far field drawn:
<bool>; input held: <bool>` when the seat is known but not placed. The M-5 test asserts `far field drawn: true;
input held: false`: the far field is drawn (I-4), and input, so the settings menu's Quit, is live.

**N4.** `tests/fixtures/observations/layout/SOURCE.md` notes that the recorder walks with `walk-step`, which RP-a
(#845) removes. The recorder must be ported when this work rebases onto RP-a. The completeness check reads only
files.

**N5.** L-4 is tracked as issue #856, owned by the 3D client lane.

**New mutants**, each restored (`cmp`):

| Mutant | Change | Result |
| --- | --- | --- |
| **M-8** (N1) | no threshold step | caught: "could not walk back out of 1 onto the street" (`rt-m8`) |
| **M-9** (N3) | D-UP-7's filter removed | caught: T-4 Market Town, "place 4 (station) is not drawn as the seat's first place" (`rt-m9`) |
| **M-10** (C1) | the leaf not hidden | caught: T-3 "3 art meshes are drawn inside the passage of house door" at each of the 3 doors (`rt-m10`) |

The docs follow the change: `PRESENTATION.md` §6.1 and the ARC-52 note now say the leaf is hidden by
containment.

Validation after the round:

- `ci_gdparse` 3D client: PASS.
- `cargo test -p mineworld-cli --test client_3d_undrawn -- --ignored`: **3 passed** (`rt-rust.log`). M-5 prints
  `[startup] 10853 ms: in an undrawn place, worded; far field drawn: true; input held: false`. Both T-1 tests
  pass.
- `cargo clippy -p mineworld-cli --tests -D warnings`: clean.
- `cargo fmt`: applied.
- `--slice-shell-door` on Market Town: PASS (`rt-base`).

#### Primary's planted mutant (M-11): a closed door bound `door` again

- **The survival.** The primary changed `_bind_behind_door` to bind a closed door as `DOOR` instead of
  `SHELL` (`ROOM if volume != "" else DOOR`), keeping the origin. T-4's ignored test still passed (1 passed,
  95 s).
- **Why it survived.** The audit counted a place as drawn by `SliceLayout.is_drawn` (an origin is bound),
  whatever `drawn_as` said. The shell-door probe caught the mutant; T-4 did not.
- **Tightening.** `slice_probe_layout_audit.gd`'s `_draws(kind)` counts a binding as drawn only when it is a
  ROOM, the STREET or a SHELL. A `door` binding draws nothing behind its door, so it is reported as `door`
  and fails, origin or not (`FAIL: … not drawn … (bound door)`).
- **T-4's own test against the mutant** (`cargo test -p mineworld-cli --test layout_coverage every_recorded_place
  -- --ignored`, `m11.txt`):

  | Tree | Result |
  | --- | --- |
  | clean | 1 passed, 31.9 s |
  | mutant | **FAILED**, 30.2 s. Places 1 (The Flats), 3 (park) and 9 (office) are "not drawn as the seat's first place (bound door)" in Market Town and in Social Café |

  The tree was restored afterwards (`cmp`). The mutant is now caught by T-4 itself, not only by the probe.
