# PR S35 N-i — Food errands: a hungry person goes to the nearest place that has food

**Lifecycle:** `DESIGN FROZEN 2026-12-06` (operator approved in the primary session, "都同意": every open
question answered as recommended, `social-framework.md` §13.1; the red team confirmed r2 freezable,
`_reviews/679-20261206.md` and its r2 re-check). Scope, invariants and acceptance are frozen; the execution contract,
progress, evidence and bounded discoveries stay writable. Implementation starts in a fresh session.

**Context:**
- Issue #600; finding F-600-1 of PR #677.
- Operator direction of 2026-12-06: "a person's itinerary should not be nailed down; it should be decided by
  needs, the same for the game and for social simulation."
- [`../research-use/social-framework.md`](../research-use/social-framework.md) §9: the agenda is derived from
  motivation and Commitments.
- Review `_reviews/679-20261206.md` M3.

**Order:** ahead of GOV-a. It is an MVP-0 fix of the #600 family.

**Depends on:** #677 merged. That PR adds the `eat` option (`Choice::Eat`) and `base.eat` = 500 to `motivated`.

**Audit base:** `origin/main @ 963f0ae5` plus #677's head.

**Parent design:** [`pr-s35-nh-hands-and-errands.md`](pr-s35-nh-hands-and-errands.md). It defined the fetch band
and `errand_fits` (F-Nh-7).

---

## 1. Problem (audited)

- **`rule`'s fetch band** (`cognition/rule-controller/src/fetch.rs`, rows 1–10) handles four cases:
  - food here: pick it up or buy it;
  - hands full: free one;
  - row 7: a **doorway** to a shop-tagged place that stocks food for me;
  - row 9: out of a one-door place.

  It never walks to a stocked shop **two or more doorways away**, although every input to do so is disclosed:
  - `shop-stock` (`systems/economy/src/component.rs`): every shop's place and the kinds it has on sale now. A
    closed shop lists nothing;
  - `needs`' `kinds`: what each kind would nourish me;
  - `ways` (`systems/movement/src/component.rs`): doors and length to the 32 nearest places;
  - `walk-to`: plans a route through any number of doorways (`ARC-75`).
