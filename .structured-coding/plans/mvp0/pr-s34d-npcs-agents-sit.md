# PR S34-d — NPCs and agents sit

## Lifecycle

```text
Design revision:        revision 1 (2026-10-26), DESIGN FROZEN 2026-10-27 (operator approved in the primary session: every question answered as recommended)
Approved by / evidence: the operator, 2026-10-27 (primary session, 21:11 UTC): §14 answered as recommended
Implementation base:    origin/main @ 0b2faf2f (#382)
Start condition:        this design frozen (met 2026-10-27). S34-c1 is merged (#368). S34-c2 (Lakeside) is not
                        required to start: Lakeside joins every test of this PR by discovery when it lands (Q-S34d-3)
Execution contract:     §12
Lifecycle:              FROZEN 2026-10-27 (header reconciled 2026-11-27). S34-d1: PR #551 READY FOR OPERATOR REVIEW
                        (2026-11-28, after #576): ASRB-1 within 96 MiB on two seeds; baselines re-recorded;
                        AC-d-4 an accepted follow-up. S34-d2: not started
```

**Dated note, 2026-10-27 (operator ruling Q-S34c3-3; SD-c3-5 in
[`pr-s34c3-station-sit-points.md`](pr-s34c3-station-sit-points.md) §5.5).** Posture will offer `sit`
only for points within 5 m (Q-S34c3-1), so a far seat is disclosed but not offered. Consumers follow one
rule:

```text
a sit point disclosed in my place's sit-points
    offered, available                  -> attempt it
    offered, refused too_far_away       -> walk to its at, then use the newest offer   (unchanged)
    not offered                         -> out of offer range: walk to its at, then use the newest offer
    offered, refused otherwise          -> do not choose it                            (unchanged)
```

- S34-d1 (SD-d-3 step 2, the rest band; SD-d-7 step 2, motivated `SeekSeat`): candidate seats are the
  disclosed points, nearest first. A seat that is offered and refused for any reason other than
  `too_far_away` is skipped. The rest band's walk step is otherwise unchanged.
- S34-d2 (the agent scenario, step 2): pick the first seat whose `sit` offer is refused only
  `too_far_away`, or is available, **or that is listed in `here.seats` with no offer**.
- No consumer measures a distance (I-S34-4). Each PR adds one test arm for the "not offered" row.

**Effort:** `mvp0`, release-blocking · **Step:** [`step-34-posture.md`](step-34-posture.md) §§8.5, 9, 12–14
(the S34-d row of §14.2; AC-S34-6's "NPCs are seen seated", AC-S34-7; I-S34-1, -2, -4, -5, -6, -7;
Q-S34-11; R-S34-2) · **Previous PRs:** [`pr-s34a-posture-pack.md`](pr-s34a-posture-pack.md) (#301),
[`pr-s34b-bodies-anchoring.md`](pr-s34b-bodies-anchoring.md) (#363),
[`pr-s34c-world-sit-points.md`](pr-s34c-world-sit-points.md) (S34-c1 #368) · **Record:** a dated note on
`ARC-147` (`docs/decisions/ARC-147.md`), and a note on `ARC-151` for the two action types the rule now
decides by name. No new id.

**Working name:** S34-d, in two PRs (Q-S34d-1): **S34-d1** the controllers and the 30-day measurement;
**S34-d2** the agent view and the recorded-agent scenario. **Branches:** `mvp0/pr-s34d1`, `mvp0/pr-s34d2`.
One worktree and one session each. The two touch no common file.

**In one sentence.** Today an NPC sits only when chance leaves it within 750 mm of a sit point, and then
stands up again on a one-in-five draw at the next consult, so in the live server people bob down and up
every few seconds; and an MCP agent is offered `sit` but cannot see where the seat is. This PR measures
both on long seeded runs, gives the rule and motivated controllers one generic "rest where I stay"
behaviour that reads only what the world discloses, and gives the agent view the seats and who sits on
them.

---

## 0. Binding inputs

- **Step row (frozen 2026-10-18), verbatim:** "evaluate the paced and motivated controllers on the 30-day
  runs; Q-S34-11's stillness gate if needed (inside posture); `clients/agent` `disclosed.py` row and words;
  the recorded-agent scenario". Integration checkpoint: "AC-S34-6's 'NPCs are seen seated'; AC-S34-7".
  Adversarial focus: "an agent attempts a stale sit offer (`stale_offer`); a taken point". Implementer:
  Haiku (Q-S34-14).
- **AC-S34-6** (step §13.1): "… a seeded 30-day run per world holds I-S34-1, I-S34-2 and I-S34-7 after every
  request, and NPCs are seen seated."
- **AC-S34-7** (step §13.1): "An MCP agent (recorded, deterministic) walks to the pier bench, sits, is seen
  seated by a human seat and by an NPC's observation, and stands; zero lines change in the adapter's act
  dispatch."
- **Q-S34-11** (ruled as recommended): "Measure first in S34-d's 30-day runs; add the 60 s gate inside
  posture only if people bob. The gate applies to players too."
- **Q-S34c-4** (ruled): the 30-day runs belong to S34-d; S34-c runs a 300-step invariant check.
- **Lane rule, no world-specific hard-coding (operator, 2026-10-18):** mechanisms are generic and
  data-driven. The world discloses facts; each controller kind decides by its own model; consequences are
  events owned by a System. Every acceptance criterion names a second world or a generated variant.
- **Agents are first-class players:** an outside agent sits through the same server path and the same
  rules as a human.
- **Local load, CI is the gate (R-LOAD-1):** no local full-workspace test runs; CI on the exact head
  decides.
- **Tools first, no hand-tuning:** a new constant is set once, with its reason, before measuring. A run
  that misses a threshold is escalated, not tuned until green.

## 1. Scope

**In, S34-d1 (controllers and measurement):**

1. A generic long-run test, `tools/cli/tests/posture_life.rs`, over every World Pack under `worlds/` whose
   `systems:` names `posture`, plus generated variants (§5 SD-d-6). It reads the saved journal and checks
   the invariants after every fact and the "seen seated" and "no bobbing" measures (§5 SD-d-1).
2. A baseline of those measures on the current controllers, recorded in §13 before any controller change
   (Q-S34-11: measure first).
3. The rule controller (`cognition/rule-controller`): `sit` and `stand` join `DECIDED_BY_NAME`, and a new
   rest band decides them (§5 SD-d-3).
4. The motivated model (`cognition/motivated`): `sit` and `stand` leave the generic `Offered` choice, and two
   new options, `seek-seat` and `sit`, with base weights in its settings (§5 SD-d-4).
5. Re-baselines of every golden the change moves: the Social Café 30-day decisions golden, the
   `scripts/baselines.txt` sections of Social Café and Market Town, with a `reason S34-d1` line.

**In, S34-d2 (the agent view and the scenario):**

6. `clients/agent`: three new reads in `disclosed.py`, typed lines in `models.py`, wired in `view.py`
   (§5 SD-d-5): who is seated (`posture-state`), where the seats of my place are (`sit-points`), and which
   seat a `sit` offer is for.
7. A recorded-agent MCP scenario, `clients/agent/tests/test_play_sit_mcp.py`, on the real server, over
   every posture world and a generated variant (§5 SD-d-7), with the stale-offer and taken-seat adversaries.
8. Docs: the `disclosed.py` module table; the agent's reference pages if they list view lines; `ARC-147`'s
   note.

**Out:**

- Any change to the `posture` pack. Q-S34-11's stillness gate is **not** added (F-d-3 shows it would not
  stop the bobbing; Q-S34d-2). If the operator rules otherwise, it is a posture change with its own
  version bump.
- The LM controller (`cognition/lm-controller`): it already sees `sit` and `stand` among its offers like
  any other complete offer (step §9.2). No change.
- Sit points in the station halls of Social Café and Market Town, and Lakeside's sit points (S34-c2,
  S34-c3; F-d-5, F-d-6, Q-S34d-3, Q-S34d-4).
- Every 2D and 3D client change (S34-e, S34-f).
- The MCP adapter's act dispatch (`mcp_server.py` `ACTS`, `player.py`): zero lines change (AC-S34-7).

## 2. Source audit (`origin/main @ 0b2faf2f`)

| # | Fact | Where |
| --- | --- | --- |
| 1 | `posture` is VERSION 2; it provides `sit {point}` and `stand {}`; it stands a seated person up on their own `arrived` off the point or on `walk-started` | `systems/posture/src/system.rs:56`, `:166-230` |
| 2 | One verdict for offer and dispatch: list forbids → `PermissionDenied`; no such point → `NoSupportedInteraction`; seated or walking → `Busy`; farther than reach (750 mm) → `TooFarAway`; taken or crowded → `TargetUnavailable` | `systems/posture/src/system.rs:245-288` (`sit_verdict`) |
| 3 | Offers: standing, one complete `sit {point}` per sit point of my place, in key order, each refused with its verdict; seated, one complete `stand {}` | `systems/posture/src/perception.rs:25-56` |
| 4 | Disclosure: a place's `sit-points` to whoever perceives the place; a person's `posture-state` to whoever perceives the person. `posture-state` serializes as `{ "seated": { "place", "point", "since" } }` | `systems/posture/src/perception.rs:59-79`; `component.rs:22-36` |
| 5 | At most 64 sit points per place | `systems/posture/src/point.rs:14` (`SIT_POINTS_MAX`) |
| 6 | Worlds with `posture`: Social Café and Market Town only (21 sit points each: café 9, park 6, street 6) | `worlds/social-cafe/world.yaml:72`; `worlds/market-town/world.yaml:125`; `docs/decisions/ARC-147.md:44-58` |
| 7 | Lakeside does not enable `posture`; its 29 sit points exist only as the 3D client's fallback depiction file, written in S34's shape for S34-c2 to copy | `worlds/lakeside/world.yaml:46-66`; `presentation/mineworld-default/3D/sit_points/lakeside.yaml`; `tools/cli/tests/lakeside_sit_points.rs:34` |
| 8 | Social Café and Market Town each have a station hall with 34 drawn benches (6 000 mm each) and two platform benches, and no `sit-points:` section | `worlds/market-town/places/station.yaml:25-36`; `station-platform.yaml:27-44` (same in `social-cafe`) |
| 9 | The paced rule's offered band attempts an available complete offer on 20 of 100 consults; constants frozen; "the remedy … is in what its packs offer" | `cognition/rule-controller/src/offered.rs:27-36`, `:56-79` |
| 10 | Action types the rule decides by name are left out of the offered band's pool (`ARC-151`); today 10 types, not `sit` or `stand` | `cognition/rule-controller/src/paced.rs:117-132` |
| 11 | The offered band is the last band before doors and wander, after needs, social, agenda and commute | `cognition/rule-controller/src/paced.rs:228-345` |
| 12 | Draw indices in use: 0–6 (walking), 8–12 (social), 13 (agenda), 14–15 (offered). A new band takes new indices and moves no other band's draws | `paced.rs:38-40`; `social.rs:48-52`; `agenda.rs:30`; `offered.rs:39-42` |
| 13 | Precedent for a controller that walks to a disclosed spot and then acts on an offer: the bed band (`to_bed`, then `sleep`), compiled against `mineworld-sleep` | `cognition/rule-controller/src/needs.rs:600-640`; `rule-controller/Cargo.toml:30` |
| 14 | Motivated: every available complete offer is one `Offered` choice (base weight 200), except `penalize`, `put-down`, `pick-up`; `stay` weighs 300; `Sleep` is a typed option (`ARC-286`) | `cognition/motivated/src/options.rs:45-73`, `:376-388`, `:495-515`; `settings.rs:226-239`; `parameters.rs:51-54` |
| 15 | **The baseline already in the repository:** Social Café, seed 7, pace 900 s, 30 days, all paced rule: `sit accepted 50`, `stand accepted 9`, `sat-down 50`, `stood-up 50` — so 41 of 50 spells ended by walking away | `tools/cli/tests/fixtures/decisions/social-cafe-seed-7-30-days.txt:39-40, 72-74` |
| 16 | A hosted server consults each paced seat every 5 **wall** seconds by default; `run` consults every 900 **world** seconds | `tools/cli/src/main.rs:140-142` (`--cadence`), `:230-233` (`--pace`) |
| 17 | Precedent for a long-run measure read from a saved journal: group-activity lengths over three worlds and two seeds | `tools/cli/tests/activity_length.rs:1-90` |
| 18 | Precedent for generated world variants built at test time | `tools/cli/tests/variants/mod.rs:1-60` |
| 19 | Bodies' `gave-way { person, for }` names the person who stepped aside | `systems/bodies/src/event.rs:304-330` |
| 20 | Agent view: `disclosed.py` reads one pack's component per function and lists them in a module table; `asleep` is the nearest precedent (`MeLine.asleep`, `PersonLine.asleep`) | `clients/agent/src/mineworld_agent/disclosed.py:9-30`, `:528-534`; `view.py:353, 375` |
| 21 | No `posture-state` or `sit-points` read anywhere in `clients/agent` | `git grep -n posture clients/agent` (no match) |
| 22 | An `OfferLine` carries action type, target, verdict, requirement, `complete`, and `about` (entities the payload names). A sit point is not an entity, so a `sit` offer shows no seat | `clients/agent/src/mineworld_agent/models.py:603-629`; `view.py:248-275` |
| 23 | `walk_to` already takes a point (`ToPoint`) | `models.py:244`, `:250` |
| 24 | The `act` tool's dispatch is one table; `attempt` sends a complete offer as is; a stale view gives `stale_offer` | `mcp_server.py:179-192`; `player.py:549`; `models.py:116` |
| 25 | Precedent for a recorded (scripted, no model) agent on the real server over MCP, choosing places by what it observes, with a generated world | `clients/agent/tests/test_play_station_mcp.py:1-12`; `test_play_lakeside.py:1-15`; `realserver.py:69-180` |
| 26 | Nothing of S34-d exists on main: no posture read in either controller, no posture read in the agent, no `posture_life` test | `git grep -n -i "posture\|sit-points" cognition clients/agent` (no match) |

## 3. Findings

- **F-d-1. NPCs sit only by accident.** A `sit` offer is available only within 750 mm of the point (audit 2).
  No band walks anyone toward a seat. So a person sits only when another band happened to leave them that
  close. Audit 15: 50 spells in 30 days among 11 people.
- **F-d-2. The bobbing is real, and its cause is `stand`, not `sit`.** A seated person's only posture offer
  is a complete `stand` (audit 3). The offered band draws it on up to 20 of 100 consults (audit 9). In a
  hosted server a seat is consulted every 5 wall seconds (audit 16), so an NPC who sits stands again after
  about 25 wall seconds on average. That is what a player watching sees.
- **F-d-3. Q-S34-11's stillness gate would not fix it.** The gate delays `sit`, not `stand`. A gate on
  `stand` would trap players, which posture must never do (step §6.2). So the remedy belongs in the
  controllers, not in posture.
- **F-d-4. An agent cannot find the seat.** It sees `sit` offers refused `TooFarAway`, but no position and
  no key (audit 22). It cannot walk to the seat. The place discloses `sit-points` (audit 4), but the view
  does not read it.
- **F-d-5. The station halls have drawn benches and no sit points** (audit 8), against I-S34-9. Their 34
  benches hold about 340 seats, more than the 64-point cap (audit 5). And posture offers one `sit` per point
  of the place (audit 3): 340 offers in every observation in the hall. This needs a step-level ruling and is
  not S34-d's work (Q-S34d-4).
- **F-d-6. Lakeside is not a posture world yet** (audit 7). AC-S34-7 names "the pier bench". S34-c2 has not
  started.
- **F-d-7. The motivated model has the same bobbing path:** `stand` is one more `Offered` choice (audit 14).

## 4. Invariants

- **I-S34-1, -2, -7** (step): checked after every fact of every long run of this PR.
- **I-S34-4** (step): no controller and no agent code computes reach, occupancy or stillness. A controller
  reads the server's verdict on each offer. The only position it reads is the seat's disclosed `at`, to
  walk there.
- **I-S34-5** (step): NPCs and agents sit through the same complete `sit` offer and the same validation as
  a human.
- **I-S34-6** (step): a world without `posture` decides exactly as before. Its controllers see no `sit` or
  `stand` offer, take no new draw, and its baseline does not move.
- **I-d-1. Generic.** No world, place, person or sit-point key appears in code or tests. Worlds are found by
  listing `worlds/` and reading `systems:`; seats are found by reading the observation.
- **I-d-2. Frozen constants stay frozen.** No existing constant of the rule controller changes
  (`ATTEMPTS_OFFERED`, the band thresholds, the draw indices 0–15). New behaviour takes new constants and
  new draw indices.
- **I-d-3. No new tool and no new act kind.** The MCP adapter's tool list and `ACTS` table are unchanged.

## 5. Decisions

- **SD-d-1. What "seen seated" and "no bobbing" mean (measured from the journal).**
  - *Seated person-hour sample:* at every whole world hour from 09:00 to 18:00, the set of persons with a
    seated row (rebuilt from `sat-down` and `stood-up`). A sample **shows seating** when the set holds at
    least one person no player holds (in `run`, nobody is held by a player).
  - *Spell:* from a person's `sat-down` to their next `stood-up`. Its length is counted in world seconds
    and in the run's consults (length ÷ pace).
  - *Bobbing:* a spell that ends by the sitter's own `stand` request (cause `Requested`) within one consult.
  - The thresholds are in §6 and are fixed before measuring (`ARC-23`); Q-S34d-5 asks the operator to
    confirm them.
- **SD-d-2. Measure first.** C1 lands the test with the invariant checks asserted and the measures printed.
  Its numbers on the unchanged controllers go into §13 as the baseline. Only then do C2 and C3 change the
  controllers, and C4 turns the thresholds on.
- **SD-d-3. The rule controller rests where it stays (one new band).**
  - `sit` and `stand` join `DECIDED_BY_NAME`, so the offered band never draws them again (the `ARC-151`
    lesson: one decision, one place). This alone removes F-d-2's bobbing.
  - A new **rest band** sits just before the offered band (after needs, social, agenda and commute). It acts
    only when I am not walking, and either have no agenda or am at my agenda's place:
    1. an **available** `sit` offer in my observation → attempt the first one in observation order, on
       `SITS_BELOW` of 100 draws at draw index 16;
    2. else a `sit` offer refused **only** `TooFarAway` → walk to that seat's disclosed `at` (movement's
       `walk-to`, as the bed band does), the nearest one first, ties by key, on the same draw;
    3. a `sit` offer refused for any other reason (taken, crowded, forbidden) is never chosen.
  - It never decides `stand`. A seated person gets up only by setting off somewhere through another band,
    which posture turns into `stood-up { Moved }` (Q-S34-4).
  - `SITS_BELOW = 50`: an even chance per consult, so a person staying near a free seat sits within two
    consults on average. It is a literal, set once here and never derived from what it produces (`ARC-23`
    rule 2), like `FOLLOWS_AGENDA`.
  - The seat position comes from the place's disclosed `sit-points`, decoded with posture's own type: the
    crate gains a dependency on `mineworld-posture`, as it has on `mineworld-sleep` (audit 13).
