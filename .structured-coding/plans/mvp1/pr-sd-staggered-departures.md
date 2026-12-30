# PR SD — Seeded staggered departures (and, optionally, a quiet waiting step)

## Lifecycle

```text
Design revision:        revision 1 (2026-11-28), FROZEN
Approved by / evidence: operator, 2026-11-28, "5A" — every freeze question Q-SD-1 … Q-SD-6 as recommended
Implementation base:    origin/main @ 7cd6c728 (after #577); re-based on main at freeze
Execution contract:     §8
Lifecycle:              DESIGN FROZEN — 2026-11-28 (implementation post-MVP)
```

**Amended 2026-12-29 (operator, item 12):** the amendment of that date to
[`ARC-392`](../../../docs/decisions/ARC-392.md) governs where the two differ. The offset replaces the chance
`FOLLOWS_AGENDA` instead of being added to it; I-SD-2's `day` is the day on which the part begins; a shift has no delay;
`motivated` takes the offset for punctual parts only; I-SD-5 and AC-SD-6 no longer hold for `rule` (with a spread of 0
they leave at the first consult). It adds acceptance bounds and a test on a world made for it.

**Effort:** `mvp1` (post-MVP follow-up).

**Origin:** the walker-avoidance analysis
`/Users/yuema137/mineworld-worktrees/_planning/walker-avoidance-20261128.md`:
- §6 holds the measurement;
- its recommendation (C) is this PR's first commit;
- its recommendation (A) is the optional second commit.

