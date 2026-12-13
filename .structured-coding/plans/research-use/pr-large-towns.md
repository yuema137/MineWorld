# Step LT: larger research towns with 30 and 100 residents (design, DRAFT)

## Status: DRAFT, not frozen

**Lifecycle:** DRAFT. This is a design for review. Nothing here authorizes implementation. The design freezes only on
an explicit operator approval recorded in a `DESIGN FROZEN` header (CLAUDE.md §3.1). The operator questions are in §13.

**Effort:** `research-use`. This is one combined step document. It covers five implementation PRs (§6): LT-a and
LT-c … LT-f. LT-b was withdrawn in r2.
- LT-c (the generator) and LT-d (the content) are designed here to commit level.
- LT-a and LT-e each change a frozen decision (`ARC-340`; `ARC-383` Q-MA3b-4). For those two this document settles the
  decision and its acceptance. Each then gets a short PR design of its own, written after the operator's ruling and
  before its implementation session.
- LT-f fixes the scale gates.

**Dependency on the parity design.** Real-speed walking is **not** a PR of this step. The operator ruled on 2026-12-12
that walking at ≈ 1.34 m/s is a world rule in every entry point. `pr-research-parity.md` (worktree `design-parity`)
designs it, together with ATUS-derived consult rates per world hour. This step depends on it (§4.7).

**Revision r2 (2026-12-12),** on the coordinator's alignment with that ruling:
- LT-b (an opt-in `--walk-cadence`) and Q-LT-6 are withdrawn.
- §4.7 now states what this step requires of the parity design.
- LT-e's round length follows the parity design's consult cadence. This file is the only authority for this work. It resolves the
experiments plan's gaps **G-28** (no 30–100-person world content) and **G-29** (lockstep wall time). Those are the gap
numbers of `research-plan-social-sim.md` §7.H on `origin/research/experiments-2`, not LDL's own G-numbers.

**Requested by:** the coordinator, 2026-12-12. A follow-up input from the experiments lane on the same day asked for
parallel consults across seats that keep determinism and replay, and for wall-time figures at 30 and 100 people (§7.3).

**Operator direction, 2026-12-12:** "扩展到30个人甚至100个人的小镇实验。这样的话每个人要有地方住，小镇是不是也要更大啊。
大规模的我们用haiku做" ("extend to town experiments with 30 or even 100 people; then everyone needs somewhere to live, so
shouldn't the town be bigger too? Run the large scale on Haiku").

**Rules that bind this design.** They come from the operator's memory files and the repository:
- `realism-first`: the more realistic the better. Information reaches people only through in-world channels, never
  persona injection. People live full normal days (sleep, meals, work and pay, errands, moving around), not only talk.
- Research runs use the game's full mechanisms and drop only rendering and animation.
- `always-far-field`: every world has a distant view.
- `realistic-defaults` and `tools-first-no-hand-tuning`: every default cites a real-world reference, and data comes
  from a tool or a dataset, not from a hand-tuned number.
- `generic-complete-concepts`; `framework-not-demo`.
- CLAUDE.md §4 (single ownership, change amplification, reuse first).