- **SD-d-4. The motivated model gets the same two choices as typed options.**
  - `sit` and `stand` leave the generic `Offered` choice (as `put-down` and `pick-up` did).
  - `Choice::Sit(index)`: attempt the available `sit` offer at that index. `Choice::SeekSeat(key)`: walk to
    that free seat's `at` (step 2 of SD-d-3's rule, nearest first).
  - Base weights in `Settings`: `sit: 300` (sitting is a way of staying, so it weighs as `stay`),
    `seek-seat: 250` (a short walk, so it weighs as `wander`). Both names join `parameters.rs`'s `OPTIONS`,
    so a world's decision list can change them. That is how a world tunes its people, not code.
  - No `stand` option: as in SD-d-3, leaving is a walk.
- **SD-d-5. The agent view says who sits, and where the seats are.**
  - `posture-state` → `MeLine.seated` and `PersonLine.seated`: a `SeatedLine { point, words, since }`.
    `words` is the seat's group key written as words (`window-stools` → "window stools"), else the key.
  - `sit-points` of my place → `Here.seats`: a list of `SeatLine { point, words, position }`, in key order.
    `position` is a `Point` in my place's frame, the one `walk_to` takes. No "taken" flag: occupancy is the
    server's verdict on the offer (I-S34-4).
  - A `sit` offer → `OfferLine.seat`: the key its payload names, read by one function in `disclosed.py`
    the way `buy_price` reads a `buy` payload.
  - The module table in `disclosed.py` gains the two rows.
  - **Correction, 2026-11-29 (S34-d2 review; the coordinator's ruling to follow the binding glossary, CLAUDE.md §2.1
    rule 3).** `CORE_CONCEPTS.md` §6.4 reserves "seat" for a player's or an agent's seat ("sit point is the term;
    'seat' is not"), and the agent schema already uses `seat` that way (`join.seat`, `SeatLost`). The names above
    are therefore implemented as `Here.sit_points` of `SitPointLine { point, words, position }` and
    `OfferLine.sit_point`, paged as `PageRef(list="sit_points")`. `MeLine.seated`, `PersonLine.seated` and
    `SeatedLine` keep their names: "seated" is posture's state, not the noun. Meaning and shape are unchanged.
    The test variant SD-d-6 calls "renamed-seats" is built as "renamed-sit-points" (keys `point-NN`, groups
    `renamed-group-N`), so no sit-point key or group is called a seat either.
- **SD-d-6. The long-run test (S34-d1).** For each world found (§I-d-1) and each variant, for seeds 7 and
  11: `mineworld run <world> --headless --seed s --days 30 --save S` with the default decision list, and
  again with every seat put on `motivated` by `--seat-model` (seats read from `world.yaml`), and once at
  `--pace 60 --days 5` (a hosted-like pace). It reads `S` back and checks §6. Generated variants (built by
  `variants/mod.rs`, never checked in):
  - **renamed-seats:** a posture world whose sit-point keys and groups are all rewritten and listed in
    reverse order. A test or controller that names a key fails here.
  - **one-seat:** a posture world with every place's sit points cut to the first one. Contention is high.
  - **no-posture:** a posture world with `posture` and every `sit-points:` section removed. Its summary
    must equal the same world's run on this PR's base with the same removal (I-S34-6).
- **SD-d-7. The recorded-agent scenario (S34-d2).** A scripted agent, no model, through the MCP adapter on
  the real `mineworld server … --town` (so NPCs act), for each posture world found and the renamed-seats
  variant:
  1. observe; if `here.seats` is empty, walk through exits to the nearest place that lists seats (at most
     12 places, as the station scenario searches);
  2. pick the first seat whose `sit` offer is refused only `too_far_away`, or is available;
  3. `walk_to` its `position`; observe; the `sit` offer for that seat is now available;
  4. `act attempt` it → accepted; `me.seated.point` is that seat;
  5. a second seat (a human seat over HTTP) in the same place sees `PersonLine.seated` for the agent;
  6. an NPC present in the place perceived the agent's `sat-down` (read with `perceived_export`); the
     scenario waits until one is present, or fails by name;
  7. `act attempt` the `stand` offer → accepted; `me.seated` is gone; the position is unchanged.
  Adversaries: (a) `attempt` the `sit` offer of a view older than the newest → `stale_offer`; (b) the second
  seat sits on a seat first, then the agent attempts it → refused `target_unavailable`, and the agent is
  not moved.

## 6. Acceptance (decided before measuring, `ARC-23`)

| Id | Criterion | Worlds | Test |
| --- | --- | --- | --- |
| AC-d-1 | I-S34-1 (no two seated on one point) and I-S34-2 (seated means on the point, same place, same facing) hold after every fact of every run | every posture world (Social Café, Market Town; Lakeside when S34-c2 lands), renamed-seats, one-seat | `posture_life.rs` |
| AC-d-2 | I-S34-7: no `gave-way` names a seated person, and no `person-shoved` targets one | as AC-d-1 | `posture_life.rs` |
| AC-d-3 | **NPCs are seen seated:** default decisions, pace 900, 30 days: at least 50 % of the 09:00–18:00 samples show seating, in each world and seed | every posture world, renamed-seats | `posture_life.rs` |
| AC-d-4 | The same with every seat on `motivated` | every posture world, renamed-seats | `posture_life.rs` |
| AC-d-5 | **No bobbing:** zero bobbing spells (SD-d-1) in every run, at pace 900 and at pace 60; the median spell is at least two consults | every posture world, renamed-seats, one-seat | `posture_life.rs` |
| AC-d-6 | I-S34-6: the no-posture variant's run summary equals the base's; bodies-yard's and Lakeside's `scripts/baselines.txt` sections do not move | no-posture variant; bodies-yard; Lakeside (until S34-c2) | `posture_life.rs`; parity job |
| AC-d-7 | AC-S34-7: SD-d-7 steps 1–7 pass | every posture world; renamed-seats | `test_play_sit_mcp.py` |
| AC-d-8 | Adversaries (a) `stale_offer` and (b) `target_unavailable`, the agent unmoved | as AC-d-7 | `test_play_sit_mcp.py` |
| AC-d-9 | Zero lines change in `mcp_server.py` and `player.py`; the closed tool list and `act` kinds are unchanged | — | `git diff --stat` in review; the existing `test_mcp_tools.py` |
| AC-d-10 | The view's new lines read only what the server sent: expected values come from a recorded observation's raw JSON, never from `view.py` | a recorded Social Café observation and a recorded renamed-seats observation | `test_view.py` additions |

## 7. Planted mutations (each must turn a named test red, then be reverted)

| Id | Mutation | Expected red |
| --- | --- | --- |
| X-d-1 | remove `sit` and `stand` from `DECIDED_BY_NAME` | AC-d-5 (bobbing spells reappear at pace 60) |
| X-d-2 | the rest band also takes offers refused `TargetUnavailable` | AC-d-1 or the rule unit test "a taken seat is never chosen" |
| X-d-3 | the rest band reads a sit point by a fixed key | renamed-seats variant: AC-d-3 |
| X-d-4 | the rest band runs in a world without `posture` (draws index 16 whenever it is consulted) | AC-d-6 (no-posture summary differs) |
| X-d-5 | `disclosed.py` reads `posture-state` from the observer instead of the subject | AC-d-7 step 5 |
| X-d-6 | `OfferLine.seat` drops the key | AC-d-7 step 3 (no offer matches the chosen seat) |
| X-d-7 | the I-S34-2 check in `posture_life.rs` skips facing | a unit test of the checker with a planted wrong-facing journal |

## 8. Commit plan

Each commit tracks **Implementation**, **Validation** and **Review** separately, each `[ ]` until done with
evidence in §13.

### S34-d1

#### C0 — Design (this file), docs only
- [ ] Implementation: this file.
- [ ] Validation: `python3 -I scripts/check_doc_headings.py` PASS.
- [ ] Review: scope equals the step's S34-d row, apart from the questions in §14.

#### C1 — The measurement, before any controller change
- Goal: SD-d-2. Know the baseline before changing anything.
- Scope: `tools/cli/tests/posture_life.rs` (new); `tools/cli/tests/variants/mod.rs` (three new variants);
  a small journal reader for posture facts beside `social::facts_of`. No production code.
- [ ] Implementation: world discovery by `systems:`; the runs of SD-d-6; the invariant checks (AC-d-1,
  AC-d-2) asserted; the measures of SD-d-1 printed per world, seed and model.
- [ ] Validation: CI on the commit's head (R-LOAD-1). Record the printed baseline in §13. A local run of one
  world, one seed, 3 days only, to check the reader.
- [ ] Review: no world, place or key in the test; the checker's expected values come from the journal, not
  from posture's code (test rules §25).

#### C2 — The rule controller's rest band
- Goal: SD-d-3.
- Scope: `cognition/rule-controller/src/rest.rs` (new), `paced.rs` (one band call, `DECIDED_BY_NAME`),
  `Cargo.toml` (`mineworld-posture`), `rest_tests.rs` (new). No existing constant changes.
- [ ] Implementation: the band; the two action types by name; draw index 16.
- [ ] Validation: unit tests on hand-built observations: an available seat is sat on; a too-far free seat
  is walked to, nearest first; a taken seat is never chosen; walking or away from the agenda → no rest; no
  `sit` offer → no draw taken (the draw sequence equals the base's). The existing `offered_tests.rs` and
  `paced_tests.rs` pass unchanged.
- [ ] Review: the band reads only the observation; no reach or occupancy computed; I-d-2.

#### C3 — The motivated model's two options
- Goal: SD-d-4.
- Scope: `cognition/motivated/src/options.rs`, `settings.rs`, `parameters.rs`, `Cargo.toml`; tests beside the existing ones.
- [ ] Implementation: `Choice::Sit`, `Choice::SeekSeat`; `sit`/`stand` out of `Offered`; the two base
  weights; the two option names.
- [ ] Validation: unit tests as in C2; a decision list that sets `sit: 0` and `seek-seat: 0` makes nobody
  sit (data controls it); the parameters test lists 15 options.
- [ ] Review: no world data in defaults; options appear only where `sit` offers exist.

#### C4 — Thresholds on, re-baselines, mutations
- [ ] Implementation: AC-d-3…AC-d-6 asserted in `posture_life.rs`; the Social Café 30-day decisions golden
  re-captured from CI; `scripts/baselines.txt` for social-cafe and market-town with `reason S34-d1`.
- [ ] Validation: CI on the exact head green; X-d-1…X-d-4 and X-d-7 planted one at a time, each red,
  reverted, each recorded in §13.
- [ ] Review: bodies-yard's and Lakeside's baseline sections untouched; the re-baseline reason names this PR.

#### Package run on the merged head, and two regressions escalated

`cargo test -p mineworld-cli --no-fail-fast` (local, Darwin/arm64, head 6a0264ed = C5 + baselines + merge of
origin/main 29401a26; `fast` CI on the same head: success, run 46085752994): 114 targets pass, 3 fail.

- `guide` `the_guide_in_this_repository_runs_green` — **unrelated, environment**: page 12's `cp` reads
  `repo-guide-home/MineWorld/entities/modern-goods`, which chapter 01's clone step creates, and that step is
  PENDING ("waits for operator-only") in a local run. No guide page or entity changed here.
- `market_town` `market_town_lives_three_hundred_days_then_the_same_seed_is_the_same_market` — **FAIL caused
  by this PR's trajectories, root cause outside S34-d1 (Q-S34d1-3)**: "erin idle in days 121-150". Evidence
  (release build, seed 7, `--save`): at t 8 000 610 (day 92) Erin gives way to Alice on the street and is
  nudged to (1100, 2300), between the terrace table's top edge (y 2020) and the planter at y 2561; from there
  every `walk-to` is rejected `no-route` for the rest of the run (3 075 rejections by day 125; the base run of
  7718d952 has 786 in 300 days and no idle bucket). No sit point is within 18 m; nobody sits near her. The
  defect is bodies/movement's (a give-way nudge leaves a person where no route can start); the rest band
  only changes who is where when. *Recommendation:* a separate bodies/movement fix PR (the nudge must not end
  where `route_in` cannot start, or the planner must start from the nearest admissible point), landed before
  S34-d1; S34-d1 then re-runs this test unchanged. Not fixed here: it is another pack's ownership and outside
  §1's scope.
- `price_reporter` `clerk_publishes_and_keepers_follow` — **FAIL caused by this PR's trajectories (Q-S34d1-4)**:
  5 keeper price moves "away from the suggestion" (e.g. 132 → 121 while the newest posted suggestion is 143).
  The test's oracle takes the newest notice Carol posted; a keeper prices from the suggestion on its own
  `notice-board` record (`price/mod.rs` `suggestion`), which can lag the newest posting. With people sitting
  instead of walking on, keepers' boards are refreshed on a different schedule. Not diagnosed further
  within S34-d1's budget. *Recommendation:* the price-reporter owner decides whether the oracle should use
  the keeper's own board (the controller's real input) or whether board delivery must be tightened; S34-d1
  does not tune the rest band to make this pass.

The two runs used for this diagnosis: `_scratch/s34d1/mt150` (this head, release) and a detached base build of
7718d952 (`_scratch/s34d1-base`, removed afterwards); logs under `/Users/yuema137/mineworld-worktrees/_scratch/s34d1/`.

#### Operator ruling 2026-11-27 on Q-S34d1-1 … Q-S34d1-4, and the one ruled measurement

The operator, relayed by the coordinator: **"坐姿按推荐"** (sitting: as recommended). Applied as recommended:

- **Q-S34d1-1:** the smallest SD-d-3 revision — a seated person who is staying (no agenda, or at its place)
  holds the consult on the same draw 16 below `SITS_BELOW`, before the walking roll (`rest.rs` `band`,
  `seated` reads my own `posture-state` by slug). No new constant or draw index. A seated person also seeks no
  seat (`choose`), which closes the gap that the "not offered" row opened for a seated observer.
- **Q-S34d1-2:** base weights set once — `sit: 1000` (as `sleep`), `seek-seat: 400` — and a third motivated
  option, `Choice::StaySeated` ("stay-seated"), weighted like `sit`, offered only seated where my day keeps me
  and no commute presses. Measured once; no further tuning.
- **Q-S34d1-3 (Erin stuck, `market_town`):** not in this PR. Owned by a separate bodies/movement fix PR the
  coordinator dispatches; the `market_town` failure is recorded as that PR's.
- **Q-S34d1-4 (`price_reporter`):** not in this PR. Goes to a small economy PR with F-S31d-13; the failure is
  recorded as that PR's.

Validation (local, Darwin/arm64): `cargo test -p mineworld-rule-controller -p mineworld-motivated` 95 + 56
passed (one new test each: seated-and-staying holds the consult on 16-48 of 64 seeds and seeks no seat; a
seated person where the day keeps them is offered `StaySeated` and no `Sit`/`SeekSeat`); clippy clean. The one
ruled measurement, `posture_life -- --include-ignored` (8 passed, 598 s):

| Run (30 days, pace 900; 5 days, pace 60) | seed 7 | seed 11 |
| --- | --- | --- |
| social-cafe rule 900 | 92 %; 732 spells; median 3 consults; bobbing 0 | 92 %; 745; 3; 0 |
| social-cafe motivated 900 | 0 %; 88 spells; median 7 consults | 0 %; 84; 7 |
| social-cafe rule 60 | 84 %; median 4; bobbing 0 | 90 %; 4; 0 |
| market-town rule 900 | 85 %; 534; 3; 0 | 85 %; 520; 3; 0 |
| market-town motivated 900 | 0 %; 88; 7 | 0 %; 84; 7 |
| renamed-seats rule 900 / motivated | 88 % / 0 % (88 spells) | 87 % / 0 % (84 spells) |
| one-seat rule 900 / motivated | 72 % / 0 % (71 spells) | 68 % / 0 % (62 spells) |

| Criterion | Result after the ruling |
| --- | --- |
| AC-d-1, AC-d-2, AC-d-3, AC-d-5 zero bobbing, AC-d-6 | **PASS** |
| AC-d-5 median ≥ 2 consults | **PASS** (3 at pace 900, 4 at pace 60; 7 for motivated) — asserted again |
| AC-d-4 motivated seen seated ≥ 50 % | **FAIL** — 0 of 300 samples; the motivated model now sits (84-88 spells per 30 days, median 7 consults) but none of those spells covers a whole hour 09:00-18:00. Reported, not tuned; stays printed as ESCALATED |

The Social Café 30-day decisions golden and `docs/reference` re-captured again (`sit accepted 732`, `stand`
none). The Social Café and Market Town long-run baselines in this branch are from the pre-ruling head and are
stale: the merge with main @ 2026-11-28 takes main's `scripts/baselines.txt` whole (N1 #552 re-recorded Market
Town), and both towns are re-recorded from this PR's head once the storage question below is settled.