Rulings and records this design depends on:
- the operator's ruling of 2026-11-28 ("接受 A1 结果": walker-to-walker avoidance as a follow-up);
- `ARC-282` (departure is each controller's decision);
- `ARC-280` (punctual parts);
- `ARC-333` (walkers yield by rank; waiting is not a stall).

**Record:** a dated note on `ARC-282` (item 3 and item 4 gain a departure spread). No new id unless the
operator rules otherwise (Q-SD-5).

**Working name:** SD. **Branch:** `mvp1/pr-sd` (at implementation). **Worktree:** one, created at
implementation, held by one session.

**In one sentence.** In Market Town, 92 % of walker-to-walker stops are queues at the Flats' and the
store's doors. 83 % of them fall at 06–08 h and 20–23 h, and 78 % are walkers going the same way, because
residents set out at the same quarter-hour. This PR lets the in-process controllers set out at a seeded,
per-person, per-day offset within a bounded window, as real commuters do. It changes no world fact and no
movement or bodies rule.

---

## 1. Evidence (what this design is answering)

Measured on origin/main `dc3329cb` plus #576, Market Town, seed 7, 300 days, release (analysis §6):

| Quantity | Value |
| --- | --- |
| `stopped-short`, all | 57 309 |
| by a walker | 49 942 |
| …within 3 m of the four doorway points (Flats hall and street, store hall and street) | 45 764 (91.6 %) |
| door-zone stops at 06:00–07:59 | 22 409 (49.0 %) |
| door-zone stops at 20:00–22:59 | 15 704 (34.3 %) |
| same-direction (queue) | 35 747 (78.1 %) |
| counter-flow | 10 017 (21.9 %) |
| walks stopped at a door | 26 252; mean 1.74 stops each; repeats 19 507 (42.6 % of door stops) |
| busiest walk-start minutes over 300 days | 06:15 2 900, 06:00 2 862, 07:00 2 580 … 21:45 2 275 (a uniform day: about 80 a minute) |

Departures bunch on quarter-hour minutes. Market Town's routines put their boundaries on whole or half
hours (`people/*.yaml` `routine:`), and a headless run consults each seat every 900 s (`--pace`, offset
within the round by `ARC-341`'s stride). Every resident whose part of the day begins at 18:00 therefore
sets out at the first consult after 18:00. A punctual part's lead (`commute.rs`) is the same arithmetic
for everyone on the same way.

## 2. Source audit (origin/main @ 7cd6c728)

| Where | What it does today | Touched |
| --- | --- | --- |
| `systems/schedule` | Discloses `Agenda` (place, label, `since`, `until`) and `next` (with `punctual`). Moves nobody. | **No.** The agenda stays the author's day, unchanged. |
| `cognition/rule-controller/src/agenda.rs` | Away from the agenda's place, heads there with probability `FOLLOWS_AGENDA` (90/100), draw 13, from the first consult of the part. | Yes: not before `since + offset` |
| `cognition/rule-controller/src/commute.rs` | `due at t ⇔ … t + pace > next.from − lead`, pure integer, `Commute` policy as data. | Yes: `lead + offset` (earlier only) |
| `cognition/rule-controller/src/needs.rs` | **Precedent:** `bedtime_spread_minutes` (0 … 240, default 60); offset `= mix(seed ^ BEDTIME_TAG, observer) mod (spread + 1)` minutes | Reused pattern, no change |
| `cognition/motivated/src/options.rs`, `considerations.rs` | `Choice::Agenda` scored option; `Choice::Commute` scored by urgency from the shared `commute` | Yes: the same offset gates both, read from the shared module |
| LM seats (`cognition/lm-controller`), MCP agents, humans | Decide from disclosed facts (`ARC-282` item 5) | **No:** they choose their own times |
| `systems/movement`, `systems/bodies`, `systems/presence` | Walks, strides, waits, stops | **No** in C1; only the optional C3 (§6) |

## 3. Invariants

- **I-SD-1, owner.** Departure time stays each controller's decision (`ARC-282`). Nothing is added to
  the world, the kernel, the SDK, a System Pack or a client. The schedule's agenda and every world fact
  it states are unchanged.
- **I-SD-2, seeded, deterministic, integer.** The offset is a pure function. `mix` is the decision
  crate's existing integer mix, and this module adds no state, clock or float (`ARC-27`, `ARC-25`). It
  takes no `Draw` index, so no other band's draws move (the bedtime precedent):

  ```text
  offset = mix(mix(seed ^ DEPARTURE_TAG, observer), day ^ part) mod (spread + 1) minutes
  ```

  - `day` is `t.div_euclid(86 400)`;
  - `part` is the agenda part (its `since`) or the punctual next part (its `from`).
- **I-SD-3, punctual parts are never made later.** For a punctual next part the offset only moves
  departure *earlier*: `due at t ⇔ … t + pace > next.from − lead − offset`. The guarantee of
  `commute.rs` (arrive by `from` whenever the walk takes no longer than the estimate with slack and
  margin) still holds.
- **I-SD-4, non-punctual parts start late by at most the spread.** Away from the agenda's place, the
  person heads there only from `since + offset`. Before that, the consult decides as it does when the
  person is where their day says. So a non-punctual arrival is delayed by at most `spread` plus one pace.
- **I-SD-5, a zero spread is today's behaviour, byte for byte.** With `spread = 0`, the offset is 0 for
  everyone and every decision is what it was.

## 4. Decisions

**SD-1, where.** One function in the shared `mineworld_rule_controller::commute` module:
`departure_offset(seed, observer, day, at) -> SimDuration`. It is used by `rule`'s agenda rung and
commute rung, and by `motivated`'s `Agenda` and `Commute` options. LM seats and humans are untouched.

**SD-2, the parameter.** `Commute` gains `departure_spread_minutes`:
- range 0 … 120, decoded with positioned refusals like its siblings (`DEP-10`);
- written in a world's decisions file under
  `models: { rule: { parameters: { commute: … } } }` and the `motivated` equivalent.

**SD-3, the default and its source (Q-SD-1).** The default is **30 minutes**.
- Real departures are spread over hours: in the US Census Bureau's 2009 American Community Survey, over
  half of workers left home for work between 6:00 and 8:59 a.m., and the busiest 30-minute period (7:00
  to 7:29 a.m.) held only 14.1 % of departures. Source: B. McKenzie and M. Rapino, *Commuting in the
  United States: 2009*, ACS-15, US Census Bureau, 2011, which is also ACS table B08302, "Time of
  Departure to Go to Work".
- That spread is across people with different start times. People who share one nominal time still
  leave at different minutes. 30 minutes is the ACS reporting bin, so a conservative lower bound for
  that within-time spread.
- With the headless pace of 15 minutes, a 30-minute spread spreads one group's departures over three
  consult instants (offset 0–14, 15–29 and 30 minutes).
- The spread does not reproduce the ACS distribution. It only removes the artificial synchronisation.
- 60 minutes (two bins) is the alternative in Q-SD-1.

**SD-4, per person and per day (Q-SD-2).** The offset mixes the day and the part, not only the person.
A fixed per-person offset would replay the same queue in the same order every day. Real people also vary
from day to day. The bedtime precedent is per person; departures differ because the conflict is the
order at a door.

**SD-5, shipped worlds.** The default applies to every world, since no shipped world writes `commute:`.
Every world whose seats are driven by `rule` or `motivated` and have an agenda changes its facts, and
its long-run baselines are re-recorded in this PR (§8). Q-SD-3 offers "default 0, Market Town opts in"
instead.

## 5. Acceptance (decided before measuring, `ARC-23`)

The measurement is the analysis reader `zz_doors.rs`, promoted into a committed test helper only if
Q-SD-4 says so. It runs on Market Town, 300 days, release, seeds 7 and 8. Base is origin/main at the
implementation base; head is this PR.

| Id | Criterion | Where |
| --- | --- | --- |
| AC-SD-1 | Door-zone walker stops (3 m of the four doorway points) at 06:00–07:59 plus 20:00–22:59 fall by **at least 30 %** against base, on both seeds | local runs, §9 |
| AC-SD-2 | Total `stopped-short` falls on both seeds, and the reductions are reported per stopper (walker, idle, solid, seated) | local runs, §9 |
| AC-SD-3 | Save size: `tools/cli/tests/market_town.rs` passes in full (ASRB-1 ≤ 96 MiB, ASRB-2, ASRB-3); seed 8's 300-day save ≤ 96 MiB; margins reported | local runs |
| AC-SD-4 | Punctuality: walks to a punctual part that arrive after its `from` do not increase against base, on both seeds. They are counted from `walk-ended arrived` against the part's `from`, read from `agenda-changed`. | local runs |
| AC-SD-5 | Non-punctual delay: the median delay from `since` to arrival rises by **at most 20 minutes**. The 95th percentile rises by at most `spread` + one pace (45 minutes at the default). | local runs |
| AC-SD-6 | I-SD-5: with `departure_spread_minutes: 0` written, a 30-day Market Town run is byte-identical to base | integration test (`tools/cli/tests`) |
| AC-SD-7 | Determinism and liveness: the same seed gives the same save, and every seat is active in every bucket (the existing `market_town` determinism and activity checks) | existing suite |
| AC-SD-8 | Unit behaviour: the offset is in `0 ..= spread` minutes and varies with person and day; a punctual due time never moves later; an agenda walk never starts before `since + offset` | `commute_tests.rs`, `agenda_tests.rs`, motivated `commute_tests.rs` |

If AC-SD-1 misses while AC-SD-3 to AC-SD-7 pass, the implementer stops and reports with the numbers.
Nothing is tuned to pass.

## 6. Optional second step: (A) a quiet waiting step (Q-SD-6)

The analysis puts 19 507 repeat stops (42.6 % of door stops) in walks stopped more than once at a door.
Under `ARC-333` R2, a walker waiting behind a higher-ranked walker is *waiting*, not stalled. Each
waiting step still records a `walk-step` request, an `arrived` and a `stopped-short`.

(A): a waiting step that moves the walker by less than `TOLERANCE` records nothing, until the way
clears or `WAITS_MAX` runs out. Movement keeps counting `waits` in `Walking`, which is component state,
not a fact.

This changes presence's and movement's fact vocabulary: what a refused or empty stride states. It is a
contract change, not a controller change. **The recommendation is a separate PR (SD-A) with its own
design**, gated on SD's measurement: if SD alone brings door stops down enough, SD-A may not be needed.
If the operator prefers one PR, it becomes commit C3 with its own acceptance:
- no interpenetration;
- `WAITS_MAX` behaviour unchanged (`walkers.rs` queue scenario);
- the reduction in `stopped-short` and `arrived` reported;
- presence and movement schema versions bumped, and their saves refused by name.

## 7. Commit plan

- **C0, design:** this file. Docs only.
- **C1, the offset:**
  - `commute.rs` `departure_offset` and the `departure_spread_minutes` key;
  - `agenda.rs` gate and `commute` due-time change;
  - motivated's `Agenda` and `Commute` options read the same offset;
  - schema of the decisions file; `ARC-282` dated note.
  - Validation: AC-SD-6, AC-SD-8; `clippy -D warnings`; rule-controller, motivated and decision
    suites.
  - Logic review: red team.
- **C2, evidence and baselines:**
  - AC-SD-1 to AC-SD-5 and AC-SD-7 in §9;
  - long baselines re-recorded for the worlds that change (Q-SD-3);
  - CHANGELOG (saves of earlier builds still load: no pack version changes, only controller behaviour).
- **C3 (only if Q-SD-6 says one PR):** the quiet waiting step, per §6.

## 8. Execution contract

```text
Scope              §4 SD-1 … SD-5 (and §6 only if Q-SD-6 = one PR)
Allowed paths      cognition/rule-controller/src/{commute,agenda,paced}.rs and their tests;
                   cognition/motivated/src/{options,considerations,settings}.rs and their tests;
                   the decisions-file schema; docs/decisions/ARC-282.md; CHANGELOG.md;
                   scripts/baselines.txt; this file's ledger; tools/cli/tests (AC-SD-6)
Forbidden          systems/* (C1, C2), kernel, sdk, clients, world data other than an opt-in
                   decisions file if Q-SD-3 = opt-in
Validation         smallest sufficient local checks (R-LOAD-1); market_town and two-seed 300-day
                   runs through with-slot.sh; saves and release builds deleted after measuring
Stop conditions    AC-SD-1 miss (report); any change needed outside the allowed paths
```

## 9. Evidence ledger

(empty until implementation)

## 10. Operator questions (each with a recommended answer)

**Ruled 2026-11-28 (operator, "5A"):** every question below is answered as recommended.

| Id | Question | Recommendation |
| --- | --- | --- |
| **Q-SD-1** | The default departure spread: 30 or 60 minutes? | **30.** One ACS reporting bin (McKenzie & Rapino 2011; B08302). It spreads a synchronised group over three 15-minute consults, and keeps a non-punctual part's worst delay at 45 minutes. Raise it only if AC-SD-1 misses. |
| **Q-SD-2** | Offset per person (fixed, like bedtime) or per person and day? | **Per person and day.** A fixed offset replays the same door order daily. Real departures vary day to day. |
| **Q-SD-3** | Default on for every world (all reference worlds re-baselined), or default 0 with Market Town opting in? | **On for every world.** The synchronisation is an artefact of the controllers, not of Market Town. A framework default should look like people. |
| **Q-SD-4** | Promote the door-queue reader into a committed measurement tool (`ci_parity.py` key or a `tools/cli` test), or keep it as scratch with its numbers in the ledger? | **Keep scratch** for SD. Promote only if SD-A follows, which needs the same numbers again. |
| **Q-SD-5** | New decision id, or a dated note on `ARC-282`? | **A dated note on `ARC-282`.** Same owner, same policy block, one more field. |
| **Q-SD-6** | The quiet waiting step (A): its own PR after SD's measurement, or C3 here? | **Its own PR (SD-A), after SD.** It changes presence's and movement's facts (a contract), while SD changes only controllers. Measure SD first. |
