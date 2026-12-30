# PR RP: research parity — walking speed is a world rule, consult cadence only changes granularity

## DESIGN FROZEN (RP-a and RP-b1)

**Design revision:** r2 (head `cce55d1fe`), which addresses the red team's review `_reviews/828-20261212.md` (B1, B2,
N1–N3).
**Approved by / evidence:** the operator, 2026-12-13, relayed by the coordinator: "全部照建议并定稿" ("everything as
recommended, and finalise"). Q-RP-2 … Q-RP-11 were answered as recommended. Q-RP-1 had already been ruled: real time
by default, fast-forward optional.

| Question | Ruling |
| --- | --- |
| Q-RP-1 | (B): playable worlds default to time scale 1 (real time); 6/12/24 stay available as a visible fast-forward. `worlds/market-town` and `worlds/social-cafe` `hosting.time_scale` 12 → 1, in RP-a a6 |
| Q-RP-2 | (A): the client scales the player's key speed to `own speed × scale`, with the N2 report spacing; (C), a server world-time speed bound on `move`, is filed as a follow-up issue |
| Q-RP-3 | (A): one world default of 1 340 mm/s plus an optional per-person `gait`; no seeded draw |
| Q-RP-4 | (A): social initiative calibrated to ATUS 0.58 h, in RP-b2 after CC-d; RP-b1 reports it only |
| Q-RP-5 | (A): non-social rates are today's 900 s values read as rates |
| Q-RP-6 | (A): reply consults at an addressed line's instant + 1 s, in both hosts (ARC-341 amended for in-process seats) |
| Q-RP-7 | (A): CC-d (per-line speaking time) is commissioned as its own design document |
| Q-RP-8 | (A): RP-a → RP-b1 → CC-d → RP-b2 |
| Q-RP-9 | (A): `--stride` becomes `--step`, used only by lockstep external seats, default 30 |
| Q-RP-10 | (A): in-flight experiments-2 arms finish on their pinned binary; results are reported pre-RP and post-RP |
| Q-RP-11 | (A): free MVP-0A checks 1–9 and 11 after each PR; Check 10 at the next milestone |

**Frozen scope:** RP-a and RP-b1: §§1–4, §5.1–5.3, §5.4's RP-b1 paragraph, §§5.5–5.6, §§6–11 and §13. RP-b2 (§5.4's
social calibration, §5.7) is not frozen. It is designed one step ahead and frozen separately once CC-d is frozen.
**Implementation base:** `origin/main` once this docs PR (#828) has merged. Each PR records its exact base commit in
its handoff.
**Execution contract:** §13.
**Lifecycle:** FROZEN for RP-a and RP-b1. Scope, invariants and acceptance are frozen. Progress, evidence and bounded
discoveries stay writable.
**Revision 2 (2026-12-12), after the red team** (`_reviews/828-20261212.md`: RP-a PASS-WITH-NITS, RP-b FAIL on B1 and B2):
- **B1:** calibrating social λ to ATUS while a conversation lasts seconds would match the time share only through
  absurd counts. The calibration therefore leaves RP-b, and the work is split and ordered **RP-a → RP-b1 → CC-d →
  RP-b2**:
  - **RP-b1:** every rate is today's 900 s value read as a rate, plus the reply consults and the motivated gate. S is
    reported against ATUS but not targeted.
  - **CC-d:** per-line speaking time, its own design.
  - **RP-b2:** the social ATUS calibration, once conversations have a realistic world-time length (§5.4, §11, §12).
- **B2:** the in-flight table (§9) gains #825 (LDL's `reached` trigger is anchored on `_stride`, which RP-a removes) and
  restates #807 and #819.
- **N1:** resume recomputes reply consults by an exact rule (§5.2).
- **N2:** client checks at 12× (`MAX_STRIDE` per `move`; the #801/#802 arm tables at 12× playback) (§4.6).
- **N3:** stalled-walk and give-way outcomes are reported before and after, including #733's make-room (§4.11 a6).

**Effort:** `research-use`. This is one combined step/PR document for **RP-a** (walking speed), **RP-b1** (cadence
invariance) and **RP-b2** (the social ATUS calibration, after the separate design CC-d). It is the only authority for
RP-a, RP-b1 and RP-b2; CC-d gets its own document.
**Requested by:** the coordinator, 2026-12-12, relaying two operator rulings made after the parity audit
`/Users/yuema137/mineworld-worktrees/_reviews/research-parity-audit-20261212.md` (the "audit" below; read in full).
**Operator rulings (2026-12-12), as relayed:**

| Id | Ruling |
| --- | --- |
| R-1 | Walking speed becomes a world rule at real speed. Movement owns a world-time walking speed of about 1.34 m/s, cited from preferred-walking-speed studies, the same in every entry point (`run`, lockstep, `server`, 2D and 3D hosted play). This reverses QTW-13 and step-19 option D (§3 says precisely what is reversed). |
| R-2 | Consult cadence must not change behaviour. Rule and motivated per-consult chances become world-time rates scaled by the time a consult covers, so that cadence only changes granularity. The conversion is derived, not tuned. Invariance is shown by a rule-only run at 60 s against one at 900 s. Interim, until RP-b merges: research runs at the hosted cadence (`--stride 12 --pace 60`). |
| R-2a (coordinator input, 2026-12-12) | Neither cadence is a reference. At the game cadence scripted people talked 5.7 h per person-day (11 of 12 person-days over the pre-registered 4 h line); at the research cadence they were unrealistically quiet. Derive the social initiative rates per world hour from a real reference, ATUS 2025 socialising and communicating (0.58 h per day overall, 1.92 h among those who did), make cadence only change granularity, and report talk and travel shares against ATUS. The game's feel changes too, which is intended (realism first); flag it as an operator question. |

**Base:** `origin/main @ e4c93825b`. Worktree `/Users/yuema137/mineworld-worktrees/design-parity`, branch
`docs/pr-design-research-parity`.
**Author:** the RP design session, 2026-12-12 (a Claude Opus 5.5 subagent of the primary coordinator).
**Binding parents:**
- `CLAUDE.md` §1.1 (operator clarification 2026-11-23: one set of rules for headless, 2D and 3D), §4 rules 1, 2, 3, 5,
  9, 10, 12, 14, 15.
- `docs/CORE_CONCEPTS.md` §10 (Process), §17 (time).
- `docs/decisions/ARC-67.md` (two time domains), `ARC-75.md` (walks), `ARC-26.md` (L-1), `ARC-27` (paced controllers),
  `ARC-281.md` (`ways`), `ARC-333.md` (walker rank), `ARC-341.md` (`--stride`, the seat cap), `ARC-383.md` (lockstep).
- `.structured-coding/plans/mvp0/step-19-time-weather.md` §4 and §14.1 (QTW-13).
- `.structured-coding/plans/research-use/pr-conversation-closings.md` (Q-CC-1, Q-CC-2).
- The memory rules *realism first*, *realistic defaults* (cite real values), *tools first, no hand-tuning* and *all
  platforms*.

---

## 0. Short answer

1. **Walking (RP-a).** A walk becomes a world-time `Process` owned by `movement`. Every walker strides once per world
   second, at most their walking speed (default 1 340 mm, Weidmann 1993). Nobody sends `walk-step` any more; the action is
   removed. `run`, lockstep, the server and both clients then walk at the same 1.34 m/s of world time, because the speed is
   the world's and no host paces it. Bodies resolve each stride exactly as today. All walkers move at one instant, in
   `ARC-333` rank order.
2. **Cadence (RP-b1).** Rule and motivated people keep their decision structure, but every *initiative* chance becomes a
   rate per world hour. A consult converts it to a chance with `p = min(1, λ·Δt)`, where `Δt` is the world time since that
   seat's last consult. The expected count of initiatives per world hour is then exactly `λ`, at any cadence where
   `Σλ·Δt ≤ 1`. *Reactive* chances (answering a line, accepting an invitation) stay chances per stimulus. Addressed seats
   get a reply consult one world second after the line, in both hosts. Without that, a reply waits for the next lattice
   instant, and conversation length becomes an artefact of the cadence (§5.2, measured).
3. **Reference (R-2a), staged.** In RP-b1 every initiative rate, the social ones included, is the per-consult value it
   was designed with at the 900 s pace (`ARC-27`), read as a rate. RP-b1 reports the socialising share against ATUS 2025
   but does not target it. Targeting it now would be dishonest: with no per-line speaking time a rule conversation
   lasts seconds, so Little's law would demand hundreds of conversations a day to reach 0.58 h. **RP-b2**, after
   CC-d gives lines a world-time length, derives the social rates from ATUS through Little's law (§5.4).
4. **Play feel.** At Market Town's time scale 12, real world-time walking is 16 m/s on screen. That is unavoidable
   arithmetic, not a defect. The operator decides what hosted play does about it (Q-RP-1, recommended: playable worlds
   default to real time, scale 1, and keep 6/12/24 as a visible fast-forward).
5. **Order: RP-a → RP-b1 → CC-d (its own design) → RP-b2.** RP-a and RP-b1 each break saves (a system version bump)
   and re-record their goldens. RP-b2 changes only seat-model constants and the goldens they move.

---

## 1. Audit (repository truth at `e4c93825b`)

### 1.1 Who paces walking today

| Entry point | Who sends `walk-step` | Cadence (world s per stride) | World-time speed | Evidence |
| --- | --- | --- | --- | --- |
| `mineworld run` (rule, motivated, scripted seats) | `run`'s stride rounds: `SeatModel::step` between lattice consults | `--stride`, default `RUN_STEP` 30 | 0.045 m/s | `tools/cli/src/run.rs:59-68` (`RUN_STEP`), `:215-277` (rounds), `:293-296` (`instant`) |
| `run --cognition` (lockstep LM seats) | the Python seat, `_stride` at every step | `--stride` (30) | 0.045 m/s | `cognition/lm-controller/src/mineworld_cognition/controller/lockstep.py:336-352` |
| `server --town` (hosted rule/motivated) | `PacedSeat`, between lattice consults | `EMBODIED_STEP` (1 wall s) × scale: 12 (Market Town, Social Café), 1 (Lakeside) | 0.11 m/s; 1.34 m/s | `tools/cli/src/hosted.rs:145-153, 200-290`; `worlds/market-town/world.yaml:241-242` |
| `server --agent` | `ReactiveSeat` (answers only; walks nobody) | — | — | `hosted.rs:106-143` |
| Hosted LM seat | `SeatRunner` pacer, 1 per wall s | scale | as hosted | `controller/seat.py:548-552`; `sdk/python/src/mineworld_sdk/pacer.py` |
| 2D client (player's click walk) | `walker.gd` timer, `STEP_INTERVAL_MS` 1 000 | scale | as hosted | `clients/2d/scripts/walker.gd:54, 327-344` |
| 3D client (far seat walk) | `player_seat.gd`, 1 per wall s | scale | as hosted | `clients/3d-spike/scripts/slice/player_seat.gd:25, 133-144` |
| MCP agent client | the SDK pacer | scale | as hosted | `clients/agent/src/mineworld_agent/player.py` |
| Player's keys | `move` reports, client physics at `WALK_SPEED` 1.45 m/s (3D) / 1.6 m/s drawn (2D) **wall** | per report | 1.45/scale m/s | `clients/3d-spike/scripts/player.gd:18`; `walker.gd:35`; `ARC-26` L-1 |

`movement` itself knows only distances: `WALK_STRIDE` 1 340 mm per `walk-step` (`systems/movement/src/action.rs:174-178`),
and "a `Way` is never a duration" (`component.rs:102`). Each `walk-step` is resolved by `walk::step`, and then by
presence's `arrivals()` through the registered arrival resolvers (bodies) (`systems/movement/src/system.rs:180-213`;
`systems/presence/src/event.rs:136-170`). `arrivals()` is a pure function of `WorldRead`, so a `Process` wake can call it
just as an action resolution does. The kernel already offers everything a periodic walk needs: `start_process`,
`reschedule_process`, `end_process` and `wake` (`kernel/src/view.rs:350-436`; `kernel/src/system.rs:581`). Wakes at one
instant run in `(WorldTime, sequence)` order (`kernel/src/schedule.rs:9-24`).

### 1.2 Who decides how often people take initiative

- The paced rule controller makes one walking roll per consult (draw 0: greet < 20, approach < 50, door < 62,
  wander < 85, stand otherwise), one social roll (draw 9: invite < 10, join < 18, or leave an activity < 10), the agenda
  roll (draw 13: 90), the offered roll (draw 14: 20) and the rest roll (draw 16: 50)
  (`cognition/rule-controller/src/paced.rs:96-115, 405-427`; `social.rs:36-52`; `agenda.rs:26-30`; `offered.rs:38-44`;
  `rest.rs:62-65`). None of them is normalised to time.
- Reactive chances are made per stimulus: answer an in-window line (draw 1: 75), accept an invitation (draw 8: 70)
  (`paced.rs:443-463`; `social.rs:69`).
- The answer window is `[now − pace, now)`, and each consult answers at most one line, the lowest-id speaker's
  (`paced.rs:443-463`).
- `motivated` scores every offered choice, `Stay` included, and draws one choice in the top band per consult
  (`cognition/motivated/src/score.rs:69-97`; `options.rs:341-431`). Its reply and accept thresholds are per stimulus
  (`model.rs:166, 202`).
- `run` consults every seat on the lattice `genesis + k + m·pace` (pace 900). The hosted `PacedSeat` uses `cadence`
  (5 wall s) × scale, which is 60 world s in Market Town (`hosted.rs:200-224`). The commute band estimates a walk as
  `strides(way) × Consult::stride` (`cognition/rule-controller/src/commute.rs:6-13, 154-187`).

### 1.3 Measured (free, headless; the audit's three Market Town saves, seed 201, 2 days, rule only)

The audit's saves were re-read with the experiments lane's `extract.py` and `daylife.py` (ATUS shares, exclusive order
sleep > meal > work > travel > talk) and with a new conversation-statistics script. Script and outputs are committed in
[`evidence/research-parity/`](evidence/research-parity/) (`convstats.py`, `measurements-20261212.txt`). The extracted
fact tables are in `/Users/yuema137/mineworld-worktrees/_reviews/research-parity-design-scratch/` (`x-30/`, `x-12/`,
`x-h/`).
All three are `PASS` as measurements. The 12/60 row reproduces the hosted cadence in `run`; it is not a live server
(`INCONCLUSIVE` as a claim about live hosted play, as the audit says).

| Run (`--stride`/`--pace`) | travel h/person-day | talk h (exclusive) | talk h (union) | conversations | mean / median / p90 conversation (s) | lines per conversation | `spoke` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 30 / 900 (research default) | 1.47 | 0.38 | 0.44 | 177 | 3 / 3 / 8 | 1.7 | 298 |
| 12 / 900 | 0.69 | 0.33 | 0.39 | 156 | 2 / 2 / 8 | 1.6 | 246 |
| 12 / 60 (hosted Market Town) | 4.70 | 4.07 | 5.42 | 981 | 179 / 60 / 420 | 4.9 | 4 866 |
| ATUS 2025 (all persons) | (travel is coded inside each category; §5.5) | 0.58 socialising and communicating (1.92 among those who did) | | | | | |

The table shows four things this design must act on:

1. **A conversation cannot outlive one exchange at the 900 s pace.** The reply comes within the same round from a seat
   with a higher roster offset (seconds later). The next line comes 900 s later, after conversation's 300 s gap has
   closed the conversation. Conversation length in world time is therefore set by the consult cadence, not by people.
2. **At 60 s, conversation length is about lines × reply latency** (4.9 lines in a mean of 179 s, about 37 s per line).
   Again it is the cadence's number, not a person's.
3. **Travel time is set by the stride cadence** (1.47 h at 30 s, 0.69 h at 12 s). At the hosted cadence it is 4.70 h,
   because people also start 15 times as many walks.
4. The coordinator's run (worlds-v7 copy, seed 1, one day, 12/60) gave 5.7 h of talk, 5.1 h of travel and 7.5 h of sleep
   per person-day, which agrees with row 3.

Scaling initiative chances alone (the ruling's literal remedy) would fix the counts of *initiations*. Items 1 and 2
show it would not fix talk time. Talk time also needs the reply latency to stop being the lattice (D-RP-8).

### 1.4 Clients' drawn walking

- The 2D client draws a walking body at `WALK_SPEED` 1.6 m/s, "above the 1.34 m a paced walk-step carries"
  (`walker.gd:33-35, 321, 373`).
- The 3D client draws other people at their observed speed, clamped to `[Player.WALK_SPEED 1.45, JOG_SPEED]`
  (`clients/3d-spike/scripts/slice/figures.gd:148, 261, 277`). Its gait animation is driven by the drawn speed
  (`n.step(delta, m / delta)`).
- At world-time walking and scale 12, positions arrive at 16 m/s of wall time. Both clients would lag behind them, or
  snap (`figures.gd` catch-up; `walker.gd` jump beyond two strides). **The clients must change** (§4.6).

### 1.5 Records this reverses or amends

| Record | What it says | Disposition (§3) |
| --- | --- | --- |
| ARC-67 item 2 and the 2026-10-08 requirement "the scale must not change how fast a character walks" | Walking is embodied time, not a world quantity | **Reversed for walking** (R-1). Speaking, typing, animation and physics impulses stay embodied |
| ARC-67 item 4 / QTW-13 | Hosted consult cadence in wall seconds, because "walking is embodied" | **The rationale is reversed; the rule stays.** Once strides are the world's and chances are rates, the hosted lattice may stay in wall seconds: it only changes granularity |
| step-19 §4.2 option D | "Embodied actions take world durations divided by the scale": rejected | **Stays rejected.** RP-a does not divide by the scale. It does the opposite: a world duration that the scale *does* speed up on screen. What R-1 reverses is ARC-75's rejection of option (a) |
| ARC-75 option (a), item 2 ("no stride, no Process, no world duration"), item 3, item 7 ("cadence belongs to the sender"), limitation 1 | A walk takes no calendar time; strides are embodied requests | **Reversed** (D-RP-1 … D-RP-4) |
| ARC-26 L-1 | `move` is a bound per request, not a speed | **Unchanged** for `move` (Q-RP-2). *Note 2026-12-29: `ARC-431` (item 47) carries out Q-RP-2 (C) and bounds the speed* |
| ARC-281 | `ways` are lengths, never durations, because the duration is the sender's | **Amended**: movement now discloses the walker's speed, from which a duration follows (D-RP-6) |
| ARC-341 | `--stride` sets `run`'s stride cadence; the seat cap is `stride − 1` | **Amended**: no stride rounds for walking; `--stride` becomes `--step`, the lockstep external seats' step period (D-RP-5) |
| ARC-27 note (one reply per window) and Q-MA3b-1 | Answer window = pace | **Amended** by RP-b1 (D-RP-8, D-RP-9) |
| D-LDL-7 (`pr-lm-daily-life.md`, #825) | `reached` armed and fired on `lockstep.py` `_walking` / `_stride` and the pacer | **Amended** by RP-a: re-anchored on the disclosed `walking` record (§9) |
| step-09 L-12, `worlds/*/people/*.yaml` comments ("crossing town takes about two and a half hours") | Walking gap accepted | **Closed** by RP-a; the comments are corrected |

---

## 2. Requirements and invariants

| Id | Invariant |
| --- | --- |
| INV-RP-1 | For one world, seed and decision list, every walk's world-time duration (`walk-ended.at − walk-started.at`) and stride positions are identical in `run`, `run --cognition` and the server runtime, at any time scale and any consult cadence, as long as the inputs (requests) are the same |
| INV-RP-2 | No System Pack, controller decision or fact reads the time scale (ARC-67 item 3 stands) |
| INV-RP-3 | Walking speed is `movement`'s: one configured world default plus an optional per-person value. No host, client or controller holds a walking speed that changes where a person is |
| INV-RP-4 | Bodies' rules (stop-short, give-way, shove, doorway reach, `WAITS_MAX`, `STALLS_MAX`) apply per stride, unchanged. All walkers' strides at one instant run in `ARC-333` rank order |
| INV-RP-5 | Replay: a save written by the new build replays byte for byte. A save written before RP-a (or RP-b1, for a seat-model change that reaches facts) is refused by name, never silently continued |
| INV-RP-6 (RP-b1) | For a rule or motivated seat, the expected number of initiatives of each kind per world hour equals that kind's rate, at every cadence with `Σλ·Δt ≤ 1`. A cadence beyond that bound is refused at start, by name |
| INV-RP-7 (RP-b1) | Reactive behaviour is per stimulus: each line addressed to a seat is considered for a reply exactly once, within one world second, in both hosts |
| INV-RP-8 | Headless first: everything above is tested without a renderer and without a model |

---

## 3. Reversal rationale (for the decision record)

**What was decided, and why it no longer holds.** On 2026-10-08 the operator wanted a day faster than real time that
must not change "how fast a character walks, animates, falls or talks" (ARC-67). The design therefore classified
walking as *embodied*: a cadence of requests from whoever drives the body, never a world duration (ARC-67 item 2,
ARC-75 item 7). Hosted consult cadence moved to wall seconds for the same reason (QTW-13). Movement then knew no speed,
and each host chose one: 0.045 m/s in `run`, 0.11 m/s hosted at 12×, 1.34 m/s in Lakeside.

**The evidence that reverses it.** The research requirement of 2026-12-12 is that social simulation uses the game's
full mechanisms and drops only rendering. The audit shows that this classification makes walking speed a property of
the *host* (§1.3). The same world, seed and decision list then give different walk durations (×2.5 between `run` and
hosted Market Town), different lateness, and different encounters on the way. That breaks `CLAUDE.md` §1.1's rule that
simulation rules are shared across headless, 2D and 3D entry points. A rule that differs per host is the defect ARC-67
itself named ("headless and hosted runs would diverge") and rejected for packs. It slipped in for walking, because the
cadence belonged to nobody.

**What is chosen instead.** Walking speed is a world rule owned by movement (R-1), at the measured preferred speed of
pedestrians. The time scale stays host pacing that no rule reads (INV-RP-2). Its visible consequence follows by
arithmetic: at scale *s*, a walk is drawn *s* times faster on screen. Of the 2026-10-08 requirement, "the scale must not
change how fast a character walks" is the part withdrawn. The part that the scale must not change *talking*, falling or
animation physics stays.

**What is not reversed.** Option D of step-19 (world durations divided by the scale) stays rejected: it would read the
scale in a rule. `move` stays a per-request bound (ARC-26 L-1, Q-RP-2; bounded in speed since 2026-12-29, `ARC-431`). Calendar time, the host journal, pause and live
rescaling (ARC-67, ARC-69) are unchanged. QTW-13's rule (the hosted lattice in wall seconds) stays, because after RP-b1 a
lattice period only changes granularity.

---

## 4. RP-a — walking speed is movement's

### 4.1 The speed (D-RP-1)

- **Default: 1 340 mm per world second.** Weidmann (1993), *Transporttechnik der Fussgänger*, ETH Zürich, Schriftenreihe
  IVT 90: the mean free walking speed of pedestrians is 1.34 m/s (SD 0.26 m/s). The repository already cites this value
  (`action.rs:174-178`). Corroborated by Bohannon (1997), *Age and Ageing* 26:15–19: comfortable gait 1.27–1.46 m/s for
  adults aged 20–59.
- **Configuration.** The optional `configure/movement.yaml` sets `walking_speed_mm_s` (an integer, 300 … 2 500; refused
  at assembly outside that range, naming the file and key). It uses the ARC-61 seam, like every pack's configuration.
- **Per person.** An optional `gait: { speed_mm_s: N }` section in a person file. Movement owns the section and reduces
  it into a `Gait` component; its absence means the world default.
- **No seeded distribution in RP-a** (Q-RP-3). The person model holds no age or sex, and the only evidenced spread
  (Bohannon & Andrews 2011, *Physiotherapy* 97:182–189: normal walking speed by age decade and sex) needs both.
  Drawing from Weidmann's SD alone would invent a structure the person model does not have.
- **`WALK_STRIDE`** stops being a constant. One stride is one world second of walking at the walker's speed. It is
  still below `MAX_STRIDE` (2 000 mm), so every stride remains one `move` would allow. The configuration's upper bound
  of 2 500 is therefore checked against `MAX_STRIDE`: a speed above 2 000 mm/s takes two strides a second, so the tick
  stays 1 s and each stride stays ≤ `MAX_STRIDE`.

### 4.2 The walk as a Process (D-RP-2)

```text
walk-to (resolve)   plan as today; insert Walking; walk-started
                    if no stride clock is running: start the world's stride clock, due at now + 1
stride clock wake   for each walker, in ARC-333 rank order (Walking::started, then entity id):
                      walk::step as today (account last stride, re-plan, stall, arrive …), with the
                      stride length = the walker's speed × 1 s
                      Stride → reachable + presence::arrivals (resolvers: bodies) → Walking updated
                      End    → walk-ended, Walking removed
                    walkers left? reschedule the clock to now + 1 : end the clock
move / walk-to      walk-ended { stopped | replaced } as today; the clock keeps going for the others
```

- **One world-level Process (the "stride clock"), not one per walk.** All strides at one instant run in a stated order
  (INV-RP-4) in a single wake. ARC-333's rank then decides who moves first, by rule rather than by the kernel's sequence
  numbers.
  - *Rejected:* one Process per walk. Its order at a shared instant would be emergent: the scheduling order, which
    equals the order walks started except for same-instant starts, which follow dispatch order rather than entity id.
    Nothing needs to interrupt one walk through the kernel (`move` and `walk-to` already end walks).
  - Participants: the walkers. It is uninterruptible (nothing asks today); a later need is an addition.
- **No walker, no Process.** The clock exists only while somebody walks, so an idle world pays nothing (`run` skips idle
  time as before).
- **The first stride is one second after `walk-to`.** A walk of length *L* in an open place ends after
  `ceil(L / speed)` strides, so it takes `ceil(L / speed)` world seconds. A doorway crossing remains one stride.
- **Ended walks** behave as today: arrival recognised in the same wake through presence's `arrived` (movement's
  `react`), plus the stall, re-plan and wait counters (`STALLS_MAX` 3, `REPLANS_MAX` 8, `WAITS_MAX` 20). These count
  strides, which are now seconds. `WAITS_MAX` therefore becomes 20 s of waiting, and its rationale (a queue of four or
  five clearing a single-file door at one or two strides a person) holds per stride.
- **Facts:** the same `arrived`, `stopped-short`, `walk-ended` facts, now caused by the Process
  (`Causation::Process`), not by a `walk-step` request. A reader that keyed "who walked" on the cause must key on
  `walk-started` instead. That is an audit item in commit a3 (`run`'s tally) and a4 (the LM controller's ingestion).

### 4.3 `walk-step` is removed (D-RP-3)

Rule 12 (no early compatibility debt) forbids keeping a request that does nothing. Movement stops providing
`walk-step` and stops offering it, and every sender is removed (§1.1 table). A client or tool that still sends it gets
`NoSupportedInteraction` / unknown action, which is the kernel's existing answer. `docs/reference/agent-tools.json` and
`server/PROTOCOL.md` §6.2 drop it. Clients and controllers learn that a walk is in progress from the disclosed `walking`
record, as today.

### 4.4 Disclosure (D-RP-4, D-RP-6)

- `walking { destination, next, speed_mm_s }`: clients draw a walk at the speed the world uses (§4.6).
- `ways` gains `speed_mm_s` (the observer's own). ARC-281 is amended: movement still discloses no duration, but the
  speed makes one computable. The commute band's estimate becomes
  `strides(way) × 1 s`, with `strides = ceil(length / speed) + doors + 1` (`commute.rs:154-187`), so `Consult::stride`
  goes (D-RP-5).

### 4.5 Hosts (D-RP-5)

| Host | Change |
| --- | --- |
| `run` | No stride rounds for walking. In-process seats are consulted on the lattice only (RP-b1 adds reply consults). The seat cap for in-process seats becomes `pace − 1` (lattice offsets `k < pace`). `--stride` is renamed `--step`: the step period of lockstep **external** seats only (Q-MA3b-1's "reply within 30 world s"), default 30, with the cap `step − 1` for external seats. The activity line's `move` column counts `move` + `walk-to` (it counted `move` + `walk-step`; trial-a Check 2's relation "every seat moves" is preserved). `RUN_STEP` is renamed `LOCKSTEP_STEP` |
| `run --cognition` | `lockstep.py` `_stride` is removed. Steps continue at `--step` for trigger detection |
| `server --town` | `PacedSeat` drops the walking state, `step` and `EMBODIED_STEP`. It is consulted only on its lattice (`cadence × scale`) |
| Hosted LM (`SeatRunner`), SDK pacer, MCP agent | The pacer goes (`sdk/python/src/mineworld_sdk/pacer.py`, its tests, `clients/agent` `player.py`) |
| Server runtime | Unchanged: `advance_to` fires the stride clock's wakes like any Process. At scale 12, 12 strides per walker reach clients per wall second |
| Launcher | Unchanged |

### 4.6 Clients (D-RP-7) — animation speed must match world speed

- **Other people walking (2D and 3D).** Draw at `speed_mm_s × time_scale` of wall time. Both are disclosed: the speed in
  `walking`, and the scale in `welcome.world.time_scale` and the `clock` frame (`ARC-69`). The gait animation's playback
  rate is that drawn speed divided by the clip's authored speed. At scale 1 that rate is 1.0; at 12× the cycle plays 12×,
  which is the honest picture of a fast-forwarded world. The 3D clamp `[WALK_SPEED, JOG_SPEED]` becomes
  `[0, speed × scale]`, and the 2D `WALK_SPEED` constant is replaced by the disclosed value.
- **The player's own click walk** is now the world's walk, drawn like everyone else's. The `walk-step` timer goes.
- **The player's keys** stay client physics reporting `move` (ARC-26 L-1). By default their wall speed is the 1.45 m/s
  clip speed, which at scale 12 is 12 times slower than every other person. Q-RP-2 decides: the recommendation is that the
  client scales its key-walking speed to `own speed_mm_s × time_scale`, so that the player walks like everyone else, with
  no server change.
- **N2: key walking at 12×, against `MAX_STRIDE` and the request budget.**
  - Today the clients report a `move` every 0.5 m or 20° (`walker.gd` `REPORT_M`, the 3D slice's same cadence), and
    never run more than `STRIDE_M` 1.9 m ahead of the last accepted position. So every request is ≤ 1.9 m < `MAX_STRIDE`
    2 m at any speed: the run-ahead clamp, not the report distance, is what bounds a request.
  - Under Q-RP-2 (A) at 12× the player walks 16.1 m/s of wall time. At a 0.5 m report distance that is 32 requests per
    wall second, above ARC-97's sustained budget `R = 10` wherever a budget is set.
  - a5 therefore makes the report distance `max(0.5 m, drawn speed / 8 per s)`, capped at 1.9 m. At 12× that is about
    1.9 m and 8.5 requests per second: within `R`, and each request within `MAX_STRIDE`.
  - Corrected by #1050: the body moves in steps, 0.27 m each at 12×, so a report asked for at 1.9 m came at up to 2.1 m
    in 3D and was refused, and in 2D the run-ahead clamp dropped the step and the body stood still. The report now comes
    one step short of 1.9 m, never two within a tenth of a second while a key is held (one request of the
    budget), and the keys go no faster than that allows: 1.9 m in a tenth of a second and one frame, 16.3 m/s at 60 frames a second (in 3D a
    ceiling of 19 m/s before, which asked 12 times a second with the run key at 8×; in 2D no ceiling). Both clients take
    it from `MineWorldKeyReports`.
  - **The ceiling this exposes:** with `MAX_STRIDE` 2 m per request and `R` 10 per second, no budgeted client can walk
    faster than 20 m/s of wall time. At 24× (32 m/s) the player's keys are therefore capped below everyone else's
    speed: about 0.7 m/s of world time.
  - This is recorded under Q-RP-2. Option (C), a server-side speed bound expressed in world time, is the durable remedy;
    raising `MAX_STRIDE` is not, because it is a per-request bound kept for its own reasons (ARC-26).
  - a5's validation drives the 2D key path (`tools/cli/tests/request_rate_2d.rs`, the operator-machine test) at scales
    1 and 12. It asserts every request ≤ 1.9 m, no `rate_limited` under `--request-budget 10/80`, and the p99 request rate.
- **N2: the arm tables of #801/#802 (S26-ac, S26-ad) at 12× playback.**
  - Those PRs bake arm clearance offline per clip frame and look it up by the clip's frame index.
  - A faster playback changes how fast frames advance, never which pose a frame holds, so the tables stay valid at any
    rate.
  - a5 verifies that the lookup is keyed by clip time, not wall time. A probe at playback rate 12 compares the arm pose
    with the baked table for every sampled frame (zero mismatches).
  - At 12× a 60 fps renderer shows roughly every 6th to 12th frame of a walk cycle. That is a presentation matter
    (visible strobing), recorded for the visual review. It does not touch the clearance tables.
- **Checks.** `clients/3d-spike/scripts/slice/slice_probe.gd:821` ("walking speed m/s", 1.30–1.50) becomes "drawn speed
  = disclosed speed × scale, ±5 %". The 2D client test `tools/cli/tests/client_2d.rs` (the paced walk) is rewritten to
  assert positions per world second.

### 4.7 Hosted play feel (input to Q-RP-1)

| Time scale | On-screen walking | Crossing a 100 m street | Day length (wall) |
| --- | --- | --- | --- |
| 1 | 1.34 m/s (real) | 75 s | 24 h |
| 6 | 8.0 m/s | 12.5 s | 4 h |
| 12 (Market Town and Social Café today) | 16.1 m/s (58 km/h) | 6.2 s | 2 h |
| 24 | 32.2 m/s | 3.1 s | 1 h |

Under R-1 there is no setting in which a hosted day is shorter than real time *and* people walk at a natural pace on
screen. Precedents: real-time worlds walk at natural speed (the *Animal Crossing* series runs on the real clock), and a
fast-forward visibly speeds everyone up (*The Sims*' speed 2 and 3). Games that compress the day while keeping natural
on-screen walking (*Stardew Valley*, *The Sims* at speed 1) have exactly the host-dependent walking R-1 removes.

### 4.8 Bodies at the new speed

The stride length is unchanged (≤ 1 340 mm by default). Each stride's resolution (corridor, head-on bias, nudges,
pushes, Rapier contact checks, give-way) is therefore the same computation on the same geometry. Two things change, both
to be tested:

1. **Simultaneity.** In `run` today, seats stride at distinct instants (offsets `k`). Now every walker strides at the same
   instant, in rank order. ARC-333 already ranks walkers and its tests already drive several walkers "in the same step"
   (`systems/bodies/tests/walkers.rs`), so this is the case ARC-333 was designed for.
2. **Counters in world time.** `WAITS_MAX` (20) = 20 s, `STALLS_MAX` (3) = 3 s. A deadlock now ends in 20 s instead of
   10 min. That is more realistic, and it is measured: the stalled-walk count for Market Town, 30 days, before and after,
   is reported in a6. More than double today's count is a finding brought to the operator, not a constant to retune.

### 4.9 Determinism, replay, save break

- The stride clock's state (`Walking` per walker plus the Process's due instant) is persisted like every component and
  Process. A resumed world continues mid-walk.
- `movement` `VERSION` goes 3 → 4. `Walking`'s schema version is bumped. The `walk-step` action type leaves movement's
  declaration. An old save is refused with `PersistedSystemOutdated { system: movement, saved: 3, running: 4 }`
  (`persistence/src/error.rs:71-81`). `bodies` `VERSION` 12 → 13 only if bodies' code changes (it should not; a3 records
  which).
- Tests that read legacy saves (`tools/cli/tests/sleep_until.rs` with `fixtures/pre-n2-market-town`,
  `tools/cli/tests/food_energy.rs` with `fixtures/pre-fe-save`) expect a refusal for another reason (drift). The movement
  refusal may now fire first. Each such test asserts "refused by name, save untouched", with the name it now gets. This
  is recorded per test, never by loosening the assertion to "any error".
- **Research consequence:** saves from experiments-1 and experiments-2 cannot be resumed on the new build. In-flight
  arms finish on their pinned binary (Q-RP-10).

### 4.10 Goldens and baselines (re-record plan)

Every golden is re-recorded in the commit that changes the behaviour it pins, with its `SOURCE.md` or header updated to
name the commit and the reason. A diff is explained in the commit's evidence (walks ≈ 30× shorter in `run`, 12× in
hosted-like runs, and counts moved), never accepted blind.

| Golden | Path | Expected change |
| --- | --- | --- |
| Decision-list summaries | `tools/cli/tests/fixtures/decisions/*.txt` | walk counts, stride counts, facts, fingerprints |
| Lakeside doorways-only | `tools/cli/tests/fixtures/lakeside/doorways-only-30d-seed7.txt` | as above |
| Posture life (3 worlds, 3 days) | `tools/cli/tests/fixtures/posture_life/*.txt` | sit/stand timing |
| Pre-N2 two-day summary | `tools/cli/tests/fixtures/pre-n2-market-town/run-seed-7-days-2.txt` | the "decide exactly as before" comparison moves to a fresh base recording |
| Agent client and observation fixtures | `clients/agent/tests/fixtures/market-town-*.json`, `tests/fixtures/observations/needs/market-town-food-energy.json` | `walking` gains `speed_mm_s`; no `walk-step` offer |
| Protocol evidence | `clients/protocol/evidence/request-*.json`, `transcript-2d-sit.log` | regenerated by `clients/protocol/run.sh` |
| `run` tests using `--stride` | `tools/cli/tests/{run.rs,run_restart.rs,demo_a.rs,client_2d.rs,request_rate_2d.rs}` | flag renamed; walking expectations per world second |
| Nightly verdicts and trial-a examples | issue #298; `trial-a-social-sim.md` "Example at" blocks | examples refreshed after merge; relations unchanged (§8) |
| Research baselines | experiments-1/2 manifests | not comparable across RP-a; reported as pre-RP and post-RP (Q-RP-10) |

### 4.11 RP-a commit plan

Each commit tracks implementation, deterministic validation and LLM logic review as separate items.

#### a1 — decision record and specification amendments

- **Goal:** the documents say what the code will do (§2.2 of `CLAUDE.md`) before the code does it.
- **Scope:** new `docs/decisions/ARC-391.md` (walking speed is movement's world-time rule; §3 as rationale) and its
  index entry. Dated amendment notes on ARC-67 (item 2 for walking; item 4's rationale), ARC-75 (items 2, 3 and 7,
  option (a)), ARC-281, ARC-341, step-19 §4 (a pointer note under QTW-13 and option D), and step-09 L-12 (closed).
  `CORE_CONCEPTS.md` §17: walking is calendar time. `server/PROTOCOL.md` §6.2: no `walk-step`; `walking.speed_mm_s`.
  `MODULE_SPEC.md` where it names `--pace`/`--stride`.
- [x] Implementation: the records above. `docs/decisions/ARC-391.md` (new) and its index row; dated notes on
  `ARC-67` (`## ARC-67 note`), `ARC-75` (Amendment 2), `ARC-281`, `ARC-341`; step-19 §4.2 (option D stays rejected)
  and §4.4 (under QTW-13); step-09 L-12 (CLOSED); `CORE_CONCEPTS.md` §17 (calendar time includes walking; rule 5);
  `server/PROTOCOL.md` §6.2 (walking somewhere; key report spacing, N2); `MODULE_SPEC.md` (the walk paragraph,
  `WAITS_MAX` in seconds, `Consult::stride`/`step` removed, the LM pacer, `server --town` and `run` rows, the
  `run` consult paragraph, the activity column); D-LDL-7 note in `pr-lm-daily-life.md`.
- [x] Validation: the repository has no Markdown link checker; `python3 scripts/check_decision_ids.py` → "292
  decision ids, all distinct; index current" (PASS); `python3 scripts/check_doc_headings.py` → "274 numbered
  sections across 381 documents, none duplicated" (PASS); `git grep -n "walk-step\|RUN_STEP\|--stride" docs/*.md
  server/PROTOCOL.md` leaves only `docs/guide/13-when-something-is-refused*.md`'s sample `run` output (re-recorded
  in a6 from a real run) and `MVP_STATUS.md`'s history rows (PASS). Every amended record names `ARC-391`.
- [x] Review: terms checked against `CORE_CONCEPTS.md` (`Process`, `Event`, `System Pack`, `World Pack`); the
  amendments state what is reversed and what stays (option D, `ARC-67` item 3, QTW-13's rule, `ARC-26` L-1); the
  three bounded deviations of a2 (§4.12) are recorded in ARC-391 rather than hidden. No requirement relaxed.
- **Acceptance:** each record in §1.5 carries a dated note pointing to ARC-391; no spec still says walking takes no
  calendar time.

#### a2 — movement: speed, gait, stride clock; `walk-step` removed

- **Goal:** INV-RP-1, INV-RP-3, INV-RP-4 in the pack that owns them.
- **Scope:** `systems/movement/src/{action.rs, component.rs, system.rs, walk.rs, lib.rs, codec.rs}`; a new `clock.rs`
  (the stride clock's `ProcessKind` and wake); the configuration decoder; `Gait`; `VERSION` 4. Tests
  `systems/movement/tests/{walk.rs, wayfinder.rs}`, `systems/bodies/tests/{walkers.rs, scenarios.rs}`,
  `systems/posture/tests/{seated_routing.rs, shipped.rs}`, `systems/sleep/tests/support/mod.rs` and
  `tests/acceptance/tests/client_rules.rs` move from sending `WalkStep` to advancing world time. Non-goals: bodies'
  resolution, `move`, wayfinders, the `walking` disclosure's other fields.
- [x] Implementation: as §4.1–4.4, with D-a-1 … D-a-3 (§4.12). New `src/clock.rs` (`StrideClock`, `wind`, `unwind`,
  `wake`, `stride`) and `src/gait.rs` (`WalkingSpeed` 300 … 2 000, `WALKING_SPEED` 1 340, `Gait`, `MovementConfiguration`,
  `MovementConfigured`, `GaitDeclared`, the `movement-settings` Process, `walking_speed`, the `PackConfiguration` and
  `AuthoredSection` impls); `system.rs` (VERSION 4, declaration, `wake`, wind on a new walk, unwind on `move` and on
  arrival, `walking.speed_mm_s`, self-disclosed `gait`, `walk-step` removed); `walk.rs` (`step` takes the stride
  length); `component.rs` (`Walking.strode`, schema 3); `action.rs` (`WalkStep`, `WALK_STRIDE` removed; counters in
  seconds). Tests migrated from `walk-step` requests to world seconds: movement `walk.rs`, `wayfinder.rs`, support;
  bodies `walkers.rs` (D-a-4), `scenarios.rs`, support (`tick`, `walking`); posture `seated_routing.rs`,
  `shipped.rs`, support (`advance`); sleep support; `worldpack/tests/social_cafe.rs`; `worldpack/tests/configuration.rs`
  (presence as the unconfigurable example; a new movement configuration/gait test). `tests/acceptance/tests/client_rules.rs`
  moves with the clients (a5).
- [x] Validation:
  - Integration: `systems/movement/tests/clock.rs` (new):
    - (i) an open-place walk of length *L* ends `arrived` at `started + ceil(L/1340)`, with every stride 1 340 mm except
      the last;
    - (ii) a per-person `gait` of 1 000 mm/s takes `ceil(L/1000)` s;
    - (iii) three walkers started at different instants stride in rank order at a shared instant (the fact order in the
      wake);
    - (iv) the clock Process exists iff somebody walks;
    - (v) a save and resume mid-walk continues the same strides (restart property);
    - (vi) replay of that save is byte-identical.
  - Bodies: the existing `walkers.rs` cases (same door, head-on door, queue, street leg) pass with the clock driving
    them; the queue case's `WAITS_MAX` bound is read in seconds.
  - Negative: `walking_speed_mm_s` 0, negative, > 2 500 or non-integer is refused at assembly, naming the key; a
    `walk-step` request is refused as an action no system provides; a pre-RP save is refused `PersistedSystemOutdated`.
  - Commands: `cargo test -p mineworld-movement -p mineworld-bodies -p mineworld-posture -p mineworld-sleep`; `cargo
    clippy -p mineworld-movement -- -D warnings`.
  - **Evidence (2026-12-13, working tree on `1f4fad955`):** `cargo test -p mineworld-movement -p mineworld-bodies -p
    mineworld-posture -p mineworld-sleep -p mineworld-worldpack` — every suite `ok`, none failed, 2 min 40 s (PASS);
    `tests/clock.rs` 6/6 (i)–(vi) plus the range refusal; `cargo clippy` of the same five crates `--all-targets -D
    warnings` clean (PASS). Negative cases: `walk-step` answered `Unavailable` (`walk.rs`
    `every_refusal_is_the_one_its_rule_names`); speeds 0, −5, 2 001, 2 500, 1.5 and a string refused when read
    (`clock.rs`), 2 600 and 0 refused through the real loader naming file, line 1 and the bound, a `gait` of 100
    refused naming line 4 (`worldpack/tests/configuration.rs`) (PASS). The pre-RP save refusal
    (`PersistedSystemOutdated`) is exercised by `tools/cli` resume tests in a3, where the CLI builds again. Mutants
    M-a1 … M-a4 killed (§4.12).
  - The CLI, cognition and clients do not build against this commit alone (`WalkStep`, `Consult::stride`); a3 … a5
    follow on the same branch.
- [x] Review: ownership — movement writes only `Walking`, `Gait`, `Passages` and its own Processes (`stride-clock`,
  `movement-settings`); `git grep time_scale -- systems/` is empty; `system.rs` 573 lines (≤ 800), `clock.rs` 194,
  `gait.rs` 300. No kernel, contract or `Person` change. Bodies' version is unchanged (no bodies source change).
- **Acceptance:** the six clock cases and every migrated test pass; `git grep WalkStep -- systems` is empty.

#### a3 — hosts and in-process models stop stepping walks

- **Goal:** no host paces a walk (D-RP-5).
- **Scope:**
  - `tools/cli/src/run.rs`: rounds only for external seats; `--stride` → `--step`; caps; activity line; `RUN_STEP` →
    `LOCKSTEP_STEP`.
  - `tools/cli/src/main.rs` (the flag), `tools/cli/src/hosted.rs` (`PacedSeat`, `EMBODIED_STEP`),
    `tools/cli/src/lockstep/frames.rs` (if a frame names the stride).
  - `cognition/decision/src/model.rs`: `SeatModel::step` and `Consult::stride` removed.
  - `cognition/rule-controller/src/{act.rs, commute.rs, paced.rs}` and `cognition/motivated/src/model.rs`: the commute
    estimate reads the disclosed speed.
  - Test fixtures that use `--stride`.
- [x] Implementation. `cognition/decision` (`Consult::stride`, `DecisionModel::step`, `SeatModel::step` removed);
  `rule-controller` (`commute.rs`: `strides`/`estimate`/`lead` take the walker's `WalkingSpeed`, read from the
  self-disclosed `gait` by `commute::speed`; `due`/`holds`/`errand_fits`/`leave_by` lose their stride argument;
  `paced.rs` `commuting(commute)`, `step` and `WalkStep` removed; `act::step` removed; `needs.rs`);
  `motivated` (`decide` loses `stride`; `step` removed; `options.rs`); `scheduled` band (no step between lattice
  instants); `price-reporter`; `tools/cli/src/run.rs` (a time-ordered `(instant, seat)` schedule: in-process seats
  on their lattice only, external seats every `--step`; caps `pace − 1` and, with external seats, `step − 1`;
  `first_due` for resume; `LOCKSTEP_STEP`; activity `move` = `move` + `walk-to`); `main.rs` (`--step`);
  `hosted.rs` (`PacedSeat` lattice only; `EMBODIED_STEP` gone); lockstep `hello.step`. The estimate table
  (`cognition/rule-controller/tests/estimate-table.json`) is re-cut by hand for speeds. CLI tests migrated:
  `run.rs` (the cap test), `run_restart.rs` (the late walk 1.4 km), `walking.rs`, `walking_pace.rs` (NW-9 reversed:
  world-time speed at every scale), `item_names.rs`, `ac7_many_players.rs`, `support` (`walk_there` waits for the
  world's walk; `walk_ended`), `walk_parity.rs` (new).
- [x] Validation (2026-12-13, working tree on `91930dd2d`):
  - `cargo test --no-fail-fast` of `mineworld-decision`, `-rule-controller`, `-motivated`, `-scheduled`,
    `-price-reporter`, `-installed-models`: all `ok` after two literals re-derived by hand (commute window 12 + 318 s;
    the sleep cut 354 min) (PASS).
  - Through `with-slot.sh`: `cargo test -p mineworld-cli --bin mineworld --test run --test run_restart --test
    walk_parity --test walking --test walking_pace --test ac7_many_players --test item_names`. First pass: bin 18 ok,
    run 4 ok (the 300-day determinism included), run_restart 2/3 (the late walk was over by 23:45:37: the walker
    had wandered next to the door — fixed by idling it in a field 1.4 km away), walk_parity 1 ok (65 s), walking 7/9,
    walking_pace 1/2, ac7 ok, item_names ok. Fixed: walking's world-time case used a route the hall's slot wall bends
    (now a clear north leg) and counted the genesis placement; NV-4's uninterrupted run now advances at the same
    instants as the killed one (each advance is a journal row); walking_pace's duration tolerance is the 10 Hz
    frames' sampling (2 + s/5 s). Re-run: walking 9/9, walking_pace 2/2, run_restart 3/3 (PASS).
  - Measured by walking_pace: median 1 340 mm per world second at 1×, 6×, 12× and 24×; 1 346, 8 075, 15 821 and
    32 433 mm per wall second (PASS: INV-RP-1 across scales).
  - `walk_parity.rs`: run, server 1× and server 12× give the identical first walk (PASS). (d) `run --cognition` is
    not part of this test: the lockstep path is exercised by `cognition/lm-controller/tests/test_lockstep_run.py`.
  - `tools/cli/tests/walk_parity.rs` (new, the parity test, §7.1).
  - `cargo test -p mineworld-cli --test run --test run_restart --test demo_a`.
  - The commute tests (`commute_tests.rs`, motivated `commute_tests.rs`) assert lead times from the disclosed speed.
  - Negative: `run --stride 30` fails with clap's unknown-argument message, and the release note names `--step`.
- [x] Review: no rule moved into a host (hosts lost their walking logic); the lockstep head-actor adjustment
  (`begun.start -= 1`) is unchanged and `first_due` resumes each seat at its first instant ≥ start (unit-tested);
  `run.rs` 810 lines (808 before; the two tests that replace the stride-round test add the growth). M-a5 as written ("PacedSeat multiplies a walking parameter by the scale") has no
  site: `PacedSeat` holds no walking parameter any more; `walk_parity.rs` (c) and `walking_pace.rs` hold any
  host-side speed to 1 340 mm per world second. RP-b1 shares `run.rs`/`hosted.rs`: whichever merges second rebases.
- **Acceptance:** `git grep -E "walk-step|WalkStep|EMBODIED_STEP|RUN_STEP" -- tools cognition/decision
  cognition/rule-controller cognition/motivated` is empty; the parity test passes.

#### a4 — LM controller, SDK and agent client

- **Scope:** `cognition/lm-controller/src/mineworld_cognition/controller/{lockstep.py, seat.py, intent.py, situation.py}`;
  `sdk/python/src/mineworld_sdk/{pacer.py, ways.py}` and `sdk/python/tests/test_pacer.py` (removed); `clients/agent`
  (`player.py`, `models.py`, tests and fixtures); `docs/reference/agent-tools.json`. The situation text tells a model
  how long a way takes, from the disclosed speed, in minutes. If LDL's implementation (#825's design) is on `main` by
  then, its `reached` trigger is re-anchored on the disclosed `walking` record (§9), and LDL's resume-equality test (M7)
  and C3 scripted count are re-run.
- [x] Implementation. SDK: `ways.py` (speed-based `strides`/`estimate`, `speed()` from `gait`,
  `WALKING_SPEED_MM_S`), `pacer.py` and `test_pacer.py` removed, `wire/lockstep.py` `Hello.step` (with a3). LM
  controller: `lockstep.py` (`_stride`, `_walking`, `_stride_taken`, `SeatState.walking`, `stride_s` removed),
  `seat.py` (the pacer, `_walking`, `_step`, `_time_scale` removed), `situation.py`/`consult_inputs.py` (minutes
  from the seat's `gait`), `lockstep_host.py`, comments in `intent.py`, `validate.py`, `deadline.py`. Agent client:
  `player.py`, `handle.py` (no pacer), `view.py`/`disclosed.py` (`plans` from `gait`), `models.py`;
  `docs/reference/agent-tools.{json,md}` regenerated (`mineworld-agent schema [--markdown]`). Tests: `test_ways.py`,
  `test_lockstep_seat.py` (a walking instant submits no stride), `test_leave_early.py`, `test_controller_resilience.py`,
  `scale_harness.py`, `test_info.py`, `test_play_market_town.py`/`test_play_mcp.py` (no `walk-step` frame at all);
  the fixture recorders no longer send `walk-step`, and `clients/agent/tests/fixtures/SOURCE.md` notes that the
  recordings predate RP-a (kept as recorded; the renderer ignores the action). LDL (#825) has not landed, so its
  `reached` re-anchoring is LDL's (D-LDL-7 note, a1).
- [~] Validation: `pytest cognition/lm-controller/tests/test_lockstep_seat.py
  cognition/lm-controller/tests/test_controller_resilience.py sdk/python/tests clients/agent/tests` (ruff and pyright
  per `.structured-coding/standards.md`); a recorded-cassette lockstep run (no paid call) of one world day completes
  with the same fact log twice.
  - **Evidence (2026-12-13):** `ruff check`, `ruff format --check`, `pyright` over `sdk/python
    cognition/lm-controller clients/agent`: clean (PASS). `pytest sdk/python/tests`: 172 passed (PASS).
    `pytest clients/agent/tests`: 357 passed, 7 failed on first run — the regenerated tool reference and the two
    play tests' pacing assertions — then the 15 re-run all passed (PASS). Through `with-slot.sh`, `pytest
    test_lockstep_seat test_leave_early test_place_labels test_lockstep_closings test_controller_resilience
    test_lockstep_run`: 46 passed, 2 failed. `test_leave_early`'s script rule waited for now ≥ leave-by, which a
    one-minute walk puts between two asks; it now goes when the next ask would be late (10/10 PASS).
    **Was open (FAIL), diagnosed 2026-12-13 (resume session, `ad3788603`):**
    `test_lockstep_closings::test_a_fixed_polite_loop_…` — 6 encounters, 5 suppressed repeats. Five encounters
    are the 5-line thank-you loop, each closed by one suppressed repeat. The sixth (10:00:30, seed 7) is **one
    line**: Alice greets Bob while person 16 (a rule seat) spoke to him at 10:00:06; Bob's step at 10:00:31
    answers 16, Alice's line is a superseded trigger (`superseded_triggers` 2), and silence closes a
    conversation that never looped. World-time walking brought the third person there; the repeat guard (CC-b
    G5) is correct. The relation now counts loops (encounters of ≥ 2 lines) against suppressed repeats and
    requires every one-line encounter to show as a superseded trigger; no bound widened. `pytest
    test_lockstep_closings.py` 4/4 (PASS, 143 s, through `with-slot.sh`).
  - The recorded-cassette lockstep run is `test_lockstep_run.py` (passed in the set above).
- [x] Review: no wall-clock pacing left in any walking path (`git grep -n "pacer\|walk-step\|WALK_STEP" --
  sdk/python/src cognition/lm-controller/src clients/agent/src` is empty).
- **Acceptance:** no Python sender of `walk-step`; cassette replay is deterministic.

#### a5 — clients draw the world's speed

- **Scope:** `clients/2d/scripts/{walker.gd, intents.gd, scene/objects.gd}`; `clients/3d-spike/scripts/slice/{figures.gd,
  player_seat.gd, intents.gd, slice_probe.gd}`; `clients/3d-spike/scripts/player.gd` per Q-RP-2;
  `clients/protocol/{checks/rev2_check.gd, demo/demo.gd, run.sh}`; locale strings that name pacing.
- [x] Implementation: §4.6. 2D: `walker.gd` (no `walk-step`: the walk is followed while the own `walking` record is
  disclosed; drawn speed = disclosed `speed_mm_s` (or `gait`) × time scale; keys at that speed; report distance
  `min(1.9 m, max(0.5 m, drawn / 8))`; jump threshold scales), `scene/people.gd` (walkers drawn at their
  `speed_mm_s` × scale with `move_toward`; others smoothed as before), `app.gd` (time scale from welcome and
  `clock`), `intents.gd` (`walk_step` removed), `scene/objects.gd`. 3D: `slice/figures.gd` (drawn speed from
  `walking.speed_mm_s` × scale, place-gap and cap scale with it), `slice/slice_link.gd` (time scale, own `gait`,
  report distance as 2D), `player.gd` (keys at `world_speed × time_scale`, ceiling `KEY_CEILING` 19 m/s =
  1.9 m × 10 reports/s, §4.6 N2), `slice/player_seat.gd` (walk to a seat followed, not paced), `slice/intents.gd`.
  Protocol module: `checks/rev2_check.gd`, `demo/demo.gd`, `ADOPTION.md` §4.2. `tests/acceptance/tests/client_rules.rs`:
  the two `walk-step` literals removed (44 → 42).
- [~] Validation: `python3 scripts/ci_gdparse.py` through `with-slot.sh`: clients/2d PASS (75 scripts),
  clients/3d-spike PASS (170), clients/protocol PASS (19). **Not yet run / not yet migrated (open):** the
  stub-driven 2D tests (`tools/cli/tests/client_2d.rs` and its stub `godot2d/mod.rs`, which still answers
  `walk-step`s and asserts pacing), `client_2d_bodies.rs`, `client_2d_sit.rs`, `client_3d_market.rs`,
  `ac13_semantic_parity.rs`, `request_rate_2d.rs` at scales 1 and 12, the protocol evidence (`clients/protocol/run.sh`),
  the drawn-speed probe check (`slice_probe.gd` "walking speed") and the 12× captures; M-a6 not yet run.
  - **Resume session (2026-12-13, `f3d469dbb` and after):**
    - The 2D stub (`godot2d/mod.rs`) walks a walk itself, a 1.34 m stride per world second at its time scale (told
      in the welcome), disclosing `walking.speed_mm_s`; `walk-step` is no action there. `StubScript` scripts
      strides (`resolve`, `teleport_after`, `stall_after`). `client_2d.rs`: a walk is one `walk-to`; a refused walk
      and a world-stalled walk both end the walk here; the café walk's strides are `Causation::Process` arrivals,
      none a request's; the relaunch oracle reads where the world put carol (her walk goes on without the client
      until the `move` ends it, and bodies may stop it short: 15 mm off the asked point); the reconnect run waits
      for the third `walk-to`. `client_2d` 12/12 (PASS).
    - **The probe check (§4.6 "Checks").** Rather than a constant row in `slice_probe.gd` (whose
      `Player.WALK_SPEED` row stays: it is the clip's authored speed), the check measures what is drawn:
      `client_2d.rs` `a_walk_is_drawn_at_the_worlds_speed_times_the_scale` (2D walker, stub at 1× and 12×, median
      drawn speed against the wall clock) and `drawn_speed_3d.rs` + `slice/drawn_speed_check.gd` (a real
      `SliceFigures` figure walked by a scripted world at 1× and 12×; drawn speed and gait speed = clip speed ×
      playback rate). Measured: 3D 1.327 m/s at 1× (want 1.340), 15.84–15.95 at 12× (want 16.08); 2D within 5 %
      at both (PASS).
    - **Found by the probe (fixed):** the stride that ends a walk arrives with the `walking` record already gone,
      so `figures.gd` drew it at an observed speed capped at a jog: median 3.9 m/s at 12×. `figures.gd` and the
      2D `people.gd` now draw that stride at the walk's speed.
    - **Discovery for the visual review:** at 12×, `Human.set_gait` plays the *jog* clip at rate 16.08/jog speed
      (its band switches clip above the walk/jog midpoint), not the walk clip at 12×. Gait speed equals drawn speed
      either way (no skating); the clip choice is presentation, unchanged here, and scale 1 is the default (Q-RP-1).
    - `ac13_semantic_parity.rs` waits for the world's walk after the replayed `walk-to` (the recordings are
      regenerated with the protocol evidence); `request_rate_2d.rs` asserts the click path is `walk-to` only and
      drives a new `--drive=keys` scenario at 1× and 12× under `--request-budget 10/80` (each `move` ≤ 1.9 m, no
      `rate_limited`, p99 ≤ 10 a second). `walk-step` left `LOCOMOTION`/`WALKING`, `client_2d_bodies`,
      `client_2d_sit`, the support helpers and the protocol `run.sh`/evidence README.
    - `ac13_clients` 3/3 (PASS). `client_2d_bodies` had a scratch-name collision already on `main`
      (`a_yard_without_bodies_in_2d` named its save and its client directory alike); renamed.
    - `ci_gdparse.py`: clients/2d 75 scripts, clients/3d-spike 171 (PASS).
  Original text: `tools/cli/tests/{client_2d.rs, client_2d_bodies.rs, client_2d_sit.rs, client_3d_market.rs,
  ac13_semantic_parity.rs}` (Godot headless, on the CI matrix for macOS, Linux and Windows per *all platforms*). A probe
  check asserts drawn speed = disclosed speed × scale (±5 %) at scales 1 and 12, and gait playback rate = drawn speed /
  clip speed. Evidence for the progress page: two short captures of one walk at scale 1 and 12 (no paid generation).
- [x] Review: no client computes where a person is beyond interpolating disclosed positions (§8 of
  `ENGINEERING_RULES.md`). Audited 2026-12-14 on the a5 diff: `walker.gd` follows the own walk only to positions an
  observation reflecting the `walk-to` discloses (`_follow_walk`, jump beyond `max(3 m, half a second of drawing)`);
  `people.gd` and `figures.gd` move a body only toward the newest disclosed position, at `speed_mm_s × scale` (the
  last stride of a walk at the walk's own speed, the record being gone by then); the 3D seat walk (`player_seat.gd`)
  follows the world's walk. Speed and scale are read from disclosures (`walking`, `gait`, welcome, `clock`); no client
  plans a route, strides, or holds a walking rule. The keys stay client physics reporting `move` (`ARC-26` L-1), now at
  the drawn speed with the N2 report spacing. `git grep walk_step -- clients` (scripts, protocol module) is empty.
  Captures for the visual review: `~/mineworld-demos/progress/visual/evidence-20261214/rp-a/` (2D 1×/12× from the real
  client against a hosted Market Town; 3D 1×, 12× as is (jog clip), 12× time-lapse variant (walk clip × rate), from
  `slice/walk_clip.gd`, a scripted street drawn by the client's `SliceFigures`; the default is unchanged).
- **Acceptance:** `git grep walk_step -- clients` is empty; the probe check passes on all three platforms.

#### a6 — content, goldens, measurements

- **Scope:** person-file comments about walking time (`worlds/*/people/*.yaml`); `hosting.time_scale` 12 → 1 in `worlds/market-town/world.yaml` and `worlds/social-cafe/world.yaml` (Q-RP-1 B), with
the launcher's fast-forward still offering 6/12/24, and the trial-a step that assumes 12×; the
  §4.10 re-recordings; measurements.
- **Done (2026-12-13):** `hosting.time_scale` 12 → 1 in `worlds/market-town` and `worlds/social-cafe` (comments
  name ARC-391 and Q-RP-1 B; 6/12/24 remain the host's fast-forward); the two `alice.yaml` walking-time comments;
  trial-a's "let it run for ten minutes" step. Measurements below (`evidence/research-parity/rp-a/`, scripts
  `run_arm.sh`, `walkstats.py`, with the experiments lane's `extract.py`/`daylife.py`; base build of `ce6b9dec0` in
  a second worktree, RP-a release build of `75429dee4`'s Rust).

  | Market Town, rule only, 30 days | before s7 | after s7 | before s201 | after s201 |
  | --- | --- | --- | --- | --- |
  | walks | 7 777 | 7 897 | 7 641 | 7 768 |
  | walk duration mean / p50 / p90 / max (s) | 238.6 / 60 / 870 / 2 070 | 7.6 / 2 / 28 / 70 | 241.2 / 60 / 870 / 2 340 | 7.7 / 2 / 27 / 71 |
  | ended: arrived / stalled / no-route / replaced | 7 717 / 15 / 11 / 34 | 7 876 / 10 / 11 / 0 | 7 580 / 4 / 9 / 48 | 7 756 / 2 / 10 / 0 |
  | stalled per 1 000 walks | 1.9 | 1.3 | 0.5 | 0.3 |
  | gave-way per 1 000: by a walker / by an idle person | 109.3 / 307.8 | 29.1 / 431.8 | 101.2 / 321.7 | 26.6 / 402.5 |
  | stopped-short per 1 000: by a person / by a solid | 124.5 / 25.2 | 48.1 / 18.6 | 103.8 / 22.2 | 41.1 / 16.7 |
  | person-shoved per 1 000 | 40.4 | 40.1 | 38.9 | 41.1 |
  | late-for-shift | 0 | 0 | 0 | 0 |
  | travel h / person-day (daylife) | 1.48 | 0.31 | 1.47 | 0.30 |
  | interpenetration pairs (< 500 mm after an instant) | 1 | 0 | 0 | 0 |
  | `run` wall time (s) | 20 | 9 | 19 | 9 |

  Acceptance read: stalled walks per 1 000 fell (≤ 2× holds) (PASS); no interpenetration at any stride instant
  (PASS; the base had one pair); `run` wall time halved (PASS, < 2×). The "mean walk duration = route length /
  1.34 m/s within 10 %" relation is **INCONCLUSIVE**: the facts do not carry the planned route's length;
  `walk_parity.rs` pins `ceil(L / speed)` on an open leg instead. WAITS_MAX-ended walks are not observable from the
  facts (the counter is `Walking` state): INCONCLUSIVE; stalled walks overall fell. The 06:00 rush and café door are
  not split out yet. The gave-way shift from walkers to idle people follows from walks 30× shorter: most people are
  idle at any instant.
- **Merge with main after RP-b1 (#852) and LDL (#850), `74a1ff9ad` (resume session, 2026-12-13).** Resolution keeps
  RP-b1's `Consult::elapsed`/`period`, `busiest_draw`, `addressed`, reply consults and `check_period`, and RP-a's removal
  of every walking path: no `Consult::stride`, no `DecisionModel`/`SeatModel::step`; `run` (RP-b1's
  `run/{schedule,consult}.rs`) runs rounds of the pace when every seat is in-process and of `--step` with a lockstep
  seat, consulting between lattice instants only a reply consult or an external step (no `Kind::Stride`, no walker
  consults); caps `pace − 1` / `step − 1`; `PacedSeat` keeps the lattice and reply consults with no walking state. LDL's
  `reached` stays on the disclosed `walking` record (§9: LDL landed first, so RP-a carried the change): an accepted
  `walk-to` arms it, and the hosted seat's reflection guard is `_reflects_last` (the pacer and `_walking` are gone).
- **Goldens (§4.10), re-recorded once on that merge, each naming both reasons** (`848fee662`): decision summary
  (consults 102 943 → 45 784, the 58 179 `walk-step` consults leaving; walks 13 489 → 13 670), Lakeside doorways-only
  (consults 73 206 → 44 330; walks 12 372 → 12 336), posture life ×3 (the test's writer), pre-N2 summary (consults
  6 768 → 2 520; walks 602 → 607; new sha256). The bodies scan (`tests/bodies/mod.rs`) checks after each request or
  stride-clock wake (`Cause::Wake`).
- **Discovery (RP-b1 × RP-a, bounded):** `walk_parity.rs` and `walking_pace.rs` assumed the walker's first walk is asked
  at every host's first consult; under RP-b1 a non-punctual part's walk is the agenda *rate's* draw, which at the hosted
  5 s lattice (scale 1) almost never fires in the test's minute. The walker's part is now punctual and begins a minute
  after genesis, so the commute rung (condition class, no draw) asks the same `walk-to` at genesis in every host.
  INV-RP-1 is about the same requests; it holds: run, 1× and 12× give the identical walk (PASS).
- **Protocol evidence** regenerated (`1acd64d99`): `run.sh evidence` and the S34-f sit pair; every walk is one
  `walk-to`. `ac13_semantic_parity` 3/3 (both flavours walked 6 959 mm, answered identically).
- **Trial-a free checks 1–9 on the merged branch (pre-merge run; §8 re-runs them on the merge commit):** all PASS on
  their relations. C1 valid, 11 seats `rule; memory: default`; C2 `(11 rule)`, 3 day lines, sold 47, items-consumed 30,
  portion-used 87, wage-due 7, money-transferred 54 = 47 + 7, fell-asleep 20:30–23:45, every seat moves (73–78),
  no `NEVER`, faults 0; C3 SAME, replay byte for byte (11 785 facts = history); C4 different, faults 0; C5 digests
  differ, spread 06:02–08:45 vs all 06:00 (the 05:00 wake is an asked one in both); C6 `(1 motivated, 10 rule)` and
  `(11 motivated)` with sold 113, items-consumed 107, wage-due 7, faults 0; C7 AC-9 line present, 120 recalled
  utterances; C8 resumed, both history lines 19 462 / `4f7bcf85…`, replay byte for byte; C9 the `lm → rule` clause.
  Check 11 (qwen) is not run here: NOT RUN — the session has no pinned local model running.
- **Pre-existing on main (reproduced at `origin/main @ ed429d7a5` without RP-a; not RP-a's):** `interaction_runs`
  (invitation lifetime 60 s no longer lapses an invitation under reply consults) and `test_lockstep_run` record (iv)
  (nobody speaks to Alice in two days). Brought to the coordinator.
- **Red-team conditions on #845 (2026-12-14).** C1: second merge with main (`52c3fc6ad`: PS-1, 3D-UP-1, MC-0, MT-1);
  MC-0's lockstep version 2 keeps `hello.step`; #854's layout recorder asks `walk-to` and waits for the world's walk
  (on a 24× server). C2: each one-line encounter of the polite loop is attributed to the superseded trigger of its own
  opening line, and their number is bounded (≤ 1, seed 7). **C4 (LT-a #851 open):** whichever of RP-a and LT-a lands
  second wires `turned_away` into `clock::stride`'s door crossing (a walker refused at a full place's door ends the walk
  as LT-a's `walk-step` path did), with a `systems/movement/tests/clock.rs` test, and takes `movement` VERSION 5. N2: the
  Q-RP-2 (C) follow-up is issue #864. N3: the MVP-0B checklist says to fast-forward wherever a check waits on the clock.
  - **C1 evidence on the merged head:** `reply_consults`, `run_restart`, `hosted_replies`, `cadence_invariance`,
    `decisions`, `sleep_until`, `lakeside_bodies`, `posture_life`, `walk_parity`, `layout_coverage` (+ the 3D layout
    audit), `lockstep_run`, `run`, `walking_pace`, `routines`, `give_way_restart`, `social_composition`, `inspect`, bin
    units: PASS. #854's shell probes (`client_3d_undrawn` 3/3) PASS after re-recording the visitor-in-flats saves
    (Social Café refused as movement v3; Market Town already refused on main by PS-1's `needs` drift). Posture life:
    only Market Town's fingerprint moved with PS-1/MT-1 (re-written). The layout recorder's port re-recorded the same
    place counts (2, 10, 9, 9, 6); its output was discarded. `test_lockstep_closings` 4/4 with C2.
  - **C3 captures** (`~/mineworld-demos/progress/visual/evidence-20261214/rp-a/`): `2d-walk-1x.mp4`, `2d-walk-12x.mp4`
    (the real 2D client, carol's walk out to the street with the town's residents, against a hosted Market Town),
    `3d-walk-1x-jog.mp4`, `3d-walk-12x-jog.mp4` (as is: the jog clip above the walk/jog midpoint),
    `3d-walk-12x-timelapse.mp4` (variant: the walk clip at drawn speed / walk-clip speed) and
    `3d-walk-12x-jog-vs-timelapse.mp4` (side by side), each with a still. The 3D clips come from
    `clients/3d-spike/scripts/slice/walk_clip.gd`, a scripted street drawn by the client's own `SliceFigures`; frames
    are written with their wall time and assembled at real spacing (the 12× time-lapse at about 11 frames a second on a
    loaded machine). The default gait is unchanged; the choice is the operator's.
- **C4 closed: LT-a (#851) landed first (`ecf0f43a5`, 2026-12-22).** `clock::stride` asks `turned_away` at the door;
  `movement` is v5. Tests: `systems/movement/tests/admission.rs`, `systems/bodies/tests/passing_through.rs`.
- **Third merge with main, after CC-d (#862) and #842 (`efd1b15a7`, 2026-12-22).** CC-d's held replies stay (`holding`,
  `MovedOn`, `_accepted`, a deadline that a held line does not spend); every stride and pacer line goes. Discovery:
  `tools/onboarding` still passed `run --stride` for worlds of 30 or more people; the helper is removed, because a run
  now takes up to `pace - 1` seats. `worldpack/tests/social_cafe.rs` said two lines at one instant and was red on main
  since #862: its second line is now said at the first line's `until`; its `TooFarAway` assertion is unchanged.
- **Goldens re-recorded once on that merge (2026-12-22), checked by relation.** RP-a changes behaviour, so nearly every
  count moves; "only the expected lines moved" cannot be shown. `evidence/research-parity/rp-a/golden_relations.py REF`
  compares each summary with the one at `REF` and fails when a relation does not hold. Against main `e2a54383c`:

  | Summary (seed 7) | Consults | `walk-step` requests | Walks started | Lines spoken | `stopped-short` |
  | --- | --- | --- | --- | --- | --- |
  | Social Café, 30 days | 102 440 -> 45 247 | 58 571 -> 0 | 13 441 -> 13 634 (x1.014) | 12 255 -> 12 562 | 1 833 -> 917 |
  | Lakeside doorways only, 30 days | 72 417 -> 43 796 | 29 467 -> 0 | 12 309 -> 12 276 (x0.997) | 13 446 -> 13 724 | 0 -> 0 |
  | Lakeside without posture, 3 days | 7 440 -> 4 214 | 3 252 -> 0 | 1 189 -> 1 177 (x0.990) | 1 230 -> 1 205 | 140 -> 68 |
  | Market Town without posture, 3 days | 9 611 -> 3 925 | 5 776 -> 0 | 885 -> 912 (x1.031) | 696 -> 696 | 92 -> 39 |
  | Social Café without posture, 3 days | 9 876 -> 4 588 | 5 392 -> 0 | 1 384 -> 1 400 (x1.012) | 1 332 -> 1 322 | 154 -> 80 |
  | Market Town (pre-N2 fixture), 2 days | 6 697 -> 2 542 | 4 258 -> 0 | 587 -> 603 (x1.027) | 347 -> 400 | 80 -> 34 |

  Relations, each PASS on all six: the same number of days; `faults` 0; `walk-step` present before and absent after;
  consults after equal consults before minus the `walk-step` requests, within 5 %; walks within 5 %; walks started and
  ended differ by at most 11 (walks open at the end); `stopped-short` no higher. The 5 % bounds were chosen after the
  counts were seen, so they describe this recording and are not a pre-registered criterion. Lines that appear or
  disappear besides `walk-step`: Social Café's 30 days have no `kick` (3 before), `throw` (2) or `object-moved` (6), and
  Market Town's 2 days gain 16 `relationship-changed`.
  **Every kind compared (red team, 2026-12-22: the first script passed with lines, meals and sleep set to 0).** In the
  30-day summaries each request and fact kind now moves by at most 10 % or four times the square root of its larger count:
  PASS on both, and FAIL when lines, conversations, relationship changes or Lakeside's meals are set to 0. Neither
  30-day file has sleep, sales, wages or shifts, so those cannot be judged there. Market Town's short recordings
  carry them, under a loose bound (none vanishes; within twice the square root of the count), which also fails on each set to 0:
  3 days: `fell-asleep` 37 -> 35, `sold` 41 -> 47, `wage-due` 7 -> 7, `shift-started` 9 -> 9, `meal-ended` 108 -> 107;
  2 days: 22 -> 22, 25 -> 30, 4 -> 4, 6 -> 6, 66 -> 68. These bounds too were chosen after the counts were seen. The short
  runs' other kinds are printed, not judged: at 2 days activities 26 -> 38, joins 8 -> 19, lines 347 -> 400; at 3 days
  invitations 67 -> 84, `relationship-changed` 13 -> 25; Social Café without posture `gave-way` 680 -> 805.
- **Recorded again with #877 (2026-12-23, `042c23dc8`: main `3402ec52d`, RP-a and #873's fix).** `rule` now answers lines it
  used to miss, so lines and consults rise. Each cell is main -> RP-a alone (the table above) -> both:

  | Summary (seed 7) | Consults | Walks started | Lines spoken | `stopped-short` | Consults above "main minus `walk-step`", RP-a alone -> both |
  | --- | --- | --- | --- | --- | --- |
  | Social Café, 30 days | 102 440 -> 45 247 -> 46 041 | 13 441 -> 13 634 -> 13 642 | 12 255 -> 12 562 -> 13 319 | 1 833 -> 917 -> 1 050 | +3.1 % -> +5.0 % |
  | Lakeside doorways only, 30 days | 72 417 -> 43 796 -> 44 324 | 12 309 -> 12 276 -> 12 291 | 13 446 -> 13 724 -> 14 262 | 0 -> 0 -> 0 | +2.0 % -> +3.2 % |
  | Lakeside without posture, 3 days | 7 440 -> 4 214 -> 4 319 | 1 189 -> 1 177 -> 1 171 | 1 230 -> 1 205 -> 1 318 | 140 -> 68 -> 57 | +0.6 % -> +3.1 % |
  | Market Town without posture, 3 days | 9 611 -> 3 925 -> 3 942 | 885 -> 912 -> 905 | 696 -> 696 -> 713 | 92 -> 39 -> 43 | +2.3 % -> +2.8 % |
  | Social Café without posture, 3 days | 9 876 -> 4 588 -> 4 693 | 1 384 -> 1 400 -> 1 427 | 1 332 -> 1 322 -> 1 430 | 154 -> 80 -> 101 | +2.3 % -> +4.7 % |
  | Market Town (pre-N2 fixture), 2 days | 6 697 -> 2 542 -> 2 570 | 587 -> 603 -> 603 | 347 -> 400 -> 425 | 80 -> 34 -> 33 | +4.2 % -> +5.4 % |

  The last column's check failed on the two-day Market Town file: 5.4 % over a bound of 5 %. An earlier version of this entry
  gave #877's replies as the reason. **That was only part of it.** The consults of its three runs, counted from their
  saves (`consult_counts.py`; each total equals the printed one exactly):

  | Market Town, 2 days, seed 7 | Schedule (11 seats x 192) | Reply consults of their own | Stride consults | Printed |
  | --- | --- | --- | --- | --- |
  | Main | 2 112 | 382 (347 lines, 50 invitations) | 4 203 | 6 697 |
  | RP-a alone | 2 112 | 430 (400, 53) | 0 | 2 542 |
  | RP-a and #877 | 2 112 | 458 (425, 53) | 0 | 2 570 |

  Of the 131 consults above "main minus `walk-step`" (2 439), 28 are #877's replies, 48 are RP-a's own extra lines and
  invitations, and 55 are `walk-step` requests that main made at a consult it would have had anyway. (Reply consults are
  fewer than lines and invitations: some share an instant, or fall on the schedule, or go to Market Town's one person
  without a seat.) So a relation without the replies was incomplete for RP-a alone too. `golden_relations.py` now expects
  main's consults, minus the `walk-step` requests, plus the lines and invitations main did not have. The bound is still 5 %. All six
  hold: +2.5, +1.3, +1.1, +1.8, +2.3 and +2.0 % in the table's order.

  The two-day file's `relationship-changed` 0 -> 19 (16 before
  #877) follows accepted activities 26 -> 37: most of these facts are caused by an activity ending. Main's own
  three-day file has 13. The per-kind and town bounds PASS wherever they are judged.
- **The naming comparison is judged over eight seeds (coordinator, 2026-12-23; for the red team's check with #845).** `social_composition`
  `without_naming_…` failed: at seed 7 the two worlds part after 3 443 facts and 42 replies, under the 4 000 and 100 of
  #862's review. They part when "someone else" and a name cut a quotation at different places, so a line lasts another
  second; where that first happens is chance. A new test compares seeds 7 to 14, fixed, for three days each:

  | Seed | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | Total | Floor |
  | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
  | Facts | 3 443 | 3 083 | 1 679 | 6 980 | 2 989 | 4 026 | 3 885 | 2 945 | 29 030 | 16 000 |
  | Replies | 42 | 20 | 7 | 265 | 37 | 130 | 103 | 25 | 629 | 200 |

  Each seed must compare something. The floors were set after the counts were seen. Is the total meaningful? A comparison that stops at the
  first substituted reply reaches 7 635 facts and 8 replies, so both floors catch it. Replies are the weaker measure: seed 10 alone gives 265, more
  than that floor. The seed-7 test keeps its 30 days, its checks before the parting and its 10 % tolerance after it.
- **Validation of that merge (2026-12-23).** Two tests that other PRs added still used the removed stride (`motivated` from #877,
  `price-reporter` from #869): git merged both without a conflict and only workspace clippy found the second.
  On `ac08ee1de` and its parents; the commits after the merges change only test code, the guide and Markdown.
  - PASS, Rust: `decisions`, `lakeside_bodies`, `posture_life`, `sleep_until`, `reply_consults`, `run_restart`, `hosted_replies`, `interaction_runs`, `lockstep_run` (with its ignored tests), `run`, `cadence_invariance`, `walk_parity`, `hosted_town`, `lateness`, `punctuality`, `motivated_town`, `reference`, `server_command`, `host_clock`, `perceived`; `client_3d_undrawn` on the new saves; the crates `rule-controller`, `motivated`, `decision`, `conversation`, `movement`, `bodies`, `price-reporter`; `worldpack` `social_cafe`; `guide` 59 of 59; workspace clippy with `-D warnings`.
  - PASS, Python: `test_lockstep_run` 6, `test_lockstep_closings` 4, second-speaker, seat, daily, scheduled, leave-early and lockstep gateway/scheduled/seat 94, `sdk/python/tests` 168 without `test_real_resume.py`; ruff, pyright.
  - PASS before today's merges, not repeated: the 12x gait checks at 1x and 12x, `conversation_and_presence`, `configure`, `client_text`, `run.sh admin`; Larkfield with bodies, 0 stranded.
  - FAIL: the tests in the table above.
  - NOT RUN locally: the 2D client tests, the other 3D tests, the rest of the Python tests, `cargo deny`.

  Failing on main `bebee38d4` as well:

  | Test | Finding |
  | --- | --- |
  | `test_lockstep_daily_life::test_six_lm_people…` | main: #855 edited the frozen `daylife.py`, so its hash check fails |
  | `sdk/python/tests/test_real_server.py::test_two_seats…` | main (6 of 6 fail there): since #862 a second line straight after the first is `busy` |
  | `sdk/python/tests/test_real_resume.py` | main, same cause: `Speaker.say` spins forever waiting for the second line. Not run here, stopped after 23 minutes. |
  | `test_controller_server::test_b…` | main, intermittent: 1 of 6 fails there, 3 of 8 here. Too few runs to compare the rates; cause unknown. |
- **CI on `24a885afd` (run 51469983393).** PASS: `fast`, farfield, every `seat3d` job, platforms, python 4/4 on all three systems.
  - This PR's, corrected after that head: `advance` `a_market_town_night…` looked for a home one door away, and Carol was
    in the café, two doors from hers (it now uses her disclosed `home`); `walking_pace` on Windows at 24x timed the walk from the watcher's
    first frame, 7 world seconds late (it now checks ground over world time between the first and last positions seen, within 10 %).
  - #877's: `hosted_replies` left its decision list behind (`check_scratch`); it removes it now.
  - `social_composition`: now judged over eight seeds (above).
  - Main's, with an owner: `test_six_lm_people…` (#880); `price_reporter_lm`, the launcher's living probe and
    `test_real_resume.py` (#887). The python 2/4 shards and removability lm 1/6 hit their 75-minute limit; lm 1/6 stopped in
    `sdk/python`, where that file hangs. So they give no result.
- **CI on `a477c71e8` (run 51525657646): two causes, in five shards of tests and one of leftovers.** Every other job passed,
  `walking_pace`, `advance` and `worldpack` `social_cafe` among them, and all python shards on the three systems.
  - This PR's: the launcher's living probe expected the welcome to say scale 12; #887's repair let it reach that line. It
    expects 1 now. The probe sets 6, 12 and 24 itself before Bob's reply and Carol's trip.
  - Main's (#860), Windows only: `mineworld-motivation` `removal` dropped its scratch before the world whose save was open in it, so
    the folder stayed (`check_scratch`; main's nightly on `dd8501f95` leaves it too). Fixed here: the scratch is dropped last.
  - Found by looking for more of the first kind: `admin` `a_paused_town…` (30 s) and `client_2d_many` `the_town_lives…` (120 s)
    wait wall seconds for a resident to act. Both towns hosted at real time, five seeds each: the first act came after 13 to 55 s, and
    with seed 4 not within 130 s. They are pinned to 24x and 12x. PASS after the change: `launcher` 10, `admin` 6,
    `the_town_lives…`, `removal`. No CI job runs `client_2d_many`, so `the_town_lives…` is checked only by hand.
  - Found by the review: `demo_a`'s two stories, which the nightly runs. At real time both stopped at step 10
    (`demo_a.rs:798`, "an agent-driven person walked on their own"); every check before it passed, steps 11 to 14 included. The two
    save checks after it (the purchase or kick, and the accepted invitation) were not reached. The last fact in each save is 62 and
    60 world seconds after the start. Step 12 passes at real time because the world finishes the walk of the player who was killed.
    Pinned to 12x, both pass. The pin (#897) then gave way to a town of its own for step 10, at 24x with nobody joined, and
    the story runs at real time again. Step 12 now asserts that the player who comes back is still walking.
  - A search of 1 927 test, script and client files and the two launcher scripts found one more:
    `mineworld-slice --street`, run by hand. S-1 needs three walkers in 60 s, and at 12x S-2's bound (a jog at scale 1) is below a
    drawn walk; its header now says to watch longer at real time. NOT RUN.
- **Fewer kicks and throws: less time beside the objects, the same rate (red team R4, 2026-12-23).** Social Café, 30 days,
  seeds 7 to 15, main `e2a54383c` against `efd1b15a7` (`evidence/research-parity/rp-a/loose_objects.py` over the saves):

  | Nine seeds together | Before | After |
  | --- | --- | --- |
  | `kick` + `throw` accepted | 28 (5, 1, 7, 4, 0, 1, 3, 2, 5) | 12 (0, 2, 2, 3, 0, 3, 0, 2, 0) |
  | Person-hours standing within 800 mm of a loose object | 60.4 | 25.3 |
  | Kicks and throws per standing hour | 0.46 | 0.47 |
  | Person-hours walking within 800 mm | 98.1 | 3.6 |

  The review's inference, that people were consulted while passing the box, does not hold: 26 of the 28 before were by
  people standing still. The standing time falls in seven seeds and rises in two. Why people stand there less
  is **not established**. Nothing was tuned: no rate in the rule changed.
- **The 12x gait is a time-lapse walk (operator, 2026-12-22).** The client played the jog clip at 12x. `Human.set_gait` now
  chooses walk or jog from the world's pace (drawn speed / time scale); the leg and arm turn limits and the feet's
  planting ramp, which are a real walk's rates, grow with the playback rate. One consequence, accepted by the coordinator: the player's own
  body with the jog key held at 12x shows a walk too, because `KEY_CEILING` (19 m/s) is 1.6 m a world second.
  Checks (`drawn_speed_check.gd`, 2026-12-23): speed, gait rate, walk clip and foot contact PASS at 1x and 12x; worst sink
  about 0.5 mm. The speed is now distance over time for the whole walk, same 5 % bound: the median of single frames
  missed it in 1 of 3 runs at a machine load above 100; the new form passed 6 of 6. Planted faults caught: the gait
  chosen from the wall speed (jog clip, feet 239 mm up), limits not scaled (feet 62 mm into the floor), figures 10 %
  slow. `feet_course.gd --self-test` FAILS `straddle-step` with the same numbers on main `2139c18db`: not this PR's.
- **`scripts/baselines.txt` is not re-recorded yet** (coordinator, 2026-12-22): the long record of `efd1b15a7` was stopped
  before it saved anything, because the machine was out of memory. It is recorded later, one world at a time. Until then
  the nightly's baseline check is red.
- **CI on `d04240769` (run 51268669306), compared by test name with #862's run 51242024823.** Failures that were this PR's,
  all corrected locally except the guide: tests that held the 12x default (`server_command`, `host_clock`, `perceived`),
  `movement` as a pack without configuration (`configure`), its component list (`conversation_and_presence`), a label in
  the capture tool (`client_text`), and the guide's two tests (re-recorded with the goldens at the end). `lockstep_run`
  `a_broken_child…` and `test_lockstep_run` `test_record_then_replay…` wait for #859. No result: the Windows core shards
  and removability lm 1/6 (time limits). Failing on main too, 3 runs each side, and never run on a pull request: the onboarding A6 restart
  check (0 of 3 on both) and `test_controller_resilience` `test_a…` (main 0 of 3, here 1 of 3).
- **Local evidence on that merge (2026-12-22).** Logs: `_scratch/rp-a/` beside the worktree.
  - PASS on the merged code (`580b6a0db` to `22fcea906`; the later commits change only the lines named here and Markdown):
    - golden binaries: `decisions`, `lakeside_bodies`, `posture_life`, `sleep_until` (re-run after its capture was corrected);
    - `mineworld-movement` and `mineworld-bodies`, whole crates; `worldpack` `social_cafe` 16/16;
    - 3D shell probes on the committed saves (`client_3d_undrawn -- --ignored`) 3/3;
    - CLI: bin units, `reply_consults`, `run_restart`, `hosted_replies`, `cadence_invariance`, `walk_parity`, `layout_coverage`, `run`, `walking_pace`, `routines`, `give_way_restart`, `social_composition`, `inspect`, `occupancy`, `walking`, `hosted_town`, `milestone_c`, `item_names`, `ac7_many_players`, `food_energy`, `lateness`, `punctuality`, `motivated_town`, `reference`; clippy for `mineworld-cli` with `-D warnings`.
  - PASS before the merge with #862 (`8eeb325a1`), not repeated since: Larkfield with bodies, 0 residents stranded at 30 and at 100; `test_lockstep_closings` 4/4.
  - FAIL: `interaction_runs` (invitation lifetime) and `lockstep_run` `a_broken_child…` (#859 changes both), and `lockstep_run` `two_submits…` (CC-d refuses the second line `Busy`, 70 of 70; #859 lane).
  - INCONCLUSIVE: the `lm-controller` suite was stopped at 48 %, with five failures in `test_controller_resilience`, `test_controller_server` and `test_controller_unconfirmed_leave` at a machine load of about 90. Those files are queued to run again alone.
  - NOT RUN locally on this code: the other crates, the rest of the Python tests, the 2D client tests and the other 3D tests. CI on the pushed head covers what its impact selection picks.
- [ ] Validation and evidence:
  - Market Town, seeds 7 and 201, 30 days, rule only, before and after: walks, mean and p90 walk duration,
    `stalled`/`gave-way`/`stopped-short`/`person-shoved` per walk, `late-for-shift`, travel share (daylife).
  - **N3, give-way outcomes at simultaneous strides.** Every walker now strides at one instant, so ARC-333 R1/R2
    (rank, waits) and #733's chained make-room (R2 moving an idle person hemmed in by idle people, F-Ni-4) meet far more
    simultaneous cases. Per 1 000 walks, before and after, the report gives:
    - `walk-ended` by outcome (`arrived`, `stalled`, `no-route`, `replaced`, `stopped`);
    - steps spent waiting (the `WAITS_MAX` counter) at p50/p99, and walks that ended `stalled` *by* `WAITS_MAX` rather
      than by `STALLS_MAX` or `REPLANS_MAX`;
    - `gave-way` facts split by who moved (a walker of lower rank, an idle person, a chained idle person);
    - `stopped-short` split by the stopper (a person or a solid).

    The 06:00 apartments rush (F-Ng-1's case) and the café door are reported separately.
  - The trial-a free checks 1–9 and 11 re-run (§8).
- **Acceptance:**
  - Mean walk duration equals mean route length / 1.34 m/s within 10 %. The excess is doorway crossings and waits, and is
    reported.
  - Stalled walks per 1 000 walks ≤ 2× before, and the share of walks ended by `WAITS_MAX` ≤ 2× before, or the finding is
    escalated with the N3 breakdown; no constant is retuned to pass.
  - No interpenetration at any stride instant. For both seeds, a check over the fact log finds no two people in one
    place closer than twice `PERSON_RADIUS` after the facts of any instant (the no-interpenetration rule). The check is
    a small evidence script committed with a6.
  - Every re-recorded golden names its reason.

### 4.12 RP-a implementation ledger (live; implementation session, 2026-12-13)

Base `origin/main @ ce6b9dec0`; branch
`impl/rp-a-walking-speed`. Handoff: `handoff-rp-a.md`.

**Bounded deviations** (each within the frozen invariants; recorded in `ARC-391`):

- **D-a-1 · One stride-clock tick per walker, not one world-level Process (§4.2).**
  - *Previous assumption:* one Process wakes once a second and strides every walker in rank order in one wake.
  - *Audit evidence:* a wake's emissions are recorded and reduced only after the wake returns
    (`kernel/src/dispatch.rs` `fire_wake` → `call` → `reduce`), so walker *k + 1*'s stride, resolved by presence's
    `arrivals()` against `Presence`, would not see walker *k*'s `arrived`. Reductions chained through facts are
    bounded by `CASCADE_DEPTH_LIMIT` (16) generations, too few for a town. The kernel fully reduces each wake before
    the next wake at the same instant (`kernel/src/advance.rs` `fire_instant`), and neither `reschedule_process`
    nor `defer` accepts the current instant.
  - *Corrected understanding:* rank order with each stride seeing the strides above it needs one wake per stride.
  - *Implementation consequence:* `systems/movement/src/clock.rs`: anonymous `stride-clock` ticks, exactly as many
    as walkers; each wake strides the highest-ranked walker not yet strided at its instant (`Walking.strode <
    now`), so the order is `ARC-333`'s rank whatever the kernel's sequence numbers. `walk-to` by a person not
    walking winds a tick (due now + 1); a walk ending outside a tick's own wake (arrived in `react`, `move`)
    unwinds one, preferring a tick due at now + 1; a tick with nobody to stride reschedules, or ends when surplus.
  - *Validation consequence:* `clock.rs` (iii) asserts the rank order at a shared instant; (iv) asserts one tick
    per walker at every second.
- **D-a-2 · Speed bound 300 … 2 000 mm/s, not 300 … 2 500 (§4.1).** Two strides a second for one walker would need
  two ticks for that walker and a per-instant stride budget per walker. Weidmann's mean + 2.5 SD is 1.99 m/s, and
  no shipped world asks for more. The bound equals `MAX_STRIDE` (a compile-time assertion in `gait.rs`).
- **D-a-3 · The walker's own speed is disclosed as `gait { speed_mm_s }`, not inside `ways` (§4.4).** `ways` is a
  bare list that every consumer builds as `Ways(vec![…])` and reads (rule controller, motivated, SDK, 2D HUD);
  a separate self-disclosed record keeps its shape. `walking` gains `speed_mm_s` as designed.
- **D-a-4 · `walkers.rs` queue case reformulated (§4.11 a2 validation).** The old case kept a higher-ranked walker
  standing still with a walk in progress — a sender that stopped stepping. With the stride clock that state does
  not exist: every walk strides each second. The case is now five people single-file through one door
  (`a_queue_at_a_single_file_door_waits_and_clears`), all arriving; the longest consecutive wait of the last of
  the queue was 1 s. The "queue never clears → `stalled` by `WAITS_MAX`" path is reachable only when a jam's head
  is itself stopped each second, which a6's N3 breakdown measures; it is no longer pinned by a unit scenario.

**Discoveries.**

- An ended tick leaves its already-queued wake in the schedule; it fires as stale (`Firing::Stale`) one second
  later and does nothing. `World::next_instant` therefore names that second once after the last walk ends.
- `World::restore` of an in-memory snapshot carries no schedule, so movement's old in-memory "restored world
  continues the walk" test became the persisted `clock.rs` (v)/(vi) test, through `PersistentWorld::resume`.
- `worldpack/tests/configuration.rs`'s "an enabled system that takes no configuration is refused" used `movement`
  as its example; movement now takes `configure/movement.yaml`, so the example is `presence`.
- `systems/bodies/tests/isolation.rs` refuses the word "bodies" in movement's source; the clock's comments name
  "the registered resolvers" instead.
- Mutation tooling: restoring a mutated file from a copy keeps the copy's older mtime, so cargo keeps the mutant
  build; the mutation script rewrites the original content in place instead (a fresh mtime).

**Mutants (M-a1 … M-a4, run 2026-12-13 on the a2 working tree, `cargo test -p mineworld-movement --test clock`):**

| Mutant | Change | Result |
| --- | --- | --- |
| M-a1 | the tick reschedules at now + 2 | killed: `clock.rs` (i) `an_open_walk…`, (ii) `a_gait…`, (iii) `walkers_stride…` |
| M-a2 | stride length the default 1 340 mm, ignoring `Gait` and the configured default | killed: (ii) `a_gait_and_a_configured_default_set_the_speed` |
| M-a3 | walkers chosen in entity-id order, not rank | killed: (iii) `walkers_stride_in_rank_order_at_a_shared_instant`; `bodies/tests/walkers.rs` head-on survives it, because both walks start at one instant, where id order is rank order (equivalent there) |
| M-a4 | no tick unwound when a walk ends by arrival | killed: (iv) `the_clock_exists_while_somebody_walks` (one tick per walker at every second) |

---

## 5. RP-b1 and RP-b2 — cadence only changes granularity, then a real reference

§5.1–5.3 and §5.6 are **RP-b1**. §5.4's social calibration is **RP-b2**, after CC-d. Wherever this section says "RP-b"
unqualified, it means RP-b1.

### 5.1 Classes of chance (D-RP-8)

Every draw in `rule` and `motivated` falls into exactly one class. The classification is part of the code (a table
in `paced.rs` and `model.rs` docs) and of this record:

| Class | Meaning | Conversion | Rule draws | Motivated |
| --- | --- | --- | --- | --- |
| **Condition** | Fires when a world condition holds; no draw, or a choice of *which* | none: cadence changes only its latency | asleep, commute, vote, eat, bed, fetch, boss, price; the choice draws 2–6, 10–12, 15 | the hard rungs; the `score::select` draw of *which* |
| **Reactive** | A chance per stimulus (a line, an invitation) | none: each stimulus is considered once (INV-RP-7) | 1 (answer, 75), 8 (accept, 70) | reply and accept thresholds |
| **Initiative** | A chance per unit of time that someone starts something | `p = min(1, λ·Δt)` | 0 (greet / approach / door / wander), 9 (invite / join / leave activity), 13 (set off for the agenda), 14 (an offered affordance), 16 (sit) | a gate in front of discretionary choices (§5.3) |

**Derivation.** Treat the initiative of kind *i* as a Poisson process of rate λᵢ per world second. A seat consulted
after Δt can act at most once. A Bernoulli trial with `pᵢ = λᵢ·Δt` gives an expected count per trial of exactly
`λᵢ·Δt`. Summed over any sequence of consults covering *T* seconds, that is `λᵢ·T`, *whatever the Δt's are*, provided
`Σᵢ λᵢ·Δt ≤ 1`, so that the outcomes fit in one draw. The usual alternative, `p = 1 − e^{−λΔt}`, keeps the probability
of at least one event, but under-counts by about `λΔt/2` relative, because the seat cannot act twice. Counts are what
research measures, so the linear form is the one that makes counts invariant. Competing kinds share one draw as today
(draw 0's bands become `[0, λ_greet·Δt)`, `[…, +λ_approach·Δt)`, …, standing otherwise). Independent draws (9, 13, 14,
16) each convert by themselves.

**Bound.** At start, each host computes `Δt_max = 1 / max_draw(Σ λ)` for the seat models in use and refuses a pace
above it by name (INV-RP-6). Example: rule's draw 0 at 900 s sums to 0.85 per 900 s, so `Δt_max` ≈ 1 059 s and 900 s
passes.

**Residual bias.** When a higher rung (a reply, a condition) takes the consult, that consult's initiative exposure is
lost, because a stateless controller cannot carry it. The bias is the fraction of consults so taken. It shrinks as Δt
shrinks, and it is reported in the invariance evidence (§7.2) rather than corrected. Correcting it would need state
(ARC-27).

**Integers.** Rates are stored as events per world hour in thousandths (`PerHour(u32)`, `mineworld-decision`), and
chances in parts per million: `p_ppm = min(1 000 000, rate_milli × Δt_s × 1 000 / 3 600)` (exact integer arithmetic,
`u64`). The draw becomes `draw.below(1_000_000, n)`. Draw indices and salts are unchanged, so a seat's other draws do not
move.

### 5.2 Reply consults (D-RP-9)

The answer window and reply latency are today the lattice: one reply per window, to the lowest-id speaker, up to `pace`
late (§1.2). §1.3 shows that this alone sets conversation length. RP-b adds a **reply consult**:

- When a fact addressed to a seat's person (a line said to them, an invitation to them) becomes perceivable, the host
  consults that seat at the line's instant + 1 world second. The model decides whether the fact is addressing:
  `SeatModel::addressed(observer, &EventEnvelope) -> bool`, so conversation vocabulary stays in cognition and the server
  learns none.
- Every consult, lattice or reply, gets `Consult::elapsed` = the world time since that seat's previous consult. It is
  both the answer window `[now − elapsed, now)` and the initiative Δt. `Consult::pace` is removed (rule 12), so each line
  lies in exactly one window and initiative exposure is counted exactly once.
- **`run`:** reply consults may share an instant with other seats' consults. At one instant the order is
  `(instant, roster k)`. That remains time order, which ARC-341 (b) feared losing, because only *ties* are ordered by
  roster. A seat with a lattice consult and a reply consult at the same instant is consulted **once**. External
  lockstep seats keep their own `--step` instants and get no reply consults (their cognition process triggers on lines
  itself). This is an ARC-341 amendment for in-process seats (Q-RP-6).
- **Resume, exactly (N1).** `run` processes instants in increasing order, and a resumed invocation consults only at
  instants ≥ `S` (`begun.start`). So:
  - A reply consult due at `h + 1 < S` had already run before the stop: it is not repeated.
  - A reply consult due at `h + 1 ≥ S` is pending. A line in the save satisfies `h ≤ S − 1`, so the pending set is
    exactly **the facts at instant `S − 1` that `addressed(seat person, fact)` accepts, for each in-process seat**. Each
    gives that seat one reply consult at `S`, merged with any lattice consult it has at `S`.
  - The first consult after resume needs `elapsed`, so each seat's last consult instant before `S` is recomputed as
    `max(last lattice instant genesis + k + m·pace < S, last accepted addressed-fact instant + 1 < S)`. That is a pure
    function of the pack, `--pace` and the fact log: a consult that submitted nothing leaves no journal row, and is not
    needed.
  - The external seats' existing head-actor adjustment (`run.rs:195-210`) is unchanged.
  - Test: kill a run at each of `h`, `h + 1` and `h + 2` around an addressed line. Each resume yields the history of
    the uninterrupted run (one reply, at `h + 1`).
- **Server:** `HostedController` gains `heard(&mut self, envelope)`, which the runtime calls for each fact the seat's
  person perceives (`PackEventPerception::admits`, the function the `perceived` stream uses). `PacedSeat` forwards it to
  `addressed` and, when true, sets its next consult to `at + 1`.
- **Consequence to state plainly:** at a 1 s reply latency, rule people's conversations last seconds, because no line
  takes world time (Q-CC-1 ruled "no per-line speaking time"). Conversation *time* therefore stays unrealistic even
  though it becomes cadence-free. That is why the social calibration waits for CC-d (Q-RP-7: CC-d is the per-line
  speaking-time design, after RP-b1), and why RP-b1 reports the socialising share without targeting it.

### 5.3 Motivated: an initiative gate

`motivated` has no per-band chance to convert: `Stay` competes with every choice by score. RP-b adds one gate, placed
after the hard rungs and the reactive rungs and before `score::select`:

- with `p = min(1, λ_init·Δt)` (its own draw index, 6, unused today), the consult may take initiative. The scored
  selection then runs over the discretionary choices (greet, approach, invite, join, wander, door, offered, sit) with
  `Stay` removed;
- otherwise the selection runs over the non-discretionary choices only (agenda heading, commute, sleep, eat, buy).
  Their scores decide as today, and with none `Stay` wins.

*Which* initiative is still the scores' (the person's motives). *Whether* is the rate.

In RP-b1, λ_init is the rate that reproduces today's behaviour at the 900 s pace. It is measured, not set by hand:
`λ_init = q₉₀₀ / 900 s`, where `q₉₀₀` is the share of today's consults (`main`, Market Town, seeds 1–5, 30 days) whose
discretionary selection chose something other than `Stay`. It is recorded with its seeds. RP-b2 replaces its social
part.

This is a model change to `motivated`, versioned in its settings (`settings.rs`), and it moves its goldens.

### 5.4 Rates: today's values read as rates (RP-b1), then a real reference (RP-b2; D-RP-10, Q-RP-4, Q-RP-5)

**RP-b1, every family.** Every initiative rate, social or not, is today's per-consult chance at the cadence it was
designed and accepted at, 900 s (ARC-27; step-08 Q10; step-09 C3): `λ = p₀ / 900 s`. Research at 900 s keeps its
behaviour, at every pace that respects the bound, and hosted towns become calmer. RP-b1 *reports* the socialising and
travel shares against ATUS (§7.3) and targets neither.

**RP-b2, the social family, after CC-d** (rule draws 0 greet, 9 invite and join; motivated's social share of
λ_init). Target: ATUS 2025, socialising
and communicating, **S = 0.58 h per person-day** (all persons; 1.92 h among those who did, a 30 % participation share).
This is the coordinator's reference, cited by the experiments lane (`daylife.py`).

By Little's law, the mean time a person spends in social episodes is `S = Λ · D̄`, where Λ is the rate of episodes a
person takes part in and D̄ the mean episode length. An episode one person initiates involves *m* people (2 for a
conversation, the mean membership for a group activity) and succeeds with probability *s* (the target replies, or
joins). Hence:

```text
S = λ_soc · A · Σ_f w_f · s_f · m_f · D̄_f        (per person-day)
λ_soc = S / (A · Σ_f w_f · s_f · m_f · D̄_f)
  A     discretionary awake hours per day (not asleep, not at work), from the world's routines
  w_f   the share of social initiative going to family f (greet, invite, join), kept at today's ratio 20 : 10 : 8
  s_f, m_f, D̄_f   measured in one calibration run (fixed seeds, fine cadence) of the world's own rules
```

- **Precondition: CC-d has merged** (red team B1). With conversations seconds long, `D̄` is an artefact of the missing
  speaking time. Solving for λ would then reach 0.58 h only through hundreds of conversations a person-day: ATUS's time
  share matched by construction, with absurd counts, possibly beyond the Δt bound. RP-b2 does not start until `D̄`
  comes from a world rule (speaking time).
- **This is a calibration to a reference, done once and in the open, not a tuning loop.** `s`, `m` and `D̄` are
  properties of the world's rules and the reactive model. They are measured once and recorded with their seeds, and
  λ_soc is computed. The acceptance run (§7.3) then checks *S* against ATUS. A miss beyond tolerance is a finding
  reported to the operator. λ is not adjusted until it fits.
- **Counts are checked as well as time.** RP-b2 reports conversations and group activities per person-day next to *S*.
  A λ_soc that implies more than one social initiative per waking quarter-hour, or that breaks the Δt bound at 900 s,
  is reported as a model-structure finding, not shipped.
- **What counts as socialising:** to match ATUS's category, which excludes talk at work and talk while buying, the
  measure is the *exclusive* talk share (daylife's order puts work first) plus time as a member of a group activity
  outside work.
- **Weights stay today's ratio (20 : 10 : 8).** They decide *which* kind of social initiative a person takes. No
  reference splits ATUS socialising into greetings, invitations and joining, so the existing ratio is kept and stated as
  such.

**Other initiatives** (rule draws 0 approach, door and wander, 9 leave activity, 13, 14, 16; motivated's non-social
discretionary share). There is no time-use reference for "wander a few metres". RP-b2 leaves them at RP-b1's
`λ = p₀ / 900 s`, and the travel share stays reported, not targeted (Q-RP-5).

### 5.5 ATUS travel figure

ATUS codes travel inside each activity category (category 18, "traveling"), so the summary table has no single travel
row. Commit b5 computes the 2025 all-person mean travel time from the ATUS activity-summary file and cites table and
code. Recent years have been about 1.1–1.3 h per day, mostly by vehicle; that range is stated here as unverified until
b5 cites it. Market Town has no vehicles, and its longest walk is on the order of 100 m, so after RP-a its travel share
is expected to be minutes per day. That difference is a property of the town, reported as such, not a defect to
correct.

### 5.6 RP-b1 commit plan

#### b1 — decision record, `Consult::elapsed`, rates and chances

- **Scope:** `docs/decisions/ARC-392.md` (initiative is a rate; reply consults; the reference), with amendment notes on
  ARC-27, ARC-341 and Q-MA3b-1. `cognition/decision/src/{model.rs, draw.rs}`: `Consult::elapsed`, `PerHour`,
  `chance_ppm`, and the bound check.
- [ ] Implementation. [ ] Validation: decision-crate tests of `chance_ppm` (exact integers at Δt 1, 60, 900; saturation;
  monotone in Δt); the bound refusal. [ ] Review.

#### b2 — rule: classes and rates

- **Scope:** `cognition/rule-controller/src/{paced.rs, social.rs, agenda.rs, offered.rs, rest.rs}`: constants become
  `PerHour`, each `p₀ / 900 s` (social bands included), and draws use `chance_ppm(λ, elapsed)`. The class table goes in
  the module doc, naming RP-b2 as the change that will replace the social rates.
- [ ] Validation: `paced_tests.rs`, `social_tests.rs` and the others. At `elapsed = 900`, every band chooses exactly as
  before (same draws, same outcomes) for a fixed set of recorded observations. That is the derivation's fixed point, and
  it proves the conversion moved nothing at the design cadence.

#### b3 — motivated: the gate

- **Scope:** `cognition/motivated/src/{model.rs, score.rs, options.rs, settings.rs, parameters.rs}`.
- [ ] Validation: `seat_tests.rs`, `social_tests.rs`, and a new gate test (the gate's frequency over 10⁵ seeded consults
  is `λ·Δt` ± 3 SE).

#### b4 — hosts: reply consults

- **Scope:** `tools/cli/src/run.rs` (the reply schedule, resume recomputation, `Consult::elapsed`);
  `server/src/hosted.rs` (`heard`); `server/src/runtime*.rs` (calling it); `tools/cli/src/hosted.rs` (`PacedSeat`).
- [ ] Validation: `run_restart.rs` (kill mid-reply and resume gives the same history); a hosted test in which a line to a
  `--town` seat is answered at `h + 1` world s at scales 1 and 12 (test clock); a test that a line is answered at most
  once across a lattice consult and a reply consult at the same instant.

#### b5 — invariance, ATUS shares reported, goldens

- **Scope:** `.structured-coding/plans/research-use/evidence/research-parity/` (the invariance runs; the motivated
  `q₉₀₀` measurement; scripts reused from experiments-2: `extract.py`, `daylife.py`, the new `convstats.py`) and
  re-recorded goldens. No rate is calibrated here.
- [ ] Validation: §7.2 (pass condition), §7.3 (reported).

### 5.7 RP-b2 (after CC-d) — the social calibration

- **Precondition:** CC-d merged, RP-b1 merged.
- **One commit plus evidence:**
  - the calibration run (seeds recorded) measures `s_f`, `m_f`, `D̄_f` and `A`, and computes λ_soc by §5.4's formula;
  - the social rate constants in `rule` and in motivated's social share become that value, with a citation comment;
  - goldens are re-recorded.
- **Acceptance:** §7.3's pass condition (socialising within ±25 % of 0.58 h; counts reported, with the plausibility
  check of §5.4).
- **Detail:** it is designed one step ahead, after CC-d freezes (the CC-d design may change what `D̄` means), in this
  document's §5.7.

---

## 6. Ownership and boundaries

| Concern | Owner | Not |
| --- | --- | --- |
| Walking speed, strides, the walk Process | `movement` | hosts, clients, controllers |
| Stride resolution, give-way | `bodies`, through presence's resolvers | movement |
| Initiative rates, reactive chances | the seat model (`rule`, `motivated`) | hosts, packs |
| When a seat is consulted (lattice, reply consults) | the host adapter (`run`, `PacedSeat`) | the world |
| Whether a fact addresses a seat | the seat model (`addressed`) | the server |
| Time scale | the host | any rule (INV-RP-2) |
| Drawing walking speed | clients, from disclosed speed × scale | — |

The change amplification check: RP-a adds one Process to the pack that owns walks, and removes an action and its senders.
RP-b1 changes two seat models and two host adapters along one new trait method. Neither touches the kernel, contracts,
`Person`, or an unrelated system. The two gate questions of `CLAUDE.md` §4 are answered as follows:

- **Minecraft-like 3D client without kernel redesign:** yes. The 3D client draws disclosed positions at the disclosed
  speed.
- **2D and 3D without duplicated logic:** yes. Neither client plans or paces a walk.

---

## 7. Tests

### 7.1 Parity: `run` vs the hosted path (RP-a)

`tools/cli/tests/walk_parity.rs`: one world (Market Town), one seed, one scripted decision list in which three people
`walk-to` fixed destinations at fixed instants (one of them through two doorways, two meeting head-on at a door).

- (a) `mineworld run --decisions … --days 1 --save A`;
- (b) the server runtime in-process (`WorldRuntime` with a test clock, scale 1), with the same requests submitted at the
  same world instants by a scripted hosted controller;
- (c) as (b) at scale 12;
- (d) `run --cognition` with a recorded cassette driving one of the three.

Assert:
- identical `walk-started`/`walk-ended` instants and outcomes per walk;
- identical `arrived` positions per stride;
- each open-leg duration = `ceil(L/speed)` s.

The test runs in CI (it is cheap: one simulated hour).

### 7.2 Cadence invariance (RP-b1)

Rule-only Market Town, seeds 1–5, 3 days each, at `--pace 60` and at `--pace 900`, both with reply consults.

- **Per person-day metrics:** `conversation-started`, `spoke`, `walk-started`, `invited`, `joined-group-activity`,
  `relationship-changed`, `became-acquainted`, socialising share, travel share.
- **Pass:** for each metric, `|mean₆₀ − mean₉₀₀| ≤ max(10 % of mean₆₀, 2·SE)`, with the SE from the seed-to-seed spread.
  The residual masking bias (§5.1) is reported per arm.
- **CI version:** `tools/cli/tests/cadence_invariance.rs`: seed 1, one day, the same relation on `conversation-started`
  and `walk-started` with a 15 % tolerance (one seed is noisier). It runs in the cognition shard by impact selection.
  The 5-seed run is evidence in b5 and is not repeated in CI.
- **Motivated:** the same comparison, seeds 1–3, reported. Pass on the same relation.

### 7.3 ATUS shares (reported in RP-b1; the socialising pass condition is RP-b2's)

Rule-only and motivated Market Town, seeds 1–5, 7 days, at the hosted cadence (pace 60) and the research cadence (900).
Report the daylife table per arm against ATUS 2025:

- **socialising** (exclusive talk + group activity outside work), with the share of person-days with any socialising
  against ATUS's 30 % participation, and conversations and group activities per person-day:
  - RP-b1 reports it, with no pass condition; the expected result is well below 0.58 h, because conversations last
    seconds;
  - RP-b2 (after CC-d) passes when the mean is within ±25 % of 0.58 h and §5.4's count plausibility check holds;
- **travel** against the b5-cited ATUS figure (reported, not a pass condition, §5.5);
- **sleep** and **meals** against 9.03 h and 1.21 h (reported; these are other lanes' mechanisms);
- **talk_high flags** (> 4 h): zero expected, in both RP-b1 and RP-b2.

The ±25 % band (RP-b2) is the tolerance of one calibration computed from measured quantities. It is stated here, before
any run, and is not widened after.

### 7.4 Mutants (each must make a named test fail; recorded in the PR evidence)

| Mutant | Must fail |
| --- | --- |
| M-a1: the stride clock reschedules at `now + 2` | `clock.rs` (i), `walk_parity.rs` |
| M-a2: stride length a constant 1 340 ignoring `Gait` | `clock.rs` (ii) |
| M-a3: walkers strided in entity-id order instead of rank | `clock.rs` (iii), `walkers.rs` head-on |
| M-a4: the clock not ended when the last walk ends | `clock.rs` (iv) |
| M-a5: `PacedSeat` multiplies a walking parameter by the scale (any host-side speed) | `walk_parity.rs` (c) |
| M-a6: client draws at a constant 1.6 m/s | the probe check, scale 12 |
| M-b1: `p = p₀` per consult (no Δt) | `cadence_invariance.rs` |
| M-b2: `p = 1 − (1 − p₀)^(Δt/ref)` | the decision-crate count test (expected count at Δt 900 vs 60 differs by > tolerance for λΔt ≈ 0.85) |
| M-b3: reply consults disabled | `cadence_invariance.rs` (conversation-started), the hosted `h + 1` test |
| M-b4: `elapsed` replaced by a constant pace | the "line answered once" test |
| M-b5: the reactive answer chance scaled by Δt | `paced_tests.rs` reactive case |

---

## 8. MVP-0A (`trial-a-social-sim.md`)

**No accepted check is re-opened.** Every check passes on relations, not on values (the checklist's own rule):

- Check 2's "the `activity` line shows `move` above zero for every seat" is preserved by counting `walk-to` with `move`
  (§4.5).
- Check 3 (same seed, same report) and Check 4 (different seed, different world) hold.
- Check 8 (stop and resume) holds by INV-RP-5. Its commands carry no `--stride`.
- Check 9 and Check 11 (lockstep) are unaffected apart from `_stride`'s removal.
- Check 10 (luna, paid) is not re-run per PR (*CI: relevant per PR*); it is re-run at the next milestone.

After each PR merges, free checks 1–9 and 11 are re-run on the merge commit. The "Example at" blocks are refreshed with
the new values, and the audit line names the commit. The milestone handoff lists this.

MVP-0B (town game) is affected by Q-RP-1 (B, ruled). The trial step "let it run for ten minutes: about two simulated
hours at time scale 12" becomes "ten simulated minutes at the default time scale 1, or pass `--time-scale 12` to
fast-forward", and a6 updates the checklist to say so.

---

## 9. Interactions with open work

| PR | Interaction |
| --- | --- |
| #825 LDL (design merged; `pr-lm-daily-life.md`) | **Conflict with RP-a.** D-LDL-7 arms the `reached` trigger where an accepted `go` sets `_walking = True` (`lockstep.py` `_consult`; `seat.py`, the pacer's start). It fires where `lockstep.py` `_stride` sets `_walking = False` (`seat.py` `_walking`). RP-a removes `_stride` and the pacer, so `reached` must be re-anchored on the **disclosed `walking` record**: armed when an accepted `go` is followed by the seat's own `walking` appearing in an observation, fired when it disappears (or a `walk-ended` for the seat is perceived). That is the same signal both runners already ingest, with no host pacing. Its cost model (D-LDL-8, ≈ 3 `reached` per seat-day) counts `go`s, not strides, so it holds. Walks become about 30× shorter, though, so `reached` and the following `part`/`idle` consult come sooner; the trigger ceilings and the C3 scripted count are re-measured on the new build. **Order:** whichever lands second carries the change. If LDL's implementation lands first, RP-a's a4 re-anchors `reached` and runs LDL's resume-equality test (M7); if RP-a lands first, LDL's implementation uses the `walking` record from the start. A note is added to D-LDL-7 in a1 |
| #807 Scheduled acts (run/server/LM seats) | Touches `run.rs` and `hosted.rs`; whichever merges second rebases. Scheduled acts are condition-class (§5.1), with no conversion. **At reply consults (RP-b1): no.** The band runs at lattice consults only, as #807 §4.2 states, because a reply consult is reactive and must not fire a time-scheduled act early. **`check_pace`:** #807 refuses a `--pace` longer than the shortest act window, so that some lattice consult falls inside every window. Under RP-b1 that check stays on the **lattice period** (`--pace`), not on `elapsed`: reply consults are extra, never guaranteed, so they cannot be counted on to cover a window. Inside the band, the window test `P ≤ t ≤ P + W` reads the consult instant, not `elapsed`, so it is unchanged. **Tests:** #807's `--stride` uses become `--step` (RP-a). Its `--pace` uses stay, with `Consult::pace` reads becoming the host's lattice period passed to the band (the band is a host wrapper, so it is told the period directly rather than reading `Consult::elapsed`) |
| #819 CC-b LM guard | **Unaffected.** Its D-b3 "4 lines" and the 5-consults-per-encounter checkpoint were set for **external LM seats** at a 30 s lattice. RP-b1's reply consults apply only to in-process seats; external seats keep `--step` (30 s by default, Q-RP-9) and trigger on lines themselves. RP-a changes nothing in its scope beyond removing `_stride`, which CC-b does not use. CC-d (Q-RP-7) follows CC-b |
| #827 LT research towns (30 and 100 residents) | The ARC-341 cap they plan around becomes `pace − 1` for in-process seats (RP-a), which removes their `--stride` workaround |
| #816 MSG-a messages | A letter is not a reply trigger (not addressed speech); `addressed` decides. Disjoint otherwise |
| Experiments-2 lane | Saves break at RP-a; the interim cadence (12/60) stands until RP-b1; results are reported pre-RP and post-RP |
| #826 HB (Haiku backend) | No interaction |
| #851 LT-a occupancy (`pr-lt-a-occupancy.md`; recorded by the LT-a session on review #851, 2026-12-13) | **Conflict with RP-a in `systems/movement/src/system.rs`.** LT-a ends a walk `walk-ended { turned-away }` when its next stride enters a place that refuses the walker (`ARC-394`): `movement::system::turned_away`, `pub(crate)`, called in `walk-step`'s resolution after `reachable` and before `arrived`. RP-a removes `walk-step`, so **whichever lands second moves that call into `clock::stride` (`clock.rs`)** at the same point — after `reachable`, before `arrived`; on a refusal the tick ends the walk (`Walking` removed) and moves nobody — and moves LT-a's mutants with it: M-a1 (the arrival build not asked), M-a2 (a refused walk left recorded), and M-a6 (admissions within one instant asked against the instant's starting count), which on RP-a's clock becomes a named test: two walkers reaching a door holding limit − 1 at one instant, exactly one admitted, the higher-ranked by `ARC-333`. Both bump `MovementSystem` (the second takes the next number) and LT-a bumps `walk-ended` to schema 2. `scripts/baselines.txt` is re-recorded once, after both (LT-a DEV-a-6) |

---

## 10. Risks

| Risk | Mitigation |
| --- | --- |
| Hosted bandwidth: 12 strides per walker per wall second at 12× (Market Town 11 people: up to 132 `arrived` per wall s; a 100-person town ~1 200) | a6 measures frames per wall second on hosted Market Town at 12× with a 2D client; if it exceeds the protocol's budget, the remedy is presentation batching in the server's frame writer (no rule change), designed separately |
| `run` wall time: strides are distance-bound, so the count is unchanged; wakes become one per second per walking second | measured in a6 (Market Town 30 days before/after); > 2× wall time is reported |
| 1 s deadlock bound (`WAITS_MAX` 20 s) ends more walks `stalled` | measured (a6 acceptance) |
| Socialising below ATUS after RP-b1, because rule conversations take seconds | expected and reported; not targeted until RP-b2, after CC-d (B1) |
| Calibration seen as tuning (RP-b2) | λ_soc is a formula of a cited reference and of quantities measured once, after `D̄` comes from a world rule; the run and its seeds are recorded before acceptance; counts are checked as well as time |

---

## 11. How many PRs, in what order

**RP-a (speed) → RP-b1 (cadence) → CC-d (speaking time; its own design) → RP-b2 (social calibration).**

- RP-a and RP-b1 own different modules (movement, hosts and clients; seat models and host scheduling) and break saves
  for different reasons.
- RP-b1's invariance evidence measures walking in world time, so it comes after RP-a.
- RP-b2 needs a realistic conversation length, so it comes after CC-d (B1).
- Size: RP-a about 6 commits, RP-b1 about 5, RP-b2 one plus evidence.
- During the interim (RP-a merged, RP-b1 not yet), hosted towns keep their lattice with real-speed walking, and research
  arms continue under Q-RP-10 (A).

---

## 12. Operator questions (each with a recommendation; all ruled 2026-12-13 as recommended, see the header)

| Id | Question | Options | Recommendation |
| --- | --- | --- | --- |
| **Q-RP-1** | Hosted play under real world-time walking: at Market Town's 12× people walk 16 m/s on screen (§4.7) | (A) keep 12× defaults and accept fast on-screen walking; (B) playable worlds default to **scale 1** (real time), with 6/12/24 offered as a visible fast-forward; (C) a middle default (e.g. 2×: 2.7 m/s on screen, 12 h day) | **(B).** It is the only setting where what the player sees is the world at natural walking speed (realism first; *Animal Crossing* precedent), and fast-forward then honestly speeds everyone (*The Sims* precedent). Cost: a hosted day takes 24 wall hours, and the 2026-10-08 "faster day by default" requirement is withdrawn for playable worlds |
| **Q-RP-2** | The player's key walking is client physics at 1.45 m/s wall, 12× slower than everyone at 12× | (A) the client scales its key speed to `own speed × scale`; (B) leave it at wall speed; (C) add a server world-time speed bound on `move` (closes ARC-26 L-1; needs sub-second accounting, WorldTime is whole seconds) | **(A) now, (C) as a filed follow-up.** Under (B) the player would be the only slow person in town. Under (A), budgeted clients hit a ceiling of 20 m/s wall (`MAX_STRIDE` 2 m × `R` 10/s; §4.6 N2): enough for 12×, not for 24×, where keys cap at about 0.8 m/s of world time until (C) |
| **Q-RP-3** | Per-person walking speed distribution | (A) one world default 1.34 m/s plus optional per-person `gait`; (B) seeded normal draw (Weidmann SD 0.26 m/s); (C) age/sex table (Bohannon & Andrews 2011), once the person model has age | **(A).** (B) invents individual differences the person model does not explain; (C) when age exists |
| **Q-RP-4** | Social initiative calibrated to ATUS 2025 (0.58 h/person-day socialising) **in RP-b2, after CC-d**; until then (RP-b1) the 900 s values are read as rates and S is only reported. Hosted towns become much quieter already at RP-b1 (from ~4–5 h of talk per person-day today) | (A) yes, mean 0.58 h, socialising = exclusive talk + group activity outside work, after CC-d; (B) calibrate to 1.92 h (those who did); (C) no reference, keep the 900 s values for good | **(A).** The all-person mean is the right target for a whole population, and participation (30 %) and counts are reported as further checks |
| **Q-RP-5** | Reference for the non-social initiative rates (wander, doors, sit, offered, agenda) | (A) today's per-consult chances at 900 s, read as rates; (B) at 60 s (hosted) | **(A).** These were designed and accepted at 900 s (ARC-27); (B) is what produced 4.7 h of travel. Travel is reported against ATUS |
| **Q-RP-6** | Reply consults one world second after an addressed line, in both hosts (amends ARC-341 for in-process seats: consults may share an instant, ordered by roster) | (A) yes; (B) no, keep the lattice (conversation length stays a cadence artefact) | **(A).** Without it R-2 is not met for anything conversational (§1.3) |
| **Q-RP-7** | **The CC-d design: per-line speaking time.** With 1 s replies, conversations last seconds because no line takes world time (Q-CC-1 ruled no speaking time), which blocks RP-b2. CC-d reopens Q-CC-1: a line takes world time at a cited conversational speech rate, and the listener can reply only after it ends | (A) commission CC-d as its own design document now, to be implemented after RP-b1 and before RP-b2; (B) leave Q-CC-1 standing and give up RP-b2 (S stays reported only) | **(A).** It is the world rule that makes conversation length a property of people rather than of hosts. A design session can draft it in parallel with RP-a's implementation |
| **Q-RP-8** | How many PRs, in what order | (A) RP-a → RP-b1 → CC-d → RP-b2; (B) RP-a then one RP-b with the social calibration marked provisional and re-run after CC-d | **(A)** (§11; red team B1). (B) would ship an ATUS-labelled constant that is known to be wrong |
| **Q-RP-9** | `--stride` after RP-a | (A) rename to `--step` (lockstep external seats' step period only, default 30); (B) remove and step external seats at the pace | **(A).** Keeps Q-MA3b-1's 30 s reply bound for LM seats |
| **Q-RP-10** | Research saves and baselines break at RP-a | (A) in-flight experiments-2 arms finish on their pinned binary; new arms after merge; results reported pre-RP / post-RP; (B) stop the lane until RP-b1 | **(A).** The interim cadence (12/60) already sits under the operator's ruling |
| **Q-RP-11** | Re-validation of MVP-0A | (A) free checks 1–9 and 11 after each PR; Check 10 at the next milestone; (B) all checks per PR | **(A)** (§8; *CI: relevant per PR*) |

---

## 13. Execution contract (RP-a and RP-b1; filled at freeze, 2026-12-13)

| Item | RP-a | RP-b1 |
| --- | --- | --- |
| Authorised scope | §4 (a1–a6), with Q-RP-1 (B)'s `time_scale` 12 → 1 in a6 | §5.1–5.3, §5.4's RP-b1 paragraph, §5.6 (b1–b5) |
| Base | `origin/main` after #828 merges; exact base in the handoff | `origin/main` after RP-a merges |
| Worktree / branch | `/Users/yuema137/mineworld-worktrees/impl-rp-a`, `impl/rp-a-walking-speed` | `/Users/yuema137/mineworld-worktrees/impl-rp-b1`, `impl/rp-b1-cadence` |
| Session | a fresh implementation session per PR; one worktree per branch, held by one session | as RP-a |
| Owner | one implementer subagent (Claude, Opus 5.5 preferred); the red-team lead reviews the PR | as RP-a |
| Handoff | `.structured-coding/plans/research-use/handoff-rp-a.md` | `handoff-rp-b1.md` |
| Commits | semantic, one per planned commit (a1 … a6), each with implementation, deterministic validation and LLM review tracked separately with evidence in §4.11 | b1 … b5 in §5.6 |
| Local validation | the per-commit commands in §4.11 / §5.6, crate-scoped; no local full-workspace test while other lanes run (R-LOAD-1); heavy local runs (Godot, 30-day measurements) through `/Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh` | as RP-a; the 5-seed invariance and ATUS runs through `with-slot.sh` |
| CI | impact-selected (`scripts/ci_impact.py`); client jobs on macOS, Linux and Windows; no `milestone` label; batch pushes, so that full CI is not repeated per push | impact-selected; cognition and CLI shards |
| Acceptance | §4.11 a2–a6 criteria, §7.1, mutants M-a1 … M-a6 caught and recorded | §7.2 pass condition, §7.3 reported, mutants M-b1 … M-b5 caught and recorded |
| Goldens | re-recorded only in the commit that changes them, each with its reason (§4.10) | as RP-a |
| Spending | none: no paid model or generation call; lockstep checks use recorded cassettes | none |
| Autonomous | bounded discoveries (test migrations, legacy-save refusal names, file splits under the size triggers) resolved and recorded in the PR's evidence | as RP-a |
| Stop and escalate | a change to an invariant in §2; any rule or pack that reads the time scale; stalled walks or `WAITS_MAX`-ended walks > 2× before; any interpenetration at a stride instant; `run` wall time > 2× before; hosted frames per wall second over the protocol budget at 12×; a conflict with #825 or #807 that needs a change to their frozen designs | any of RP-a's; a host change that would make the server learn conversation vocabulary; the invariance relation failing with reply consults on |
| Ready for review | CI green on the exact head; evidence and deviations in this document; handoff updated | as RP-a |
| Merge | by the primary under the 2026-11-27 grants: CI green on the exact head, red-team review passed, the primary's review with a planted mutant caught. The save break (movement v4) is logged for the operator's milestone review | as RP-a; the seat-model save break is logged |
| After merge | update this document's progress, `research-use/overall.md`, the trial-a "Example at" blocks (free checks 1–9, 11), and the progress page | as RP-a; then detail RP-b2 (§5.7) once CC-d freezes |

---

## 14. Progress

- [x] Audit (§1), with measurements from the audit's saves (§1.3).
- [x] Red-team review r1 (`_reviews/828-20261212.md`): RP-a PASS-WITH-NITS; RP-b FAIL (B1, B2). Revision 2 addresses
  B1 (split into RP-b1 / CC-d / RP-b2), B2 (§9: #825, #807, #819), N1 (§5.2 resume), N2 (§4.6), N3 (§4.11 a6).
- [x] Operator answers to §12 (2026-12-13; header).
- [x] `DESIGN FROZEN` for RP-a and RP-b1 (2026-12-13).
- [ ] RP-a implementation (fresh session, §13).
- [ ] RP-b1 implementation (branch `impl/rp-b1-cadence`, base `ce6b9dec0`; ledger in §14.2).

### 14.2 RP-b1 implementation ledger (live)

**Base deviation (bounded, coordinator 2026-12-13).** §13 says RP-b1's base is `origin/main` after RP-a merges. The
coordinator dispatched RP-b1 in parallel with RP-a on `ce6b9dec0`. RP-b1 therefore still sees `walk-step`, stride
rounds and `Consult::stride`, and leaves them alone. The files shared with RP-a are `tools/cli/src/run.rs` (RP-b1 keeps
the stride rounds and adds the reply consults through a new `run/replies.rs`), `tools/cli/src/hosted.rs` (`PacedSeat`)
and `cognition/decision/src/model.rs` (`Consult`). Whichever PR merges second rebases, as the coordinator ruled.

**Commits.**

| Commit | Implementation | Deterministic validation | LLM logic review |
| --- | --- | --- | --- |
| b1 `3e4f2fa40` | [x] ARC-392 and its notes on ARC-27, ARC-341 and Q-MA3b-1; `PerHour`, `chance_ppm`, `longest_gap`, `check_period`, `Draw::ppm`; `Consult { elapsed, period }`; `busiest_draw` and `addressed` on the model traits; `reply_instant` and `reply_lookback` | [x] six cognition crates' tests pass, with 9 new rate tests; clippy `-D warnings` on those and on `mineworld-cli --all-targets`; fmt | [x] every host passes the pace to both fields, so no behaviour changes; the bound is refused by model name; integer arithmetic only |
| b2 | [x] rule's initiatives become `PerHour` (draws 0, 9, 13, 14, 16); answer window and price slots use `elapsed`; condition rungs use `period`; class table in `paced.rs` | [x] rule-controller tests (111 pass, 3 new: busiest covers every band, greeting rate at 60/900 ± 3 SE (M-b1), answer chance unchanged by Δt (M-b5)); 900 s fixed point on the goldens, unchanged byte for byte: `cargo test -p mineworld-cli --test decisions --test posture_life --test lakeside_bodies --test sleep_until` PASS (20 tests, among them the social café 30-day summary, Lakeside doorways-only 30 days and the pre-N2 two-day comparison); clippy and fmt clean | [x] conversions are only on initiative draws; reactive draws 1 and 8 untouched; cumulative bands keep their order, so the passing-through branch picks the same band at 900 s; `BUSIEST_DRAW` covers every shared draw (tested) |
| b3 | [x] `motivated`'s initiative gate, draw 6, `λ` 1 per 900 s (D-b-12); `Choice::is_discretionary`; `score::gated`; reply window `[t − elapsed, t)` (D-b-6); price slots on `elapsed`; `busiest_draw` = the gate | [x] `cargo test -p mineworld-motivated` 69 PASS (new: gate rate at 60/300 s = `w·λΔt` ± 3 SE); `cargo test -p mineworld-cli --test motivated --test motivated_town --test decision_models` PASS (at 900 s the gate is always open); clippy and fmt clean; `q₉₀₀` measured and recorded (`evidence/research-parity/motivated-q900.txt`) | [x] the literal §5.3 gate broke three tests at 900 s, and the reason is recorded (D-b-12); the implemented gate is exact at 900 s and rate-invariant elsewhere; flagged to the red team |
| b2-A `841760c39` | [x] the joint initiative roll (`initiative.rs`, draw 7), operator ruling (A) | [x] rule-controller 113 PASS; A-2 distribution at 900 s, seeds 1–5, base against A, 11 kinds within 3 SE: PASS 11 / 11 (`evidence/research-parity/distribution-20261213.txt`) | [x] red team A-1 (would-act ranges, a new draw index), A-3 (bound 900 s) |
| b3 follow-up `10806f485` | [x] D-b-12-1: `motivated`'s routine choices behind the gate (closed = stay) | [x] motivated 69 PASS; invariance re-measured below (sold 112 / 114 / 122, items-consumed 102 / 105 / 112: PASS) | [x] at 900 s the model is exactly as before |
| b4 `a3012f456` | [x] reply consults in `run` (`run/replies.rs`, position resume) and the server (`heard`, `HostedSlot` replies, consult re-read), `PacedSeat`, the cadence bound in `run` and `serve` | [x] server lib 97 PASS, cli bin 20 PASS; `reply_consults` PASS (4 cuts incl. a shared instant); `hosted_replies` PASS (60×: 22 quoted replies, 300×: 12, all one second after the line); `scheduled` PASS; final batch in b5 | [x] the server learns no conversation vocabulary (`addressed` is the model's); a consult that cannot be made is passed |
| b5 | [x] invariance evidence, A-2 distribution, re-recorded goldens with reasons | [x] see below | [x] |

**STOP (§13, "the invariance relation failing with reply consults on"), 2026-12-13, reported to the coordinator.**

- *Measured:* Market Town, rule only, seed 1, one day, the b1–b4 tree. Pace 60 against pace 900:
  - `conversation-started` 86 vs 57;
  - `walk-started` 463 vs 298;
  - `spoke` 369 vs 246;
  - `invited` 37 vs 37.

  `cadence_invariance.rs` (15 % tolerance) FAILS.
- *Diagnosis:* rule's initiatives are independent sequential draws that mask one another: the agenda (13, 90 %),
  the social roll (9), the rest band (16, 50 %), the walking roll (0, 85 %) and the offered band (14). Each converts
  correctly by itself. At 900 s, though, the 900 s chances of the bands applicable in one state sum past one per
  consult: the 900 s regime is saturated. For someone away from their agenda, the agenda takes 90 % of consults at
  900 s but 6 % at 60 s. So the walking roll behind it gets about 10 % of its exposure at 900 s and about 94 % at
  60 s. This is not §5.1's residual bias, which is about higher rungs, and per-band linear conversion cannot remove
  it.
- *Options put to the operator:*
  - (A) One shared ppm draw over every initiative band, with disjoint ranges in today's order. Each band's rate is
    its effective (masked) 900 s chance, `λ_j = p_j·∏_{i<j, applicable}(1 − p_i)/900`. Invariance is then exact
    for Δt ≤ 900, and the outcome distribution at 900 s is today's. The goldens move, because the draw-for-draw
    fixed point is lost. Recommended.
  - (B) Report the bias and relax §7.2.
  - (C) Lower the rates so that Σλ·900 ≤ 1 (a change to Q-RP-5).
- *Held until ruled:* b5's invariance evidence and the goldens.
- **Ruled (A) by the operator, 2026-12-13, relayed by the coordinator.** The red team confirmed (A)
  (`_reviews/rpb1-stop-20261213.md`) with these conditions:
  - A-1: a band is applicable only if it would act when hit, with its request built from its own sub-draws, and the
    joint roll takes a new draw index;
  - A-2: record that b2's claim becomes "the 900 s distribution is today's", that D-RP-8 is one joint draw, and
    that Q-RP-5 reads the effective masked chances; re-record the goldens with an explained diff, and check per-kind
    counts at 900 s over seeds 1–5 against base within 3 SE;
  - A-3: the rule bound is 900 s, and the in-interval state-change bias is reported;
  - D-b-12-1: show that motivated's routine choices are condition-class, with a cadence test for purchases and
    meals.
- *Implemented (A):* `cognition/rule-controller/src/initiative.rs` (`Band`, `roll`, draw 7). `paced.rs` builds every
  band's request first: the agenda, leave / invite and join, sit, offered, then the walking roll as one group. The
  seated hold stays a fixed thinning before the roll (D-b-4). A walking band whose walk my own walk already makes
  is a range that asks for nothing, so carrying on still ends the consult. `BUSIEST_DRAW` is 1 per 900 s.
  Rule-controller tests: 113 PASS, including the joint roll's unit tests (masked share at 900 s, linear at 60 s, no
  range for a band that would not act).
- *Re-measured (seed 1, one day, Market Town, rule only), pace 60 / 300 / 900:*
  - `conversation-started` 57 / 53 / 58;
  - `walk-started` 345 / 298 / 316;
  - `invited` 37 / 35 / 32.

  All motivated, the same runs: `sold` 29 / 30 / 31, `items-consumed` 33 / ? / 27, `conversation-started` 7 / 11 /
  14. Small counts; the five-seed evidence is in b5.

**Operator rulings of 2026-12-13 (second set), relayed by the coordinator after the network outage.**

1. The residual masking bias is accepted and reported, and §7.2's tolerance for `rule` is 25 %.
2. Initiative must emerge from people's motivation (traits and needs), not from tuned dice. A new design (traits and a
   motivation pack) will replace the chance bands of `rule` and `motivated`. From now on the dice `rule` controller is
   a declared random baseline: ruling A stays as implemented, and no further effort goes into `rule` fidelity.
3. Finish D-b-12-1, re-measure, re-record the goldens, and push the draft PR.

**§7.2 invariance evidence (b5).**
- Run: Market Town, seeds 1–5 for rule and 1–3 for motivated, 3 days, at pace 60, 300 and 900, with reply consults
  on, on the b4 binary.
- Files: `evidence/research-parity/invariance.sh`, `invariance-lines-20261213.txt`, and `invariance-20261213.txt`
  (produced by `invariance_summary.py`).
- **rule: PASS on every kind at 60 and 300** at the ruled 25 %. The residual bias stands as reported:
  conversations 173.6 / 167.4 / 156.0, walks 963 / 929 / 864, lines 716 / 683 / 596. That is 11–20 % more at
  60 s than at 900 s, because a consult taken by a condition rung loses that consult's exposure (§5.1).
- **motivated: 3 relations FAIL at §7.2's 10 %; reported as a finding, not tuned (ruling 2).**
  - walks at 60 s: 369 against 415;
  - conversations at 300 s: 39.3 against 31.7;
  - lines at 300 s: 79 against 59.

  The counts are small (3 seeds, SE 2–7). Purchases and meals PASS after D-b-12-1.
- The CI version is `tools/cli/tests/cadence_invariance.rs`: rule at 25 %; motivated purchases within 15 % and meals
  within 25 %.

**A-2 distributional check (b5).**
- Run: Market Town, rule only, seeds 1–5, 3 days, pace 900, without reply consults. The base is `b03643418`'s
  independent draws; A is the joint roll.
- Files: `evidence/research-parity/distribution.sh`, `distribution-lines-20261213.txt` and
  `distribution-20261213.txt`.
- **11 of 11 kinds within 3 SE.** For example: conversations 243.0 against 242.2, walks 785 against 797, invitations
  85.0 against 77.8, purchases 45.6 against 46.8.

**Goldens re-recorded (b5), each with its reason:**
- `fixtures/decisions/social-cafe-seed-7-30-days.txt`:
  - consults 85 343 → 102 943 (the reply consults);
  - conversations 5 597 → 3 503, lines 8 541 → 13 581 (fewer, longer conversations);
  - walks 11 337 → 13 489.
- `fixtures/lakeside/doorways-only-30d-seed7.txt`, with a `# reason` line.
- `fixtures/posture_life/*.txt`, written by the test's own writer; `SOURCE.md` note.
- `fixtures/pre-n2-market-town/run-seed-7-days-2.txt`: `SOURCE.md` gets a note and the new sha256.

**Final local validation (b5 head, through `cast-slots/with-slot.sh`, CAST_PRIORITY=1), all PASS:**
- `cargo test -p mineworld-decision -p mineworld-rule-controller -p mineworld-motivated -p mineworld-price-reporter
  -p mineworld-scheduled -p mineworld-installed-models -p mineworld-server`;
- `cargo test -p mineworld-cli --bin mineworld` plus 20 integration binaries: `decisions`, `posture_life`,
  `lakeside_bodies`, `sleep_until`, `cadence_invariance`, `reply_consults`, `run_restart`, `hosted_town`,
  `hosted_replies`, `scheduled`, `motivated`, `motivated_town`, `decision_models`, `run`, `demo_a`,
  `lockstep_run`, `food_energy`, `give_way_restart`, `fx24` and `needs_controllers`. In total 77 passed,
  0 failed and 19 ignored (milestone-only).
- clippy `-D warnings` (`--all-targets`) on the touched crates, and fmt, are clean.

**Mutants (each caught by a named test; reverted):**
- M-b1, a chance that ignores Δt: 4 `rate_tests` fail.
- M-b5, the answer chance scaled by Δt: `a_line_is_answered_with_the_same_chance_one_second_or_a_pace_later` fails.
- M-b3, run's reply consults disabled: `reply_consults` fails, with replies arriving at the next lattice consult.
- M-D-b-5, resume at the head instant + 1, the old rule: `reply_consults` fails at the cut between two acts at one
  instant, because the fact row counts differ.

**Red-team review of #852 (`_reviews/852-20261213.md`, PASS-WITH-NITS): the required items and the nits.**

*Required:*
- **C1 (done, `2180a4228`).** `run()` was 308 lines and `run.rs` 1 023. They are now 92 and 781.
  `run/schedule.rs` holds `ConsultSchedule`: the start position, the reply consults and the round loop.
  `run/consult.rs` holds one consult. `run()`'s setup moves into `roster`, `resolve_seats`, `rebuild_schedules` and
  `open_hosting`. `round_consult` carries `#[allow(clippy::too_many_arguments)]` (eight arguments: the loop's
  mutable state). It is recorded as a review trigger, not hidden.
- **C2 (done).** Seven more mutants were planted by `evidence/research-parity/mutants.sh`, each restored after. Every one
  was caught:
  - M-b2 (`1 − (1 − p₀)^(Δt/900)`): `rate_tests::the_expected_count_is_the_rate_at_every_cadence` and 3 more.
  - M-b4 (`elapsed` replaced by the pace): `reply_consults` fails on the "answered once" and one-second checks.
  - M-r1 (masking ignored): `initiative::each_band_acts_at_its_masked_900_s_share_per_world_second`.
  - M-r2 (a band that would not act still takes a range): `initiative::a_band_that_would_not_act_takes_no_range`.
  - M-r3 (the joint roll on sub-draw index 2): `decisions::with_no_decision_list_run_prints_what_the_base_printed`, the
    30-day golden. That is a strong but non-specific catch: any index change moves it. No dedicated sub-draw
    independence test is added, since `rule` is now a baseline.
  - M-g1 (motivated's gate always open): `seat_tests::the_initiative_gate_opens_at_its_rate_whatever_the_gap`.
  - M-h1 (hosted `heard` returns `None`): both `hosted_replies` cases.
- **C3 (a duty, not done here).** RP-b1 merges first (coordinator, 2026-12-13), so RP-a rebases onto it. After the
  rebase, RP-a re-runs these on its exact rebased head, then re-records the goldens once, with both reasons:
  - `reply_consults`, `run_restart`, `hosted_replies`, `cadence_invariance`;
  - the golden binaries: `decisions`, `posture_life`, `lakeside_bodies`, `sleep_until`;
  - RP-a's `walk_parity`.

*Nits:*
- **N1, the A-2 check's power.** The minimum detectable difference per kind is the `3SE` column of
  `distribution-20261213.txt`. Examples: conversations 25, walks 50, `joined-group-activity` 7.3, `invited` 14.5.
  `joined-group-activity` moved +53 % (9.4 → 14.4, about 2 SE), the one suggestive shift. The joint roll keeps
  the join band's acting share by construction: it has the same width, and it is ranged only when it would act,
  exactly where the independent draw let it act. No mechanism was found. The counts are small, and `rule` is now a
  declared baseline (ruling 2), so it is flagged, not investigated further.
- **N2.** `motivated`'s gate is a decision rate of about 900 s at every cadence (ARC-392). Lateness at 60 / 300 / 900 s:
  11 / 5 / 0 `late-for-shift` over 3 seeds × 3 days.
- **N3.** For `motivated`, CI (`cadence_invariance.rs`) pins only purchases and meals. Its social and walking counts
  are **reported** under §7.2, not invariant, and a CI pass does not claim them.
- **N4.** Hosted owed replies are lost on a server restart (ARC-392).
- **N5 (done, `2180a4228`).** The slot is the one owner of owed replies. `HostedController::replying()` tells the
  controller just before `decide`, and `PacedSeat` keeps only a one-shot flag. There is a new slot test.
- **N6.** The cost is O(facts × seats), as noted in ARC-392.
- **N7.** CC-d's signature changes to `reply_instant` and `reply_lookback` are recorded in ARC-392.

**Re-validation after the review round (merged with `origin/main` @ `2048b47de`; `with-slot.sh`, CAST_PRIORITY=1).**
All PASS:
- clippy `-D warnings --all-targets` over the 8 touched crates;
- the cognition crates and `mineworld-server`: 415 passed, 0 failed;
- the `mineworld-cli` bin and the same 20 integration binaries as before: 77 passed, 0 failed, 19 ignored;
- fmt clean.

**§7.3 ATUS shares: not run (INCONCLUSIVE).** RP-b1 only reports them and sets no pass condition. Ruling 2 replaces the
chance bands they would describe. The experiments lane's `daylife.py` was not available in this lane, and neither was
the b5 ATUS travel citation. Both are left to RP-b2 or the motivation design.

**Bounded discoveries (each resolved within the frozen principles).**

- **D-b-1 `Consult::period` is kept, renamed from `pace`.** §5.2 removes `Consult::pace`. The answer window becomes
  `elapsed`, as designed. The condition rungs, though, need the lattice look-ahead ("would waiting until the next
  consult make me late?": `commute::due`, `holds`, `errand_fits`, `needs::asleep`). With `elapsed` alone, a commute
  checked at a 1 s reply consult would look 1 s ahead while the next lattice consult is a pace away, so people would
  set out late. §9's #807 row already names the "host's lattice period". Price slots tile time like answer windows,
  so they read `elapsed`.
- **D-b-2 `Draw::ppm` is percent-major.** §5.1 writes the draw as `draw.below(1_000_000, n)`. That draw is not
  `below(100, n)` scaled, so b2's acceptance ("at elapsed = 900, every band chooses exactly as before") could not
  hold. `ppm(n) = below(100, n)·10 000 + four more digits of the same mix` makes `ppm < p·10 000 ⇔ below(100) < p`
  exact. The draw indices and salts are unchanged, as §5.1 requires.
- **D-b-3 rule's busiest draw is the agenda's.** §5.1's example takes draw 0 (85 %, Δt_max ≈ 1 059 s). The busiest
  draw is draw 13, the agenda's 90 % (Δt_max 1 000 s). The default 900 s still passes.
- **D-b-4 the seated hold stays unconverted.** Draw 16 has two uses. Sitting down (or seeking a seat) is an initiative
  and is converted. Holding the seat while seated is a fixed 50 % that thins the initiatives below it. Converting it
  too would scale those initiatives twice, and the seated person's rate of setting off would then depend on Δt.
- **D-b-5 resume is a position, not an instant.** With shared instants, "a request at the head ⇒ resume at head + 1"
  would skip the consults ranked after the head's seat at the head's instant. Resume starts at `(head instant, head
  seat + 1)`, or at the head seat itself for an external seat re-stepped (`ARC-383`). Reply consults and each seat's
  last deciding consult are recomputed from every fact at or after `start − pace − reply_lookback()`, with no upper
  bound, so a line at the head instant ordered before the head (LT-e red team R1) owes its reply at `+ 1`. This
  matches LT-e's D-LTe-10 item 4.
- **D-b-6 motivated's reply window becomes `[t − elapsed, t)`.** It was `(t − pace, t]`. Under reply consults, a
  line said at a shared instant after the listener's consult there would fall in no window. Rule's window has been
  `[ , )` since the ARC-27 note of 2026-11-27.
- **D-b-7 hosted reply consults are held by `HostedSlot`.** They are a set of instants, separate from the
  controller's chain. The runtime re-reads the earliest due consult after each one, so a reply consult runs at
  h + 1 inside the same tick at any scale. A consult the runtime cannot make (the world will not advance, or the
  seat's Person is missing) is passed. Otherwise the re-read loop would ask for it forever.
- **D-b-8 `HostedController::heard(observer, fact) -> Option<WorldTime>`, default `None`.** §5.2 names
  `heard(envelope)`, with `PacedSeat` setting its own next consult. The slot holds the reply instead, because the
  slot owns the due instant.
- **D-b-9 the hosted bound is checked at start against the start scale.** That scale is the flag's, else the pack's.
  A save's journal scale or a live rescale (`ARC-69`) can exceed the bound. The chance then saturates at 1, and this
  is recorded as a limitation.
- **D-b-10 an external seat's fallback consult is told `elapsed = pace`.** The cognition process, not `run`, tracks
  that seat.
- **D-b-12 motivated's gate offers every choice when open (flagged for the red team; it departs from §5.3's literal
  mechanism, not from its aim).**
  - *Previous assumption (§5.3):* when the gate opens (`λ_init = q₉₀₀/900 s`), selection runs over the discretionary
    choices with `Stay` removed; when it is closed, over the routine choices.
  - *Evidence:* `q₉₀₀` was measured as specified: 36 441 of 84 710 consults, 0.430, on Market Town, seeds 1–5, 30 days
    (`evidence/research-parity/motivated-q900.txt`). With that gate, three existing tests that pin behaviour at
    900 s failed:
    - a hungry resident at lunch bought food in 38 of 64 seeds, against 64;
    - a fed resident at dinner bought in 30 of 64, against 0;
    - a candle was bought at a meal in 16 of 64, against 0 (#677: nobody buys a non-food by chance).

    With `Stay` removed, an open gate makes the only discretionary option certain, however low it scores.
    Routing the routine choices first fixed the first two, not the third.
  - *Implemented:* open, every choice is offered, `Stay` included (the selection made before the gate existed).
    Closed, only the routine choices and `Stay` are offered. `λ` is 1 per 900 s (`INITIATIVE`, 4 per world hour).
  - *Consequences:*
    - At 900 s the gate is always open, so `motivated` decides exactly as before. This is §5.3's aim, "the rate
      that reproduces today's behaviour at the 900 s pace", met exactly rather than in counts.
    - At a gap Δt the discretionary choices are offered at the same rate per world hour, so INV-RP-6 holds.
      *Which* choice, `Stay` included, stays the scores'.
    - The busiest-draw bound for `motivated` becomes 900 s.
  - *Validation:* all 69 `motivated` tests pass, including the new gate-rate test (`seat_tests.rs`: the share
    acting at 60 s and 300 s is `w·λΔt` within 3 SE, where `w` is the share at 900 s).
- **D-b-13 #807's `a_pace_longer_than_a_window_is_refused` used `--pace 1800` as the pace that runs.** That pace is
  now refused for a `rule` seat, whose bound is 1 000 s. The test keeps its relation, "a pace equal to the window
  runs, a longer one is refused by the window rule", with a 15-minute window: `--pace 900` runs and `--pace 1800`
  is refused for the window. `run` checks the scheduled-act window before the model bound, so #807's message comes
  first. #807's frozen design is unchanged.
- **D-b-14 `hosted_town.rs` (CP-B4) asserted three accepted requests from *every* driven seat in 24 world minutes.**
  With initiative a rate, one seat may by chance start nothing in that time. The test now runs at 24× (48 world
  minutes) and asserts that more than half of the driven seats act. The tick-budget assertion, the test's purpose,
  is unchanged.
- **D-b-15 `run_restart.rs`'s straddling-line test** looked for a day boundary with a line said before it and
  answered after it. With replies one second after the line, only a line said in a day's last second straddles one,
  and 30 days may hold none. The test now stops at day 10 when none is found and still asserts answer-once over the
  whole history. The straddling case itself (a resume between a line and its reply) is cut on purpose by
  `reply_consults.rs`, at the line, just before the reply, just after it, and between two acts at one shared
  instant.
- **D-b-11 rule's tests that assert a per-consult share at `PACE = 600`** (the street-crossing share) now consult
  with `since(900)`, the cadence the band was set at. No assertion is loosened.
- **D-b-16 two lockstep tests rested on a resident's chance initiative landing at a fixed point (post-merge red on
  main, found at `f68fe44c6`, fixed in `fix/lockstep-regressions`).** Bisected with a worktree at each merge:
  `4496950d7` (before #852) passes both, `8131701a0` (#852) fails both; #850 changes no Rust and does not affect
  either cause. The joint initiative roll (ruling A) and reply consults move which residents meet and talk on seed 7,
  as designed; neither test was wrong about the code, both were wrong about the world.
  - `lockstep_run.rs` `a_broken_child_stops_the_run_by_name_and_the_save_resumes` (`five`): the stub submitted only
    at every 200th step, and with Alice standing still (`quiet` and `five` submit nothing until then) a `talk` offer
    is up on steps 96–302 before #852 and on 1–2, 273–332, 334–392, 456–483, 849–872, 1053–1083, 1116–1142 and
    1266–1382 after: no multiple of 200. `five` now submits on the first step that offers `talk`; the run still
    refuses the fifth by name, and the save still resumes.
  - `test_lockstep_run.py` (iv) A-5: the scripted model `replies` speaks only when spoken to. Before #852 Bob
    addressed Alice once on day 2 (consult 11, `spoken_to`); after, no line in the two days names Alice (listener
    10) among 76 she perceived. The record run now uses `lockstep_cognition.py --greet` (`greets`: `replies`, plus a
    hello to the first person I can talk to on an `arrived`), so a consult of hers chooses a `talk` whatever the
    residents do. Her greeting is now the first line between strangers, so her accepted talk also returns
    `became-acquainted`, caused by her `spoke` fact rather than by an action. The old check ran "caused by an action"
    over every returned fact, which held only because Bob's line had made them acquainted first. It now checks that
    every `spoke` fact is caused by an action, as (iv) states, and that every other returned fact is caused by an
    action or by one of the returned facts.
- **D-b-17 the rest of main's reds after #852 (same branch).** The whole `mineworld-cli` package was run on
  `5656b97ee`: ten tests red. A worktree at `4496950d7`, `8131701a0` (#852) and `ed429d7a5` (#848) placed each one.
  - *Hosted towns are calm, as ARC-392 says ("hosted towns at a 60 s lattice become as calm as research runs per
    world hour").* `ac3_reconnect` waited 7 wall seconds at 12x (84 world s) for the town to act: now `--time-scale
    24` and a 20 s hold (408 world s). `facts::observation_events_are_exact_or_accounted_on_a_hosted_town` perceived
    nothing in 13 wall seconds at 12x: now `--solo --time-scale 900 --cadence 1` (a 900 s period, `run`'s pace).
  - *A consult period over the busiest draw is refused at start (INV-RP-6, D-b-9).* `--town` at 3 600x with
    `--cadence 5` is an 18 000 s period. `advance` now starts at 12x and fast-forwards with `/admin/clock` to 3 600x,
    which D-b-9 allows as a live rescale. `place_names` runs at `--time-scale 900 --cadence 1`, its three moments 6
    world hours apart instead of 12. `clients/agent`'s `--cadence 600` at 12x (7 200 s) is now `CALM`, `--cadence
    75` (900 s).
  - *Replies one second after an invitation (D-RP-9).* `interaction_runs` IB-3 (b) asserted that a 60 s
    invitation lifetime lowers the count accepted. Since every invitation is answered at its reply consult one
    world second later, inside any lifetime the section may state (1 s or more, open until inclusive), it no
    longer does (seed 7: 1 092 unconfigured, 1 101 at 60 s). This is a real behaviour change by design, not a defect:
    `invitation_lifetime` no longer changes what rule people do in `run`. The count comparison is removed with
    that reason; "no acceptance is refused" stays. M-IB3 (the controller judging by 1 800 s) moved to
    rule-controller: `a_configured_lifetime_closes_an_invitation_at_its_own_until` gives a world's 60 s invitation
    and checks both sides of its own `until`.
  - *Recorded output moved.* The guide's console blocks and the numbers its prose quotes, re-measured on the head
    (04, 07, 09, 10, 13, compare/a-forbidden-action, compare/relationship-decay, compare/weather, each with its
    mirror), plus the fixture page. Write mode (§11.2) wrote wrong lines under `...` anchors, so the blocks were
    edited by hand. The downgrades the pages show moved: chapter 10 now shows `close` → `friend` (no
    `friendly` → `acquaintance` remains), and compare/relationship-decay shows `friend` → `friendly`.
  - *`posture_life::a_world_without_posture_decides_as_before`* is #848's, not #852's: PS-1 bumped
    `needs-interactions-configured` to schema 4, so Market Town's fingerprint line moved. Re-written by the writer
    (fixtures SOURCE.md).
  - *`walking_pace`* (hosted walker never starts its walk at 1x within 180 s: the agenda band is a rate now) is
    rewritten by RP-a (#845), which replaces the hosted stride. It is left red here: fixed by #845.
  - *`price_reporter::clerk_publishes_and_keepers_follow` is a real product regression, not fixed here.* Carol
    publishes at the first consult after each slot (08, 12, 16, 20 h), so on her lattice at `:00:02`, exactly 24 h
    apart. On day 9 a line addressed to her at 20:00:00 gave her a reply consult at 20:00:01, which saw the 20:00 slot
    and published one second early. That is 86 399 s after the previous day's 20:00:02 notice. The notices board's
    limit is "4 in any 24 hours", a rolling window (`board.rs` `issued_within`), so the publish is refused
    `over-daily-limit`. The clerk cannot see the limit: `publish-notice` is offered incomplete and available
    whatever the count. Fixing it changes either the notices offer (price the limit as unavailable, or disclose
    the publisher's own issue times) or the price-reporter policy (S31-d §5.2). Both are frozen designs, so the
    question goes to the operator.
    *Ruled 2026-12-22:* a publisher sees their own issue times and the limit stays as it is; done in its own PR,
    #869.
  - *Red-team round (2026-12-22; C1, N1–N3).*
    - C1: `interaction_runs` IB-3 (b) again shows the world applying the configured lifetime, end to end through the
      loader: with `invitation_lifetime: 60` an acceptance 60 s after the invitation is accepted and one at 61 s is
      refused, while the unconfigured copy accepts at 61 s. M-IB3b (group-activity's `lifetime()` always answers the
      compiled default) fails it at the 61 s check. ARC-392 records that the setting no longer changes what rule
      people do in `run`.
    - N1: the traceability check compares event ids as strings. N2: `place_names` has a fourth moment, at night.
    - N3: the guide's check mode passes on the head merged with main `cc136fb04`. The write-mode defect is #867.
  - *Merged with CC-d (#862, main `e2a54383c`).* CC-d re-recorded the guide pages and all three `posture_life` files on
    a base that already held PS-1 and LT-a, so main's versions are taken as they are and this branch re-records
    nothing. Its earlier guide and `posture_life` numbers are superseded.
    - *A new red from CC-d: `lockstep_run` `two_submits_at_one_instant_both_dispatch`.* The stub sent two `talk`s in
      one step. Since ARC-393 the first line holds the floor until it ends, so the second is refused `Busy` by design.
      The second request is now an `invite` to the same person. The claim is unchanged (two requests of one step both
      take effect at its instant, in submit order), and every such invitation is now checked, not only matching pairs.
    - *`fast` was red for five reasons, each hidden by the one before.* All are fixed here: `docs/decisions/INDEX.md`
      held duplicate rows from merges (regenerated); CC-d's `caption_check.gd` quit directly instead of through
      `SliceQuit` (#609); `systems/motivation` named an optional pack (`pr-mt1-traits-social.md` ledger); `test_felt.py`
      was not formatted; `test_needs_prompt.py` had an untyped value.
    - *Seven more tests were stale, found by reading the failures on the pushed head.* Under ARC-393: relationships'
      eviction script (its two contacts at one instant are now two people speaking to the holder), messages' `privacy`
      (the harness runs a line's scheduled end first), and the 100-day test's scripted model (it now reads whom it may
      answer once the line ends). Under ARC-392: `test_supervised_process`, `test_controller_unconfirmed_leave`, and
      `test_controller_server`'s takeover and kill tests waited seconds for a resident to act unasked; a visitor now
      speaks to that resident. The kill test runs at 12x and keeps AP6-8's 6 s bound.
    - *Two defects of CC-d found on the way, not fixed here.* #873: a line is never answered when an ordinary consult
      falls while it is being said (measured at a 1 s cadence: two-second lines 0 of 24, one-second lines 18 of 24).
      #874: the hosted prompt's rules forbid answering a person who is still speaking. The launcher's living probe is
      #875.
- [ ] CC-d design (commissioned 2026-12-13; its own document).
- [ ] RP-b2 design detail and freeze (after CC-d).
- [ ] **Required amendment from LT-e (red team R1 on #838, `_reviews/838-20261213.md`; operator ruling 2026-12-13).**
  - The bounded correction to §5.2's N1 resume rule: with shared instants, resume may stop at S partway through an
    instant. The pending reply set is therefore the facts at S − 1 that `addressed` accepts, **plus the facts at S that
    `addressed` accepts and that were recorded by work ordered before the head position at S**.
  - In-process consults at S run only if ordered after the head position.
  - Test: a kill between two acts at one shared instant, around a line addressed to an in-process seat. The resumed run
    gives exactly one reply consult at h + 1, and history equals the uninterrupted run's.
  - The authority is `pr-lt-e-lockstep.md` D-LTe-10 rules 4–5. The RP-b1 session has been told and may cover it as
    D-b-5. Whichever of RP-b1 and LT-e merges second implements it and its test, if the other has not.