#### Storage finding (coordinator request 2026-11-27): ASRB-1 over budget with #557; cannot fit inside the frozen design

Verified locally on a throwaway merge of this head (18f389d5) with `origin/fix/give-way-nudge-routable` (#557,
fe0468fe) and main (a8a74659): `cargo test -p mineworld-cli --test market_town` — Erin no longer idles, ASRB-3
30-day save 22.7 MiB (bound 48), **ASRB-1 300-day save 96.8 MiB (101 449 728 B) over the 96 MiB bound**,
ASRB-2 0.274 MiB/day (bound 0.28).

Which facts add the bytes (market-town seed 7, 300 days, base 7718d952 vs the ruled head, `run` summary):
facts 1 527 856 → 1 623 248 (+95 392, +6.2 %): `arrived` +62 802, `walk-step` requests +53 476, `stopped-short`
+17 518, `walk-to`/`walk-started`/`walk-ended` +8 386 each, `person-entered-place` +6 026, `gave-way` +4 896,
`sit`/`sat-down`/`stood-up` +5 066 each. Posture's own facts are ~10 % of the growth; the rest is walking and
being stopped short by seated (anchored) people. A seated, staying person's held consult records nothing.

Two experiments, not committed (each a full 300-day release save, same merge):
- skip a seat that another person's disclosed `posture-state` names (an occupancy inference, against
  I-S34-4): 101 056 512 B = 96.4 MiB (−0.38 MiB);