- **`motivated`** (with #677):
  - It raises `eat` and `buy` offers *here* by hunger.
  - It scores `Door` options to *adjacent* eat- or shop-tagged places (`door_considerations`).
  - Its only long-range move is `Commute` to a punctual agenda part.
- **Effect.** A hungry resident whose agenda never passes a stocked shop does not eat. In Market Town, all seats
  `motivated`, seed 7, over 30 days: Dev every day, Bob and Erin after day 1. AC-Nc3-3 fails: one person was
  famished for 716.8 h (#677 evidence).

## 2. Design

- **One shared pure function**, in `cognition/rule-controller/src/fetch.rs`. It is exported the way `commute` is,
  since `motivated` already depends on `mineworld_rule_controller`:

  ```text
  nearest_food(observation, food) -> Option<Way>
    candidates  shop-stock shops, not the place I stand in, stocking a kind that is worth it to me
                (food.worth(kind, held): nourishes me, by needs' kinds)
    reachable   the shop's place has an entry in my disclosed `ways`
    order       (doors, length, PlaceId) ascending — the order `ways` already uses
  ```

  - It reads disclosures only. It names no place, item or person.
  - It takes no draw and keeps no state (`ARC-27`).
  - It returns nothing when any of `needs`, `shop-stock` or `ways` is not disclosed, so worlds without them
    decide exactly as before (I-Nc-1).
- **`rule`.** Fetch row 7 becomes "a doorway to a stocking shop **or else** the nearest stocking shop by
  `nearest_food`". The row order is otherwise unchanged:
  - an adjacent shop still wins;
  - row 9 (a dead end) runs only when `nearest_food` finds nothing;
  - row 10 (`errand_fits`) gates the walk exactly as before;
  - the walk uses `head_for` (`walk-to`), as rows 7 and 9 do.
- **`motivated`.** A new option, `Choice::Errand(PlaceId)`, is offered when:
  - `nearest_food` returns a place;
  - I hold nothing nourishing;
  - nothing here sells food for me;
  - `errand_fits` holds.

  - Score: `base.eat` × `hungry` × the ATUS `eating` hour. It is the same product as `Choice::Eat`, because
    walking to food is how eating happens here.
  - Execution: `walk-to` that place, as `Commute` does.
  - No new weight is introduced, so no tuning is needed (operator rule: tools first, no hand-tuning).
- **Bounded by disclosure.**
  - A shop beyond the 32 places in `ways` is invisible (`DISCLOSED_WAYS`, `ARC-281`). In a larger world a person
    may then not find food. That is the disclosure's bound, recorded, not worked around.
  - A shop that is closed lists nothing in `shop-stock`, so nobody walks to a closed shop.
- **No contract change.** No new disclosure, no world rule and no client logic. Games and simulation share the
  path.

## 3. What moves (review M3)

Every Market Town and Commute Town run in which a hungry `rule` seat has no adjacent food now walks further. Each
of the following moves and is re-recorded **in this PR**, with the diff of numbers recorded in §6:
- Market Town's rule goldens and CLI fixtures. The candidates, audited at C2:
  - `posture_life` and its posture-withheld check;
  - the pre-N2 `sleep_until` golden (its withheld-offer method);
  - `needs_controllers`;
  - the town baselines.
- The MVP-0A checklist's quoted numbers in #670 (`docs/MVP.md` §13). This PR states the new values; #670's author
  updates the checklist, or this PR does so if #670 has merged.

Social Café has no `needs`, so it is byte-identical (I-Nc-1).

## 4. Commits

### C1 — the shared function and `rule`
- **Scope:** `cognition/rule-controller/src/fetch.rs` (`nearest_food`, row 7) and `fetch_tests.rs`. No golden
  moves yet; goldens are moved in C3 so that this commit stays reviewable.
- **Steps:**
  - [ ] Write `nearest_food`.
  - [ ] Change row 7 to its fallback.
  - [ ] Update the module doc table.
- **Validation:**
  - [ ] order is (doors, length, id), shown on a three-shop fixture;
  - [ ] a closed shop or a shop with no food for me is skipped;
  - [ ] a shop not in `ways` is skipped;
  - [ ] `errand_fits` false gives no walk;
  - [ ] without `ways` or `shop-stock` the result equals the pre-change result;
  - [ ] **mutation:** dropping the `ways` filter fails the not-in-ways test.
- **Acceptance:** every existing `fetch_tests` passes unchanged, and the new tests pass.

### C2 — `motivated` `Errand`
- **Scope:** `cognition/motivated/src/options.rs`, `considerations.rs`, `model.rs` (walk), `needs_tests.rs`,
  `explain`.
- **Steps:**
  - [ ] Add the option and its gates.
  - [ ] Score it with the same considerations as `Eat`.
  - [ ] Walk with `walk-to`.
- **Validation:**
  - [ ] a hungry person two doorways from a café sets out;
  - [ ] a sated one does not;
  - [ ] a person holding food eats instead;
  - [ ] near a punctual shift there is no errand;
  - [ ] without `needs` the scores are identical (I-Nc-1).
- **Acceptance:** the `mineworld-motivated` test suite passes, with the new tests failing on reversion.

### C3 — town acceptance and re-records
- **Scope:** `tools/cli/tests/needs_town.rs`, the goldens listed in §3, and the numbers for #670.
- **Acceptance:**
  - **AC-Ni-1** (all `motivated`, Market Town, 30 days × seeds 1, 7, 42; `motivated_towns_sleep_by_the_two_process_model_and_go_for_food`):
    AC-Nc3-3 **passes**, meaning nobody is famished (≥ 900 or the kcal equivalent) for more than 24 h. Dev, Bob
    and Erin each eat on at least 25 of 30 days.
  - **AC-Ni-2** (all `rule`, the same worlds and seeds):
    - AC-S35-8 still passes;
    - nobody is famished for more than 24 h;
    - AC-Nc3-4 holds: every shift present, 0 late.
  - **AC-Ni-3:** Commute Town's AC-Nc3 results do not regress.
  - **AC-Ni-4:** Social Café is byte-identical.
  - **AC-Ni-5:** kill-and-resume (`the_same_seed_is_the_same_town_after_a_kill`) passes.
  - **Mutation:** reverting row 7's fallback fails AC-Ni-2's famished bound, if rule seats were affected. If they
    were not, it is recorded that only `motivated` exercises the path in Market Town, and the C1 mutation stands.
- **Evidence:** the milestone tests are `#[ignore]`d and run locally once on the final head (R-LOAD-1, one heavy job).
  Record wall time, counts and the before/after table of meals per person per day.

## 5. Failure and edge cases

| Case | Handling |
| --- | --- |
| No food anywhere in `shop-stock` | row 6: nothing; motivated offers no errand |
| Broke | row 4 is unchanged, and checked here; a buy refused `insufficient-funds` gives no walk |
| The nearest shop sells out on arrival | the next consult re-plans; no memory is needed |
| A hungry crowd at one shop | a shop's stock limits it; queues are movement's, unchanged |
| A shop beyond `ways`' 32 places | invisible, so no errand; recorded as the disclosure's bound |

## 6. Open questions

| ID | Question | Recommendation |
| --- | --- | --- |
| Q-Ni-1 | Rank by `ways` (doors, then length), not by estimated walking time? | **Yes.** It is already disclosed, integer and deterministic. |
| Q-Ni-2 | Only shops count as food sources (`shop-stock`), not eat-tagged places without a shop? | **Yes** for this PR. A place with free food would need its own disclosure. |
| Q-Ni-3 | `Errand` reuses `base.eat` with no new weight? | **Yes.** No hand-tuning. |
| Q-Ni-4 | Accept the golden and #670 re-records as part of this PR? | **Yes.** The behaviour change is the point. |

---

## 7. Execution contract (filled at implementation start, 2026-12-05)

```text
PROJECT / PR:            MVP-0 S35 N-i — food errands (F-600-1), PR "S35 N-i: a hungry person goes to the
                         nearest place that has food (F-600-1)"
PRIMARY DESIGN DOC:      .structured-coding/plans/mvp0/pr-s35-ni-food-errand.md (this file)
RELATED / BINDING DOCS:  pr-s35-nh-hands-and-errands.md (fetch band, errand_fits); research-use/social-framework.md §9;
                         trial-a-social-sim.md (the #670 checklist); CLAUDE.md; docs/ENGINEERING_STANDARDS.md
IMPLEMENTATION BASE:     origin/main @ dd8a66297 + origin/docs/plan-social-framework @ 94e54eb9 (#679, this design)
                         + origin/fix/600-residents-eat @ 6409fcab (#677, Choice::Eat and base.eat); main is merged
                         again before the final push
BRANCH / WORKTREE:       mvp0/pr-s35-ni-food-errand, /Users/yuema137/mineworld-worktrees/impl-ni-errand (one owner)
APPROVED SCOPE:          §2–§4 of this document: nearest_food + rule row 7 fallback (C1); motivated Choice::Errand
                         (C2); town acceptance and golden/checklist re-records (C3)
FROZEN INVARIANTS:       no contract change; no kernel change; no new disclosure, world rule or client logic; no new
                         weight (Errand scores base.eat × hungry × eating hour); I-Nc-1 (worlds without needs,
                         shop-stock or ways decide as before); ARC-27 (pure, no draw, no state); Social Café
                         byte-identical
AUTONOMOUS VALIDATION:   affected test binaries, fmt, clippy on touched crates; the #[ignore]d town tests once on
                         the final head (one heavy job, R-LOAD-1); no full-workspace run, no milestone dispatch, no
                         Godot
ENDPOINT AUTHORITY:      implementation + local validation: authorized (primary's dispatch, 2026-12-05)
                         semantic commits: authorized (same); branch push: authorized, never force, never main
                         (CLAUDE.md §3.4 grant 2026-11-27); PR creation: authorized (same); CI repair: authorized
                         merge: explicit operator / primary authorization only — not this session
POST-MERGE SYNC OWNER:   the primary session (step/overall); this session owns this ledger and the evidence
NORMAL STOP CONDITION:   PR opened, pushed, evidence recorded — READY FOR REVIEW, DO NOT MERGE
```

## 8. Ledger

### C1 — the shared function and `rule`

- [x] Implementation: `fetch::nearest_food` (public, reads `needs` itself) and its private twin `nearest_with`
  (for the band, which has already read `needs` and holdings); row 7's fallback; module doc table.
- [x] Validation (`cargo test -p mineworld-rule-controller`, 106 passed): five new tests in `fetch_tests.rs`
  (ranking on a three-shop fixture, closed/no-food/here skipped, not in `ways` skipped, `errand_fits` false gives no
  walk, without `ways`/`shop-stock` as before plus the one-door dead end unchanged); every existing test unchanged.
- [x] Mutations: (a) dropping the `ways` filter (a missing way ranks as 0 doors) fails 3 tests including
  `a_shop_not_in_my_ways_is_not_an_errand`; (b) ranking by (length, doors, id) fails 2 tests; (c) removing the
  fallback fails 4 tests.
- [x] Review: `fetch.rs` 443 → 494 lines; `fetch_within` grows by 3 lines (it was already ~90; no new branch). No new
  dependency (`mineworld_movement` was already one). Bounded deviation BD-Ni-1 below.

**BD-Ni-1 (bounded).** §2 writes `nearest_food(observation, food)`; `Food` is private to `fetch.rs`, so the public
function takes the observation alone and reads `needs`' `kinds` and `holdings` from it, and the band calls the private
`nearest_with` with what it has already read. Same inputs, same result; no public type was added.

### C2 — `motivated` `Errand`

- [x] Implementation: `Choice::Errand(PlaceId)`; `Context::errand` set in `Context::new` from `fetch::nearest_food`
  when `needs` is disclosed, nothing nourishing is held and no food offer for me is here (available, or refused
  `insufficient-funds` / `cannot-carry`, which a walk would not mend — §5's "broke" row); `Context::hosted` keeps it
  only while `commute::errand_fits`. Scored with `Eat`'s considerations (`hungry`, `HungryHour` = ATUS `eating`) and
  `base.eat`; `option_name` is `eat`, so `eat`'s attribute rules weigh it too. Request: `head_for`, as `Commute`.
- [x] Validation (`cargo test -p mineworld-motivated`, 62 passed; clippy `-D warnings` clean): four new tests in
  `needs_tests.rs` — hungry two doorways from a café sets out (score equals `combine(base.eat, [eating, hungry])`,
  > half of 64 seeds walk there), sated does not (0 of 64); holding food: no errand; shift at 13:00 at 12:00: no
  errand, at 22:00: errand; without `needs` or without `ways`: no errand, no `hungry`.
- [x] Mutations: never pushing `Errand` fails the hungry test; dropping the `errand_fits` filter fails the shift test.
- [x] Review: `options.rs` 590 → ~640 lines (was already past the 500 review trigger; growth is the option's own
  gate, kept beside `sleep_for`, its sibling host-dependent input). No new dependency, no new weight, no new
  consideration. `explain` (unhosted) shows the errand without the `errand_fits` gate, as it shows no `commute`
  (bounded, BD-Ni-2).

**BD-Ni-2 (bounded).** `explain` has no host pace/stride, so its context is not `hosted`: it lists the errand before
the punctual-part gate, exactly as it omits the commute. `decide` always hosts the context, so a decision is never made
from the ungated errand.

### C3 — town acceptance: STOPPED, material deviation (escalated 2026-12-05)

- [x] AC-Ni-1 gate added to `needs_town::motivated_towns_sleep_by_the_two_process_model_and_go_for_food`: in Market
  Town every seated person eats on ≥ 25 of 30 days (printed, not gated, for Commute Town).
- [ ] Goldens and #670 numbers: **not re-recorded** — held until the deviation below is ruled, since the behaviour
  that would be recorded is not the accepted one. Known movers on this head: `sleep_until` (pre-N2 2-day summary:
  `sold` 30 → 37, …) and `posture_life::a_world_without_posture_decides_as_before` (Market Town); Market Town's
  `scripts/baselines.txt` section. Trial-checklist numbers measured on this head (rule seats): Check 2 `sold 60`,
  `items-consumed 51`, `portion-used 65`, `wage-due 7`, `money-transferred 67`, `fell-asleep 33`, `woke 25`;
  Check 3 `7933 revision(s) … 10906 fact(s) and 4 snapshot(s)`; Check 6 all-motivated `sold 110`,
  `items-consumed 108`; Check 8 `18353 facts, fingerprint 06d5ce18b3321b1c`, replay 13621 revisions; Check 5
  unchanged. Evidence: `/Users/yuema137/mineworld-worktrees/_evidence/ni-errand/trial/`.

**Evidence (local macOS, `--ignored`, one heavy job at a time; logs in `_evidence/ni-errand/`).** "Before" is this
head with the errand disabled in both models (row 7's fallback removed, `Choice::Errand` never pushed), which is
behaviourally the base; it is also the planted-mutation run.

| Run (30 days × seeds 1/7/42) | Before (errand off) | After (frozen design) |
| --- | --- | --- |
| Market Town, all `motivated`: longest famished | 704.4 / 704.4 / 704.4 h | 700.0 / 700.0 / 683.9 h — **AC-Nc3-3 FAIL** |
| Market Town, `motivated`: days eaten, Dev (#13) | 0 / 0 / 0 | 8 / 8 / 10 |
| Market Town, `motivated`: days eaten, wanderer (#21) | 30 / 30 / 30 | **1 / 1 / 2 (regression)** |
| Market Town, `motivated`: Bob, Erin, everyone else | 29–30 | 29–30 |
| Market Town, `motivated`: meals per person per day | 4.46 / 4.43 / 4.45 | 4.22 / 4.32 / 4.26 |
| Market Town, `motivated`: sleep h/day (AC-Nc3-1) | — | 8.82 / 8.80 / 8.83 (PASS) |
| Commute Town, `motivated`: longest famished | 21.9 / 23.7 / 22.2 h | 21.9 / 23.7 / 22.2 h (AC-Ni-3 holds) |
| Market Town, all `rule` (AC-S35-8): longest famished | 8.7 / 8.5 / 9.0 h | 4.1 / 4.7 / 3.1 h, every row PASS |
| Commute Town, `rule` (AC-S35-8) | 0.2 / 0.4 / 0.4 h | 0.4 / 0.4 / 0.3 h, PASS |
| Shifts, all `rule` (AC-Nc-3 / AC-Ni-2's AC-Nc3-4 clause) | 90/90 ×3, 120/120 ×3, 0 late | Market Town seed 42: **89 of 90, 1 late — FAIL** (Felix, day 17, 08:03, 215 s late) |
| Shifts, all `motivated` (AC-Nc3-4) | Market Town seed 7: 1 late (pre-existing FAIL) | Commute Town seed 1: 1 late (FAIL) |
| Kill-and-resume (AC-Ni-5) | — | PASS (heads 85023 / 22968) |

Wall time: the after-run of `needs_town` (three tests) and `needs_controllers` (two) ≈ 8 + 3 min; the before-run ≈ 2 + 2 min.

**Finding F-Ni-1 (material).** Away from the agenda place `Choice::Agenda` scores `base.agenda` 900 × `lateness`
(≥ 600) ≥ 540, and an `eat` offer at most `base.eat` 500. So an errand away from the agenda reaches the shop and the
agenda pulls the person back before they buy; back at the agenda place there is no `Agenda` option and the errand
wins again. The wanderer ping-pongs park ↔ store every ~30 min from 17:00 and no longer reaches the café that fed
him at 13:00 (trace: `_evidence/ni-errand/diag/`). Dev oscillates likewise between work and a shop. The frozen
design (§2: four gates, `Eat`'s score) cannot meet AC-Ni-1, and makes one resident worse.

**Finding F-Ni-2 (material).** With `rule` seats the fallback costs one late shift in 90 (Market Town seed 42) that
the base does not have, although row 10 (`errand_fits`) gated the walk; not yet diagnosed beyond the fact.

**Prototype R-Ni-1 (not committed; `_evidence/ni-errand/prototype-R-Ni-1.diff`).** In `motivated`: (a) the errand is
offered only at hunger ≥ `rule`'s `fetch_from` (600, the line at which a person goes for food), and (b) a person
at or above that line, holding nothing nourishing, where food for them is offered available, is held there as an
early arrival is (`at_agenda`), so the agenda does not call them away before they buy. Result: Dev 30/30/30 days;
every `motivated` shift present in both towns (fixes the base's late too); Commute Town longest famished 17.6 /
12.3 / 10.8 h; but the wanderer still eats on only 2 / 12 / 4 days (longest famished 688 / 441 / 632 h). AC-Ni-1
still FAIL. It needs a ruling and more work; it is a change to §2's option semantics (a hold rule and a threshold),
so it is not applied.
