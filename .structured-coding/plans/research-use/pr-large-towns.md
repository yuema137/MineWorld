# Step LT: larger research towns with 30 and 100 residents

## DESIGN FROZEN

**Design revision:** r4. That is r3 (head `8db9a37ce`), which the red team passed in its re-review
(`_reviews/827-20261212.md`: "Verdict: PASS … One nit remains, N5"), with N5 folded into §4.8 rule 5 and I-LT-9. The
r1 → r3 history is below.

**Approved by / evidence:** the operator, 2026-12-13, relayed by the coordinator: "全部照建议并定稿" ("everything as
recommended, and finalise"). Every question of §13 was answered as recommended:

| Question | Ruling |
| --- | --- |
| Q-LT-1 | A new generated world family, "Larkfield" (a placeholder name), in two sizes. Market Town stays unchanged |
| Q-LT-2 | Amend `ARC-340`: per-place occupancy from IBC 2021 Table 1004.5 by default. Residential occupancy is max(IBC, residents + 4). Entry to a full place is refused `place-full`. Residents are always admitted to their own home, and an unmapped role tag gets no limit |
| Q-LT-3 | Adults-only residents. Children and schools are gap G-LT-1 |
| Q-LT-4 | One 5-minute pedestrian shed. Houses and flats follow San Diego County structure shares |
| Q-LT-5 | All jobs in town at ≈ 60 % employment, with an ATUS work-from-home share. No commuting out until a transit pack exists |
| Q-LT-6 | Withdrawn in r2. Walking at real speed is the parity design's world rule (operator, 2026-12-12) |
| Q-LT-7 | Round-snapshot lockstep, opt-in. Shared instants are allowed in round mode. If they cannot be proven safe, the fallback is stride 120 with the cap kept |
| Q-LT-8 | `tools/worldgen/town.py` is the generator ON-f later extends |
| Q-LT-9 | A separate small PR fixes the tiler, or the weekly gate's use of it, against the town rule (F-LT-4) |
| Q-LT-10 | LT-c and LT-d go to Haiku implementers. LT-a, LT-e and LT-s go to Opus |
| Q-LT-11 | Check the account's Haiku rate-limit tier before H4. On Tier 1, run 2 sessions at a time |
| Q-LT-12 | The 100-person session defaults to 20 days, with the §8.5 ladder below that. It returns to 30 days only on measured cost and with ≈ US$18 moved from H6 |
| Q-LT-13 | T1 at 30 people × 3 seeds first, with T3 embedded. Then 100 people |
| Q-LT-14 | **The own-home or invited-sleep world rule comes first** (LT-s, its own short design, before H4). Gate P-10 stays |
| Q-LT-15 | HR-1.5's measured cache-hit rate decides which Haiku lines survive, by §7.H's bottom-up rule |

**Implementation base:** `origin/main` at each PR's start, with the prerequisites of §6 and §14 merged. Each
implementation session records the exact commit in its handoff.

**Execution contract:** §14.

**Lifecycle:** FROZEN.
- **Frozen:** scope (§1, §6), the decisions D-LT-1 … D-LT-8 (§4), the invariants (§14.1), the gates and their bounds
  (§7.5), the tests and mutants (§10), and the cost envelope (§8).
- **Writable:** progress, evidence and bounded discoveries, in §15.
- LT-a, LT-e and LT-s each get a short PR design that implements the frozen decision. That design is reviewed and
  frozen before its implementation session.

**Revision r4 (2026-12-13):**
- the operator's freeze;
- N5: retried timeouts are charged to the Haiku meter at their bounded estimate;
- LT-s added to the PR order;
- the execution contract filled.

**Effort:** `research-use`. This is one combined step document. It covers six implementation PRs (§6): LT-s, LT-a and
LT-c … LT-f. LT-b was withdrawn in r2. LT-s, the own-home or invited-sleep rule, was added at the freeze under Q-LT-14
and gets its own short design.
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
- LT-e's round length follows the parity design's consult cadence.

**Revision r3 (2026-12-12),** on the red-team review `_reviews/827-20261212.md` (FAIL: B1–B3, M1–M4). Every finding is
folded in:
- **B1:** §8 is re-derived from #826's measured Haiku token counts, both cached and uncached. It shows the combined
  budget against US$190 (§8.4), and restates the H4-0 check and the Q-LT-12 ladder (§8.5).
- **B2:** §4.8 rules 2 and 4–7 cover:
  - uncounted transport retries that never fall back;
  - re-ask situations (padding on T_n, refusal on the newest situation);
  - canonical file order;
  - gates P-6 (file identity) and P-6b (injected failures).
- **B3:** a seeded per-round dispatch permutation π_n (rule 3) and gate P-9.
- **M1:** pre-registration rules (rule 9).
- **M2:** resident admission and the default for unmapped role tags (§4.4), gate P-11.
- **M3:** F-LT-6, gate P-10 and Q-LT-14.
- **M4:** §9.
- **Wall time** is relied on only at Haiku's measured latency (§7.3).
- New mutants M-14 … M-21.

**Authority.** This file is the only authority for this work. It resolves the experiments plan's gaps **G-28** (no 30–100-person world content) and **G-29** (lockstep wall time). Those are the gap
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
   perceived up to the round's start. The model calls fly concurrently, and the acts are dispatched in a seeded per-round
   permutation, π_n from (seed, round). Transport failures are retried uncounted and never fall back, and files are
   written in a canonical order. History, and the cassette and log files, stay a function of pack, seed, code and
   answers, and the cassette replays them.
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
r3 re-derives the cost from #826's measured Haiku token counts: 1.75× luna's input and ≈ 109 output tokens.
- **Per LM person-day:**
  - US$0.0107 at 30 people and US$0.0179 at 100 people, cached;
  - US$0.0137 and US$0.0209, uncached;
  - all at 31.6 calls per seat-day.
- **The full H4 line** (30 × 30 × 3 + 100 × 30 × 1) costs **US$82–88 cached, US$100–106 uncached**. That is **above**
  §7.H's US$67.69 allocation.
- **Fallback ladder** (Q-LT-12): cut the 100-person session to 20 days, which costs US$64.6 cached at 31.6 calls and
  fits the allocation.
- **Combined Haiku budget** against the US$190 stop: #826's replication arm (US$49.3 cached / 66.6 uncached) plus the
  full H4 line comes to US$132–137 cached and US$166–172 uncached.
- H4-0's ±25 % check is made against the corrected cached figure.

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
3. The scale gates P-1 … P-11 (with P-6b) (§7.5) pass on the operator's Mac.
4. A scripted-model lockstep run in round mode reproduces its fact log, journal, cassette and logs byte for byte. This
   must hold under shuffled completion order, under injected transport failures, and under cassette replay (§10.4).
5. Haiku pilot H4-0, 30 people × 2 days × 1 seed (US$0.64 cached, US$0.82 uncached), lands within ±25 % of the
   corrected cached cost, US$0.0107 per seat-day (§8.5). Then the H4 sessions are cleared to run on the §8.5 ladder.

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
  The rule controller goes to its own `home` (routine), and LDL makes LM seats go home. But nothing in the world forbids a
  stranger's bed. That is a realism defect, and it opens at exactly the scale this design creates (red team M3).
  Two measures:
  - **(i) Gate before H4.** P-10 counts sleeps outside one's own home (`slept_away`):
    - 0 tolerated in rule runs;
    - ≤ 2 % of LM person-nights in H4-0, else no H4.
    - Every H4 session reports it. A session above 2 % is INVALID under the normal-life rule.
  - **(ii) A world rule.** Sleep in a `residential` place is accepted only in one's own home (`home_of`), or as a guest a
    resident has invited. This is the home pack's deferred A-7, owned by `sleep` reading `home`'s read API, and it belongs
    with the LDL and sleep owners as its own small design. Q-LT-14 asks whether to build it before H4. The recommendation
    is yes: a refusal the world gives beats a flag the analysis counts.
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
     | **A role tag that maps to no IBC use** | **none (reach): no limit, never an accidental refusal** (M2). `validate` lists such places so the author can map them |

   - A building code's occupant load is an egress-design maximum. Using it as the most people a room admits is the
     closest published real-world bound.
   - A residential load (a 75 m² flat → 4 occupants) is low for a dinner party. For residential places the default is
     therefore **max(IBC load, residents + 4)**, so a household can have guests. The 4 is the IBC's figure for a
     residential room of 75 m²; LT-a's design settles the rule's final form, and Q-LT-2 asks the operator.
2. **Capacity check:** `needed = 4·(min(reach, occupancy + residents) − 1) + 1`, where `residents` is the place's
   residents (`home::residents_of`; 0 for a non-home). Since `occupancy ≤ reach` for any real room, a big town no longer
   forces big rooms, and the floor still holds everyone rule 3 can admit.
3. **Admission:** an entry through a passage into a place that holds `occupancy` people is refused **`place-full`**, a
   `bodies` rejection code like `bodies-capacity`.
   - **A resident is always admitted to their own home, whatever the count (M2).** Guests can fill a home. Its own
     residents are never refused at their own door.
   - `bodies` reads the residency through `home`'s public read API (`home_of`), read-only. It writes nothing in `home`.
     The dependency is `bodies` → `home`'s read API, one way; `home` depends on nothing. LT-a's design records the
     dependency and checks that no cycle appears. The check is in the one function the dispatch and the offer share, so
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
| (e) **Round-snapshot**: all external seats due in round *n* decide on what they perceived through the round's start T_n; calls run concurrently; acts are dispatched in a seeded per-round permutation | deterministic and replayable, with a declared perception lag ≤ one stride | see §7.3 | **adopt as an opt-in mode** |

**Round-snapshot rules (the contract LT-e implements; r3 adds rules 3–6 and 9 after the red team's B2, B3 and M1):**

1. **Round frame.** At T_n the host sends one `round` frame. It lists every external seat whose instant falls in
   `[T_n, T_n + stride)`, each with its perceived facts through T_n and its observation at T_n.

2. **Phase A, in parallel, on the T_n snapshot.**
   - The child runs each due seat's ingestion, triggers and model calls, concurrently, bounded by
     `max_parallel_consults` (cognition config, default 8, ≤ the account's rate limit).
   - This includes every re-ask that needs no new world fact: a padding or format re-ask (#812/#820) is the same
     question corrected, so it is made in phase A on the **T_n situation**.
   - The child answers `decided` only after every due seat's phase-A calls have returned. Completion order cannot reach
     the world.

3. **Dispatch order: a seeded permutation per round (B3).**
   - The order in which the round's seats act is a permutation π_n of the due seats.
   - π_n is drawn from a PRNG keyed only by (run seed, round index n): SplitMix64 over `seed ⊕ n` driving a
     Fisher–Yates shuffle. It is deterministic and replayable.
   - It draws from no controller's random stream, so no rule seat's decision changes.
   - Instants:
     - when there are fewer due seats than seconds in the stride, the seat at position p acts at `T_n + 1 + p`;
     - otherwise they share instants and act in π_n order.
   - Why: with a fixed roster order, the earlier roster seat would win every contest in every round (the last item, a
     sit point, a conversation partner, a place under its occupancy limit). That is a systematic first-mover advantage,
     and it confounds any measure correlated with roster position, because the generator writes the roster by household
     and workplace.
   - Gate P-9 reports first-mover wins by roster position (§7.5).
   - Sequential mode keeps its existing fixed offsets (`ARC-341`). P-9 reports the same table for it, so the existing
     bias is visible too.

4. **Phase B, sequential, at each seat's instant.**
   - For each seat in π_n order, at its instant t, the host sends `act`, and the child submits that seat's decided
     requests (≤ 4) through the unchanged one authority path.
   - **A refusal re-ask** is a consult's follow-up after the world refused an act. It is made at t, sequentially, and it
     sees the **newest situation at t**: the world after every act dispatched before it in π_n. This is today's semantic
     retry, which refreshes from `deps.newest()` (`consult.py` l.323, l.366).
   - It is deterministic because the world at t is a function of the T_n snapshot, π_n and the earlier seats' decided
     acts.
   - Measured, follow-ups are 13 of 201 calls (6.5 %) in CC-b Gate 1. With padding re-asks moved to phase A, phase B
     keeps only the refusal re-asks.
   - A test fixes both choices: a padding re-ask's request equals the first request plus the correction, and a refusal
     re-ask's request contains a fact dispatched earlier in the same round.

5. **Transport failures never decide anything (B2, option a).**
   - In round mode a transport failure is retried with the identical request below the consult. That covers HTTP 429,
     5xx, a timeout, a connection error, or any `BackendFailure` that carries no completion.
   - The retry uses exponential backoff with jitter, which is wall time only.
   - A retry **does not count** toward `max_calls`, any call or token budget, or the world-day ceilings. It never ends a
     consult `fell_back`.
   - **The spend meter is the exception (red team N5).** A timed-out attempt may have been processed and billed by the
     provider even though no response arrived. Each retried timeout is therefore charged to the Haiku meter at its
     bounded estimate, request estimate plus `max_output_tokens` (#826 D-H-7). This keeps the US$190 stop from being
     undercounted during an outage storm.
     - A 429 or a 5xx returned before processing is charged nothing.
     - The meter is cost bookkeeping, not a world-facing budget, so it never changes a decision.
     - P-6b checks that the meter total equals billed usage plus one bounded estimate per retried timeout.
   - Retries stop only on success, or after `transport_patience_s` of wall time (default 1 800 s). After that the child
     reports `fatal`, and the run stops with a resumable save, as `ARC-383` already does for a model that stays
     unavailable. It never falls back.
   - Outcomes that *are* answers are recorded in the cassette and replayed like any answer (D-H-5 of #826): a `refused`
     or `length` completion, or a schema-invalid answer.
   - Hence no wall-clock event (rate limiting, a provider outage) reaches the history. Gate P-6b proves it.

6. **Files in a canonical order (B2).**
   - Within a round, every record the child writes is buffered and appended after the round's last `act`, sorted by
     (phase A before phase B, roster index, call ordinal within the seat). That covers cassette entries in `record`
     mode, decision-log and controller-log rows, and `lockstep.json` updates.
   - The records are therefore byte-reproducible, not only the facts.
   - The only wall-clock fields are the cassette's `meta.recorded_at` and `meta.latency_ms`. P-6 compares the files
     with exactly those two fields masked. Any other difference fails.
   - A crash before the append loses only that round's buffered records. The round then re-runs on resume (rule 7), so
     nothing is half-written.

7. **Resume.**
   - The resumable unit is the round. Before the first `act`, the round's decided acts and π_n are written to
     `<store>/round.lockstep.json`.
   - A run killed between `decided` and the last `act` resumes by re-dispatching from the stored decisions, never by
     re-asking the model.
   - A run killed before `decided` re-runs phase A. In `record` mode the cassette then contains each first call once,
     because the buffered records of an unfinished round were never appended.
   - A mismatch is refused by name, as today.

8. **Version and seat cap.**
   - The frames bump `LOCKSTEP_VERSION`. `--lockstep round|sequential` defaults to `sequential`, so every existing run is
     unchanged. Larkfield H4 sessions use `round`.
   - Under the parity design, walking no longer rides the consult stride. The stride is then only the consult lattice,
     set by the parity design's ATUS-derived consult rates per world hour, and LT-e's PR design takes the round length
     from it. The figures below assume today's 30-s lattice.
   - In round mode, decisions do not depend on the instant inside the round, so the `ARC-341` seat cap (seats < stride)
     can be lifted **for round mode only**: seats share instants in π_n order when N ≥ stride.
   - This lets 100 LM seats keep a 30-second stride instead of ≥ 101 s. A 101-s stride would slow conversation turns and
     invalidate the 30-s calibration of CC-a/CC-b and LDL.
   - LT-e's design must re-prove resume over shared instants. If it cannot, the fallback is stride 120 with the cap kept.

9. **What the semantics cost, and how the preregs handle it (M1).**
   - A seat decides on perception up to one stride old: ≤ 30 s at stride 30. In sequential mode, B perceives A's line if
     A acted earlier in the same stride. In round mode, B perceives it next round. This adds up to one stride per
     conversational turn, and a delay of up to one stride per hop in diffusion.
   - Human turn-taking is sub-second (Levinson 2016), so both modes are coarser than life.
   - **Pre-registered rules** (each H4/H8 prereg states them):
     - **(a)** No contrast ever mixes round-mode and sequential-mode sessions. Every arm of a contrast runs in one mode.
     - **(b)** The 12-person sequential results (experiments-1/-2, H3) and the H4 round-mode results are compared
       **descriptively only**, with the mode named beside every figure, never in a test.
     - **(c)** The measures the lag can move:
       - reply latency;
       - lines per conversation and conversation duration;
       - turn counts;
       - the loop share (LS-1);
       - time to first contact;
       - diffusion hop time and reach by a deadline (T2);
       - first-mover outcomes (who gets the last item, a sit point, a place under its limit).
     - Measures the lag is not expected to move, because their scale is ≥ 100× one stride:
       - tie strength and network structure over days (T1);
       - vote outcomes (T3);
       - daily time shares (the normal-life check).

       The comparison below tests this expectation.
   - LT-e's acceptance compares round and sequential mode:
     - on the scripted baselines, where they are identical by construction, because a rule seat makes no model call;
     - on a 6-seat Haiku replay pair, for every measure in (c), as a reported, not gated, difference.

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
| **LT-s** own-home sleep rule | `sleep`: sleep in a `residential` place is accepted only in one's own home (`home_of`) or as a resident's invited guest; the home pack's A-7; `sleep` → `home` read API, one way | Q-LT-14 (ruled yes, 2026-12-13); LDL merged | S–M | **its own short design first** (with the LDL and sleep owners); not designed here |
| **LT-f** scale gates | `tests/` scale scripts for P-1 … P-11 (with P-6b), the weekly workflow entry, evidence | LT-a, LT-c, LT-d, LT-e, LT-s, PARITY-walk | S–M | gates fixed here (§7.5) |

**Order (frozen 2026-12-13):**
1. **LT-s's short design and LT-a's short design** are written first, in parallel. Q-LT-14 rules that the
   own-home/invited-sleep world rule comes first. LT-s's implementation follows LDL's merge.
2. **LT-a** (occupancy), in parallel with the parity design's walking rule, which that design owns.
3. **LT-c → LT-d.** LT-c's C0–C4 need only LT-a. C5 needs PARITY-walk and LT-s merged, so that its normal-life check
   includes the world-enforced sleep rule.
4. **LT-e**: its short design, then its implementation. It runs in parallel with 2–3, once CC-b and LDL have merged and
   the parity design's consult cadence is frozen.
5. **LT-f** last: gates P-1 … P-11 with P-6b.
6. Then the paid H4-0 pilot (experiments lane, under §7.H's meter), then H4 on §8.5's ladder.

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

**Inputs.**
- The figures use today's 30-s lattice and calls per seat-day. LT-e re-derives this table from the parity design's
  consult rates per world hour once that design freezes.
- Calls per LM seat-day: 31.6 (LDL projection) to 33.5 (CC-b Gate 1); upper bound 41.3.
- **Latency L per call.**
  - Haiku's latency has not been measured: #826's smoke check reports usage and cost, not time.
  - **The wall-time plan is relied on only with Haiku's latency** as the Haiku re-estimate session measures it (#826
    HR-1.5: 6 workers × 2 days, seed 201). It is taken from the cassette's `meta.latency_ms`, median and p90.
  - Until then the table is given at two values:
    - L = 1.0 s, a working assumption for ~3 k input / ~110 output tokens with thinking off;
    - L = 1.7 s, luna measured: CC-b Gate 1, 349 s for 201 calls in series.
  - **Wall time is linear in L,** so every cell below rescales by L_Haiku ÷ L.

**Wall time per run.**
- Sequential: calls × L.
- Round mode: (R + F) × L per world day, where R is the number of rounds with ≥ 1 phase-A call and F the phase-B
  refusal re-asks.
  - With calls spread at rate λ per round (Poisson), R = rounds/day × (1 − e^(−λ)). λ = calls per day ÷ rounds per
    day, and rounds per day = 86 400 ÷ stride.
  - F is bounded by Gate 1's 6.5 % follow-up share. All 13 of those were padding re-asks, which r3 moves to phase A, so
    this bound is conservative.
- Transport retries (rule 5) add wall time and are unmeasured. P-6b and H4-0 report them.

| Run | Stride | λ | R + F per world day | Round mode, 30 days, L = 1.0 / 1.7 s | Sequential, 30 days, L = 1.0 / 1.7 s | Gain |
| --- | --- | --- | --- | --- | --- | --- |
| 30 people | 30 | 0.33 | 806 + 62 = 868 | 7.2 h / 12.3 h | 7.9 h / 13.4 h | 1.09× |
| 100 people | 30 (shared instants) | 1.10 | 1 919 + 205 = 2 124 | 17.7 h / 30.1 h | 26.3 h / 44.8 h | 1.49× |
| 100 people | 120 (cap kept) | 4.39 | 711 + 205 = 916 | 7.6 h / 13.0 h | 26.3 h / 44.8 h | 3.4× |

**Notes on the table.**
- The Poisson figure is a floor on the gain. Real calls cluster at routine boundaries (07:00, 12:00, 18:00 meals and
  arrivals), which raises λ in those rounds and lowers R. LT-e's acceptance measures the real clustering by replaying a
  recorded cassette with injected latency (free).
- **The honest conclusion: within-run parallelism alone does not make a 100-seat run fast at a 30-s stride.** The calls
  are spread thin over world time. What helps, in order:
  1. **Across-run parallelism (D-LT-8 a).** H4's 3 × 30-person seeds and the 100-person session run as 4 concurrent
     processes.
     - Wall ≈ the longest session: 17.7–30.1 h. The sequential sum would be 3 × 13.4 + 44.8 = 85 h at 1.7 s.
     - Rate limit needed: 4 processes × ≤ 8 in flight, ≤ ~150 requests per minute at peak. Q-LT-11 asks the account's
       tier.
  2. **Round mode at 100 people:** 1.5–3.4×, depending on the stride choice in Q-LT-7.
  3. **Latency:** Haiku's own (above). #826's prompt caching may cut time to first token for the cached prefix.
     Unmeasured; not assumed.
- **Planning wall times** (to be rescaled by HR-1.5's L):
  - 30 people × 30 days: 7–12 h per session; 3 seeds concurrently, the same.
  - 100 people × 30 days: 18–30 h in round mode at stride 30; 8–13 h at stride 120; 26–45 h sequential.
  - All of H4 run concurrently: **≈ 0.75–1.3 days**.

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
| P-3 | Larkfield-100, all 100 seats `lm` on the **scripted** backend with injected latency at Haiku's measured median (1.7 s until HR-1.5 reports), round mode, 2 days | completes; cognition RSS ≤ 4 GB; wall within ±20 % of the §7.3 model for 2 days |
| P-4 | consult preparation time per call (memory retrieval plus prompt build) at day 30 of a scripted 100-seat run | p95 ≤ 250 ms (≤ 15 % of a model call) |
| P-5 | save plus homes plus cassette on disk after P-1/P-3, extrapolated to 30 days | ≤ 5 GB per 100-person session |
| P-6 | determinism: the P-3 run twice with shuffled completion order (randomized injected latency) | fact log and journal byte-identical; **the cassette, decision log, controller log and every `lockstep.json` byte-identical with only `meta.recorded_at` and `meta.latency_ms` masked** (rule 6) |
| P-6b | transport failures: the P-3 run twice with randomized injected HTTP 429 and 5xx responses and timeouts (≥ 10 % of attempts, a different failure seed each run), then replayed from its cassette | facts, journal, cassette and logs byte-identical across both runs and the replay (masking as P-6); zero consults `fell_back`; the retries counted in the controller log but in no budget |
| P-7 | replay: P-3 re-run from its cassette in `replay` mode | identical fact log; no backend call |
| P-8 | normal life: P-1's run through `daylife.py` plus §10.2 | ≥ 95 % of person-days normal |
| P-9 | roster fairness: over P-3 (round mode) and the same run in sequential mode, every contested outcome (a `place-full` refusal, a taken sit point, an out-of-stock purchase, a busy talk target) tabulated by the winner's roster decile and, in round mode, by its position in π_n | **reported** for both modes; in round mode a χ² test of wins across roster deciles gives p ≥ 0.01 (a gate) |
| P-10 | sleep location: in P-1 and P-3, sleeps outside one's own home (`slept_away`) | 0 in the rule run; reported for P-3; in H4-0 ≤ 2 % of LM person-nights (a gate on H4). **2026-12-29 (operator, 19b):** only nights the person chose; whoever fell asleep because they could not stay awake is counted by itself and not against the gate |
| P-11 | resident admission: a scripted test fills a home to its occupancy with guests, then walks a resident home | the resident is admitted, the next guest is refused `place-full`, and the floor holds everyone (no E3 failure) |

Then the paid pilot:
- **H4-0:** Larkfield-30, all LM on Haiku, 2 days, 1 seed: US$0.64 cached, US$0.82 uncached.
- Its cost per seat-day must lie within ±25 % of the corrected cached figure (US$0.0107, band [0.0080, 0.0134]; §8.5).
- It must pass the normal-life, loop-share and P-10 checks.
- It reports Haiku's latency (median, p90), the cache-hit rate and the size factor.
- Only then may H4 run, on §8.5's ladder.

---

## 8. Cost on Haiku (r3: re-derived from #826's measured Haiku token counts; red team B1)

### 8.1 Basis
- **Prices** (operator, §7.H; #826 D-H-6):
  - US$0.10 per M input tokens and US$0.50 per M output tokens;
  - cache reads at 0.1× and cache writes at 1.25× the input rate.
- **Haiku's token counts, measured on identical requests** (#826 §4, calls 8–14; `evidence/haiku-smoke-20261212/results.md`):
  - Haiku counts **1.65–1.9× luna's input tokens**; #826 uses 1.75×.
  - With thinking off, it writes **99–118 output tokens**; r3 uses 109, the midpoint.
- **The 12-person request:**
  - luna's 1 735 input tokens become **3 036** Haiku input tokens;
  - the cached prefix (system block plus schema) is **1 154** tokens, read on 94 % of calls and written on 6% (#826 D-H-10);
  - output is 109.
- **Growth with town size.**
  - Only the volatile part of the request (the situation, the people perceived and recalled) grows with the people
    present and remembered. The cached prefix does not.
  - The total input is scaled by §7.H's size factors, 1.25 at 30 people and 2.0 at 100, and the prefix is held at
    1 154:

    | Size | Total input | Volatile part |
    | --- | --- | --- |
    | 30 people | 3 795 | 2 641 |
    | 100 people | 6 072 | 4 918 |

  - H4-0 and HR-1.5 re-measure the factor.
- **Per-call formulas:**
  - Uncached = input × 0.10 + 109 × 0.50, per M tokens.
  - Cached = volatile × 0.10 + 1 154 × (0.94 × 0.01 + 0.06 × 0.125) + 109 × 0.50, per M tokens.
  - The prefix term is US$0.0000195 per call.
- **Cache-hit caveat.** The 94 % hit rate comes from a 1-day, 6-seat profile with a median gap of 7 s. Over 30 days a
  seat's calls are sparser overnight, and a gap over the 5-minute TTL misses. The two cases below therefore bracket the
  truth.
- **Calls per seat-day:** 31.6 (LDL), 33.5 (CC-b Gate 1), 41.3 (upper bound).

### 8.2 Per call and per LM person-day

| Size | Cost per call, cached / uncached | Per seat-day, 31.6 calls, cached / uncached | 33.5, cached / uncached | 41.3, cached / uncached |
| --- | --- | --- | --- | --- |
| 12 people | US$0.000262 / 0.000358 | US$0.0083 / 0.0113 | US$0.0088 / 0.0120 | US$0.0108 / 0.0148 |
| 30 people | US$0.000338 / 0.000434 | **US$0.0107** / 0.0137 | US$0.0113 / 0.0145 | US$0.0140 / 0.0179 |
| 100 people | US$0.000566 / 0.000662 | **US$0.0179** / 0.0209 | US$0.0190 / 0.0222 | US$0.0234 / 0.0273 |

(#826 itself prices the 12-person call at US$0.000250 cached and US$0.000346 uncached with luna's 84 output tokens.
r3's 109 output tokens add US$0.000012 per call.)

### 8.3 Per study

| Study | Seat-days | Cached, 31.6 | Cached, 33.5 | Uncached, 31.6 | Uncached, 33.5 | Uncached, 41.3 |
| --- | --- | --- | --- | --- | --- | --- |
| 30 p × 30 d × 1 seed | 900 | US$9.61 | US$10.19 | US$12.34 | US$13.09 | US$16.13 |
| 30 p × 30 d × 3 seeds | 2 700 | US$28.84 | US$30.58 | US$37.03 | US$39.26 | US$48.39 |
| 100 p × 30 d × 1 seed | 3 000 | US$53.64 | US$56.86 | US$62.73 | US$66.50 | US$81.98 |
| **H4 as specified** | 5 700 | **US$82.48** | **US$87.44** | **US$99.76** | **US$105.76** | **US$130.37** |
| H4 with the 100-person session at 20 days | 4 700 | **US$64.60** | US$68.49 | US$78.85 | US$83.59 | US$103.05 |
| H4-0 pilot (30 p × 2 d) | 60 | US$0.64 | US$0.68 | US$0.82 | US$0.87 | US$1.08 |

**H4 as specified does not fit §7.H's US$67.69 allocation in any case.** It is US$15–20 over cached and US$32–38 over
uncached. With the 100-person session at 20 days it fits, cached at 31.6 calls (US$64.60).

### 8.4 The combined Haiku budget against the US$190 stop
§7.H's other lines (H5, H6, H7) were priced at US$0.00722 per seat-day. They are rescaled here by the corrected 12-person
rate at 33.5 calls: × 1.22 cached (0.0088 ÷ 0.00722), × 1.66 uncached (0.0120 ÷ 0.00722). H8 is a fixed allocation.

| Line | Cached | Uncached |
| --- | --- | --- |
| #826 replication arm (HR-1: T1/T2/T3/T6 twins at n = 7, re-estimate, certification, exploration) | 49.3 | 66.6 |
| H4, 100-person session at 20 days (31.6 calls) | 64.6 | 78.9 |
| **Subtotal** | **113.9** | **145.5** |
| H5 power (14.32 rescaled) | 17.5 | 23.8 |
| H7 sensitivity (5.59 rescaled) | 6.8 | 9.3 |
| H8 follow-up of an H4 phenomenon | 23.0 | 23.0 |
| H6 T6 power (17.79 rescaled) | 21.7 | 29.5 |
| **Total of all lines** | **182.9** | **231.1** |
| Left for the reserve under US$190 | 7.1 | −41.1 |

What the table says:
- **Cached,** everything fits with a thin reserve. With H4 as specified (30 days at 100 people), the total is US$200.8,
  over the stop: H6 must go, and the reserve is then ≈ US$11.
- **Uncached,** the budget cannot hold everything. §7.H's re-ranking rule cuts from the bottom:
  - H6, then H7;
  - that leaves US$190 − (145.5 + 23.8 + 23.0) = −2.3. So H8 also shrinks to ≈ US$20, or H5 is trimmed.
- The caching behaviour HR-1.5 measures therefore decides which lines survive. Nothing in H4 runs before that
  measurement.

### 8.5 The pilot check and the fallback ladder (restated against the corrected figures)
- **H4-0's check.** The measured Haiku cost per LM seat-day of the 30-person pilot must lie within ±25 % of the
  corrected cached figure, US$0.0107, i.e. within **[US$0.0080, US$0.0134]**.
  - Above the band: the uncached case or worse; the ladder below applies.
  - Below the band: money is freed, and it goes to H4 seeds per §7.H's re-ranking.
  - The pilot also reports the measured cache-hit rate, the size factor (input tokens versus 12 people) and the
    latency.
- **The ladder (Q-LT-12),** applied in order until the projected H4 fits its allocation, based on H4-0's measured rate:
  1. The 100-person session runs 20 days, not 30. This is the planned default: US$64.60 cached.
  2. The 100-person session runs 14 days: US$25.0 for that session cached (H4 US$53.9), US$29.3 uncached (H4
     US$66.3, which fits even uncached).
  3. The 30-person seeds drop from 3 to 2.
- **Going the other way.** The 100-person session returns to 30 days only if HR-1.5 and H4-0 measure at or below the
  cached planning figure, **and** the operator moves ≈ US$18 from H6 (the lowest-ranked line).

## 9. Which experiments scale first

**Recommendation:**
1. **T1 (relation networks) at 30 people, 3 seeds × 30 days**, as H4a.
   - 30 people give 435 dyads against the 12-person world's 66 (6.6×), so the partner-percentile and network measures
     (degree distribution, clustering, triadic closure, which experiments-1 found absent at 12) finally have room.
   - 30 days is one relationship half-life (30 d) of the T1 world.
   - T1 is passive measurement, so it needs no extra mechanism.
   - **Coworkers start as strangers, by design (red team M4).** Every relationship except between housemates starts at
     zero, because the town is newly formed. T1's prereg must state this as a pre-registered modelling choice. Its
     results are about tie formation in a new town, and must not be read as ties among long-standing coworkers or
     neighbours.
   - **Mode (M1).** H4 sessions run in round mode, and §4.8 rule 9's pre-registered rules apply. No contrast mixes modes,
     and the 12-person comparison is descriptive only, with the mode named.
2. **T3 (vote)** embedded in the same H4a sessions as a secondary, pre-registered measure.
   - A GOV-a Provision vote (lateness fines) is held on day 21 among the employed residents (18 voters at 30 people).
     The ballot is announced through the notices inbox on day 14, an in-world channel (`realism-first`).
   - The vote is late enough that T1's network forms first. T1's primary measure is read on days 1–13, before the day-14
     announcement can influence ties.
   - The experiments lane's prereg owns the exact days.
3. **The 100-person session (H4b)** runs after H4a passes its checks. It runs for 20 days by default (§8.5, Q-LT-12),
   with T1 and T3 run the same way at 100 people: 60 employed voters, 4 950 dyads. In 20 days the vote moves earlier,
   and the prereg owns the days. Its question for T1 is whether network structure differs at town scale (communities by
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
- **Resident admission (M2):** P-11. A home full of guests still admits its residents. A place whose role tag maps to
  no IBC use has no limit, and is listed by `validate`.
- **Sleep location (M3):** P-10. `slept_away` is counted; it is gated in rule runs and in H4-0.

### 10.4 Lockstep determinism (LT-e)
- Round mode with the scripted backend and randomized latency: the fact log, the journal, the cassette, the decision and
  controller logs, and `lockstep.json` are byte-identical across 3 runs. Only `meta.recorded_at` and `meta.latency_ms`
  are masked (P-6).
- Randomized injected 429, 5xx and timeouts: the same identity holds across 2 runs and a replay, with no fallback (P-6b).
- π_n is a function of (seed, n) alone: the same across runs, different across rounds, and unchanged when completion
  order or failures change.
- Re-ask situations: a padding re-ask's request equals the first request plus the correction (the T_n situation). A
  refusal re-ask's request contains a fact dispatched earlier in the same round (the newest situation at t).
- Roster fairness (P-9).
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
| M-14 | LT-e: a transport failure counts toward `max_calls` and ends the consult `fell_back` | P-6b (zero fallbacks; facts differ across the two failure seeds) |
| M-15 | LT-e: cassette and log records appended in completion order | P-6 file identity |
| M-16 | LT-e: dispatch in fixed roster order (π_n = identity) | P-9 χ² across roster deciles; the π_n test |
| M-17 | LT-e: π_n drawn from the controllers' random stream | rule-seat decisions change against sequential mode; the π_n independence test |
| M-18 | LT-e: a padding re-ask refreshes to the newest situation | the re-ask situation test |
| M-19 | LT-a: residents counted against occupancy at their own door | P-11 |
| M-20 | LT-a: an unmapped role tag defaults to occupancy 0 or 1 | the unmapped-tag test (no refusal; listed by `validate`) |
| M-21 | Analysis: a contrast mixes round and sequential sessions | the prereg checker (each contrast's sessions carry one `lockstep` mode in their manifest) |

---

## 11. Test ownership (test rules §26)

| Failure class | Owner |
| --- | --- |
| Format, types, lint | ruff, pyright strict (Python); `cargo fmt`, `clippy -D warnings` (LT-a, LT-e Rust) |
| Allocation, plan invariants, refusals | Unit tests in `tools/worldgen/tests` |
| Pack loads, routes exist, normal life | Real-binary tests (`real_binary`, `slow`), through `with-slot.sh` locally; CI impact-selected |
| Occupancy, walking cadence, round determinism | Integration tests in the owning crates (`systems/bodies/tests`, `tools/cli/tests`) and `cognition/lm-controller/tests` with the scripted backend |
| Scale (P-1 … P-11 (with P-6b)) | LT-f scripts, run on the operator's Mac; recorded evidence; the weekly workflow thereafter |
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
| Rate limits throttle concurrent sessions | `max_parallel_consults` bounded; Q-LT-11 (the account's tier); in round mode transport retries are uncounted and never fall back (rule 5), so throttling costs wall time, never history; P-6b |
| H4 exceeds its allocation (B1) | the 100-person session defaults to 20 days; the §8.5 ladder; HR-1.5 and H4-0 re-measure before any H4 money is spent |
| Disk | ≈ 4.5 GB for H4; compressed archive after analysis; `disk-hygiene` |
| The generator becomes a God tool | pure stages (plan / geometry / people / write), each tested; it emits ordinary packs; nothing in the framework knows it exists |
| Realism claims outrun data | every number in a data file with `read` provenance; `status: verify` blocks use |

---

## 13. Operator questions (each with a recommendation; all ruled as recommended on 2026-12-13, see the header)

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
| **Q-LT-12** | r3, corrected by #826's Haiku token counts. H4 as specified costs US$82–88 cached and US$100–106 uncached, above its US$67.69 allocation. Plan H4 with the 100-person session at **20 days** (US$64.6 cached), with the §8.5 ladder below that (14 days, then 2 seeds of 30)? Return to 30 days only if HR-1.5 and H4-0 measure at or below the cached figure and ≈ US$18 moves from H6? | **Yes.** Three 30-person seeds give the replication, and the 100-person run is exploratory. At 20 days, T1's ties have run two-thirds of one 30-day relationship half-life. In a 20-day session the T3 vote moves earlier (for example, announced on day 7, voted on day 14), and the prereg owns the days |
| **Q-LT-14** | M3: add a world rule that one sleeps only in one's own home or as an invited guest (`sleep` reading `home`, the home pack's A-7), before H4, as its own small design with the LDL and sleep owners? Gate P-10 holds in the meantime | **Yes.** In a 51-home town a stranger's bed is a realism defect the world should refuse, not one the analysis counts |
| **Q-LT-15** | Combined Haiku budget (§8.4): cached, all lines fit US$190 with a ≈ US$7 reserve; uncached, H6 and H7 are cut and H8 shrinks. Accept that HR-1.5's measured cache-hit rate decides which lines survive, by §7.H's bottom-up rule? | **Yes.** It is §7.H's own rule, applied to the corrected figures |
| **Q-LT-13** | Scale order: T1 at 30 people × 3 seeds first, T3 embedded as a secondary measure (vote on day 21), then 100 people? | **Yes** (§9); the experiments lane writes the preregs |

---

## 14. Execution contract (filled at freeze, 2026-12-13)

```text
PROJECT / PR:            Step LT — larger research towns. PRs, in the frozen order of §6: LT-s, LT-a, LT-c, LT-d,
                         LT-e, LT-f. LT-c and LT-d are designed here to commit level. LT-a, LT-e and LT-s each start
                         from a short PR design of their own, which implements the decision frozen here (§4.4, §4.8,
                         F-LT-6 / Q-LT-14), is reviewed, and is frozen before its implementation session. Real-speed
                         walking is the external dependency PARITY-walk (pr-research-parity.md).
PRIMARY DESIGN DOC:      .structured-coding/plans/research-use/pr-large-towns.md (this file); for LT-a, LT-e and
                         LT-s, their own PR designs, bound by this file's frozen sections
RELATED / BINDING DOCS:  docs/CORE_CONCEPTS.md, docs/ENGINEERING_RULES.md, docs/ENGINEERING_STANDARDS.md,
                         docs/MODULE_SPEC.md (§4 body:, §4.3 settlement), docs/REUSE_POLICY.md, ARC-340, ARC-341,
                         ARC-281, ARC-383, ARC-58, pr-home-pack.md, pr-lm-daily-life.md, pr-haiku-backend.md (#826),
                         pr-research-parity.md, research-plan-social-sim.md §7.H (experiments-2)
IMPLEMENTATION BASE:     origin/main at each PR's start, recorded in its handoff. Prerequisites per §6:
                         LT-a none; LT-c C0–C4 LT-a merged; LT-c C5 and LT-d LT-a, PARITY-walk and LT-s merged;
                         LT-e CC-b (#819) and LDL merged, parity consult cadence frozen; LT-s LDL merged;
                         LT-f all of the above
APPROVED SCOPE:          §1.1–§1.3 and §6. LT-a: bodies occupancy, admission and resident rule (§4.4). LT-c/LT-d: the
                         generator, data tables, Larkfield 30/100 and their far fields (§5, §6.2). LT-e: round-snapshot
                         lockstep, opt-in (§4.8 rules 1–9). LT-s: the own-home/invited-sleep rule (F-LT-6). LT-f: the
                         gates of §7.5. Nothing else; LT-b is withdrawn.
FROZEN INVARIANTS:       §14.1
APPROVED SEQUENCE:       §6 order; LT-c/LT-d commits §6.2; the others per their own frozen PR designs
VALIDATION BUDGET:       ordinary unit/integration/static tests unrestricted; real-binary and scale runs through
                         /Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh, each bounded ≤ ~1 h wall
                         (P-1 ≤ 60 min; P-3 2 world days); no paid model call in any LT PR (source: operator rule
                         for this effort's design and the CLAUDE.md §3.4 spending limits; the H4-0 pilot and H4
                         belong to the experiments lane under §7.H's US$190 Haiku meter, priced per §8)
ENDPOINT AUTHORITY:      implementation + local validation: authorized
                           source: operator freeze 2026-12-13, "全部照建议并定稿", relayed by the coordinator
                         semantic commits: authorized (working rules §14)
                           source: same; default
                         branch push / PR create-update: authorized for each implementer's own feature branch;
                         never force-push, never push main
                           source: operator grant 2026-11-27 (CLAUDE.md §3.4)
                         CI repair to review readiness: authorized
                           source: default; CLAUDE.md §3.4
                         merge: never by the implementation session. The primary merges a code PR only under
                         CLAUDE.md §3.4's conditions (green exact-head CI with relevant tests, red-team PASS, the
                         primary's own review with a planted mutation caught, no frozen scope/spending/release action)
POST-MERGE SYNC OWNER:   the primary session owns overall.md, the research plan and this file's §0/§6 status; each
                         implementation session owns its PR's §15 rows, merge identity, evidence and deviations
NORMAL STOP CONDITION:   each PR READY FOR OPERATOR REVIEW — DO NOT MERGE
STOP CONDITION:          implementation complete + required validation complete (its §7.5 gates where it owns them)
                         + PR opened/updated + impact-selected CI green on the exact final head
MATERIAL-DEVIATION STOP: any change to §14.1, to a frozen decision D-LT-1 … D-LT-8, to a public contract beyond what
                         §4.4/§4.8/F-LT-6 state, or to the cost envelope stops and goes back to the operator
MERGE AUTHORITY:         never without explicit authorization as above
```

### 14.1 Frozen invariants
- **I-LT-1:** No kernel change. No change to Market Town, Social Café or Lakeside content, nor to their fingerprints and
  goldens, except where the parity design's walking rule re-baselines them; that design owns the re-baseline.
- **I-LT-2:** Larkfield's system list equals Market Town's.
- **I-LT-3:** Every generated number traces to a cited table cell. No hand-tuned constant in the generator.
- **I-LT-4:** No persona carries knowledge of another person or event, nor a direction. Relationships start at zero
  except between housemates, a pre-registered modelling choice (§9).
- **I-LT-5:** The headless run is deterministic: same pack, seed, flags and answers give the same history, in every mode.
  In round mode, the cassette and log files are byte-identical too, with only `meta.recorded_at` and `meta.latency_ms`
  differing. No wall-clock event (latency, a 429, a 5xx, a timeout) reaches history.
- **I-LT-6:** This step's new behaviours are opt-in or invisible to existing worlds (`--lockstep round`; occupancy derived
  ≥ reach in every bundled world).
- **I-LT-7:** `bodies` alone owns admission and placement. `sleep` alone owns where sleep is accepted. Each reads `home`
  through its read API only, one way. `movement` gains no new writer.
- **I-LT-8:** No contrast mixes round-mode and sequential-mode sessions (§4.8 rule 9).
- **I-LT-9:** Every retried timeout is charged to the Haiku meter at its bounded estimate (N5). No LT PR spends model
  money.

---

## 15. Ledger (live)

### 15.1 Evidence
- 2026-12-12, design session. Measurements §3.1 (macOS, release `b5d99a758`, `with-slot.sh`). Scratch files:
  `/Users/yuema137/mineworld-worktrees/design-large-towns-meas/{mt3,t30,t100,L30,L100,mt30}.{out,err}` and the tiled
  packs `town-30`, `town-100` (tile, `--drop settlement`, `settlement: {kind: none}`).
- 2026-12-12: red-team review `_reviews/827-20261212.md`.
  - r1 → r3 FAIL (B1–B3, M1–M4); all folded into r3.
  - The re-review of r3 (`8db9a37ce`) gave PASS with nit N5, which is folded into r4.
- 2026-12-13: operator freeze ("全部照建议并定稿"); every §13 question ruled as recommended. Design revision r4.

#### LT-c (implementation session, worktree `impl-lt-c`, branch `impl/lt-c-larkfield`)

**Base:** `origin/main @ ce6b9dec0` (#828). LT-a is **not merged** (its PR design `pr-lt-a-occupancy.md` is a DRAFT,
`248ea985b` in worktree `design-lt-a`); PARITY-walk and LT-s are not merged. By §6 that permits C0–C4 and defers
C5, which is what this session builds.

**C0 audit (2026-12-13, at `ce6b9dec0`):**

| Assumption | Finding | Disposition |
| --- | --- | --- |
| `employment` has weekday shifts (§4.5) | `systems/employment/src/section.rs` `RawJob`: `employer, workplace, from, until, wage, produces, manages, title`. No weekday field | **G-LT-3 applies**: shifts are daily; the normal-life check accepts daily work |
| `calendar` has weekdays | yes (`happenings` schedules by weekday) | not read by employment; no change |
| The attribute sampler has a CLI | `mineworld attributes resolve <world> --json --packs entities` (`tools/cli/src/main.rs` `AttributesCommand::Resolve`), profile `san-diego-county` | **adopted**: the generator builds a throw-away sampling world and reads sex, `core.birth` and ancestry |
| Furnishing kinds both clients draw | kinds are free keys a Presentation Pack resolves; Market Town uses `table.round`, `chair.dining`, `bench.station`, `shelves.*` | homes reuse the café's `seating.east` group (table and two chairs); workplaces, the park and the station reuse Market Town's places whole |
| LT-a's merged API matches §4.4 | not merged. The draft recommends `body.occupancy: ibc` or a whole number, absent = no limit (Q-LTa-2 A) | **seam** (below) |
| Housemates' initial familiarity "through the existing `relationships` section" (§4.2) | there is **no** authorable `relationships:` person section (only `configure/relationships.yaml`, the Interaction List); familiarity is only reduced from meetings | not authored; recorded as G-LT-9. Inventing a section would be a public-contract change (§14 material-deviation stop), so it is left to the operator |
| People's appearance from the sampler (§5.3 step 3) | Market Town's system list has `appearance` (a `look:` key a Presentation Pack resolves) but not `attributes`, and I-LT-2 fixes the list | no `appearance:` is written; both clients draw the fallback (`ARC-91`). G-LT-7 |
| Headless `run` of 30 / 100 seats | `ARC-341`: a run takes at most `stride − 1` seats | tests pass `--stride 36` (30) and `--stride 150` (100), the smallest divisors of the 900 s pace above the seat count, until PARITY-walk / LT-e |

**The occupancy seam.** `town.py --occupancy absent|ibc`. `absent` (the default) writes no `occupancy`, which is
D-LT-4 rule 1's own text ("when absent it is derived") and what today's `bodies` accepts. `ibc` writes
`body.occupancy: ibc` on every generated place, the draft LT-a's form. Today's `bodies` refuses it as an unknown
field. When LT-a freezes, LT-d (or a one-line change) picks the form LT-a ruled on. Until LT-a merges, a connected
town of more than about 13 people is refused by `bodies-capacity` (`ARC-340`; F-LT-1), at 30 and at 100 alike. The
real-binary test `test_with_bodies_the_full_size_town_waits_only_for_lt_a` pins this: with bodies, both sizes are
refused only by `bodies-capacity` (absent) or the unknown `occupancy` field (ibc). It is the test that must change when
LT-a merges.

**Commits (C0 is this ledger, committed last with the evidence; D-LTc-6 joins C2 and C3):**

| Commit | Implementation | Validation | Review |
| --- | --- | --- | --- |
| `36f4e8d87` C1 data tables, loader, `derive.py`, DEP-169 | [x] | [x] loader refusals (no cite, no read date, `verify`, undeclared source, shares ≠ 1 ± 1e-6); `derive.py --check` reproduces every derived table from the raw files (`TOWN_SOURCES`, PASS); a wrong-hash raw file refused, exit 2 | [x] cells spot-checked against the sources: B25024 002/003/004/009 against acs.json; OEWS 353023 20.28, 412011 17.80, 291051 79.39 against the API response; LNU02300000 60.1; ATUS Table 6 112,224 / 81,252 / 8.05 against the PDF; RECS 165.56 / 82.51 |
| `84829abf7` C2+C3 plan, places, spec | [x] | [x] residuals ≤ 1 household per category at 30 and 100; employed round(0.601 N); every shop staffed; one household per home; same seed same plan, another seed moves only who lives where; feasible N ∈ {10 … 300}; refusals (N < 2, shops > jobs, segment too short, lot too wide); every door on its floor and clear of solids; streets ≤ 190 m, ≤ 56 solids, ±100 m; every place reached, homes within 400 m | [x] one house and one shop read against Market Town's conventions: door 0.4 m inside the front wall (as every Market Town place), the shop is Market Town's store whole; RS-1-7 house 12.80 m wide |
| `852058b8b` C4 people, organizations, routines, CLI | [x] | [x] couples share a surname and are of the other sex; full names unique (a one-surname table forces redraws); older adults employed less often; every routine 2–24 parts, increasing, valid labels, punctual work first, home last; lunch at ATUS's midday peak; personas free of other people's names and of the forbidden words; savings bound 960 000 cents (300 d × 2 000 kcal × 1.60 c/kcal); real binary below | [x] 10 persons of Larkfield-100 read end to end (every 10th file): summaries state age decade, occupation and workplace, household size and address, nothing about anyone else; no forbidden word |

**Mutants (each applied, caught, reverted; 2026-12-13):**

| Mutant | Caught by | Result |
| --- | --- | --- |
| M-1: every household 2 adults | `test_households_match_the_census_distribution…`, the 10–300 property test | caught (11 failures) |
| M-2: persona "Is friends with the neighbours." | `test_personas_hold_only_the_person_s_own_facts` (the forbidden-word scan refuses it) | caught |
| M-3: work part without `punctual` | `test_every_routine_keeps_schedule_s_rules_and_work_is_punctual[30, 100]` | caught |
| M-4: two households in one home | `test_every_household_has_a_home_of_its_own` | caught |
| M-8: the shed bound ×10 | `test_a_home_door_beyond_the_shed_is_refused` | caught |
| M-12: the ticket office dropped from the spec | `test_a_small_town_loads_with_bodies_and_lives_a_day` (`TOWN_STATION_NO_TICKET_OFFICE`) | caught |
| determinism: the routine RNG unseeded | `test_the_town_regenerates_byte_for_byte[30, 100]` | caught |

M-3's C5 half (the `work_low` rate) waits for C5.

**Local validation on `852058b8b` (macOS, debug binary built from that base, through `with-slot.sh`; 2026-12-13):**

| Check | Result |
| --- | --- |
| `ruff check`, `ruff format --check`, `pyright` over `tools/worldgen` | PASS (0 errors) |
| `TOWN_SOURCES=… pytest tools/worldgen` (unit, real binary, `derive.py` reproduction; no skip) | PASS, 75 passed in 78 s |
| `scripts/check_decision_ids.py` | PASS (292 ids, index current) |
| `mineworld validate` Larkfield-10, every system | PASS |
| `mineworld validate` Larkfield-30 and -100, every system | **INCONCLUSIVE, pending LT-a**: refused `bodies-capacity` (bakery: 81 points of the 650 mm grid; 117 needed at 30, 397 at 100), as F-LT-1 predicts |
| `mineworld validate` Larkfield-30 and -100 without `bodies` | PASS |
| Headless day, Larkfield-30 without `bodies`, `--stride 36` | PASS: 0 faults, 30 of 30 asleep at night, 18 of 18 shifts started, 885 `walk-to` accepted, none refused, 26 purchases, 9.4 s |
| Headless day, Larkfield-100 without `bodies`, `--stride 150` | PASS: 0 faults, 100 of 100 asleep, 60 of 60 shifts started, 1 928 `walk-to`, none refused, 82 purchases, 32.9 s |
| Plan report, 30 | households 6/7/2/1 (targets 5.40/7.92/1.77/0.90); homes 8 detached, 2 attached, 6 flats; 18 jobs, 5 at home; longest home walk 112.8 m |
| Plan report, 100 | households 18/26/6/3 (17.90/26.23/5.88/3.00); homes 27/6/20; 60 jobs, 17 at home; longest home walk 185.7 m |

Not done here: C5 (the 7-day normal-life rule run; needs PARITY-walk and LT-s), the Linux and Windows halves (CI's
impact-selected `python` layer runs `pytest tools/worldgen` on all three), and LT-d (the checked-in packs).

### 15.2 Gaps raised (not patched around)
- **G-LT-1:** no children, schools or guardianship (owner: a future pack).
- **G-LT-2:** no partnership institution (couples are housemates with initial familiarity; owner: the social-framework
  Relation/Commitment work).
- **G-LT-3:** weekday shifts, if `employment` lacks them (settled at LT-c C0).
- **G-LT-4:** no transit, so no commuting out (owner: a future `lines` pack).
- **F-LT-4:** the tiler is broken against the town rule (Q-LT-9).
- **G-LT-5 (LT-c):** given names are not weighted by birth year: the SSA yob files refused automated download
  (HTTP 403), so names come from the Census 1990 first-name frequencies by sex (D-LTc-1).
- **G-LT-6 (LT-c): closed** by the operator's ruling of 2026-12-13. Same-sex couples are allocated at the ACS 2024
  San Diego share of married couples:
  - B09019011 same-sex spouses 11 818, against all spouses (B09019010 + B09019011) 578 845, a share of 0.020417 (`households.yaml`).
  - Allocated by largest remainder, like the other cells. It yields 0 of 7 couples at 30 residents (target 0.14)
    and 1 of 25 at 100 (target 0.51).
  - The ruling named B11009. Census Reporter does not serve it, and the Census API needs a key. B09019 carries the
    same split counted by person, one spouse per married-couple household.
  - The split between male and female couples is not modelled: a partner has the first member's sex.
- **G-LT-7 (LT-c):** no `appearance:` look for generated people (C0 audit); a presentation PR or the `attributes`
  system is the owner. Until then Larkfield is **research-only**: in a client, its people draw the fallback
  figure, below `npc-same-standard` (red team #844).
- **G-LT-8 (LT-c):** personas carry a summary of the person's own facts only, no traits or speech: no sourced
  personality data was read. Owner: the person-model work.
- **G-LT-9 (LT-c):** no authorable initial familiarity between housemates (C0 audit). The operator ruled on
  2026-12-13 (R2) that `relationships` gets an authorable section. Its design is PR RI, #847
  (`pr-relationships-initial.md`, DRAFT), owned by `relationships`, with ARC-395 proposed; it is not part of LT-c.
  T1's prereg states the starting condition (red team #844).
- **G-LT-10 (LT-c):** mobile homes and boats/RVs (ACS B25024 010, 011) are not modelled; the structure shares are
  renormalised over one-unit and multi-unit structures.

#### LT-c review round (red team `_reviews/844-20261213.md`, PASS-WITH-NITS; operator rulings 2026-12-13)

| Item | Disposition |
| --- | --- |
| **R1** (an authored daily lunch and leisure outing) | **Ruled:** lunch and leisure default to home. Going out is the person's decision (needs, controllers). `town_people.routine` writes `lunch` and `leisure` at the home Place. The non-employed keep one errand at a food shop (the purchasing row's hours), and the employed keep one after the shift. The test asserts every `lunch`, `leisure` and `home` part is at home |
| **R2** (couples start as strangers) | **Ruled:** a separate design, PR RI (#847), not folded in (G-LT-9 above) |
| **G-LT-6** | **Ruled:** same-sex couples at the ACS share (above) |
| **N1** (the reproduction check runs only where the raw files are) | `derive.py --fetch --sources DIR --check` downloads every raw source and checks it. A fresh fetch on 2026-12-13 matched every recorded hash. The BLS response's per-call `responseTime` is excluded from its hash (`volatile` in `sources.yaml`). DEP-169 records that Census Reporter's bytes may change without a cell changing. **Not done here: a scheduled job.** Any change under `.github/` is a global CI prefix (`scripts/ci_impact.py` `GLOBAL_PREFIXES`), which would make this PR run the full matrix. Scheduling the command (weekly or nightly) is the CI owner's one-line change, offered to the coordinator |
| **N2** (`ratio(age)` raises `ValueError` below 20) | `town_people.employment_ratio` refuses by name (`TownRefused("age 17", "below the labour table's first band (20)")`), tested |
| National households (D-LTc-4) | A **modelling choice**: CPS ASEC's adults-per-household distribution is national. San Diego's higher housing cost likely means more multi-adult households. A San Diego check against ACS B11016 (household size, persons not adults) is left to LT-d's report |
| Work-at-home reading | `all-work-at-home-share` is ATUS Table 6's per day worked share of the employed who did not work at their workplace ("elsewhere", mostly home), used as a per-person "works from home". Shifts are daily (G-LT-3), so the per-day and per-person readings coincide here. Table 6 has no "only at home" row |
| SSA by birth year (D-LTc-1) | The operator may fetch `names.zip` once by hand. With its SHA-256 and read date recorded, `derive.py` can weight given names by birth year as designed |

**Extra mutants (each applied, caught, reverted):**
- Surnames drawn by count alone, ignoring ancestry: caught by `test_surnames_follow_the_sampled_ancestry[asian]`.
- Employment uniform by age: it survived the first version of the test, which compared only that the old are employed
  less often. The test now requires the 65+ rate to be under half the 25–54 rate (BLS 18.9 % against ≈ 80 %), and the
  mutant is caught by `test_older_adults_are_employed_less_often_than_prime_age_adults`.
- The work-at-home share forced to 0: caught by `test_employment_is_the_bls_ratio_and_every_shop_is_staffed[30]`.
- The work-at-home share forced to 1: caught; with no jobs left on site, the plan refuses "cannot staff every shop".
- R1, lunch at a food place: caught by `test_every_routine_keeps_schedule_s_rules_and_work_is_punctual[30]`.

**Local validation of the review round (macOS, through `with-slot.sh`):**

| Check | Result |
| --- | --- |
| ruff, format, pyright | PASS |
| `TOWN_SOURCES=… pytest tools/worldgen` (unit, real binary, `derive.py` reproduction; no skips) | PASS: 82 passed. The new tests are the same-sex allocation ×3, surnames by ancestry ×3 and the age refusal |
| `derive.py --sources … --check` | PASS |
| `derive.py --fetch --check` into an empty directory | PASS |
| Plan reports | couples: same-sex 0 / opposite-sex 7 at 30; 1 / 24 at 100 |


### 15.3 Deviations
Bounded, LT-c (recorded as they were made; none touches §14.1 or a frozen decision's substance):
- **D-LTc-1 (data source):** given names from the Census 1990 first-name lists, not SSA yob (G-LT-5).
- **D-LTc-2 (data source):** floor areas from EIA RECS 2024 Table HC10.1 (heated square feet per unit, a mean), not
  the AHS median by structure: the AHS by-structure figure is an interactive query no script could read. Detached
  186.4 m², attached 126.0 m², flat 72.4 m².
- **D-LTc-3 (data vintage):** OEWS wages are May 2025 (the BLS API returns the latest year), not May 2024. A wage below
  the City of San Diego minimum (waiters, USD 17.23) is raised to USD 17.75.
- **D-LTc-4 (data source):** the adults-per-household distribution is computed from the CPS ASEC 2025 public-use
  household file (H_NUMPER − HUNDER18, weighted by HSUP_WGT), not derived from a mean. The mean, 1.9065, is reported.
- **D-LTc-5 (geometry convention):** a room's floor edge is its wall, as in every Market Town place file, not four wall
  solids with a door gap. Workplaces, the park and the station reuse Market Town's places whole (§5.3 step 2: "reused
  from the café's kinds").
- **D-LTc-6 (commit plan):** C2 and C3 are one commit: the plan's street allocation reads the template places'
  frontages, so C2's tests need C3's reader.
- **D-LTc-7 (files):** `town.py` is the CLI and orchestrator; the stages are `town_data.py`, `town_plan.py`,
  `town_geometry.py`, `town_people.py`, each under the §4 size thresholds. The functions are §5.3's.
- **D-LTc-8 (scope):** the spec `worlds/_specs/larkfield.yaml` lands with LT-c: it is the generator's input and its
  tests read it. LT-d keeps the generated packs, far fields and READMEs.
- **D-LTc-9 (record number):** the reuse record is `DEP-169` (a dependency decision; `DEP-168` is claimed on the CC-d
  branch). C5's `ARC-<next>` record is not needed for it.

Bounded, LT-a (recorded by the LT-a implementation session, PR #851; the coordinator's rulings of 2026-12-13):
- **D-LTa-1 (generated content, `tools/worldgen`):** Larkfield's stair landings (tag `landing`) have no IBC 2021
  row, so `occupancy: ibc` would give them no limit and `bodies-capacity` refuses the town (LT-a DEV-a-8). With
  `--occupancy ibc`, `town.py` now states each landing's limit: the Residential row (200 ft² gross; under the
  gross-area rule a building's circulation is part of its use) over the landing's floor, capped at what the floor
  holds under `ARC-340`'s grid rule (`town_occupancy.py`), as bodies caps a derived load (LT-a DEV-a-7, `ARC-394`).
  Every other place keeps `ibc`. `test_with_bodies_the_full_size_town_waits_only_for_lt_a` is replaced by
  `test_with_bodies_the_full_size_town_loads_with_ibc_occupancy_and_lives_a_day`: Larkfield-30 and -100 validate
  with bodies and live a day (10 passed with `test_town_occupancy.py`). Mutants M-py1 (no cap) and M-py2
  (landings `ibc`) caught. No spec, table or frozen decision changed.
- **D-LTa-2 (rule, LT-a DEV-a-9; operator ruling (a), 2026-12-14, "路过的人可以穿过"):** occupancy limits govern only
  people who stop in a place; a walker passing through (their walk continues beyond it) is admitted when the next
  place admits them and while the floor has room (`ARC-394` note, `pr-lt-a-occupancy.md` §3.3a). Measured by review
  #851's C1 on the Larkfield-30 and -100 day runs with bodies: residents stranded by a landing 1 and 7 before, 0 and
  0 after (pre-registered bound 0, PASS).