- seek only seats within 5 m (changes SD-d-3 step 2): 100 917 248 B = 96.2 MiB (−0.51 MiB); `walk-to`
  barely moves (116 278 → 115 526), so seat-seeking walks are not the main cost.

No fact this PR emits restates state; the repeated `stopped-short` of walkers blocked by a sitter (S34-b
Q-S34b-3: stopped short, not routed around) is the visible redundancy, and it is bodies/movement's. It cannot
fit 96 MiB without changing a frozen contract. Options for the operator: (a) ASRB-1 to 98 MiB (+2 %); (b)
movement/bodies record a blocked walker's `stopped-short` once per walk rather than per stride (bodies' fact,
not S34-d1's; size unmeasured); (c) route walkers around a sitter (revises S34-b Q-S34b-3).

#### Merge with main after S34-c2 (#553), FE-a (#555) and N1 (#552)

Lakeside now installs posture and joins every `posture_life` run by discovery (Q-S34d-3): short profile,
rule 100 % seen seated, motivated 20 %, median 3-4 consults, zero bobbing, invariants hold. The no-posture
fixtures were re-recorded with main's controllers (this PR's `cognition/rule-controller` and
`cognition/motivated` checked out from origin/main for the recording, then restored): Social Café unchanged,
Market Town moved by N1's shop hours, Lakeside added. Golden re-captured (`sit accepted 765`). `decisions`,
`reference`, `posture_life` (short) pass locally.

#### Operator ruling 2026-11-27: "存档选 C，AC-d-4 后续处理"

- **AC-d-4 — accepted follow-up.** The motivated model is not seen seated in the 09:00-18:00 hour samples
  (0 % after the ruled weights, 84-88 spells per 30 days). Recorded as an accepted follow-up: the criterion
  is not loosened; `posture_life` keeps printing it as ESCALATED and does not assert it.
- **Storage — option C.** Walkers route around seated people instead of stopping short: a separate S34-b
  amendment and bodies/movement PR by the movement lane. #551 merges after it; then this PR re-measures the
  300-day Market Town save against the unchanged 96 MiB bound (ASRB-1) and re-records the Social Café and
  Market Town long-run baselines. Until then `scripts/baselines.txt` is main's for both towns.