**Base:** `origin/main @ e4c93825b` (#825). Worktree `/Users/yuema137/mineworld-worktrees/design-large-towns`, branch
`docs/pr-design-large-towns`. Measurements were made in `/Users/yuema137/mineworld-worktrees/design-large-towns-meas/`,
outside Git, with the release binary of `impl-home-b` (`b5d99a758`, main plus HOME-b), through
`cast-slots/with-slot.sh`. No paid model call was made.

---

## 0. Summary for the reviewer

A town of 30 or 100 people **cannot be built on today's main by adding content alone.** The audit found three framework
blockers, each in a frozen decision. The operator has already ruled on the second (it goes to the parity design). The
first and third need rulings here:

1. **Floor capacity (`ARC-340`).** `bodies` refuses a world at genesis unless every place's floor could hold every
   person who can reach it. In a connected town that is the whole population. At 100 people each flat, shop and
   bathroom would need room for 100 people (397 free points of the 650 mm grid, about 170 m² of clear floor). This is
   why Market Town tops out at about 13 people with `bodies` (experiments-1 §3.0).
   **Fix (LT-a):** each place gets an occupancy limit, derived by default from its floor area with building-code
   occupant-load factors. The capacity check counts `min(reach, occupancy)`, and an entry into a full place is refused
   `place-full`.
2. **Walking speed in world time (`ARC-281`, `ARC-341`).** Headless `run` moves a walker one 1.34 m stride per *seat
   step*. That is every 30 world seconds by default, so 0.045 m/s, 30 times slower than a real walk. A 100-seat run
   must use `--stride` ≥ 101, which makes it 0.013 m/s or slower. Crossing even today's 93 m street takes hours, and a
   larger town would make travel swallow the day.
   **Fix: not in this step.** The operator ruled on 2026-12-12 that walking speed becomes a **world rule** at real speed
   (≈ 1.34 m/s), the same in every entry point, the game included. That ruling reverses QTW-13 and step-19 D. A
   separate design, `pr-research-parity.md` (worktree `design-parity`), implements it together with consult rates per
   world hour derived from ATUS. This step **depends on** that design (§4.7). The number of strides per metre does not
   change, so facts per metre do not grow.
3. **Sequential lockstep (`ARC-383`, Q-MA3b-4).** The full 100-person H4 run is about 95 000 model calls. In series
   that is about 45 h of wall time at the measured 1.7 s per call. Even then, the per-round parallelism a stride allows
   is small (§7.3).
   **Fix (LT-e):** a deterministic *round-snapshot* mode. Every external seat due in a round decides on what it
   perceived up to the round's start. The model calls fly concurrently, and the acts are dispatched at each seat's own
   instant in roster order. History stays a function of pack, seed, code and answers, and the cassette replays it.
   This is combined with running seeds and arms as concurrent processes, which is exact and needs no code.

On top of those three fixes, the work needs:

- a **town generator** (LT-c). It turns a short, reviewable spec and cited data tables into a World Pack: houses,
  flats, streets, workplaces, people, households, jobs and routines.
- the **two towns** themselves (LT-d).
- **scale gates** (LT-f) that must pass before any paid H4 session runs.

**Recommendation:**
- One **new world family**, "Larkfield", generated as `worlds/larkfield-30` and `worlds/larkfield-100` from one spec at
  two sizes. Do not extend Market Town (§4.1).
- Both towns are an adults-only resident population (§4.2), on one walkable street grid within a 5-minute pedestrian
  shed (§4.3).

**Haiku cost (§8):**
- US$0.0068–0.0123 per LM person-day, depending on prompt size.
- The H4 line (30 × 30 × 3 + 100 × 30 × 1 person-days) costs **US$59–68**, inside §7.H's US$67.69 allocation. The upper
  bound of 41.3 calls per seat-day gives US$77–83.

**Experiments to scale first (§9):**
- **T1 (ties) at 30 people, 3 seeds:** 435 dyads instead of 66, the largest statistical gain per dollar.
- **T3 (vote)** embedded in the same sessions as a secondary measure.
- The 100-person session only after the 30-person session passes its checks.

---

## 1. Goal, scope, non-goals

### 1.1 Goal
The research lane can run a 30-resident and a 100-resident town for 30 world days with Haiku LM seats, under the game's
full mechanisms:
- bodies and collisions;
- walking at real speed;
- homes, sleep, needs, meals, economy, employment, calendar, weather.

People live normal days (they pass the experiments' normal-life check), the runs are reproducible from a seed and a
cassette, and a run finishes in bounded wall time and disk.

### 1.2 Observable outcome (the step's integration checkpoint)
1. `mineworld validate worlds/larkfield-30` and `worlds/larkfield-100` pass, far-field slot check included, on all three
   OSes.
2. A rule-controlled 30-day run of each town (no model) passes the **normal-life check** (§10.2) on ≥ 95 % of person-days.
   Its walking times match 1.34 m/s within ±10 % on measured legs (§10.3), and nobody interpenetrates (the existing
   `bodies` guard plus the scale-gate audit).
3. The scale gates P-1 … P-8 (§7.5) pass on the operator's Mac.
4. A scripted-model lockstep run in round mode reproduces its fact log byte for byte under shuffled completion order and
   under cassette replay (§10.4).
5. Haiku pilot H4-0, 30 people × 2 days × 1 seed (about US$0.50), lands within ±25 % of the §8 cost projection, and
   then the H4 sessions are cleared to run.

### 1.3 Non-goals
- Children, schools, childcare (a gap, §4.2 and Q-LT-3).
- Transit lines and commuting out of town. The station exists for the town rule but runs no trains: no `lines` pack yet.
- Vehicles.
- Multi-storey interiors beyond flats reached through a stair landing (§4.4).
- The 2D/3D presentation of the new towns beyond what `validate` requires (a far field and plain-drawn places). Visual
  quality of Larkfield is a later presentation PR. The towns must stay playable in both clients, because the plain
  drawing from disclosure already covers any place (`ARC-52`).
- Changing Market Town, Social Café or Lakeside content, their goldens or their reference role.
- Any change to LM prompts, triggers or memory policy. That is LDL's and CC-b's ground, and they must merge first.

---

## 2. Audit

### 2.1 Source anchors (all at `e4c93825b` unless noted)

| Area | Files / symbols | Finding |
| --- | --- | --- |
| Bundled worlds | `worlds/{social-cafe,market-town,lakeside,bodies-yard}` | All YAML. A place has its own frame in mm; places are joined by `passages` (door points in both frames), in a hub topology. Market Town's `places/` equals Social Café's. 12 / 12 / 10 people. Homes: one `apartments` place for 11 people in the café towns; `cottages` and `boathouse` in Lakeside. |
| Person file | `worlds/social-cafe/people/grace.yaml`, `worlds/market-town/people/felix.yaml` | Sections `name`, `appearance`, `routine`, `home`, `persona`, `tags`, `note`, `location`; in Market Town also `holdings`, `economy`, `job`, `needs`. No separate jobs, homes or routines files. |
| Home | `systems/home/src/section.rs`, `systems/home/README.md`, `pr-home-pack.md` | `home: { place }` only. Housemates are the people who name the same place, with no household entity (A-2 deferred). Per-flat places were deferred (A-3). `home_of`, `residents_of`. |
| Sleep | `systems/sleep/src/place.rs:14` (`SLEEPING_TAG`) | Anyone may sleep at any `residential` place, not only their own home. |
| Employment | `systems/employment/src/section.rs` | `job: { employer, workplace, from, until, wage, produces, manages, title }`. No overnight shifts; at most one manager per employer. Pay is wage × seconds present. |
| Routine | `systems/schedule/src/segment.rs` | 2–24 segments, labels `[a-z0-9-]` of 1–32 bytes, increasing times. Schedule moves nobody; `cognition/rule-controller` `agenda.rs` / `paced.rs` walks rule seats. |
| Capacity | `systems/bodies/src/genesis.rs` `reach`, `fits`; `ARC-340` | A place's floor must hold `4·(reach−1)+1` points of the 650 mm grid, where reach = every living person in the passage-connected component. The check exists for entry placement's fallback E3 (`entry.rs`): an arrival lands on the nearest free point. |
| Bodies limits | `systems/bodies/src/geometry.rs`, `component.rs`, `route.rs` | `COORDINATE_BOUND` ±100 m per place frame (a place is at most 200 m across); `SOLIDS_MAX` 64 (the café-town street already uses 60); `FURNISHINGS_MAX` 64; `OBJECTS_MAX` 32; `WAYPOINTS_MAX` 64; `PATH_MAX` 40. Guard `closest_pair` is O(n²) over people standing in one place (`geometry.rs:510-521`). |
| Walking | `systems/movement/src/action.rs:25,89` | `MAX_STRIDE` 2 000 mm; `WALK_STRIDE` 1 340 mm, "sent once a wall second … 1.34 m/s" (Weidmann 1993; Bohannon 1997). A distance per step: cadence belongs to the sender (`ARC-281`). |
| Headless cadence | `ARC-341`, `tools/cli/src/run.rs`, `action-duration/overall.md:44,411` | `run` strides a walker once per seat instant (`--stride`, default 30 s). "A 20-stride walk spans 600 s headless (0.045 m/s)". A run refuses a pack with ≥ `stride` seats (seat instants `genesis + k + n·stride` must not coincide). |
| Lockstep | `ARC-383`; `tools/cli/src/lockstep/mod.rs`; `cognition/lm-controller/src/mineworld_cognition/controller/lockstep.py` | A single-threaded loop: world time waits on each consult; seats are never consulted in parallel (Q-MA3b-4: "parallelism would need speculative execution. Revisit only with measurements"). |
| Cassette | `ARC-58`, `backend/canonical.py`, `record.py` | Key = sha256 of canonical request JSON. Replay is strict per key in file order, so it is independent of the order in which different keys were issued. |
| Validation | `tools/cli/src/main.rs:866`; `worldpack/src/settlement.rs`; `worldpack/src/far_field_slots.rs` | `validate` = load + settlement (a town needs a station hall, stop, ticket office and landmark, all reachable from every seat) + 3D far-field slots. No playability checks (ON-e not built). |
| Generators | `tools/worldgen/tile.py`; `tools/cli/src/create.rs`; experiments-1 `make_scaled.py`, `make_nobodies.py` | The tiler copies a pack into disconnected blocks. **It now fails validation against Social Café** (measured, §3.1). `make_scaled.py` clones people (jobless, " K<i>" names). No name source; no street-grid generator (ON-f planned, no design). |
| Population data | `entities/populations-us/populations/san-diego-county.yaml` | An adults-only ACS 2024 profile (sex, age, ancestry, appearance) with dated provenance; sampled by `authoring/attributes`. It has no names and no households. |
| Far field | `presentation/mineworld-default/{2D,3D}/far_field/<world>.yaml` | Presentation data per world; the café towns use `reach_m: 100`, San Diego Bay. |
| Research plan | `origin/research/experiments-2` `research-plan-social-sim.md` §7.H; `prereg-t1-relations.md`, `prereg-t3-vote.md` | H4 = 30 × 30 × 3 + 100 × 30 × 1 = 5 700 seat-days, US$67.69 with cost-size factors 1.25 / 2.0; seeds 401+; contingent on G-28 and G-29. `daylife.py` is the normal-life check (ATUS 2025 Table 1 thresholds). |

### 2.2 Findings

- **F-LT-1 (blocker, `ARC-340`).** Capacity scales with the town, not with the room. At 30 people every place needs
  ≥ 117 grid points. These already fail: the café-town flats (96), café (110), store (81), ticket bay (54) and Lakeside's
  bakery, boathouse, station and ticket bay. At 100 people every place needs ≥ 397 points. ARC-340 accepted reach as "the
  tightest bound the world data already discloses". A real room's bound is its occupancy, which the world data does not
  yet disclose.
- **F-LT-2 (blocker, `ARC-281`/`ARC-341`).** World-time walking speed in a headless run is `1.34 m / stride`. It is
  0.045 m/s at the default and 0.013 m/s at `--stride 101`, the smallest legal stride for 100 seats. The café-town
  routines are built around it ("crossing town takes about two and a half hours", `alice.yaml`). In a hosted game at
  `time_scale` 12 the world-time speed is 0.11 m/s (a stride per wall second = 12 world s). Parity with the game therefore
  does not mean real speed today. The normal-life check would flag the result: travel would crowd out work and meals.
- **F-LT-3 (blocker, `ARC-383`).** Lockstep is sequential. §7.3 shows why parallelism within a round is small at stride
  30 and what helps.
- **F-LT-4 (tooling defect).** `tools/worldgen/tile.py --source worlds/social-cafe` output fails `validate` with
  `TOWN_STATION_SCATTERED`, then `TOWN_STATION_UNREACHABLE`. The tiler predates the town rule (`ARC-105`, `ARC-107`).
  `--drop settlement` plus an appended `settlement: {kind: none}` makes it load (§3.1). The nightly/weekly 100-person
  memory gate builds `town-100` with it, so the weekly gate should be checked for the same failure (Q-LT-9). This is not
  in LT's scope beyond reporting it.
- **F-LT-5.** No household entity, no per-flat places (HOME A-2, A-3). LT-d models a flat as its own Place, which HOME-b
  already allows. A household stays derived ("the people who name the same home"). No home-pack change is needed.
- **F-LT-6.** Sleep is allowed in any `residential` place. With 50 homes a person could sleep in a neighbour's house.
  The rule controller goes to its own `home` (routine); LDL makes LM seats go home. A trespass rule is out of scope; the
  normal-life check counts sleep-not-at-home person-days (§10.2, new flag `slept_away`).
- **F-LT-7.** `COORDINATE_BOUND` ±100 m and `SOLIDS_MAX` 64 bound one place. A street longer than 200 m, or with more
  than ~60 solids, must be split into segments joined by passages. The generator does this.
- **F-LT-8.** There is no name source. Uniqueness hacks (" 2", " K3") are unrealistic. LT-c adds cited name tables
  (§5.4).
- **F-LT-9.** No retrieval-latency, per-person save-growth or 100-seat cognition-memory measurement exists. The single
  100-seat-home Linux worker has never completed (#790). LT-f measures these before H4.
- **F-LT-10.** The H4 cost line applies its size factor (1.25 / 2.0) to the whole cost. Only input tokens grow with
  people present, so §8 prices both ways.

---

## 3. Measurements taken in this session (free, headless, rule controllers)

Command shape: `with-slot.sh ./mineworld run <world> --headless --seed 1 --days D [--stride S] --save <dir>`, macOS
(the operator's Mac), release build `b5d99a758`, `/usr/bin/time -l`. "Tiled" = `tile.py --source worlds/social-cafe
--people N --drop settlement` plus `settlement: {kind: none}`: independent café blocks, every person reaching only their
block (so `bodies` capacity holds). Tiled runs therefore measure what grows with the number of seats. They are not a
connected town.

### 3.1 Results

| World | People / seats | Days | Stride | Wall | Peak RSS | Facts | Consults | Save (`world.sqlite`) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| market-town | 12 / 11 | 3 | 30 | 3.2 s | 36.6 MB | 11 090 | 9 157 | 15.9 MB |
| tiled-30 | 30 / 29 | 3 | 150 | 5.4 s | 91.6 MB | 28 004 | 19 292 | 18.0 MB |
| tiled-100 | 100 / 92 | 3 | 150 | 23.6 s | 288 MB | 94 141 | 64 551 | 23.6 MB |
| market-town | 12 / 11 | 30 | 30 | 31.2 s | 88.4 MB | 108 849 | 92 130 | 20.7 MB |
| tiled-30 | 30 / 29 | 30 | 150 | 60.9 s | 100 MB | 275 586 | 194 558 | 31.8 MB |
| tiled-100 | 100 / 92 | 30 | 150 | 301.4 s | 356 MB | 918 334 | 642 020 | 82.2 MB |

What the tiled-100 30-day facts are made of:
- `arrived` 474 256 (52 %), `walk-started` / `walk-ended` 83 7xx each (18 %), `gave-way` 42 458 (5 %).
- 419 531 `walk-step`s were accepted, which is 140 per person-day, ≈ 188 m walked per person-day.

Also measured:
- The tiler's raw output fails validation: `TOWN_STATION_SCATTERED: town-30/places/station-02.yaml … not joined to the
  station hall 'station-01'`. Removing the station role tags from the later blocks then gives
  `TOWN_STATION_UNREACHABLE: … 'alice-02' starts in 'cafe-02', from which no passages lead to the station hall`.
  This is F-LT-4.
- Prior evidence agrees (audit): the experiments-1 no-bodies Market Town takes 7 days in 3.2 s at 12 people, 19.2 s at 45
  and 57.9 s at 89, which is superlinear (≈ n^1.5). The S28-g tiled 100-person café runs 300 days in 3 101 s. The 12-person
  memory gate's worker RSS peaks at 240–270 MB, and the per-block 100-person workers at 127–164 MB (#788).

### 3.2 What the numbers say
- **The world itself is not the bottleneck.** A 100-seat world runs 30 days in 5 minutes, about 10 s per world day.
  Market Town, with the full system list, runs about 1 s per day at 12 people. Even at 5× for that system list and a
  connected town, 30 days at 100 people stay under ~30 min. The LM is the bottleneck by two orders of magnitude (§7.3).
- **Facts grow linearly with people:** 306 facts per person-day at both 30 and 100 people, 70 % of them walking. With
  realistic walking (the parity design's world rule, §4.7) and a larger town, the strides per person-day grow with the metres walked, not with the
  cadence (§7.2).
- **Save size is small per fact** once the sealed blocks amortize: 89 B per fact at 100 people over 30 days (82 MB for
  918 k facts) and 115 B at 30 people. The 3-day saves are dominated by fixed snapshot cost.
- **World RSS** stays modest: 356 MB at 100 seats over 30 days.

---

## 4. Decisions

Each decision is numbered D-LT-n. A **[Q-LT-n]** mark names the operator question whose "no" would change it.

### 4.1 D-LT-1: a new world family, generated, not an extension of Market Town [Q-LT-1]

**Options.**

| Option | For | Against |
| --- | --- | --- |
| (a) Extend Market Town to 30 / 100 | One familiar town | Market Town's identity is "Social Café plus configuration only" (`ARC-35` check 3: no place file changes). It anchors goldens, AC-1, the 2D/3D reference presentation, a far field and 865 experiments-1 runs. Growing it breaks every comparison with the 12-person experiments and its role as the composition proof. |
| (b) Tile Market Town | Cheap | Disconnected blocks are not a town (nobody meets across blocks). The tiler refuses organizations and is broken against the town rule (F-LT-4). |
| (c) **A new generated world family "Larkfield", two sizes from one spec** | A real connected town; sizes comparable (same generator, same data, same systems); Market Town untouched | A new presentation far field and a generator to build |

**Choice: (c).**
- `worlds/larkfield-30` and `worlds/larkfield-100` are generated from `worlds/_specs/larkfield.yaml` with `--residents 30`
  or `100` and checked in (generated files carry a "Do not edit; regenerate" header, as the tiler's do).
- The system list is **exactly Market Town's**, so every mechanism the 12-person experiments use is present and the
  comparison across sizes changes only the town.
- The name is a placeholder; any fictional name will do (Q-LT-1).
- The setting is a fictional town in San Diego County. It reuses Market Town's weather data, its USD prices and wages, and
  the `san-diego-county` population profile, so economy and appearance stay sourced.

### 4.2 D-LT-2: residents are adults; households are sized from census data [Q-LT-3]

**Children are omitted** and recorded as a realism gap (G-LT-1). The reasons:
- No school, childcare or guardianship pack exists. A child with an adult's routine and a wallet would be less realistic
  than no child.
- LM-driven minors raise content questions the plan has not settled.
- The population profile already `covers: adults`.

Consequence: households are drawn from the distribution of **adults per household**, not persons per household.

| Quantity | Value | Source |
| --- | --- | --- |
| Average persons per household | 2.5 (2025) | U.S. Census Bureau, CPS ASEC 2025, *America's Families and Living Arrangements*, press release 2025-12-02 |
| One-person households | 29 % (39.7 M) | same |
| Married-couple households | 47 % | same |
| Adults 18–24 living with parents | 58 % | same |
| Adults per household (derived) | ≈ 1.98 | adult population (Census Vintage 2024, 18+ ≈ 77.9 % of ≈ 340 M) ÷ households (≈ 133 M, CPS 2025). To be re-read and cited exactly by LT-c's data file |
| Employment-population ratio, 16+ | ≈ 60 % (2024 annual average) | U.S. BLS, CPS series LNS12300000. Re-read by LT-c |
| Housing units by structure | ≈ 62 % one-unit detached, ≈ 6 % attached, ≈ 7 % 2–4 units, ≈ 19 % 5+ units, ≈ 6 % mobile | ACS 2024 1-year, table B25024 (national). Re-read by LT-c; San Diego County B25024 preferred, since the town is set there |

**Rule (tools-first).** None of these numbers is typed into the generator. LT-c's `data/households.yaml` and
`data/housing.yaml` carry the table cells with `cite`, `url`, `read` date and `status`, in the format the population
profile already uses. The generator **allocates** households by largest-remainder rounding so that the town's
distribution matches the table as closely as an integer town allows, and it reports the residual.

Illustrative allocation at 1.98 adults per household, before LT-c reads the exact cells:

| Town | Adults | Households | 1 adult | 2 adults | 3 adults | 4 adults |
| --- | --- | --- | --- | --- | --- | --- |
| larkfield-30 | 30 | 15 | 5 | 7 | 2 | 1 |
| larkfield-100 | 100 | 51 | 17 | 25 | 7 | 2 |

**Household composition.** A 2-adult household is a couple in proportion to the married/cohabiting share; otherwise it
is roommates or adult relatives (an adult child with a parent). The relationship is authored as initial **familiarity
between housemates**, through the existing `relationships` section, at the value Market Town uses for people who
already know each other. Partnership as an institution is outside `relationships` today, so a couple is not labelled
"married". That is gap G-LT-2, raised and not faked. It goes to the social-framework (Relation/Commitment) owner.

### 4.3 D-LT-3: layout, a walkable street grid inside one pedestrian shed

**Scale reference.**
- The **pedestrian shed**, a 400 m (¼ mile) radius that takes about 5 minutes to walk, is the planning unit of a
  walkable neighbourhood: Perry's neighbourhood unit (1929), and the Congress for the New Urbanism's *Charter* / SmartCode
  (§3.3 "Pedestrian Shed").
- At 1.34 m/s, 400 m is 5.0 minutes.
- A typical U.S. single-family lot in an older small town is about 15–20 m wide. The generator reads lot width and depth
  from its spec, citing the source in the spec (Q-LT-4).

**Layout per size** (the generator's output for the default spec; figures are targets the generator meets and reports):

| Element | larkfield-30 | larkfield-100 |
| --- | --- | --- |
| Households / homes | 15 | 51 |
| Houses (one-unit) | 10 (each its own Place, ~110–150 m² floor) | 34 |
| Flats | 5 in 1 small block (2 floors, via a stair landing Place) | 17 in 2 blocks (3 floors) |
| Street segments | 2 (a main street of ~160 m and one side street) | 5–6 (a main street of ~190 m, 2 cross streets, 2 residential streets), each ≤ 190 m and ≤ 56 solids |
| Extent | ≈ 200 × 120 m | ≈ 400 × 300 m (one shed) |
| Longest home-to-centre walk | ≈ 150 m (≈ 2 min) | ≈ 350 m (≈ 4.5 min) |
| Workplaces with jobs (§4.5) | café, store, bakery, office, post office/station kiosk, school-free civic hall | café, store, bakery, diner, pharmacy, hardware shop, office, clinic, library, civic hall, station kiosk, garage |
| Public spaces | park, main-street plaza | park, plaza, library reading room, riverside path |
| Station (town rule) | hall, ticket bay, platform (as Market Town) | the same |
| Far field | presentation far fields for both sizes, 2D and 3D, `reach_m` ≥ 150 / 300 | the same |

- **Flats or houses.** The structure shares come from `data/housing.yaml`, so about 2/3 of homes are houses and about
  1/3 flats at San Diego County shares (`realistic-defaults`).
- **Floor areas** come from the American Housing Survey (median unit size by structure type) and are cited in the spec.
- A **flat** is one Place of ~70–85 m², joined to its building's landing. A landing is joined to the stair/landing of
  the next floor by a semantic passage, plus a doorway passage on the ground floor to the street. Vertical travel time on
  stairs comes from the passage's length. A stair passage's cost is 2 strides per floor (≈ 3 m vertical rise ≈ 17 risers
  at 0.5 s per riser; Fruin 1971) and is stated in the spec.
- **Shops and workplaces** are sized from their function and given an occupancy limit by D-LT-4.

### 4.4 D-LT-4 (LT-a): an occupancy limit per place replaces "everyone who can reach it" [Q-LT-2]

This amends `ARC-340`. It needs its own short PR design after the ruling. This section is the decision it must
implement.

1. **Occupancy is place data owned by `bodies`.** It sits beside the floor it is derived from (`body.occupancy:
   <persons>`, optional).
   - When absent it is **derived** from clear floor area ÷ an occupant-load factor chosen by the place's role tag. The
     factors come from the International Building Code 2021 Table 1004.5 (*Maximum floor area allowances per occupant*):

     | Use | Factor |
     | --- | --- |
     | Residential | 200 ft² gross ≈ 18.6 m² per occupant |
     | Business | 150 ft² gross ≈ 13.9 m² |
     | Mercantile | 60 ft² gross ≈ 5.6 m² |
     | Assembly, unconcentrated (tables and chairs) | 15 ft² net ≈ 1.4 m² |
     | Assembly, standing space | 5 ft² net ≈ 0.46 m² |
     | Outdoor | none (reach) |

   - A building code's occupant load is an egress-design maximum. Using it as the most people a room admits is the
     closest published real-world bound.
   - A residential load (a 75 m² flat → 4 occupants) is low for a dinner party. For residential places the default is
     therefore **max(IBC load, residents + 4)**, so a household can have guests. The 4 is the IBC's figure for a
     residential room of 75 m²; LT-a's design settles the rule's final form, and Q-LT-2 asks the operator.
2. **Capacity check:** `needed = 4·(min(reach, occupancy) − 1) + 1`. Since `occupancy ≤ reach` for any real room, a big
   town no longer forces big rooms.
3. **Admission:** an entry through a passage into a place that holds `occupancy` people is refused **`place-full`**, a
   `bodies` rejection code like `bodies-capacity`. The check is in the one function the dispatch and the offer share, so
   clients and controllers see it in the affordance. A walk whose next leg enters a full place stops at the door and
   reports it to its controller, which decides (wait, go elsewhere).
4. **Who owns which part.**
   - `movement` owns passages and `move`.
   - `bodies` owns floors and entry placement (E3), so the guarantee "an admitted arrival has a free point" stays inside
     `bodies`.
   - `movement` asks no new question. The admission refusal is `bodies`' answer at the entry it already resolves.
   - LT-a's PR design must audit `entry.rs` and `movement`'s passage dispatch and record exactly where the refusal is
     evaluated, so no second writer appears.
5. **Unchanged:** worlds that set nothing and are small, which covers every existing world, behave as now. Every
   existing place's derived occupancy is ≥ its current reach, or the place is outdoor. LT-a proves this with a test over
   every bundled world: the same genesis and the same run fingerprints.

### 4.5 D-LT-5: employment at a realistic rate, all jobs in town, some working from home [Q-LT-5]

- **Employed share:** ≈ 60 % (BLS employment-population ratio) → 18 of 30, 60 of 100. The rest are retired, between
  jobs, or not in the labour force; that share and its split come from BLS CPS tables cited in `data/labour.yaml`.
- **Where they work.** Commuting out needs transit (none yet), so every job is in town, except a **work-from-home**
  share.
  - BLS ATUS 2024 reports the share of employed people who did some or all of their work at home on days worked. The
    generator takes the "all work at home" fraction from that table.
  - A home worker's `job.workplace` is their home Place. `employment` already pays presence at the workplace, so no
    change is needed.
- **Jobs and shifts.** Each workplace has an employer organization with positions. The positions, opening hours and
  shift patterns come from the spec:
  - café 05:30–14:00 and 10:00–18:30;
  - store 08:00–16:30 and 12:00–20:00;
  - office 09:00–17:30;
  - clinic, library, etc.
- **Shift length** ≈ 8–8.5 h. BLS ATUS 2024: employed people worked 7.9 h on days worked (full-time 8.4 h).
- **Wages:** the San Diego 2026 minimum (Market Town's USD 17.75/h) for entry jobs. The other wages come from BLS OEWS May
  2024, San Diego–Chula Vista–Carlsbad MSA, median hourly by occupation: baristas, cashiers, pharmacists, librarians and
  so on. They are cited per position in the spec.
- **Weekly pattern.** The calendar pack has days of the week. Shifts follow a 5-day week: employed people work 5 of 7
  days, and weekend staff cover the café and store.
  - If `employment` has no weekday field today, LT-d uses only weekday-agnostic shifts, records the gap (G-LT-3), and
    the normal-life check accepts daily work.
  - LT-c's audit settles which applies before LT-d is written.
- **Economy:** Market Town's provable no-bankruptcy sizing (pr-fe-b §5) is re-run by the generator for every person
  (savings, prices, wages, 300 days), and a person who would run out of money is refused at generation.

### 4.6 D-LT-6: routines are derived from job, home and household, then checked against ATUS

- A routine is generated from the person's job shift (with `punctual: true` for work, as Alice's), their home, meals and
  errands (shop, café, park) and an evening at home.
- Segment lengths are not hand-tuned. The generator draws activity windows from the ATUS 2024 activity timing tables
  (the share of people doing an activity by hour of day) by seeded sampling, and the result must pass the normal-life
  check in a rule run (§10.2).
- Today's "every part of a day lasts at least four hours" constraint (`alice.yaml`) is an artefact of F-LT-2. With the
  parity design's real-speed walking (§4.7) it falls away, and routine segments may be as short as the activity requires (≥ 30 min, the schedule's practical
  resolution).

### 4.7 D-LT-7: walking at real speed comes from the parity design (dependency, not a PR of this step)

**Operator ruling, 2026-12-12, relayed by the coordinator:**
- Walking speed becomes a world rule at real speed (≈ 1.34 m/s), the same in every entry point: headless `run`,
  lockstep, the hosted game and agents.
- The ruling reverses QTW-13 and step-19 D.
- It is designed in `pr-research-parity.md` (worktree `/Users/yuema137/mineworld-worktrees/design-parity`), together
  with consult rates per world hour derived from ATUS.

This step therefore has **no walking PR of its own.** The earlier draft's LT-b (an opt-in `--walk-cadence` flag) and
Q-LT-6 are withdrawn. In their place:

1. **Dependency.** LT-c's rule-run acceptance (C5), LT-f's gates P-1/P-8 and every Larkfield research run require the
   parity design's walking rule merged. Without it, F-LT-2 makes travel crowd out the day in a town of Larkfield's size,
   and the normal-life check's `travel_high` would flag it.
2. **What this step asks of the parity design.** These are requirements, which that design is free to meet as it
   chooses:
   - (a) Walking time is (path length ÷ 1.34 m/s) plus door and give-way time, in world time, and it is independent of
     the number of seats and of any consult stride. 100 walkers at once must not slow anyone.
   - (b) Strides stay distance-based (1.34 m), so facts per metre do not change (§7.2's disk estimate relies on it).
   - (c) The headless run stays deterministic and resumable mid-walk (`ARC-27`).
   - (d) The consult cadence the parity design derives per world hour determines LT-e's round length and its λ (§7.3).
     LT-e's design re-derives §7.3's table from the parity design's consult rates, instead of from the 30-s stride.
3. **What this step keeps.**
   - The walking-realism test (§10.3): 20 sampled walks within [0.9, 1.25] × length ÷ 1.34 m/s.
   - The `travel_high` normal-life flag (§10.2).
   - Mutant M-7.
   - These become acceptance checks *on Larkfield* of the parity design's rule, not tests of a pack this step owns.

### 4.8 D-LT-8 (LT-e): round-snapshot lockstep, deterministic parallel consults [Q-LT-7]

This revisits Q-MA3b-4 ("revisit only with measurements"; the §3/§7.3 figures are those measurements). It needs its own
PR design after the ruling.

**Options.**

| Option | Exact sequential semantics? | Expected gain at 100 seats | Verdict |
| --- | --- | --- | --- |
| (a) **Across-run parallelism**: run seeds and arms as concurrent processes | yes | × the number of sessions (3–4 for H4) | **adopt now**, no code |
| (b) Speculative consults with exact verification (predict a seat's request, call early, use only if byte-identical) | yes | low: the request embeds the observation at the seat's instant, which earlier seats' acts change; misses waste money | decline |
| (c) Optimistic execution with rollback (Time Warp) | yes | low, and complex: most consults produce acts, so rollbacks are frequent | decline |
| (d) Conservative locality lookahead (a seat in another place cannot perceive an act within the lookahead) | yes | moderate | decline for now: every System would have to declare its influence latency (messages, notices, happenings), which is premature abstraction |
| (e) **Round-snapshot**: all external seats due in round *n* decide on what they perceived through the round's start T_n; calls run concurrently; acts are dispatched at each seat's own instant in roster order | deterministic and replayable, with a declared perception lag ≤ one stride | see §7.3 | **adopt as an opt-in mode** |

**Round-snapshot rules (the contract LT-e implements):**
1. At T_n the host sends one `round` frame. It lists every external seat whose instant falls in `[T_n, T_n + stride)`,
   each with its perceived facts through T_n and its observation at T_n.
2. The child runs each seat's ingestion, triggers and **first** model call. Calls are issued concurrently, bounded by
   `max_parallel_consults` (cognition config, default 8, ≤ the account's rate limit). The child answers `decided` only
   after **all** of the round's calls have returned. Completion order cannot reach the world.
3. For each due seat in roster order, at its own instant t_k, the host sends `act`, and the child submits that seat's
   decided requests (≤ 4) through the unchanged one authority path. A follow-up model call that a seat's consult makes
   after seeing an answer (a refusal re-ask, a padding re-ask) is made **at t_k, sequentially**. Measured, those are 13 of
   201 calls (6.5 %) in CC-b Gate 1.
4. **Determinism argument.**
   - Every first call's request is a function of the world at T_n and of the seat's own memory, both deterministic.
   - Answers come from the model (or from the cassette in replay), and the cassette is keyed by request (`ARC-58`).
   - Dispatch order is roster order at fixed instants.
   - Hence history = f(pack, seed, code, answers), independent of latency and of completion order, exactly the
     `ARC-383` property.
   - Replay with the cassette needs no model; `mineworld replay` of the save needs no cognition process.
5. **Resume.** The resumable unit is the round. `<seat>.lockstep.json` gains the round's decided-but-undispatched acts.
   A run killed between `decided` and the last `act` resumes by re-dispatching from the stored decisions, never by
   re-asking the model. A mismatch is refused by name, as today.
6. **Version.** The frames bump `LOCKSTEP_VERSION`, and `--lockstep round|sequential` defaults to `sequential`, so every
   existing run is unchanged. Larkfield H4 sessions use `round`.
7. **Seat cap.** Under the parity design, walking no longer rides the consult stride. The stride is then only the
   consult lattice, and the parity design's ATUS-derived consult rates per world hour set it. LT-e's PR design takes the
   round length from that design. The figures below assume today's 30-s lattice.
   - In round mode, decisions do not depend on the instant inside the round, so the `ARC-341` seat cap (seats < stride)
     can be lifted **for round mode only**: seats share instants when N ≥ stride, ordered by roster.
   - This lets 100 LM seats keep a 30-second stride instead of ≥ 101 s. A 101-s stride would slow conversation turns and
     invalidate the 30-s calibration of CC-a/CC-b and LDL.
   - LT-e's design must re-prove resume over shared instants. If it cannot, the fallback is stride 120 with the cap kept.
8. **What the semantics cost (stated plainly).**
   - A seat decides on perception up to one stride old: ≤ 30 s at stride 30.
   - In sequential mode, B perceives A's line if A acted earlier in the same stride. In round mode, B perceives it next
     round.
   - Conversation turns therefore alternate at ≥ one stride per line, as they do today whenever the partner's instant
     comes first.
   - Human turn-taking is sub-second (Levinson 2016), so both modes are coarser than life. Round mode's added coarseness
     is ≤ one stride.
   - LT-e's acceptance compares round and sequential mode on the scripted baselines (identical by construction, since a
     rule seat makes no model call) and on a 6-seat luna or Haiku replay pair (talk lines per conversation, reply
     latency distribution) as a reported, not gated, difference.

---

## 5. The generator (LT-c) and content (LT-d)

### 5.1 Why a generator
- 100 person files, 51 homes, 12 workplaces and ~60 places by hand are a maintenance trap. A hand edit cannot be checked
  against the census allocation, and two sizes from one design must stay comparable.
- The operator's onboarding direction is that agents build worlds from a loose spec plus examples, never a rigid schema
  (`spec-to-world-onboarding`).
- The generator is the deterministic **back end** an onboarding agent can call. The spec is short, readable YAML with
  defaults, not a schema an author must fill completely. This is the "connected street-grid generator" ON-f planned and
  never designed. LT-c builds it as `tools/worldgen/town.py` beside `tile.py`. ON-f then extends it instead of starting
  over (Q-LT-8).

### 5.2 Reuse, both ways (`REUSE_POLICY.md`)
- **Adopt.**
  - PyYAML (already used by the tiler).
  - The repository's own schemas (`docs/reference/schema`) for validation.
  - `authoring/attributes`' sampler, through its CLI, for sex, age, ancestry and appearance from the population profile.
- **Considered and declined.**
  - Procedural city generators: Esri CityEngine is commercial. Open-source road-network generators such as
    `procedural_city_generation` (MPL-2.0, Python) produce road meshes, not MineWorld places with door points and
    collision solids, so adapting one costs more than a grid. A grid is what a small U.S. town is.
  - Name generators such as `Faker` (MIT): its `en_US` name lists are not frequency-weighted from a cited source, so they
    fail `realistic-defaults`.
  - Synthetic-population tools (SynthPop, PopulationSim, MIT/BSD): built for tract-level IPF over thousands of
    households. A 15–51-household town needs only largest-remainder allocation against two marginal tables, and those
    tools would be a heavy dependency for it. Revisit if a town over ~500 people is requested.
- The decision record (`docs/decisions/`) for "build our own small town generator; adopt PyYAML, schemas, attribute
  sampler; decline CityEngine, procedural_city_generation, Faker, PopulationSim" is written in LT-c's first commit.

### 5.3 Spec → pack pipeline

```text
worlds/_specs/larkfield.yaml        the town spec (short; defaults filled; cites its sources)
tools/worldgen/data/*.yaml          cited tables: households, housing, labour, names, ATUS timing, OEWS wages
tools/worldgen/town.py              plan → people → places → content → write (pure functions; CLI)
tools/worldgen/tests/test_town.py   unit + real-binary cases
```

1. **Plan:** the number of households and their adult counts (largest remainder, §4.2) → homes by structure type →
   lots on street segments → workplace and public lots on the main street.
2. **Geometry:**
   - A street segment is one Place with a floor rectangle, sidewalk solids and lamp-post furnishings.
   - A house or shop is one Place whose shell is four wall solids with one door gap, plus furnishings from a small
     per-kind catalogue (bed, table, chairs, sofa for homes; counter, shelves for shops), reused from the café's kinds so
     both clients can draw them.
   - Door points are computed on both frames. Every place's occupancy is derived (D-LT-4).
   - Sit points are placed with the posture pack's spacing rule.
3. **People:** sex, age, ancestry and appearance come from the attribute sampler with the town's seed; names from
   §5.4; a household and home from the plan; job and shift from §4.5; routine from §4.6; holdings, economy and needs
   from Market Town's sized defaults.
4. **Persona (realism rules):**
   - A persona holds only a short summary, traits and speech, generated from the person's own facts: occupation, age
     band, household.
   - It **states no knowledge of other people or events and no direction** (research plan §2.1 item 4).
   - The generator runs the forbidden-phrase list of every pre-registration (T1: friend/avoid/prefer/dislike; T2:
     tell/spread/mention/news) over every persona and refuses a match.
   - Relationships among non-housemates start at zero. Who knows whom emerges in the world.
   - A neighbour's or a colleague's existence is never written into a persona. It is perceived in the world.
5. **Organizations:** one per employer, with `shop` sections (prices from Market Town's sourced table, hours from the
   spec) and starting holdings sized by the FE-b method.
6. **Write:** deterministic key order, LF, a "Generated by … Do not edit; regenerate." header. The same spec and seed
   give byte-identical output on every OS.
7. **Check:** the generator runs `mineworld validate` on its output and refuses to finish on any refusal. It also prints
   a report (allocation residuals, occupancy per place, longest walk, jobs per employer) that the reviewer reads.

### 5.4 Names
- **Given names:** the U.S. Social Security Administration, *Popularity of names* national data (yob files), weighted
  by birth year from the person's sampled age, and by sex.
- **Surnames:** the U.S. Census Bureau's 2010 surname list (`Names_2010Census`, top 1 000 with race/Hispanic-origin
  shares).
  - Surnames are drawn conditionally on the sampled ancestry using the published shares. That is a frequency fact, not a
    stereotype.
  - The cast note R-S26-7 forbids choosing *appearance* from surnames. Here surnames follow the already-sampled
    ancestry, never the reverse.
- **Household surnames.** Housemates in a couple share a surname with the probability of the married share among
  couples. Roommates draw independently.
- **Licensing.** Both sources are U.S. federal public-domain data. The data file records URL, read date and table.
- **Uniqueness.** Full names are unique within a town (redraw on collision); keys are slugs of the full name.

### 5.5 LT-d content
- The checked-in output of LT-c: `worlds/larkfield-30`, `worlds/larkfield-100`, a `decisions.yaml` (rule seats by
  default, as Market Town), and far fields:
  - 2D and 3D, `presentation/mineworld-default/{2D,3D}/far_field/larkfield-{30,100}.yaml`;
  - the San Diego inland-valley profile, derived with `tools/far-field` from USGS data like Lakeside's (`SOURCE.md`).
- `settlement: {kind: town, station, landmark}`.
- READMEs for humans (concise), and a `world.yaml` header that states what is generated and how to regenerate it.
- The research decisions files (all-LM, mixes) live with the experiments lane, not in the pack.

---

## 6. PR breakdown and order

| PR | Scope | Depends on | Size | Design status |
| --- | --- | --- | --- | --- |
| **LT-a** occupancy | `bodies`: `body.occupancy`, derived default, capacity uses min(reach, occupancy), `place-full` admission; MODULE_SPEC `body:`; ARC-340 amendment record | Q-LT-2 ruling | M | decision here (§4.4); own PR design after the ruling |
| ~~LT-b~~ | Withdrawn. Real-speed walking is the parity design's world rule (`pr-research-parity.md`, §4.7) | — | — | external dependency **PARITY-walk** |
| **LT-c** town generator | `tools/worldgen/town.py`, data tables with provenance, tests, decision record | LT-a (output must validate); PARITY-walk for C5 only | L | **designed here to commit level (§6.2)** |
| **LT-d** Larkfield content | generated packs, far fields, READMEs | LT-a, LT-c | M (generated) | **designed here (§6.2)** |
| **LT-e** round-snapshot lockstep | `tools/cli/src/lockstep/*`, `mineworld_sdk.wire.lockstep`, `controller/lockstep*.py`, config, ARC-383 amendment | Q-LT-7 ruling; CC-b, LDL merged; the parity design's consult rates (frozen, at least) | L | decision here (§4.8); own PR design |
| **LT-f** scale gates | `tests/` scale scripts for P-1 … P-8, the weekly workflow entry, evidence | LT-a, LT-c, LT-d, LT-e, PARITY-walk | S–M | gates fixed here (§7.5) |

**Order:**
- LT-a and the parity design's walking rule in parallel (the latter is owned by that design); then LT-c → LT-d.
  LT-c's C0–C4 need only LT-a; C5 needs PARITY-walk merged.
- LT-e in parallel with LT-a … LT-d, once CC-b and LDL merge and the parity design's consult cadence is frozen.
- LT-f last.
- Then the paid H4-0 pilot.

Under the operator's model split, implementation of frozen designs may go to Haiku implementers. LT-c and LT-d are
mechanical once frozen. LT-a and LT-e touch determinism and should go to Opus implementers (Q-LT-10).

### 6.1 Procedure for every commit
Re-read the file before editing. Implement. Run the cheapest sufficient validation. Make the logic review a separate
item. Record evidence in §15. Inspect the staged diff. Commit with `git commit -F`. Each commit tracks three items:
`[ ] Implementation`, `[ ] Validation`, `[ ] Review`.

### 6.2 Commit plans for LT-c and LT-d

#### LT-c / C0: base and re-audit (Markdown only)
1. **Goal:** confirm the base. Re-audit `employment` for weekday shifts (§4.5), `calendar` weekdays, the attribute
   sampler's CLI, and furnishing kinds drawable by both clients.
2. **Scope:** this document §15 only.
3. **Plan:**
   - [ ] Implementation: record the base commit and the audit results.
   - [ ] Validation: N/A (no code).
   - [ ] Review: confirm that LT-a's merged API matches §4.4.
4. **Validation:** none.
5. **Acceptance:** §15 names the base, and every assumption of §4.5–§4.6 is confirmed or recorded as a deviation.
6. **Edge cases:** if `employment` has no weekdays, G-LT-3 applies (§4.5).
7. **Commands:** `git log`, `rg`.
8. **Boundary:** Markdown only.

#### LT-c / C1: data tables with provenance
1. **Goal:** every number the generator uses comes from a cited table.
2. **Scope:**
   - New `tools/worldgen/data/{households,housing,labour,names-given,names-surname,atus-timing,wages}.yaml`, each with
     `sources: {cite, url, read, status}`.
   - A loader in `town.py` that refuses a table with no `read` source.
   - Non-goal: no generation yet.
3. **Plan:**
   - [ ] Implementation: write the tables from the sources in §4.2, §4.5, §4.6 and §5.4. Large source files (SSA yob,
     Census surnames) are reduced by a checked-in script `tools/worldgen/data/derive.py`, which records the source hash.
   - [ ] Validation: the loader test refuses a table without a source and a table whose shares do not sum to 1 ± 1e-6;
     `derive.py` reproduces the checked-in files.
   - [ ] Review: spot-check five cells per table against the source page.
4. **Validation:** unit tests (refusals), plus a reproduction test of `derive.py`.
5. **Acceptance:** every table loads; every cell traces to a source cell; `derive.py` output is byte-identical.
6. **Edge cases:** an unreachable source is recorded `status: verify` and blocks generation that uses it. It stops; it
   does not fall back.
7. **Commands:** `uv run --locked pytest tools/worldgen/tests -k data`, plus ruff and pyright.
8. **Boundary:** data and loader only.

#### LT-c / C2: plan (households, homes, lots, jobs)
1. **Goal:** a deterministic town plan from a spec and a seed.
2. **Scope:** `town.py` `plan(spec, tables, residents, seed) -> TownPlan` (frozen dataclasses).
3. **Plan:**
   - [ ] Implementation: largest-remainder allocation; structure-type allocation; lot assignment on segments; positions
     per employer; employment and work-from-home allocation.
   - [ ] Validation:
     - allocation residuals ≤ 1 household per category at 30 and 100;
     - employed share within ±1 person of round(0.60·N);
     - the same seed gives an identical plan; a different seed gives a different assignment with the same marginals;
     - property tests over N ∈ [10, 300].
   - [ ] Review: confirm that no marginal is hand-set in code.
4. **Validation:** unit and property tests; negative tests (N < 2, a spec asking for more jobs than adults, a street
   segment over 190 m) are refused by name.
5. **Acceptance:** the plan report for 30 and 100 matches §4.2–§4.5's tables within the stated residuals.
6. **Edge cases:** an infeasible spec stops with a named refusal (`TownRefused(what, why)`, exit 2, nothing written).
7. **Commands:** pytest, ruff, pyright strict.
8. **Boundary:** no files written.

#### LT-c / C3: geometry (places, shells, doors, furnishings, occupancy)
1. **Goal:** valid `bodies` geometry for every planned place.
2. **Scope:** `town.py` `places(plan) -> dict[key, PlaceDoc]`. Street segments ≤ 190 m and ≤ 56 solids; houses, flats,
   landings, shops; door points in both frames; sit points.
3. **Plan:**
   - [ ] Implementation: as stated in Scope.
   - [ ] Validation: real-binary test — a generated 30- and 100-person town loads with `bodies` (LT-a merged); every
     route home → work → shop exists (`walk-to` accepted in a 1-day rule run); no solid overlaps a door point.
   - [ ] Review: compare one house and one shop against the café's geometry conventions (wall thickness, door width
     ≥ 0.9 m, the ADA clear width of 32 in ≈ 0.81 m rounded up).
4. **Validation:** real-binary load and 1-day run; negative test: a lot wider than its segment is refused.
5. **Acceptance:** `mineworld validate` passes for both sizes; the occupancy report lists every place.
6. **Edge cases:** `SOLIDS_MAX` or `COORDINATE_BOUND` exceeded → split the segment or refuse by name.
7. **Commands:** `uv run --locked pytest tools/worldgen/tests -m real_binary` through `with-slot.sh`.
8. **Boundary:** geometry only.

#### LT-c / C4: people, personas, organizations, routines; write and validate
1. **Goal:** a complete pack.
2. **Scope:** `people(plan, tables)`, `organizations(plan)`, `routines(plan, atus)`, `write`, `main`.
3. **Plan:**
   - [ ] Implementation: as stated in Scope.
   - [ ] Validation:
     - byte-identical output on a second run;
     - the forbidden-phrase scan of personas;
     - no-bankruptcy proof for every person over 300 days;
     - every routine passes `schedule`'s rules;
     - `validate` passes.
   - [ ] Review: read 10 generated persons end to end for realism and for knowledge leaks.
4. **Validation:** unit, real-binary, and negative tests (a persona containing "friend" is refused; a duplicate full name
   is redrawn).
5. **Acceptance:** the generated 30- and 100-person packs validate on macOS. The CI matrix covers Linux and Windows.
6. **Edge cases:** a routine that fails ATUS bounds in the rule run (C5) is a generator defect, not a hand fix.
7. **Commands:** pytest, ruff, pyright, `mineworld validate`.
8. **Boundary:** the generator only; no checked-in world.

#### LT-c / C5: rule-run acceptance and the decision record
1. **Goal:** prove normal life in a rule run before LT-d checks the packs in.
2. **Scope:** `tools/worldgen/tests/test_town_life.py` (marker `real_binary`, `slow`); `docs/decisions/ARC-<next>.md`
   (the reuse record of §5.2).
3. **Plan:**
   - [ ] Implementation: as stated in Scope.
   - [ ] Validation: a 7-day rule run (seed 1) of each size, on a base with the parity design's real-speed walking (PARITY-walk), passes `daylife.py`
     (vendored path with SHA-256, as LDL Q-LDL-7) on ≥ 95 % of person-days, plus the §10.2 additions.
   - [ ] Review: read the flags breakdown.
4. **Validation:** as above; mutants M-1 … M-4 (§10.5).
5. **Acceptance:** a PASS row in §15 with counts and wall time.
6. **Edge cases:** a FAIL is diagnosed to a generator rule or a data table, never to a tuned number.
7. **Commands:** listed in §15 at execution.
8. **Boundary:** tests and the record only.

#### LT-d / D1: generate and check in Larkfield 30 and 100
1. **Goal:** the two worlds.
2. **Scope:** `worlds/larkfield-30/**`, `worlds/larkfield-100/**`, `worlds/_specs/larkfield.yaml`, READMEs.
3. **Plan:**
   - [ ] Implementation: generate with the fixed seed.
   - [ ] Validation: `validate` on both; the generator's reproduction test (regenerate, then diff is empty) runs in CI.
   - [ ] Review: the human README; the plan report.
4. **Validation:** as above.
5. **Acceptance:** both packs validate and regenerate identically.
6. **Edge cases:** none beyond C4.
7. **Commands:** `mineworld validate worlds/larkfield-{30,100}`.
8. **Boundary:** content only.

#### LT-d / D2: far fields
1. **Goal:** `always-far-field`.
2. **Scope:** `presentation/mineworld-default/{2D,3D}/far_field/larkfield-{30,100}.yaml`, derived by `tools/far-field`
   from a cited USGS profile, with `SOURCE.md`.
3. **Plan:**
   - [ ] Implementation: derive the files.
   - [ ] Validation: `mineworld packs validate`; the far-field slot check of `validate`; a 2D smoke screenshot and a 3D
     headless far-field shot, as for Lakeside.
   - [ ] Review: no empty horizon in any direction.
4. **Validation:** as above.
5. **Acceptance:** both packs validate with their far fields; the two shots are recorded in §15.
6. **Edge cases:** the reach must exceed the town's extent (≥ 150 / 300 m).
7. **Commands:** `mineworld packs validate …`.
8. **Boundary:** presentation data only.

---

## 7. Performance

### 7.1 Headless world speed (no LM)
- **Measured:** a 100-seat tiled town runs 30 days in 301 s (≈ 10 s per day), a 30-seat tiled town 30 days in 61 s,
  and Market Town 30 days in 31 s (§3.1).
- **Projection for Larkfield-100** with the full Market Town system list and one connected town: ≤ 5× the tiled rate,
  ≈ 40 s per day, ≈ 20 min for 30 days. The O(n²) bodies guard is per place, and a 100-person town spreads people over
  ~60 places, so the worst place (the plaza at lunch) holds tens, not 100.
- **Gate P-1** measures this.

### 7.2 Walking volume with real-speed walking (PARITY-walk)
- A person in Larkfield-100 makes about 6 trips a day of ~150–350 m: ≈ 1.5 km, ≈ 1 100 strides, ≈ 19 min of walking.
  ATUS: travel time for all purposes ≈ 1.1–1.2 h per day, most of it by car; a walkable town without cars is below that.
- That is about 8× the tiled town's 140 strides per person-day (§3.1), so walking facts grow about 8×, from ≈ 215 to
  ≈ 1 265 per person-day. The other ≈ 90 facts per person-day are unchanged, so the total is ≈ 1 400 facts per
  person-day: ≈ 4.2 M facts for 100 people × 30 days.
- At the measured 89 B per fact (§3.1) that is ≈ 0.4 GB per 100-person 30-day save. **Gate P-5** measures it. If it is
  materially larger, the per-stride `arrived` fact is the place to look (a sealed-block compaction question for
  persistence, not a reason to slow walkers).
- **World run time** scales with facts. At the tiled rate of ≈ 3 000 facts/s (918 k facts in 301 s), 4.2 M facts take
  ≈ 25 min. That is consistent with §7.1's ≤ 60 min gate.

### 7.3 LM consults: throughput, parallelism and wall time

**Inputs** (today's 30-s lattice and calls per seat-day; LT-e re-derives this table from the parity design's consult
rates per world hour once that design freezes):
- Calls per LM seat-day: 31.6 (LDL projection) to 33.5 (CC-b Gate 1); upper bound 41.3.
- Latency: 1.7 s per call (CC-b Gate 1: 349 s for 201 calls, luna, in series; Haiku is expected similar or faster, and
  H1 measures it).

| Run | Seat-days | Calls (31.6) | Sequential wall at 1.7 s |
| --- | --- | --- | --- |
| 30 people × 30 days | 900 | 28 440 | 13.4 h |
| 100 people × 30 days | 3 000 | 94 800 | 44.8 h |

**How much round-snapshot buys.** In round mode the wall time is ≈ (rounds containing ≥ 1 first call) × latency +
sequential follow-ups × latency. With calls spread at rate λ per round (Poisson), the fraction of rounds with a call is
1 − e^(−λ):
- λ = (calls per day ÷ rounds per day);
- rounds per day = 86 400 ÷ stride.

| Run | Stride | Rounds/day | λ | Rounds with a call/day | Round-mode wall per world day | 30 days | Gain vs sequential |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 30 people | 30 | 2 880 | 0.33 | 806 | 22.8 + 1.8 min (follow-ups) ≈ 25 min | 12.3 h | 1.09× |
| 100 people | 30 (shared instants) | 2 880 | 1.10 | 1 919 | 54.4 + 5.8 ≈ 60 min | 30.1 h | 1.49× |
| 100 people | 120 (cap kept) | 720 | 4.39 | 711 | 20 + 5.8 ≈ 26 min | 13 h | 3.4× |

- The Poisson figure is a floor on the gain. Real calls cluster at routine boundaries (07:00, 12:00, 18:00 meals and
  arrivals), which raises λ in those rounds and lowers the number of rounds with calls. LT-e's acceptance measures the
  real clustering by replaying a recorded cassette with injected latency (free).
- **The honest conclusion: within-run parallelism alone does not make a 100-seat run fast at a 30-s stride.** The calls
  are spread thin over world time. What helps, in order:
  1. **Across-run parallelism (D-LT-8 a):** H4's 3 × 30-person seeds and the 100-person session run as 4 concurrent
     processes. Wall ≈ max(12.3 h, 30.1 h) ≈ **1.3 days**, instead of the sequential sum 3 × 13.4 + 44.8 = 85 h. The
     rate limit needed: 4 processes × ≤ 8 in flight; ≤ ~150 requests per minute at peak. Within Anthropic's Tier 2+
     limits for Haiku; Q-LT-11 asks the account's tier.
  2. **Round mode at 100 people** (1.5–3.4×, depending on the stride choice in Q-LT-7).
  3. **Latency:** Haiku's latency for ~2 k input / ~90 output tokens is measured in H1. Prompt caching, if the backend
     uses it, cuts time to first token for the cached prefix. Unmeasured; not assumed.
- **Wall-time figures for planning:**
  - **30 people × 30 days: ≈ 12–13 h per session**, 3 seeds concurrently ≈ 13 h.
  - **100 people × 30 days: ≈ 30 h** (round mode at stride 30), ≈ 13 h at stride 120, ≈ 45 h sequential.
  - Run concurrently: **≈ 1.3 days of wall time for all of H4**.

### 7.4 Memory and disk
- **World process RSS:** 356 MB at 100 seats over 30 days (tiled, measured). Gate P-2 re-measures it on Larkfield
  with real walking.
- **Cognition child:**
  - The memory home grows ≈ 195 KB per seat per world day before retention (`memory-architecture.md`). For 100 seats
    × 30 days that is ≈ 585 MB of dump. The file is ≈ 3.13× the dump (`K_FILE`), so ≈ 1.8 GB on disk.
  - RSS is unmeasured at 100 seats in lockstep, and the single-home 100-seat Linux worker never completed (#790).
  - Gate P-3 measures it with a scripted model.
- **Disk per H4 session:** 30-person ≈ 0.7 GB (world ≈ 0.1 GB, homes ≈ 0.55 GB, cassette); 100-person ≈ 2.3 GB (world
  ≈ 0.4 GB, homes ≈ 1.8 GB, cassette ≈ 0.1 GB). All of H4 ≈ 4.5 GB
  against ~91 GB free today. `disk-hygiene` keeps > 50 GB free, so the runs fit. Saves are archived compressed after
  analysis.
- **Retrieval latency** of consult preparation with large homes is unmeasured. Gate P-4.

### 7.5 Gates that must pass before any paid H4 session (LT-f)
All are free (rule or scripted model), run on the operator's Mac through `with-slot.sh`, and are recorded in §15. Each
bound is fixed before measuring (`ARC-23`).

| Gate | Measurement | Pass bound |
| --- | --- | --- |
| P-1 | Larkfield-100 rule run, 30 days, on a base with PARITY-walk | wall ≤ 60 min; world tick p99 ≤ 50 ms (CP-B4) |
| P-2 | the same run's peak RSS | ≤ 1 GB |
| P-3 | Larkfield-100, all 100 seats `lm` on the **scripted** backend with 1.7 s injected latency, round mode, 2 days | completes; cognition RSS ≤ 4 GB; wall within ±20 % of the §7.3 model for 2 days |
| P-4 | consult preparation time per call (memory retrieval plus prompt build) at day 30 of a scripted 100-seat run | p95 ≤ 250 ms (≤ 15 % of a model call) |
| P-5 | save plus homes plus cassette on disk after P-1/P-3, extrapolated to 30 days | ≤ 5 GB per 100-person session |
| P-6 | determinism: the P-3 run twice with shuffled completion order (randomized injected latency) | fact log and journal byte-identical |
| P-7 | replay: P-3 re-run from its cassette in `replay` mode | identical fact log; no backend call |
| P-8 | normal life: P-1's run through `daylife.py` plus §10.2 | ≥ 95 % of person-days normal |

Then the paid pilot:
- **H4-0:** Larkfield-30, all LM on Haiku, 2 days, 1 seed, ≈ US$0.50.
- Its cost per seat-day must lie within ±25 % of §8's figure, and it must pass the normal-life and loop-share checks.
- Only then may H4 run.

---

## 8. Cost on Haiku

Prices: US$0.10 per M input tokens, US$0.50 per M output tokens (operator, §7.H). Tokens per call: 1 735 in, 84 out
(CC-b Gate 1). Input grows with the people present and remembered; output does not.

| Size | Input tokens per call | Cost per call | Per LM seat-day at 31.6 calls | at 33.5 | at 41.3 (upper bound) |
| --- | --- | --- | --- | --- | --- |
| 12 people (measured) | 1 735 | US$0.000216 | US$0.0068 | US$0.0072 | US$0.0089 |
| 30 people (input × 1.25) | 2 169 | US$0.000259 | US$0.0082 | US$0.0087 | US$0.0107 |
| 100 people (input × 2.0) | 3 470 | US$0.000389 | US$0.0123 | US$0.0130 | US$0.0161 |

**Per study:**

| Study | Seat-days | Input-only factor, 31.6 calls | Input-only factor, 33.5 | §7.H whole-cost factor, 33.5 | Upper bound, 41.3, whole-cost factor |
| --- | --- | --- | --- | --- | --- |
| 30 p × 30 d × 1 seed | 900 | US$7.36 | US$7.81 | US$8.12 | US$10.01 |
| 30 p × 30 d × 3 seeds | 2 700 | US$22.09 | US$23.42 | US$24.37 | US$30.04 |
| 100 p × 30 d × 1 seed | 3 000 | US$36.88 | US$39.09 | US$43.32 | US$53.40 |
| **H4 total** | 5 700 | **US$58.97** | **US$62.51** | **US$67.69** | **US$83.44** |
| H4-0 pilot (30 p × 2 d) | 60 | US$0.49 | US$0.52 | US$0.54 | US$0.67 |

Notes:
- A 100-person day costs about US$1.23 (100 seats × US$0.0123).
- §7.H allocates US$67.69 to H4, and the input-only projection leaves ≈ US$5–9 of it unspent. Per §7.H's re-ranking
  rule, that goes to more H4 seeds: one more 30-person seed ≈ US$7.4.
- The upper bound (41.3 calls, whole-cost factor) exceeds the allocation by ≈ US$16. The H4-0 pilot decides: if it
  projects above US$67.69, the 100-person session drops to 20 days (US$24.6 at 31.6 calls) before anything else is cut
  (Q-LT-12).
- Caching would lower all of these. It is not assumed.

---

## 9. Which experiments scale first

**Recommendation:**
1. **T1 (relation networks) at 30 people, 3 seeds × 30 days**, as H4a.
   - 30 people give 435 dyads against the 12-person world's 66 (6.6×), so the partner-percentile and network measures
     (degree distribution, clustering, triadic closure, which experiments-1 found absent at 12) finally have room.
   - 30 days is two relationship half-lives (30 d) of the T1 world.
   - T1 is passive measurement, so it needs no extra mechanism.
2. **T3 (vote)** embedded in the same H4a sessions as a secondary, pre-registered measure.
   - A GOV-a Provision vote (lateness fines) is held on day 21 among the employed residents (18 voters at 30 people).
     The ballot is announced through the notices inbox on day 14, an in-world channel (`realism-first`).
   - The vote is late enough that T1's network forms first, and T1's primary measure is read on days 1–20, before the
     announcement can influence ties.
   - The experiments lane's prereg owns the exact days.
3. **The 100-person session (H4b)** runs after H4a passes its checks. It runs T1 and T3 the same way at 100 people: 60
   employed voters, 4 950 dyads. Its question for T1 is whether network structure differs at town scale (communities by
   neighbourhood and workplace). Its question for T3 is whether advocacy reach changes with an electorate 3× larger.
4. **T2 diffusion** is cheap and natural at 100 people (reach of second-hand news). It is a candidate for H8 after H4b.
   T4/T5/T6 wait for their missing packs or their own preregs.

The experiments lane owns the preregs. This design only provides the worlds and the throughput.

---

## 10. Tests

### 10.1 Validation
- `mineworld validate` passes for both packs, far-field slots included, on macOS, Linux and Windows (CI impact selection
  picks `worlds/larkfield-*` and `tools/worldgen`).
- Regeneration reproducibility: regenerating yields an empty diff.
- LT-a's test: every existing world's genesis and run fingerprints are unchanged (occupancy derived ≥ reach or outdoor).

### 10.2 Normal-life checks on rule-controller runs
- `daylife.py`, pre-registered thresholds, ATUS 2025 Table 1: `sleep_low`, `sleep_high`, `no_meal`, `talk_high`,
  `work_low`, `still`.
- New flags for large towns, thresholds fixed here before any run:
  - **`travel_high`:** travel > 3 h in a day. ATUS travel ≈ 1.2 h; 3 h ≈ 2.5×. This flag catches F-LT-2's slow walking.
  - **`slept_away`:** sleep in a residential place that is not the person's home (F-LT-6).
  - **`no_errand`:** an adult who neither works nor enters any shop or café on a day. Reported, not gated: ATUS shows
    many days without purchases.
  - **`homeless_night`:** at 03:00 not in their home. Gated for rule runs: the rule controller has no reason to be out.
- Pass bound for rule runs: ≥ 95 % of person-days normal (a rule run has no model excuse); every flag broken down.

### 10.3 Parity with the game's mechanics
- **Same mechanisms:** the Larkfield system list equals Market Town's (a test diffs the two `systems:` lists).
- **Same rules:** a hosted `server --solo` session of Larkfield-30 for one world hour and the headless run of the same
  seed take the same paths. Every completed walk's route (sequence of places and door crossings) and its stride count
  are equal. Under the parity ruling, walking is one world rule in every entry point, so world-time
  durations are compared too (equal within door and give-way differences). The parity design owns the cross-entry-point
  test; this step runs it on Larkfield-30.
- **Walking time realism:** for 20 sampled completed walks, (walk-ended − walk-started) ÷ (path length ÷ 1.34 m/s) lies
  in [0.9, 1.25]. The upper slack covers doors and give-way; give-way is reported.
- **No interpenetration:** the existing bodies guard never fires (no `bodies` invariant panic) over P-1, and a
  post-run audit samples 1 000 instants: no two people closer than 2 × 250 mm − tolerance.
- **Occupancy:** a scripted test walks occupancy + 1 people into the smallest shop. The last is refused `place-full`,
  its walk stops at the door, and both clients' affordances show it (2D smoke S-1 pattern).

### 10.4 Lockstep determinism (LT-e)
- Round mode with the scripted backend and randomized latency: the fact log is byte-identical across 3 runs (P-6).
- Replay from the cassette: identical (P-7).
- Kill between `decided` and the last `act`, then resume: identical to the uninterrupted run.
- Sequential mode unchanged: existing lockstep tests and goldens pass untouched.

### 10.5 Mutants (each must be caught by the named test)

| ID | Mutation | Caught by |
| --- | --- | --- |
| M-1 | Generator hard-codes 2 adults per household | C2 allocation residual test |
| M-2 | A persona includes "is friends with <neighbour>" | C4 forbidden-phrase / knowledge-leak scan |
| M-3 | A routine's work segment omits `punctual` | C5 normal-life `work_low` rate rises; C4 routine check |
| M-4 | Generator gives two households the same home Place | C2 plan invariant (one household per home) |
| M-5 | LT-a: occupancy ignored at admission | §10.3 occupancy test (the 9th person admitted) |
| M-6 | LT-a: capacity uses reach again | LT-a genesis test on Larkfield-100 (refused) |
| M-7 | Walking reverts to one stride per seat stride (the pre-parity cadence) | §10.3 walking-time test on Larkfield (ratio ≈ 30); `travel_high` |
| M-8 | Generator places a home door more than 400 m of walk from the town centre | C3 longest-walk report bound (§4.3) |
| M-9 | LT-e: dispatch in completion order | P-6 with randomized latency |
| M-10 | LT-e: a seat's round-n request includes a fact after T_n | a round-input test asserting `through ≤ T_n` for every first call |
| M-11 | LT-e: resume re-asks the model instead of re-dispatching | the kill-and-resume test with a `replay` cassette (an `exhausted` miss) |
| M-12 | Generator drops the station's ticket office | `validate` (town rule) |
| M-13 | A far field with `reach_m` below the town's extent | D2 far-field check |

---

## 11. Test ownership (test rules §26)

| Failure class | Owner |
| --- | --- |
| Format, types, lint | ruff, pyright strict (Python); `cargo fmt`, `clippy -D warnings` (LT-a, LT-e Rust) |
| Allocation, plan invariants, refusals | Unit tests in `tools/worldgen/tests` |
| Pack loads, routes exist, normal life | Real-binary tests (`real_binary`, `slow`), through `with-slot.sh` locally; CI impact-selected |
| Occupancy, walking cadence, round determinism | Integration tests in the owning crates (`systems/bodies/tests`, `tools/cli/tests`) and `cognition/lm-controller/tests` with the scripted backend |
| Scale (P-1 … P-8) | LT-f scripts, run on the operator's Mac; recorded evidence; the weekly workflow thereafter |
| Real-LLM Gate | H4-0 only (Haiku, ≈ US$0.50), owned by the experiments lane under §7.H's meter |
| Terminal CI | the PRs' impact-selected CI on the exact head; a full matrix only at the milestone |

---

## 12. Risks

| Risk | Mitigation |
| --- | --- |
| Occupancy changes a frozen bodies guarantee | min(reach, occupancy) keeps E3's promise for every admitted arrival; admission is refused before placement; unchanged fingerprints on all existing worlds |
| The parity design slips, or its walking rule misses §4.7's requirements | LT-a, LT-c C0–C4 and LT-e proceed; C5, LT-f and H4 wait; §4.7's requirements (a)–(d) are sent to the parity design's review |
| Round mode changes conversational dynamics | opt-in; the lag is stated (≤ one stride); a reported round-vs-sequential comparison; the preregs declare the mode |
| 100-person prompts exceed the 2× input factor | H4-0 re-measures; the 100-person session waits for it; Q-LT-12 cuts days before seeds |
| Rate limits throttle concurrent sessions | `max_parallel_consults` bounded; Q-LT-11 (the account's tier); the lockstep gateway already retries identically below the consult |
| Disk | ≈ 4.5 GB for H4; compressed archive after analysis; `disk-hygiene` |
| The generator becomes a God tool | pure stages (plan / geometry / people / write), each tested; it emits ordinary packs; nothing in the framework knows it exists |
| Realism claims outrun data | every number in a data file with `read` provenance; `status: verify` blocks use |

---

## 13. Operator questions (each with a recommendation)

| ID | Question | Recommendation |
| --- | --- | --- |
| **Q-LT-1** | A new generated world family ("Larkfield", two sizes), or extend Market Town? | **New family.** Market Town stays the 12-person reference and comparison base; the name is a placeholder you may change |
| **Q-LT-2** | Amend `ARC-340`: per-place occupancy (IBC 2021 Table 1004.5 occupant-load factors by default; residential = max(IBC, residents + 4)), with entry refused `place-full`? | **Yes.** No town larger than ~13 people with bodies is possible without it. Real rooms have occupancy limits; the reach bound is a framework artefact |
| **Q-LT-3** | Adults-only residents for now (children and schools recorded as gap G-LT-1)? | **Yes.** No school or guardianship pack exists; a child living an adult's day is less real than none |
| **Q-LT-4** | Town scale: one 5-minute pedestrian shed (≈ 400 × 300 m for 100 people; ≈ 200 × 120 m for 30), houses/flats at San Diego County structure shares? | **Yes.** It keeps walks at 1–5 minutes, as in a real walkable small town |
| **Q-LT-5** | All jobs in town at the ≈ 60 % employment rate, with a work-from-home share from ATUS; no commuting out until a transit pack exists? | **Yes.** Commuting out without travel time would be less real than local jobs |
| ~~Q-LT-6~~ | Withdrawn: the operator ruled on 2026-12-12 that walking at ≈ 1.34 m/s is a world rule in every entry point (`pr-research-parity.md`). This step depends on it (§4.7) | — |
| **Q-LT-7** | Round-snapshot lockstep (deterministic parallel consults, perception up to one stride old), opt-in; and in round mode, may seats share instants so 100 seats keep a 30-s stride? | **Yes to both.** Fallback if shared instants cannot be proven safe: stride 120 with the cap kept (faster, but slower conversation turns) |
| **Q-LT-8** | Build the town generator as `tools/worldgen/town.py`, the base ON-f later extends for onboarding? | **Yes.** One generator, not two |
| **Q-LT-9** | F-LT-4: the tiler's output fails today's town rule. Should a small fix PR (tiler drops `settlement` or declares `kind: none`) be queued for the weekly 100-person memory gate? | **Yes, a separate small PR** (not LT), after checking the weekly run's last result |
| **Q-LT-10** | Implementation model split: LT-c and LT-d on Haiku implementers; LT-a and LT-e on Opus? | **Yes.** The latter two touch determinism and frozen decisions |
| **Q-LT-11** | The Anthropic account's rate-limit tier for Haiku, so 4 concurrent sessions × 8 in flight (≈ 150 requests per minute at peak) are allowed? | **Check before H4;** if Tier 1, run 2 sessions at a time (≈ 2 days of wall time instead of ≈ 1.3) |
| **Q-LT-12** | If the H4-0 pilot projects H4 above US$67.69, cut the 100-person session to 20 days before cutting the 30-person seeds? | **Yes.** Three 30-person seeds give the replication; the 100-person run is exploratory |
| **Q-LT-13** | Scale order: T1 at 30 people × 3 seeds first, T3 embedded as a secondary measure (vote on day 21), then 100 people? | **Yes** (§9); the experiments lane writes the preregs |

---

## 14. Execution contract (draft; completed per PR at freeze)

```text
PROJECT / PR:            Step LT — larger research towns; PRs LT-a … LT-f (this file designs LT-c and LT-d to
                         commit level; LT-a and LT-e get their own short PR designs after Q-LT-2/7;
                         real-speed walking is the dependency PARITY-walk, pr-research-parity.md)
PRIMARY DESIGN DOC:      .structured-coding/plans/research-use/pr-large-towns.md
RELATED / BINDING DOCS:  docs/CORE_CONCEPTS.md, docs/ENGINEERING_RULES.md, docs/ENGINEERING_STANDARDS.md,
                         docs/MODULE_SPEC.md (§4 body:, §4.3 settlement), ARC-340, ARC-341, ARC-281, ARC-383, ARC-58,
                         pr-home-pack.md, pr-lm-daily-life.md, research-plan-social-sim.md §7.H (experiments-2)
IMPLEMENTATION BASE:     origin/main after the operator's rulings; LT-e also after CC-b (#819) and LDL merge
APPROVED SCOPE:          unresolved until freeze
FROZEN INVARIANTS:       unresolved until freeze; proposed: §14.1 below
APPROVED SEQUENCE:       §6
VALIDATION BUDGET:       ordinary tests unrestricted; real-binary runs through with-slot.sh; no paid model call in
                         LT-a … LT-f (source: operator rule "no paid model calls" for this design session; the H4-0
                         pilot belongs to the experiments lane under §7.H's meter)
ENDPOINT AUTHORITY:      implementation + local validation: unresolved (awaits freeze)
                         semantic commits: default authorized after freeze (working rules §14)
                         branch push / PR create-update: authorized for delegated agents' own branches (operator
                         grant 2026-11-27, CLAUDE.md §3.4)
                         CI repair to review readiness: default authorized
                         merge: explicit operator authorization only (the primary may merge code PRs only under
                         CLAUDE.md §3.4's conditions)
POST-MERGE SYNC OWNER:   the primary session owns overall.md and the research plan; each implementation session owns
                         this file's §15 rows for its PR
NORMAL STOP CONDITION:   each PR READY FOR OPERATOR REVIEW — DO NOT MERGE
```

### 14.1 Proposed frozen invariants
- **I-LT-1:** No kernel change. No change to Market Town, Social Café or Lakeside content, nor to their fingerprints and
  goldens.
- **I-LT-2:** Larkfield's system list equals Market Town's.
- **I-LT-3:** Every generated number traces to a cited table cell. No hand-tuned constant in the generator.
- **I-LT-4:** No persona carries knowledge of another person or event, nor a direction. Relationships start at zero
  except housemates.
- **I-LT-5:** The headless run is deterministic: same pack, seed, flags and answers give the same history, in every mode.
- **I-LT-6:** This step's new behaviours are opt-in or invisible to existing worlds (`--lockstep round`; occupancy
  derived ≥ reach in every bundled world). Defaults reproduce today's outputs, except where the parity design's world
  walking rule changes them, which that design owns and re-baselines.
- **I-LT-7:** `bodies` alone owns admission and placement. `movement` gains no new writer.

---

## 15. Ledger (live)

### 15.1 Evidence
- 2026-12-12, design session. Measurements §3.1 (macOS, release `b5d99a758`, `with-slot.sh`). Scratch files:
  `/Users/yuema137/mineworld-worktrees/design-large-towns-meas/{mt3,t30,t100,L30,L100,mt30}.{out,err}` and the tiled
  packs `town-30`, `town-100` (tile, `--drop settlement`, `settlement: {kind: none}`).

### 15.2 Gaps raised (not patched around)
- **G-LT-1:** no children, schools or guardianship (owner: a future pack).
- **G-LT-2:** no partnership institution (couples are housemates with initial familiarity; owner: the social-framework
  Relation/Commitment work).
- **G-LT-3:** weekday shifts, if `employment` lacks them (settled at LT-c C0).
- **G-LT-4:** no transit, so no commuting out (owner: a future `lines` pack).
- **F-LT-4:** the tiler is broken against the town rule (Q-LT-9).

### 15.3 Deviations
None yet.
