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

Progress and evidence: (none yet).