- Lifecycle consequence: #551 is complete apart from those two post-amendment steps.
- Merged main bdb83457 (#566 paced reply window) cleanly. Re-run locally: `mineworld-rule-controller` 98 and
  `mineworld-motivated` 56 passed; `mineworld-cli` `decisions` (golden unchanged by #566), `reference`,
  `posture_life` (short), `activity_length` pass. `social_composition` fails 2 tests expecting `bodies v7`
  where main's #557 bumped bodies to v8 — main's own drift, no file of this PR involved.

#### C5 — Docs
- [ ] Implementation: dated notes on `ARC-147` (NPCs sit through a rest band; why no stillness gate) and on
  `ARC-151` (`sit`, `stand` decided by name); the rule controller's module docs.
- [ ] Validation: `check_doc_headings.py` and `check_decision_ids.py` PASS.
- [ ] Review: notes state the measured baseline and the after numbers from §13.

### S34-d2

#### C1 — The view's lines
- Scope: `clients/agent/src/mineworld_agent/disclosed.py`, `models.py`, `view.py`; a recorded observation
  fixture captured from a real Social Café server and one from the renamed-sit-points variant
  (`tests/fixtures/`, with `SOURCE.md` lines); `tests/test_view.py`.
- [x] Implementation: SD-d-5's three reads and lines; the module table rows. `disclosed.py` `seats`, `seated`,
  `sit_seat` (and `SIT_POINT`); `models.py` `SeatLine`, `SeatedLine`, `SitPointName`, `MeLine.seated`,
  `PersonLine.seated`, `OfferLine.sit_point`, `Here.sit_points`, `ListName` + `"sit_points"`; `view.py` wiring, the seats window,
  `Caps.seats = 24`, and a change of seats answering a whole view. Fixtures `social-cafe-seats.json`,
  `social-cafe-seated.json`, `renamed-sit-points.json` by `fixtures/record_sit_points.py`; the variant builder
  `tests/sit_points_variant.py`; tests in a new `tests/test_sit_points_view.py` (D-d2-4). Generated references
  `docs/reference/agent-tools.{json,md}` regenerated (the closed tool list's schema gains the new fields).
- [x] Validation: view tests with expected values from the fixtures' raw JSON (AC-d-10): 11 passed. X-d-5
  (`PersonLine.seated` read from the observer) → `test_another_persons_seat_is_read_from_that_person` red;
  X-d-6 (`OfferLine.sit_point` dropped) → `test_a_sit_offer_names_…` red (2 cases); both reverted, `cmp` equal, green.
  `ruff check`, `ruff format --check`, `pyright` (strict) clean on `clients/agent`. `pytest clients/agent -m "not
  real_server"`: 308 passed, 1 skipped (§13 E-d2-1).
- [x] Review: no occupancy computed (no `taken` flag; occupancy is the offer's verdict); unknown shapes give
  `None` or are skipped (`test_shapes_the_view_does_not_know_are_left_out`); `words` is `WorldText` (label), so
  `test_world_text.py`'s rule holds.

#### C2 — The recorded-agent scenario
- Scope: `clients/agent/tests/test_play_sit_mcp.py` (new); the renamed-sit-points variant built in the test from
  a posture world, as `test_play_station_mcp.py` builds its generated world.
- [x] Implementation: SD-d-7 steps 1–7 and adversaries (a), (b), in `test_play_sit_mcp.py`, over every world under
  `worlds/` whose `systems:` names `posture` (today Lakeside, Market Town, Social Café) and the renamed-sit-points variant
  of the first (Lakeside). Two MCP sessions (D-d2-5); the dated rule's "not offered" arm is
  `test_a_seat_with_no_offer_may_be_chosen`. Deviations D-d2-5 … D-d2-7.
- [x] Validation: AC-d-7, AC-d-8 locally, twice, with a main-equivalent binary (E-d2-2): 6 passed both times;
  CI's `real_server` job on the exact head is the gate (recorded at handoff). **Reopened (review, 2026-11-29):**
  E-d2-2/E-d2-3 predate the N-2 rewrite and the merge of main. **Closed by E-d2-4:** the whole agent suite,
  real_server included, 340 passed on ab4cc025 with a clean build of the merged head (local; remote `python`
  deferred). AC-d-9: `git diff --stat origin/main
  -- …/mcp_server.py …/player.py` empty (0 lines).
- [x] Review: the script holds no world, place, person or seat key (worlds by `systems:`, sit points by
  `here.sit_points`, people by the names the view shows, seats of a manifest by `seats:`); every oracle is a server
  answer (an outcome, a view, `mineworld perceived`).

#### C3 — Docs
- [x] Implementation: `docs/reference/agent-tools.{json,md}` regenerated in C1 (the generated pages); a dated
  note on `ARC-147` for the view and the scenario.
- [x] Validation: `test_reference_pages.py`, `test_markdown_reference.py`, `test_cli.py` pass (inside E-d2-1's 308);
  `check_decision_ids.py`, `check_doc_headings.py` PASS.
- [x] Review: the note's words match the field names (`MeLine.seated`, `PersonLine.seated`, `Here.sit_points`,
  `OfferLine.sit_point`, `PageRef(list="sit_points")`).

## 9. Test ownership

| Failure class | Owner |
| --- | --- |
| A controller sits on a taken seat, or computes reach | C2/C3 unit tests (deterministic observations) |
| A controller bobs | `posture_life.rs` (AC-d-5), pace 60 and 900 |
| NPCs never seen seated | `posture_life.rs` (AC-d-3, AC-d-4) |
| Seat exclusivity or seated-on-point broken over a long run | `posture_life.rs` (AC-d-1, AC-d-2) |
| A world without posture changes | no-posture variant (AC-d-6); the parity job's baselines |
| The view misreads a component | `test_view.py` against raw fixtures (AC-d-10) |
| An agent cannot reach, sit or stand through the real server | `test_play_sit_mcp.py` (AC-d-7, AC-d-8) |
| Real-model behaviour (LM controller) | not owned here: no LM is attached in tests (step §9.3) |
| Gate 1 (real LLM) | N/A: the scenario is recorded and deterministic |
| CI impact | `tools/cli` tests (long runs: the heaviest new cost, §11 R-d-2), `cognition/*` units, the agent's `real_server` job |

## 10. Is any of this material?

- **The rest band and the motivated options change controller behaviour**, which the step expected only
  "if needed" (§9.2). F-d-1 and F-d-2 show it is needed, and that the step's named remedy (the stillness
  gate) does not reach the cause (F-d-3). This is the operator's call: Q-S34d-2.
- **The agent view reads `sit-points` and the offer's key**, beyond the step's one `posture-state` row. The
  step's §9.3 already says the agent "`walk_to`s within reach when needed"; without the seat's position it
  cannot. This is a bounded completion of the step's intent, recorded here.
- Everything else follows the frozen step.

## 11. Risks

| Id | Risk | Mitigation |
| --- | --- | --- |
| R-d-1 | People sit too much: the café fills, and staff sit on customers' stools | AC-d-3 is a floor, not a target; the weights are world data for the motivated model; a follow-up may read the agenda's purpose. Recorded, not tuned here |
| R-d-2 | CI time: 2 worlds × 2 seeds × 2 models × 30 days plus variants | Run the 30-day set in the milestone profile, as the parity job does; keep a 3-day set in the PR profile. Q-S34d-6 |
| R-d-3 | Lakeside lands (S34-c2) and fails AC-d-3 with a layout of its own | It joins by discovery; a failure there is S34-c2's evidence, raised, not tuned |
| R-d-4 | The scenario waits for an NPC that never comes to the place | A bounded wait (world time), then a named failure; the server runs `--town` so NPCs move |
| R-d-5 | The re-baselines hide an unrelated change | One reason line per world; the summary diff is read in review |

## 12. Execution contract

```text
PROJECT / PR:           MineWorld mvp0 · S34-d1 (controllers, measurement) and S34-d2 (agent view, scenario)
PRIMARY DESIGN DOC:     .structured-coding/plans/mvp0/pr-s34d-npcs-agents-sit.md
RELATED / BINDING DOCS: step-34-posture.md; pr-s34a, pr-s34b, pr-s34c; docs/decisions/ARC-147.md, ARC-151.md;
                        docs/ENGINEERING_RULES.md; docs/ENGINEERING_STANDARDS.md
IMPLEMENTATION BASE:    origin/main at freeze (≥ 0b2faf2f)
WORKTREES / BRANCHES:   /Users/yuema137/mineworld-worktrees/s34d1 · mvp0/pr-s34d1
                        /Users/yuema137/mineworld-worktrees/s34d2 · mvp0/pr-s34d2
IMPLEMENTER:            Haiku (Q-S34-14); Opus reviews C2 and C3 of S34-d1
APPROVED SCOPE:         §1 "In"; nothing in §1 "Out"
FROZEN INVARIANTS:      §4
VALIDATION BUDGET:      unit tests and one-world 3-day runs locally; every long run and the real-server
                        scenario in CI only (R-LOAD-1); no real LLM; no spend
ENDPOINT AUTHORITY:     implementation + local validation: authorized on freeze (source: freeze ruling)
                        semantic commits, push, PR create/update, CI repair: authorized on freeze (same)
                        merge: explicit operator authorization only; the coordinator merges
STOP CONDITION:         each PR READY FOR OPERATOR REVIEW: PR number and head SHA reported to the coordinator,
                        CI green on that exact head
ESCALATE:               AC-d-3, AC-d-4 or AC-d-5 missed after C4 (report the numbers; do not tune);
                        any change to systems/posture or to mcp_server.py / player.py
POST-MERGE SYNC OWNER:  the implementation session owns this file's ledger; the coordinator owns the step
                        and overall updates
```

## 13. Evidence ledger

### S34-d1 (branch `mvp0/pr-s34d1`, base `origin/main @ 7718d952` #531, 2026-11-27)

Execution contract as §12, with these sourced updates: implementer is a Claude Opus 5.5 subagent (operator
ruling 2026-11-27, CLAUDE.md §3.4), worktree `impl-s34d1` (not `s34d1`); per-PR CI runs `fast` only and the
relevant tests run locally (operator CI policy 2026-11-27; ARC-154), so §8's "CI on the commit's head" items
are local runs, each through `cast-slots/with-slot.sh` with this worktree's own `CARGO_TARGET_DIR`.

**Audit against main @ 7718d952 (the design audited 0b2faf2f).** Every row of §2 still holds, with these
changes: posture still offers one `sit` per point (S34-c3 not merged), so the dated note's "not offered" row
is reachable only through a hand-built observation, and is covered there (C2, C3 unit tests); Lakeside still
does not install posture (S34-c2 not merged), so the discovered posture worlds are Social Café and Market Town.

**Bounded deviation D-d1-1 — posture is read by slug, not through its crate.**
- Previous assumption (SD-d-3 last bullet): "the crate gains a dependency on `mineworld-posture`, as it has on
  `mineworld-sleep`".
- Audit evidence: `systems/posture/Cargo.toml` depends on `mineworld-bodies`, which depends on `mineworld-item`
  (`systems/bodies/Cargo.toml`), a market pack (`ARC-35` note 2026-10-07: item, inventory, item-transfer,
  economy, employment, consumption). `ARC-35` check 2 forbids any normal dependency path from `rule-controller`
  to a market pack. `needs` is read by slug for the same reason (`needs.rs` module docs).
- Corrected implementation: `rest.rs` reads `sit-points` (component slug) and the `sit`/`stand` offers by slug
  and JSON, as `needs.rs` reads `needs` and `place-shape`. No new dependency in either controller crate.
- Validation: the C2/C3 unit tests build those records by slug; no `mineworld-posture` edge from
  `cognition/*` (`cargo metadata` unchanged for both crates).

**Bounded deviation D-d1-2 — the no-posture comparison is a recorded base fixture.** AC-d-6 asks the
no-posture variant's summary to equal "the same world's run on this PR's base". A test cannot run the base
binary, so C1 recorded each posture world's no-posture summary (seed 7, 3 days, pace 900) on the base, before
any controller change, as `tools/cli/tests/fixtures/posture_life/<world>-seed-7-3-days.txt`
(`MINEWORLD_WRITE_NO_POSTURE=1`), and `a_world_without_posture_decides_as_before` compares against it (rules
§25: expected values captured before the change). A later PR that moves a world's posture-free behaviour
re-records it with its reason, like any golden.

**Bounded deviation D-d1-3 — I-S34-2's facing is checked at the sit.** pr-s34a BC-2: I-S34-2 binds place and
position, and facing may change while seated (a turn does not stand a person up). The checker holds facing
equal to the point's facing at every `sat-down`, and place and position after every request. X-d-7's planted
journal sits facing away from the point and is named (`posture::tests::a_sit_facing_away_from_the_point_is_named`).

#### C0 — Design
- [x] Implementation: merged as #501 (`c5cab206`), frozen by the 2026-10-27 banner (#527 freeze, #528 dated notes).
- [x] Validation: N/A here — the merged design's checks ran on #501/#528.
- [x] Review: the scope matches step §14.2's S34-d row (reviewed at freeze).

#### C1 — The measurement, before any controller change
- [x] Implementation: `tools/cli/tests/posture_life.rs` (world discovery by `systems:`; the runs of SD-d-6;
  `posture_life_short` 3 days + 1 at pace 60, default; `posture_life_long` 30 days + 5 at pace 60,
  `#[ignore]`d per Q-S34d-6; AC-d-1/AC-d-2 asserted; measures printed); `tools/cli/tests/posture/mod.rs` (the
  journal reader and checker, with five planted-journal unit tests); `tools/cli/tests/variants/mod.rs`
  (`renamed_seats`, `one_seat`, `no_posture`); `a_world_without_posture_decides_as_before` and its two base
  fixtures (D-d1-2); `mineworld-posture` as a dev-dependency of `mineworld-cli` (decode posture's facts with
  its own types). No production code.
- [x] Validation (local, base binary of 7718d952 + test-only files, Darwin/arm64):
  `cargo test -p mineworld-cli --test posture_life` 7 passed, 1 ignored (116 s);
  `-- --ignored posture_life_long` 1 passed (641 s). **PASS** for AC-d-1 and AC-d-2 on every base run. The
  baseline, recorded before any controller change (Q-S34-11, SD-d-2):

  | Run (30 days at pace 900; 5 days at pace 60) | seed 7: samples showing seating; spells (by `stand`); median consults; bobbing | seed 11 |
  | --- | --- | --- |
  | social-cafe, default, 900 | 27/300 (9 %); 50 (9); 2.00; 4 | 22/300 (7 %); 52 (7); 1.00; 5 |
  | social-cafe, motivated, 900 | 0/300; 0 spells | 0/300; 0 spells |
  | social-cafe, default, 60 | 7/50 (14 %); 147 (45); 2.00; 21 | 7/50 (14 %); 151 (37); 2.00; 19 |
  | market-town, default, 900 | 7/300 (2 %); 11 (2); 2.00; 1 | 6/300 (2 %); 13 (3); 1.00; 0 |
  | market-town, motivated, 900 | 0/300; 0 spells | 0/300; 0 spells |
  | market-town, default, 60 | 5/50 (10 %); 67 (13); 2.00; 8 | 2/50 (4 %); 81 (20); 2.00; 10 |
  | renamed-seats (of market-town), default, 900 | 7/300 (2 %); 11 (2); 2.00; 1 | 6/300 (2 %); 13 (3); 1.00; 0 |
  | renamed-seats, motivated, 900 | 0/300; 0 spells | 0/300; 0 spells |
  | renamed-seats, default, 60 | 4/50 (8 %); 57 (12); 2.00; 6 | 3/50 (6 %); 72 (15); 2.00; 6 |
  | one-seat (of market-town), default, 900 | 1/300 (0 %); 8 (1); 1.00; 1 | 7/300 (2 %); 8 (1); 3.00; 0 |
  | one-seat, motivated, 900 | 0/300; 0 spells | 0/300; 0 spells |
  | one-seat, default, 60 | 1/50 (2 %); 32 (8); 2.00; 4 | 2/50 (4 %); 41 (14); 2.00; 5 |

  It confirms F-d-1 (seen seated in 2-9 % of daytime hours; the motivated model never sits) and F-d-2
  (bobbing in every world, worst at the hosted pace: 19-21 spells per 5 days in Social Café). Social Café seed
  7 at pace 900 reproduces audit 15 (50 spells, 9 ended by `stand`).
- [x] Review: no world, place or key in the test or the variants (worlds found by `systems:`, seats by
  `seats:`, sit points by their section); the checker's expected positions and facings come from the run's
  own `place-sit-points` facts, never from posture's code; the reader decodes with the owners' published
  types, as `social::decoded` does.

#### C2 — The rule controller's rest band
- [x] Implementation: `cognition/rule-controller/src/rest.rs` (new: `seats`, `sit_point`, `available_sit`,
  `seat_to_seek`, `choose`, `request`, `band`; `SITS_BELOW = 50`, `REST_DRAW = 16`; public so the motivated
  model reads the same rule); `paced.rs` (`DECIDED_BY_NAME` 10 → 12 with `sit` and `stand` by slug; the band
  called after the social bands and before the offered band, with `staying = no agenda or at the agenda's
  place`, `waiting` included; draw table row 16); `lib.rs` (module and test registration);
  `rest_tests.rs` (new). No `Cargo.toml` change (D-d1-1). No existing constant changed (I-d-2).
- [x] Validation (local, Darwin/arm64): `cargo test -p mineworld-rule-controller` 94 passed (7 new in
  `rest_tests`: an available seat is sat on by its own offer on 16-48 of 64 seeds; out of reach the nearest
  free seat is walked to, ties by key; a seat **not offered** is walked to (the dated note's row); a seat
  refused `TargetUnavailable`, `PermissionDenied`, `Busy` or `NoSupportedInteraction` is never chosen and
  the band takes no part; walking or away from my day rests nowhere; without posture the band takes no part;
  the paced rule never submits a chance `stand` over 64 seeds × 8 consults). `offered_tests.rs` and
  `paced_tests.rs` pass unchanged. `cargo clippy -p mineworld-rule-controller -p mineworld-motivated -p
  mineworld-cli --all-targets -- -D warnings` clean.
- [x] Review: the band reads the observation only — disclosed sit points and posture's verdict on each
  offer; the one distance it computes ranks candidate seats for the walk (I-S34-4 allows reading `at`; reach
  and occupancy are never computed); no key, place or world in code or tests; the band takes no draw unless a
  seat is offered or disclosed, so a world without posture decides as before (AC-d-6, checked in C4).

#### C3 — The motivated model's two options
- [x] Implementation: `options.rs` (`Choice::Sit(index)`, `Choice::SeekSeat(Seat)` — the seat itself
  rather than its key, so the request needs no second lookup; built from `rest::choose`, only where my day
  keeps me and no commute presses; `sit` and `stand` left out of `Offered`; names `sit`, `seek-seat`; base
  weights); `settings.rs` (`Base::sit = 300`, `Base::seek_seat = 250`, serialized `seek-seat`);
  `parameters.rs` (`OPTIONS` 13 → 15, `set_base`); `considerations.rs` (`Sit` takes `stay`'s `Rested`,
  `SeekSeat` takes `wander`'s `LeisureHour` without the weather); `seat_tests.rs` (new). No `Cargo.toml`
  change.
- [x] Validation (local): `cargo test -p mineworld-motivated` 55 passed (5 new: a seat in reach is one `Sit`
  option and never an `Offered` one, and some seed sits; a seat out of reach or not offered is one
  `SeekSeat`, nearest first; a taken seat gives no option and a seated person's `stand` is never submitted
  over 256 seeds; a decision list with `sit: 0` and `seek-seat: 0` makes nobody sit or walk to the seat;
  without posture no seat option appears). "The parameters test lists 15 options": no test enumerates
  `OPTIONS`; the generated reference (`docs/reference/decisions.md`, the schema) carries the two new
  weights, regenerated in C4.
- [x] Review: no world data in the defaults; options appear only where a seat is offered or disclosed; the
  base weights are the design's literals (300 = `stay`, 250 = `wander`), set before measuring.

#### C4 — Thresholds on, re-baselines, mutations
- [x] Implementation: `posture_life.rs` checks AC-d-3 … AC-d-5 per run (`Measured::misses`; one-seat is
  held to AC-d-5 only, §6; a run with no spell has no median) and AC-d-6 (`a_world_without_posture_decides_as_before`).
  **AC-d-4 and AC-d-5's median were missed and are escalated (Q-S34d1-1, Q-S34d1-2 below), not tuned**: they
  are printed as `ESCALATED` and not asserted until ruled; AC-d-1, AC-d-2, AC-d-3, AC-d-5's zero bobbing and
  AC-d-6 are asserted. The scratch name of each run carries model and days (the two profiles ran at once and
  collided on the first attempt — a test defect, fixed). The Social Café 30-day decisions golden re-captured
  locally (not from CI: per-PR CI runs `fast` only); `docs/reference/decisions.md` and
  `schema/decisions.schema.json` regenerated (`mineworld reference --out docs/reference`: the two weights).
- [x] Validation (local, Darwin/arm64, working tree = 090c6410 + this commit's files):
  `cargo test -p mineworld-cli --test posture_life --test decisions --test reference -- --include-ignored`
  all pass (posture_life 8 passed in 550 s, the long set included). The after numbers (30 days at pace 900; 5
  at pace 60):

  | Run | seed 7: seen seated; spells (by `stand`); median consults; bobbing | seed 11 |
  | --- | --- | --- |
  | social-cafe, default, 900 | 239/300 (79 %); 1160 (0); 1.00; 0 | 221/300 (73 %); 1075 (0); 1.00; 0 |
  | social-cafe, motivated, 900 | 0/300; 0 spells | 0/300; 0 spells |
  | social-cafe, default, 60 | 37/50 (74 %); 2239 (0); 1.00; 0 | 35/50 (70 %); 2203 (0); 1.00; 0 |
  | market-town, default, 900 | 211/300 (70 %); 776 (0); 1.00; 0 | 199/300 (66 %); 736 (0); 1.00; 0 |
  | market-town, motivated, 900 | 0/300; 0 spells | 0/300; 0 spells |
  | market-town, default, 60 | 40/50 (80 %); 2233 (0); 1.00; 0 | 34/50 (68 %); 2113 (0); 1.00; 0 |
  | renamed-seats, default, 900 | 195/300 (65 %); 806 (0); 1.00; 0 | 199/300 (66 %); 718 (0); 1.00; 0 |
  | renamed-seats, motivated, 900 | 0/300; 0 spells | 0/300; 0 spells |
  | renamed-seats, default, 60 | 40/50 (80 %); 2218 (0); 1.00; 0 | 32/50 (64 %); 2147 (0); 1.00; 0 |
  | one-seat, default, 900 | 141/300 (47 %); 482 (0); 1.00; 0 | 154/300 (51 %); 446 (0); 1.00; 0 |
  | one-seat, motivated, 900 | 0/300; 0 spells | 0/300; 0 spells |
  | one-seat, default, 60 | 28/50 (56 %); 1206 (0); 1.00; 0 | 24/50 (48 %); 1209 (0); 1.00; 0 |

  | Criterion | Result |
  | --- | --- |
  | AC-d-1, AC-d-2 (invariants after every request, every run, both profiles) | **PASS** |
  | AC-d-3 (rule seen seated ≥ 50 %, every world and renamed-seats) | **PASS** (65-79 %) |
  | AC-d-4 (motivated seen seated ≥ 50 %) | **FAIL — escalated, Q-S34d1-2** (0 %, no spell at all) |
  | AC-d-5 zero bobbing, pace 900 and 60 | **PASS** (0 `stand` requests in 23 000 spells) |
  | AC-d-5 median spell ≥ 2 consults | **FAIL — escalated, Q-S34d1-1** (1 consult in every run) |
  | AC-d-6 no-posture variants equal the base record | **PASS** |

  Planted mutations, each run against the tests named, each **red** as expected, then reverted
  (`git checkout`; the tree re-verified clean before the commit):
  - X-d-1 (`sit`, `stand` out of `DECIDED_BY_NAME`): `posture_life_short` red — AC-d-5, 2-45 bobbing spells
    per run in every world, pace 900 and 60.
  - X-d-2 (the band also takes `TargetUnavailable`): `rest_tests::a_taken_crowded_forbidden_or_busy_seat_is_never_chosen` red.
  - X-d-3 (the band reads only keys containing `-`, i.e. the authored naming): `posture_life_short` red —
    AC-d-3, renamed-seats 0 of 30 samples, both seeds; every authored world still passed.
  - X-d-4 (the band takes its draw and holds the consult without posture): `a_world_without_posture_decides_as_before`
    red (market-town moved against its base record).
  - X-d-7 (the checker skips facing): owned by `posture::tests::a_sit_facing_away_from_the_point_is_named`
    (C1). X-d-5, X-d-6 belong to S34-d2.
- [x] Long-run baselines: `scripts/baselines.txt` `[world market-town]` and `[world social-cafe]` re-recorded
  with a `reason S34-d1` line, from a local long record of 92fda43c (`/opt/homebrew/bin/python3.12 -I
  scripts/ci_parity.py record --binary target/release/mineworld --profile long`, Darwin/arm64, 2 785 s; then
  `baseline write` to a copy and only those two sections spliced in; `baseline check` then reports neither of
  them). In the same record bodies-yard and Lakeside differ from their committed sections in every key; neither
  installs posture and the rest band is inert there (AC-d-6), so that is main's drift since their last
  re-record, left untouched and to main's next re-record (as S33-b did).
- [x] Review: bodies-yard's and Lakeside's baseline sections untouched; the decisions golden diff is
  posture's: `sit accepted 50 → 1160`, `stand accepted 9 → 0`, and every count downstream of the walks a
  sitter no longer takes (consults 81 235 → 86 639, more facts per day); no `sit` is ever rejected, because
  the band attempts only available offers.

**Escalation (contract §12: AC-d-4 and AC-d-5 missed after C4; numbers reported, nothing tuned).**

- **Q-S34d1-1 — the rule's spells last one consult (AC-d-5 median).** Cause, from `paced.rs`: a seated
  person is consulted again one pace later; the rest band does not decide for a seated person (SD-d-3: "it
  never decides `stand`"), so the consult falls to the walking roll — approach (30), a doorway (12, or up to
  60 on a street of several doors) and wander (23) out of 100 — and the agenda, and any walk stands them up
  (`stood-up { moved }`). Nobody bobs (zero `stand` requests), but half the spells end at the first consult.
  *Recommendation:* the smallest revision inside SD-d-3's band — a seated person who is staying (no agenda,
  or at its place) holds the consult on the same draw 16 below `SITS_BELOW`, before the walking roll; no new
  constant, no new draw index, no posture change. Expected median ≈ 2 consults; measured after the ruling.
  *Alternative:* revise AC-d-5 to "zero bobbing" only.
- **Q-S34d1-2 — the motivated model never sits (AC-d-4).** Cause, from `score.rs` `select`: a consult draws
  among the choices within `top_band` (100 ‰) of the best score; `sit` (300 × `Rested` ≤ 1 000) and
  `seek-seat` (250 × `LeisureHour`) are below 90 % of `approach` (350) and of the agenda (900) whenever those
  are offered, so they are almost never drawable — as `stay` is not. The motivated runs moved only by the
  removal of a chance `stand` (none happened). *Recommendation:* the operator sets the two base weights
  once (for example `sit: 1000` as `sleep`, and `seek-seat: 400` above `approach`), with Q-S34d1-1's "a
  seated, staying person stays" as a third motivated option weighted like `sit`; then measure once and
  record, without further tuning. *Alternative:* accept AC-d-4 as a follow-up, leaving the motivated model
  seat-capable but rarely seated.

#### After #576 (route around seated people, bodies v9): ASRB-1 re-measured, baselines re-recorded

Merged origin/main (392b3e99 and after; 916bcb96). Local, Darwin/arm64, release build of 916bcb96:

| Seed | 300-day Market Town save | Bound (unchanged) | Verdict |
| --- | --- | --- | --- |
| 7 | 100 036 608 B = 95.40 MiB | 96 MiB | **PASS** |
| 11 | 99 393 536 B = 94.79 MiB | 96 MiB | **PASS** |

`cargo test -p mineworld-cli --test market_town` (seed 7): ASRB-1 95.4 MiB, ASRB-2 0.270 MiB/day (bound 0.28),
ASRB-3 22.6 MiB — **PASS**; `posture_life` long and short, `decisions`, `rule-controller` 98, `motivated` 56,
`posture` tests — **PASS** apart from the no-posture fixtures, which #576 moved (bodies v9 routes every walk);
they were re-recorded with main's controllers checked out (this PR's restored afterwards), as before. The decisions
golden re-captured. AC-d-4 stays an accepted follow-up, printed ESCALATED and not asserted (operator 2026-11-27,
"存档选 C，AC-d-4 后续处理"); Lakeside's motivated runs now show seating in 61 of 300 samples (20 %).

Baselines: `scripts/baselines.txt` `[world market-town]` and `[world social-cafe]` re-recorded with a
`reason S34-d1 #551` line from a local long record of 916bcb96 (`ci_parity.py record --profile long`, 2 619 s;
`baseline write` to a copy, the two sections spliced); bodies-yard and Lakeside left as main has them.

#### Red-team review of d1bf56b4 (CHANGES; `_reviews/s34d1-551.md`) and its fixes

- **HIGH-1, fixed.** Merge 916bcb96 committed conflict markers in `docs/decisions/ARC-147.md`. The markers are
  gone and both notes are kept, the S34-d1 note first (S34-b A1 answers its storage finding); the S34-d1 note is
  rewritten to state the 2026-11-27 rulings and the post-#576 save result instead of the superseded "still never
  sits". New fast-layer check `scripts/check_conflict_markers.py` (scan of every `git ls-files` text file for
  `^<<<<<<< `, `^=======$`, `^>>>>>>> `, plus `--self-test`), registered in `scripts/ci_layer.py`'s `fast`
  layer. Evidence: it names the three lines of the committed ARC-147 (FAIL), passes on the fixed tree (0 of
  5 352 files), self-test 4/4.
- **MEDIUM-1, fixed.** `[world lakeside]` re-recorded with a `reason S34-d1 #551` line from the same long record of
  916bcb96 (Lakeside installs posture since #553, so this PR changes it; the earlier "inert there" line no longer
  holds for Lakeside). `baseline check` of that record now names neither market-town, social-cafe nor lakeside.
  bodies-yard is still main's.
- **MEDIUM-2, recorded.** ASRB-1 headroom after this PR is about **0.6 MiB** (seed 7: 95.40 of 96 MiB, 99.4 %;
  seed 11: 94.79). The bound is unchanged; the coordinator takes ASRB-1 to the operator before the FE-b, FE-c and SD
  lanes, which all add Market Town facts.
- **MEDIUM-3, recorded.** `posture_life_long` (the 30-day set AC-d-3 and AC-d-5 are defined on) is `#[ignore]`d and
  no automated job runs it: it needs the milestone profile (Q-S34d-6). The coordinator routes it to the CI lane.
- **MEDIUM-4, recorded.** AC-d-6's no-posture fixtures (D-d1-2) are honest for this PR (recorded with main's
  `cognition/` on the PR head; the red team re-ran that check: PASS) but become a change detector after merge: any
  trajectory-moving PR must re-record them, and that re-record no longer compares against a base without the rest
  band. A later replacement is an in-binary check that a no-posture run records no `sit`, `stand` or `sat-down`,
  beside `rest_tests::without_posture_the_band_takes_no_part`.
- **LOW-1.** Since Lakeside joined, `worlds[0]` is Lakeside, so `renamed-seats` and `one-seat` derive from
  Lakeside; the "(of market-town)" labels in the C1 and C4 tables describe the runs of those dates only.
- **LOW-2.** AC-d-4's diagnosis: the motivated model's spells (median 7 consults, 105 min at pace 900) do cover a
  whole hour, so the 0 % samples mean they fall **outside 09:00-18:00** — the motivated model sits in its leisure
  hours, not in the sampled day. The follow-up is the operator's accepted item from 2026-11-27; owner: the
  coordinator's ready queue (no id yet).
- **LOW-3, fixed.** `rest.rs` `seats()`: an unreadable `sit-points` record is handled by an explicit branch with its
  reason (no seat to walk to; available offers still sit; AC-d-3 fails loudly if seats stop being read).
  `stay-seated` is now a decision-list option with its own weight, `Base::stay_seated`, default 1 000 = `sit`'s
  (the ruling), listed in `OPTIONS` (16). The dead `Ledger::sitters()` is removed. `renamed_seats` gives each
  authored group its own new name (`renamed-gNN` by first appearance), so distinct groups stay distinct.
- **LOW-4.** Existing oversized functions (`paced.rs` `decide`, `options.rs` `choices`): no action here.

#### After PDN #588 (place names): merged, re-measured, baselines re-recorded (2026-11-29)

Merged origin/main twice (c8bc56a2 after #588; c0477379 at ef370b48, docs only). The merge with #588 took
main's `scripts/baselines.txt`, which dropped this PR's earlier `reason S34-d1 #551` lines, so all three posture
worlds are re-recorded here. Local, Darwin/arm64, each heavy job through `cast-slots/with-slot.sh`
(CAST_PRIORITY=1):

- `cargo test -p mineworld-cli --test posture_life --test decisions --test market_town` on c0477379 with the
  re-recorded fixtures: decisions 7/7, market_town 1/1, posture_life 7/7 (1 ignored: `posture_life_long`) —
  **PASS**. AC-d-4 still printed ESCALATED (accepted follow-up).
- **ASRB-1 (seed 7): 100 122 624 B = 95.49 MiB against the unchanged 96 MiB bound — PASS** (was 95.40 MiB;
  PDN added +0.08 MiB; headroom ≈ 0.5 MiB). ASRB-2 0.270 MiB/day (bound 0.28) PASS; ASRB-3 22.6 MiB PASS.
  Seed 11: NOT RUN this time.
- No-posture fixtures (AC-d-6) and the decisions golden re-recorded: the fixtures move only by PDN's genesis
  `place-named` facts (fact counts, one row, fingerprint); behaviour rows unchanged.
- `ci_parity.py record --profile long` of c0477379 (5 494 s), then `baseline write`: lakeside, market-town and
  social-cafe moved in all six keys, each with a `reason S34-d1 #551` line; bodies-yard equal to its committed
  section. The 300-day saves in the same record: market-town 100 122 624 B, social-cafe 74 981 376 B, lakeside
  62 210 048 B, bodies-yard 71 057 408 B.
- Main after c0477379 (0bd0f0d7: relayout tooling, a requirements test, docs) changes no simulation code, so
  the record stands.

#### After #613, #571 and #594: merged again and re-checked (2026-11-30)

Merged origin/main at 6680dee5 (5f9a3c41). Main changed no simulation code (no file under `systems/`, `kernel/`,
`cognition/`, `server/`, `worlds/` or `tools/cli/src`); #613 had re-captured main's decisions golden for bodies v9,
which conflicted with this PR's. This PR's golden is kept and re-captured from this head's release `run`
(seed 7, 30 days, `wall` removed): byte-identical to the committed file. The ledger conflict with S34-d2's section
is resolved by keeping both sections. Local, Darwin/arm64, CAST_PRIORITY=1:

- decisions 7/7, market_town 1/1, posture_life 7/7 (1 ignored) — **PASS**.
- **ASRB-1 seed 7: 100 122 624 B = 95.49 MiB — PASS** (market_town test); **seed 11: 99 442 688 B = 94.84 MiB
  — PASS** (`mineworld run worlds/market-town --headless --seed 11 --days 300 --save`, `world.sqlite`, no `-wal`;
  the test's `save_bytes` measure). Bound 96 MiB unchanged.
- `ci_parity.py record --profile long` of 5f9a3c41 (4 031 s): `baseline check` **PASS** for all four worlds, and
  `ci_parity.py diff` against the c0477379 record: no world differs. `baseline write` would change nothing, so the
  three `reason S34-d1 #551` lines written for that record stand.

#### C5 — Docs
- [x] Implementation: dated notes on `ARC-147` (NPCs sit through a rest band; why no stillness gate; the
  measured before and after; the two escalations) and `ARC-151` (`sit`, `stand` decided by name); the rule
  controller's README paragraph; `rest.rs` module docs and `paced.rs`'s draw table (row 16) and rung order.
- [x] Validation: `python3 -I scripts/check_doc_headings.py` (256 sections, none duplicated) and
  `python3 -I scripts/check_decision_ids.py` (257 ids, index current) PASS.
- [x] Review: the notes state the measured baseline and after numbers from this ledger; the README stays
  orientation-only and links the record.

### S34-d2 (branch `mvp0/pr-s34d2`, base `origin/main @ 73e0f91a`, #579)

Implemented by the coordinator's dispatch of 2026-11-29 ("Take #1 yourself: implement S34-d2") in a fresh
worktree. Handoff: [`handoff-s34d2.md`](handoff-s34d2.md). S34-c2 (#553) has merged, so Lakeside is a posture world
and joins the scenario by discovery (Q-S34d-3).

**Deviations (bounded, recorded per working rules §15).**

- **D-d2-1. `Here.sit_points` (first written `Here.seats`, D-d2-8) is a paged list.** SD-d-5 says "a list". S34-c3 (frozen, Q-S34c3-2) raises the cap to 512
  points per place, and `sit-points` stays disclosed whole (I-c3-7); a station hall's ~340 seats are about 40 KiB,
  over the view's 8 KiB cap. So the sit points page like every other list (step-27 §5.10): `ListName` gains
  `"sit_points"`, `Caps.sit_points = 24`, and a change of seats answers a whole view (as the paged lists of `me` do). It adds one value
  to `observe`'s `page.list` and changes no tool or act kind (I-d-3 holds).
- **D-d2-2. `words` is `WorldText` (kind `label`), not a bare string.** A seat's group is world-authored text;
  `test_world_text.py` requires every such string to be `WorldText`.
- **D-d2-3. The packaged guide chapter copy.** `clients/agent/.../resources/play-as-an-agent.md` differed from
  `docs/guide/14-play-as-an-agent.md` on `origin/main @ 73e0f91a` (c77fa76c re-recorded the chapter without copying
  it), so `test_reference_pages.py::test_the_packaged_chapter_is_the_chapter` and
  `test_mcp_resources.py::test_the_guide_resource_is_chapter_14` fail on main. Copied again in its own commit; it
  is not this PR's behaviour, it keeps the PR's `python` layer green.
- **D-d2-5. The second seat is a second MCP session, not a plain client "over HTTP".** Step 5 asks that a second
  seat see `PersonLine.seated` for the agent; that line is the agent view's, so the second seat reads it through
  the same adapter (its own grant and handle). It must also find the agent's place, and only the view's names can
  say where the agent is without a key: it explores exits until a person with the agent's name is listed.
- **D-d2-6. Adversary (b)'s answer is the adapter's `refused`, with the server's `target_unavailable` in the
  view.** Posture checks reach before occupancy (`sit_verdict`, audit 2), so the agent first walks to the taken
  seat; there its `sit` offer is refused `target_unavailable`. `attempt` on an offer shown unavailable is refused
  by the adapter before any request (`offers.attempt`, `player.py`, which AC-d-9 keeps unchanged), so the act's
  outcome is `refused` and the server's verdict is read from the offer. The agent is not moved and not seated.
  **Amended after review (2026-11-29):** the act's code is asserted (`not_offered`), and the server path is
  exercised over the wire too: a plain client on a third seat sends `sit` straight to the server, past every
  offer check, for the taken sit point and for a key no place discloses; the server rejects both (for the taken
  point any rejection, since the third seat stands wherever the world put it: `no_supported_interaction` in
  another place, `busy` while walking, `too_far_away`, or `target_unavailable`; for the unknown key
  `no_supported_interaction`). The adapter's check stays a convenience; the server is the authority
  (`server_refuses` in `test_play_sit_mcp.py`).
  **Amended after the second review (N-2, 2026-11-29):** the occupancy verdict is now asserted in every world.
  The agent first walks to a sit point it chose with a neighbour within 750 mm (posture's default reach); the
  second seat takes that neighbour; the agent, standing at its own point, must then see the neighbour's offer
  refused `target_unavailable`, and `attempt` on it is refused `not_offered` with the agent unmoved. The earlier
  walk "beside" the taken point, with its silent `too_far_away` fallback, is gone.
- **D-d2-7. The scenario re-chooses when a seat is taken while it walks** (at most 5 choices). Residents act
  (`--town`); in the renamed Lakeside run a resident took the chosen bakery chair before the agent arrived
  (`target_unavailable`). Choosing again by the same rule (which skips that seat) is what the rule says an agent
  does; failing would make the test depend on residents' timing.
- **D-d2-8. Sit-point terms, not "seat" (review F1, coordinator's ruling).** The public agent schema uses the
  glossary's term: `Here.sit_points`, `SitPointLine`, `OfferLine.sit_point`, `PageRef(list="sit_points")`,
  `Caps.sit_points`; recorded as a correction under SD-d-5. `docs/reference/agent-tools.{json,md}` regenerated.
  The schema's other `seat`s (`join.seat`, the `seats` tool, `SeatLost`) are the player's seat, as §6.4 says.
- **Known debt (review N-4, recorded, not new structure).** `disclosed.py` grows from 734 to about 800 lines with
  posture's three reads, at the ~800-line strong-warning threshold; `models.py` (≈1 730) and `view.py` (≈775)
  were already past their triggers and grow additively. The growth is in the owning module (each pack's reads
  live in `disclosed.py`). First candidate to move out: the posture reads, into a `disclosed/` package by pack.
  N-5 (no measured bound on the unpaged part of a page, which PDN #588 grows) and N-7 (`words` derived from the
  group key until posture or PDN discloses an authored label) are recorded as follow-ups; N-6 is done (one
  sit-point key pattern, `SIT_POINT_PATTERN`, and one manifest-list reader, `manifest_list`).
- **D-d2-9. One addition to an MCP tool's input schema (review F4):** `observe`'s `page.list` (and the
  `PageRef` every result carries) gains the value `"sit_points"`. No tool, act kind or argument is added or
  removed (I-d-3); it is named for the merge review.
- **D-d2-4. The view tests are in a new file**, `tests/test_sit_points_view.py` (first `test_seats_view.py`), beside `test_needs_view.py` and
  `test_notices_view.py`, rather than in `test_view.py`, whose fixtures are Market Town's (no sit points recorded).

**Validation.**

```text
E-d2-1  C1, working tree on 73e0f91a (not yet committed), macOS, Python 3.14 (uv --locked)
  uv run --locked ruff check clients/agent; ruff format --check; pyright clients/agent   PASS (0 errors)
  uv run --locked pytest clients/agent/tests/test_seats_view.py                          PASS 11 passed
  MINEWORLD_BIN=<recording binary> uv run --locked pytest clients/agent -m "not real_server"
                                                                                         PASS 308 passed, 1 skipped
  mutations X-d-5, X-d-6: each RED as named in C1's validation, reverted (cmp equal), GREEN
  fixtures: recorded 2026-11-29 by fixtures/record_seats.py (now record_sit_points.py); provenance and hashes in fixtures/SOURCE.md

E-d2-2  C2, working tree on 14c107ef, macOS; MINEWORLD_BIN = the recording binary (server/systems/worlds
        identical to origin/main @ 73e0f91a; its cognition/ carries S34-d1's uncommitted changes, which only
        steer residents under --town)
  uv run --locked pytest clients/agent/tests/test_play_sit_mcp.py                         PASS 6 passed, 104.2 s
  (again)                                                                                  PASS 6 passed, 103.9 s
  worlds: lakeside, market-town, social-cafe, renamed-sit-points (of lakeside); plus the discovery and "not offered"
  arms. Earlier attempts, recorded: (1) adversary (b) asserted target_unavailable from afar -> FAIL, the verdict
  was too_far_away (reach is checked first): fixed by walking to the taken seat (D-d2-6); (2) Market Town's sit
  offers were past the first page of offers -> the script now joins every page of offers and seats; (3) the
  renamed Lakeside run found its chosen chair taken on arrival -> re-choose (D-d2-7).
  AC-d-9: git diff --stat origin/main -- mcp_server.py player.py                           PASS (empty)
  CI real_server on the exact head: SKIPPED by the PR profile (impact selection, deferred); see E-d2-3

E-d2-3  review fixes (sit-point terms, server refusal, worst case), macOS, a CLEAN debug build of this head
        (cargo build -p mineworld-cli at 9628971f into _targets/s34d2; no uncommitted change anywhere;
        server/systems/cognition identical to origin/main @ 73e0f91a)
  MINEWORLD_BIN=<clean> uv run --locked pytest clients/agent  (every test, real_server included)
      on 9628971f: 337 passed, 1 skipped, 1 FAILED (Lakeside: the third seat stood in another place, so the
      server answered no_supported_interaction for the taken key, a rejection the test had not listed)
  then, with the test fixed (any server rejection; "busy" when the third seat is walking; the approach to the
  taken point tries spots 500 mm beside it, since a walk onto an occupied point is refused precondition_failed
  by bodies, and falls back to the distance verdict when furniture leaves no spot within reach):
  test_play_sit_mcp.py + test_sit_points_view.py                                            PASS 18 passed, twice
  worst case (512 sit points, 512 sit offers, 30 more people): 45 pages, largest 8 161 of 8 192 bytes
  ruff, ruff format, pyright (strict)                                                       PASS

E-d2-4  after review N-1/N-2 and the merge of origin/main @ 0bd0f0d7 (f412ae2c), macOS; MINEWORLD_BIN = a clean
        debug build of f412ae2c (cargo build -p mineworld-cli --bin mineworld into _targets/s34d2); the later
        commits change only Python and docs, so the binary is this head's
  MINEWORLD_BIN=<clean> uv run --locked pytest clients/agent   (every test, real_server included)
      on bdea1347: 338 passed, 1 skipped, 2 FAILED, twice (lakeside and its renamed variant): the second seat did
      not find the agent, which residents had nudged 740 mm from its arrival spot (gave-way) in the bakery; the
      sit scenario alone passed 6 of 6 on the same head. Fixed in ab4cc025 (the agent's newest position is read
      when the second seat looks). Market Town's earlier failure on the pre-merge binary had the same shape.
      on ab4cc025:                                                                         PASS 340 passed, 1 skipped
      log: /Users/yuema137/mineworld-worktrees/_scratch/s34d2-rs-final.log
  test_play_sit_mcp.py -k market-town (diagnostic run)                                     PASS 1
  ruff, ruff format, pyright (strict) on clients/agent                                     PASS
  Remote CI: the `python` job is deferred on this PR (ARC-154); not run remotely.
```

### Post-merge fix of #551 (branch `fix/rest-band-group-activity`, base `origin/main @ dc92a325`, 2026-11-30)

Two regressions on main after #551 (merge 7d16d6ae), found by the CI lane (evidence:
`/Users/yuema137/mineworld-worktrees/_scratch/ci-lane/fad/`; bisected, #594 clean):

1. `tools/cli/tests/activity_length.rs` AC-FAD-1: median group activity 2 856 s, under 3 300 s (60 min before).
2. `clients/agent/tests/test_play_sit_mcp.py` (lakeside and renamed-sit-points): the taken neighbour's offer is
   refused `too_far_away`, not `target_unavailable`.

**Bounded correction D-d1-4 — the rest band never acts for a group-activity member.**
- Previous assumption (SD-d-3): the band acts when I am not walking and have no agenda or am at its place.
- Evidence: with that rule the band took the consults of activity members too (they sat, sought seats and held
  consults seated), so their talk fell and the next set-off pulled members out; activities fell below two people
  early (AC-FAD-1 2 856 s; reproduced exactly by the mutation below).
- Correction: `paced.rs` passes `staying = !member && (no agenda || at agenda)`, the same `in_activity` test the
  doorway rule already uses ("never while part of an activity"). A member's consult goes to the activity's band
  and the walking roll exactly as before S34-d1. The alternative (seat members in place without ending their
  participation) would need a new rule inside the band; not taken. No constant, draw index, contract or
  ownership changes. `rest.rs` module docs state the condition.

**Bounded correction — the agent sit scenario reads live state.** Since residents sit, two of the scenario's
assumptions about where people stand no longer held (`clients/agent/tests/test_play_sit_mcp.py`):
- The agent, standing, may be nudged (`gave-way`) out of reach of the taken neighbour between its arrival and its
  look (`too_far_away` instead of `target_unavailable`). The neighbour the second seat takes is now chosen within
  `NEIGHBOUR_MM` (posture's default reach) of the agent's live position, nearest first; after the second seat
  sits, the agent walks back to where it stood while the taken point is out of reach (helper `near`, at most
  `CHOICES` walks; never toward the seated second seat, which a walk could shove — an earlier try that did so
  stood it up); step 4 likewise walks back within reach of its own point. The `target_unavailable`,
  `not_offered`, unmoved and unseated assertions are unchanged.
- `server_refuses`'s third seat stands wherever the world put it. A sit point's key is its place's own (the
  renamed variant repeats `point-NN` in every place), and the third seat was in another place (place 8, beside its
  own free `point-02`), so the server rightly accepted its sit there: the request never named the taken point.
  It is now asserted rejected only when the third seat perceives the taken point's occupant in its own place
  (`posture-state` `seated { place, point }`); the no-such-key rejection (`no_supported_interaction`) is always
  asserted, and the occupancy verdict remains the agent's, asserted above (as the docstring already said).

Local evidence, Darwin/arm64, each heavy job through `cast-slots/with-slot.sh` with CAST_PRIORITY=1:

```text
cargo test --release -p mineworld-rule-controller                                PASS 98
activity_length (3 worlds x seeds 7, 11)                                        PASS median 59 min (3 540 s)
  social-cafe 60/60, market-town 45/32, lakeside 60/46 (min, seeds 7/11)
  mutation: guard removed -> FAIL "AC-FAD-1: the median activity lasts 2856 s"  CAUGHT
posture_life (AC-d-3 seating 70-100 % of samples, bobbing 0)                    PASS 7 (1 ignored)
decisions (golden re-captured from this build's run)                            PASS 7
ci_parity record --profile long (4 959 s) + baseline write; baseline check       PASS
  lakeside, market-town, social-cafe moved (reason lines added); bodies-yard unchanged
  Market Town 300-day save 99 786 752 B = 95.16 MiB (ASRB-1 bound 96 MiB)
clients/agent full suite with real_server, before the test fix                   339 passed, 1 FAILED (renamed)
clients/agent full suite with real_server, with the test fix                     PASS 340 passed, 1 skipped
test_play_sit_mcp.py alone, final file                                           PASS 6 passed
ruff check, ruff format --check, pyright (strict) on clients/agent               PASS
cargo fmt --check; clippy -D warnings (rule-controller, cli, all targets)        PASS
Remote CI: not yet run on this head.
```

## 14. Operator questions (each with a recommended answer)

**Ruled 2026-10-27 (operator, primary session):** every question below is answered as recommended.

| Id | Question | Recommendation |
| --- | --- | --- |
| **Q-S34d-1** | One PR or two? The controller half and the agent half share no file | **Two, in parallel:** S34-d1 (controllers, measurement) and S34-d2 (agent view, scenario), one Haiku implementer each |
| **Q-S34d-2** | NPCs bob because the rule draws `stand` by chance (F-d-2), and they rarely sit because nothing walks them to a seat (F-d-1). The step's stillness gate does not reach either cause (F-d-3). Change the controllers? | **Yes.** `sit` and `stand` decided by name (no chance `stand`); one rest band in the rule (`SITS_BELOW` 50, draw 16), two options in motivated (`sit` 300, `seek-seat` 250). No change to posture; no existing constant changes. Measure the baseline first (C1) |
| **Q-S34d-3** | AC-S34-7 names Lakeside's pier bench, but Lakeside is not a posture world (S34-c2 not started). Wait for it? | **No.** S34-d tests every posture world it finds, plus a generated variant. Lakeside joins by discovery when S34-c2 lands; S34-c2's CI then runs this scenario on the pier. Schedule S34-c2 next in the lane |
| **Q-S34d-4** | The station halls of Social Café and Market Town draw 34 benches (about 340 seats) with no sit points. The cap is 64 per place, and posture offers one `sit` per point. Who fixes it? | **A separate S34-c3 PR, with a step-level ruling first.** Recommended ruling: posture offers `sit` only for the points within a fixed radius of the observer (e.g. 5 m), and the cap rises to 512. That changes frozen step §6.3, so it is yours to rule. Not in S34-d |
| **Q-S34d-5** | Thresholds for "seen seated" and "no bobbing" (§6) | **Accept:** at least 50 % of 09:00–18:00 hourly samples show a seated NPC; zero spells ended by the sitter's own `stand` within one consult; median spell at least two consults. Missed → escalate with numbers, not tune |
| **Q-S34d-6** | The full 30-day set is heavy for every PR's CI | **30-day set in the milestone profile, 3-day set in the PR profile**, as the parity job splits default and long |
