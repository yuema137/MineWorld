# PR S35 N-i — Food errands: a hungry person goes to the nearest place that has food

**Lifecycle:** `DESIGN FROZEN (operator approved 2026-12-29, item 25)`: r4, which changes rules 2, 3 and 4 of §2.1; the rest is r3,
`DESIGN FROZEN 2026-12-06`.
- **r4's ruling (2026-12-29), relayed by the coordinator:** "全部同意" ("I agree to all of it") and "方向基本都同意，但是要注意generic
  不要hardcode" ("I agree with the direction of practically all of it, but mind: generic, nothing hardcoded"). Item 25: staying
  for food and wanting to buy it are one measure, so at night a hungry person goes home to bed. It answers F-Ni-5 (§8).
- **It changes an earlier ruling:** Q-Ni-r3-1's rule 3, "stays until they buy or the offer is gone".
- **Generic:** the rule holds no hour, place or kind. It reads the scores of the decision list, and its only number is the list's
  own `top_band`. Its test gives another list another answer at the same hour.
- r3's approval:
- **The operator's ruling (2026-12-06, evening), relayed by the coordinator:** "我觉得这些可以都按建议" ("I think
  these can all go as recommended").
- **The item it answers:** the N-i r3 revision, branch `mvp0/pr-s35-ni-food-errand`, head `f6582b08` §9:
  - four rules with the single-margin fit;
  - the stranding fix #693 first;
  - `motivated`'s own `fetch_from` parameter;
  - no disclosure change (Option A).
- **Red team:** `_reviews/ni-r3-20261206.md`. Re-freezable with F1–F4 resolved, plus the sensitivity row it requested.
- r3 amends r2. r2 itself was frozen on 2026-12-06 ("都同意"; `social-framework.md` §13.1; `_reviews/679-20261206.md`).
- r3's rules are §2.1, its findings §1.1 and its evidence the ledger (§8).
- Scope, invariants and acceptance are frozen. The execution contract, progress, evidence and bounded discoveries stay
  writable.

**Context:**
- Issue #600; finding F-600-1 of PR #677.
- Operator direction of 2026-12-06: "a person's itinerary should not be nailed down; it should be decided by
  needs, the same for the game and for social simulation."
- [`../research-use/social-framework.md`](../research-use/social-framework.md) §9: the agenda is derived from
  motivation and Commitments.
- Review `_reviews/679-20261206.md` M3.

**Order:** ahead of GOV-a. It is an MVP-0 fix of the #600 family.

**Depends on:** #677 (`Choice::Eat`, `base.eat` = 500) and #693, the F-Ni-3 give-way stranding fix. Both are merged on
`origin/main @ a7559b9d`.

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

## 1.1 Findings at C3 that led to r3 (from traces)

**(a) F-Ni-3 — the wanderer is stranded by movement.** He is not pulled away, and he is not short of food.
- At 13:01, on his way to the café, he gives way and ends at street `(1350, 2300)`. That point is 30 mm from a café
  terrace table's solid and 11 mm from a 213 mm bollard.
- His walk ends `no-route`, and every later `walk-to` is refused `no-route` ("no way leads there inside the place")
  for the rest of the run. He never moves, sleeps or eats again.
- Same point in every seed. Day 2 / 12 / 4 under R-Ni-1; day 10 / 5 / 6 under r3.
- `bodies` holds that a give-way lands only where a route can start (`ARC-330`, bodies v10). Movement's in-place
  wayfinder disagrees at this point.
- All-`motivated` errands route people past the terrace at lunch, which exposes it.
- It is a `bodies`/`movement` defect, fixed separately by **#693** (merged).
- Repro: all `motivated`, seed 1, R-Ni-1 build, day 2 13:01, entity 21. Traces: `_evidence/ni-errand/diag3/`,
  `diag6/`.

**(b) F-Ni-2 — the late shift comes from the agenda walk after the errand.**
- Felix, `rule`, seed 42, day 17:
  - errand to the café at 06:45; buys at 07:00, eats at 07:15;
  - at 07:30 the 08:00 store shift is not yet due from the café, so the agenda band sends him home (a habit). He
    arrives at 07:41;
  - at 07:45 the commute is due from home with exactly its lead. A doorway jam with Dev makes him 215 s late.
- A second hole of the same kind (Commute Town, all `motivated`): `errand_fits` is silent at the punctual part's
  own place, because `pending()` is `None` there. Ana walked from the mill to the bakery and back twice before her
  shift and was 12.5 min late.

**(c) F-Ni-1 — `motivated` lets a habit outrank food.**
- ARC-286 §2 puts eating before the agenda.
- `rule` does so as a hard rung.
- `motivated` scores `Agenda` at least 540 (900 × lateness ≥ 600) against at most 500 for food.


## 2. Design (r2; amended by §2.1)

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

## 2.1 r3 amendments (frozen 2026-12-06): obligations > needs > habits

These rules amend §2. Where they differ, §2.1 governs: `motivated`'s errand gates, `errand_fits`, and the agenda walk.

Principle (operator): *a person's itinerary is not nailed down; it is decided by needs; obligations come from
relations and institutions.* So the order is obligations > needs > habits.

**Obligation.**
- The **next** obligation is a punctual next part: `commute::next_part(..).punctual`. That is the agenda's next part
  flagged `punctual` (ARC-280), or the next shift (R6).
- The obligation **in force** is a disclosed shift in force: employment's `from` ≤ time of day < `until`, across
  midnight when `until` < `from` (`commute::obligation_in_force`).
- One definition serves both rules below (F1). It names no workplace test of its own.
- **Known limit (Option A).** Schedule discloses the punctual flag of the *next* part only. So a punctual part that
  is **not a shift** is treated as a habit while it is in force.
  - No shipped world with needs has one. Every punctual part in Market Town (Alice, Felix) and Commute Town (Ana,
    Ben, Cy, Dee) is also their job shift.
  - Follow-up if a world needs it: **Option C**, a schedule-disclosed `DisclosedAgenda.punctual` for the part in force
    (additive, omitted when false). It changes no save or summary, but it changes observation bytes during punctual
    parts in every world that has them, Social Café included. So it is a contract change for its own PR.
  - **Option B** (carrying the "next" flag as controller state) is rejected: a run resumed after a kill would decide
    differently from an uninterrupted one (AC-S35-1).

1. **An obligation keeps priority; every walk must fit before it.**
   - Late for an obligation in force that I have not reached: no errand fits (F2).
   - Otherwise, with a punctual next part ahead:
     ```text
     fits(to) ⇔ mode = at-boundary ∨ no punctual next part ahead
               ∨ now + 2·pace + 2·travel(here→to) + lead_here ≤ next.from
     travel(w)  = estimate(w), the walk's own duration; the cap when the way is not disclosed
     lead_here  = 0 at next.place, else lead(here→next.place)
     ```
   - This is a **conservative upper bound**. The return leg is modelled as `to → here → next`, because `ways` is
     disclosed only from where the person stands, so `to → next` cannot be known. The bound follows from the triangle
     inequality.
     - `2·pace` covers the consult that buys and the consult that sets out.
     - **One margin only**: `lead_here`'s slack and margin. The first draft costed each leg with `lead` (three
       margins). The ledger's fit-sensitivity row shows the extra two bought no punctuality, so they are dropped.
     - Cost: a shop near work but far from home fails the fit from home although it is feasible.
   - Where `needs` is disclosed, a walk to the agenda's place while a punctual next part is pending elsewhere must also
     fit. Otherwise the person sets out for the obligation. This applies in both models.
     - It is gated on `needs`, so a world without needs decides exactly as before (I-Nc-1, AC-Ni-4).
     - Social Café has punctual parts and no needs. Its golden is byte-identical (ledger, r3 evaluation).
2. **A need at or above the fetch line outranks a habit, never an obligation.**
   - Applies to a person with hunger ≥ `fetch_from` and nothing nourishing held.
   - While food is reachable (an available food offer here, or an errand that fits), **the score that `eat` and `errand` share
     reaches the band of `stay`** (within `top_band` of it), and no obligation is in force, `motivated` does not offer `Agenda`.
     (r4. One measure for "stay for food" and "buy food": what could not be chosen over staying put keeps nobody from the day.)
   - The errand itself is offered only at or above the line.
3. **At a food source with a pressing need, the person stays until they buy, the offer is gone, or eating no longer weighs enough
   to be chosen over staying put** (r4). This follows from rule 2. No explicit hold: R-Ni-1's hold also enabled `sit`, and Dev sat in the café for 29 days.
4. **When food is gone, or eating no longer weighs enough (r4), the agenda returns.** When no food is offered here and no errand
   fits, `Agenda` is offered again. Without this, sleep fell to 6.58 h.
5. **The fetch line (Q-Ni-r3-3).**
   - A shared constant `fetch::FETCH_LINE` = 600 beside `commute`. `rule`'s `fetch_from` default reads it.
   - `motivated` gets its own decision-list parameter `fetch_from` (1 … 1 000), defaulting to the constant.
   - `motivated` no longer reads `rule`'s policy, so a world can set either controller's line.
6. **Unchanged from r2:**
   - `nearest_food` and its ranking;
   - `rule`'s row 7 fallback;
   - `Errand`'s score (`base.eat` × hunger × eating hour);
   - no new weight, no contract or kernel change.
   - The host's pace and stride are never defaulted in a `motivated` context: `host: Option<…>`, set only by
     `hosted()`.

**Tests added or rewritten in the prototype:**
- `needs_tests::late_and_hungry_there_is_no_errand`: it fails when the F2 gate is removed.
- `fetch_tests::an_errand_fits_only_while_the_commute_stays_ahead_of_it`, rewritten to the new edge
  `from − 2·pace − 2·cap − cap`.
- motivated 63 tests and rule-controller 106 tests pass; clippy `-D warnings` is clean.

## 3. What moves, and the merge order (r3, F4)

**Re-records** (each with a reason line, by its documented writer, last, after merging main):
1. `scripts/baselines.txt` `[world market-town]`: a long record, market-town only, spliced as FE-b did, or a full
   long record. `rule` seats' days move.
2. `tools/cli/tests/fixtures/posture_life/market-town-seed-7-3-days.txt`: `MINEWORLD_WRITE_NO_POSTURE=1`. Checked on
   r3e: **only** Market Town's file moves; Social Café and Lakeside are byte-identical.
3. `tools/cli/tests/fixtures/pre-n2-market-town/run-seed-7-days-2.txt`: the withheld-offer method in its `SOURCE.md`.
4. #670's checklist numbers: `trial-a-social-sim.md` and its zh-CN mirror ("Example at <sha>", checks 2, 3, 6, 7, 8).
5. `fetch_tests::an_errand_fits_only_while_the_commute_stays_ahead_of_it`: the new edge.

No other change:
- Commute Town has no recorded golden; its tests check relations (grep: no fixture names it except `pre-fe-save`'s
  SOURCE note).
- Social Café: no file moves.

**Merge order:**
1. **#693, the F-Ni-3 fix (merged).** It is a precondition for N-i's AC-Ni-1 and for any milestone
   that runs all-`motivated` Market Town for ≥ 5 days. #689's `motivated_town` runs 3 days and does not catch it.
2. **#677** (`Choice::Eat`, `base.eat`): N-i depends on it.
3. **#682 (AD-b, merged) and #683 (AD-a, open)**, and #601 for `[world lakeside]`. Both rewrite `[world market-town]`, the posture_life Market Town
   file and the pre-N2 golden.
4. **N-i last**: merge main, re-run the r3 table (ledger), and re-record items 1–4 once, on top of all of the above.

**#601** (S33-h) touches only `[world lakeside]` and is independent of N-i.


**Golden order (coordinator, 2026-12-06):** N-i records its goldens **after #601 and #683**. Every other step is
done first, and the coordinator is told before recording.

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

### C3 — town acceptance gate (done at r2; see the ledger)
- `needs_town`: AC-Ni-1's every-seated-person ≥ 25 of 30 days gate (commit `069e278e`).

### C4 — r3 (frozen §2.1)
- **Scope:**
  - `cognition/rule-controller/src/commute.rs`:
    - `errand_fits`, with the single-margin round-trip fit;
    - `obligation_in_force`, the late-for-a-shift-in-force gate.
  - `fetch.rs`: `FETCH_LINE`. `needs.rs`: its default.
  - `paced.rs`: the agenda walk must fit, needs-gated.
  - `cognition/motivated/src/{options,settings,parameters}.rs`:
    - `fetch_from`, `needs_first`, the errand at the line;
    - the agenda walk fit;
    - a hosted pace and stride, never defaulted.
  - Tests in `fetch_tests.rs`, `needs_tests.rs` and `paced`/`needs` tests as needed.
- **Validation:**
  - [ ] `rule` seat, late and hungry: a worker whose shift is in force, not yet at work and hungry, with a stocked shop
    in `ways`, gets no errand walk. A purchase here still happens.
  - [ ] `motivated`: the same case gives no errand and no habit override (`late_and_hungry_there_is_no_errand`).
  - [ ] The fit edge, single margin: travel is the estimate; the cap when the way is not disclosed.
  - [ ] Needs at the line suppress `Agenda` while food is reachable; below the line, or with no food reachable, the
    agenda stays.
  - [ ] A world without `needs` gets no agenda-walk change (I-Nc-1).
  - [ ] `fetch_from` decodes, refuses 0 and 1 001, and defaults to `FETCH_LINE`.
  - [ ] **Mutations:**
    - the F2 gate removed;
    - the agenda-walk fit removed;
    - `needs_first` ignoring the obligation;
    - the fit with a margin dropped from `lead_here`.
- **Acceptance (milestone tests, `--ignored`, local once on the final head, then CI):**
  - **AC-Ni-1:** all `motivated`, Market Town, 30 days × seeds 1/7/42: nobody famished > 24 h, and **every** seated
    person, the wanderer included, eats on ≥ 25 of 30 days. No exception: #693 is merged.
  - **AC-Ni-2:** all `rule`, Market Town and Commute Town, same seeds: AC-S35-8 passes; nobody famished > 24 h; every
    shift present, 0 late.
  - **AC-Ni-3:** Commute Town's AC-Nc3 does not regress.
  - **AC-Ni-4:** Social Café is byte-identical (`decisions::with_no_decision_list_run_prints_what_the_base_printed`;
    no-posture Social Café and Lakeside unchanged).
  - **AC-Ni-5:** kill-and-resume.
  - **AC-Ni-6:** all `motivated`, both towns: every shift present, 0 late.
- **Goldens:** the §3 list, recorded last (after #601 and #683), by their documented writers, with reason lines. No
  hand edit.

## 5. Failure and edge cases

| Case | Handling |
| --- | --- |
| No food anywhere in `shop-stock` | row 6: nothing; motivated offers no errand, and the agenda stays (§2.1 rule 4) |
| Broke | row 4 is unchanged; a buy refused `insufficient-funds` gives no walk |
| The nearest shop sells out on arrival | the next consult re-plans; no memory is needed |
| A hungry crowd at one shop | a shop's stock limits it; queues are movement's, unchanged |
| A shop beyond `ways`' 32 places | invisible, so no errand; recorded as the disclosure's bound |
| Late for a shift in force, hungry, not yet at work | no errand walk (F2); a purchase where I stand is still allowed |
| Early at the shift's own place | the fit is the round trip there and back before `from` (`lead_here` = 0) |
| A punctual non-shift part in force | treated as a habit (Option A's known limit); no shipped world with needs has one; Option C is the follow-up |

## 6. Rulings

| ID | Question | Ruling |
| --- | --- | --- |
| Q-Ni-1 … 4 | r2's four (ranking by `ways`; shops only; `base.eat` reused; re-records in this PR) | As recommended ("都同意") |
| Q-Ni-r3-1 | r3 rules in place of r2's `motivated` gates, and rule 1 in `rule` | As recommended (2026-12-06, "我觉得这些可以都按建议") |
| Q-Ni-r3-2 | #693 first; AC-Ni-1 for everyone | As recommended |
| Q-Ni-r3-3 | Shared `FETCH_LINE`; `motivated`'s own `fetch_from` | As recommended |
| Q-Ni-r3-4 | Option A, no disclosure change | As recommended |
| Q-Ni-r4-1 | F-Ni-5: "stay for food" and "buy food" by one measure, in place of rule 3's stay until bought (page item 25) | As recommended (2026-12-29, "全部同意"), generic, nothing hardcoded |

---

## 7. Execution contract (filled 2026-12-05; updated for r3 on 2026-12-06)

```text
PROJECT / PR:            MVP-0 S35 N-i — food errands (F-600-1), PR "S35 N-i: a hungry person goes to the
                         nearest place that has food (F-600-1)"
PRIMARY DESIGN DOC:      .structured-coding/plans/mvp0/pr-s35-ni-food-errand.md (this file)
RELATED / BINDING DOCS:  pr-s35-nh-hands-and-errands.md (fetch band, errand_fits); research-use/social-framework.md §9;
                         trial-a-social-sim.md (the #670 checklist); CLAUDE.md; docs/ENGINEERING_STANDARDS.md
IMPLEMENTATION BASE:     r3: origin/main @ a7559b9d (merged at 93f9fd8c; #677, #682, #693, #565 in); r2: origin/main @ dd8a66297 + origin/docs/plan-social-framework @ 94e54eb9 (#679, this design)
                         + origin/fix/600-residents-eat @ 6409fcab (#677, Choice::Eat and base.eat); main is merged
                         again before the final push
BRANCH / WORKTREE:       mvp0/pr-s35-ni-food-errand, /Users/yuema137/mineworld-worktrees/impl-ni-errand (one owner)
APPROVED SCOPE:          §2, §2.1 and §4 of this document: nearest_food + rule row 7 fallback (C1); motivated
                         Choice::Errand (C2); the town gate (C3); r3 — round-trip single-margin fit, F2 late gate,
                         agenda-walk fit (needs-gated), needs over habits, FETCH_LINE and motivated's fetch_from (C4);
                         golden/checklist re-records last, after #601 and #683, the coordinator told before recording
FROZEN INVARIANTS:       no contract change; no kernel change; no new disclosure, world rule or client logic; no new
                         weight (Errand scores base.eat × hungry × eating hour); I-Nc-1 (worlds without needs,
                         shop-stock or ways decide as before); ARC-27 (pure, no draw, no state); Social Café
                         byte-identical; r3: one obligation definition (punctual next part; shift in force,
                         Option A), no disclosure change; no golden hand-edit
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

### r3 prototype evaluation (before the freeze) — 30 days × seeds 1 / 7 / 42, both towns (local macOS; the r3 column is `prototype-r3e.diff`)

"Base" is r2's head with the errand off in both models. Late counts are out of 90 shifts (MT) or 120 (CT) per run. The r3 column is the single-margin fit
(`prototype-r3f.diff`). Its `motivated` rows are identical to the three-margin r3e run except Commute Town sleep
(8.88 / 8.61 / 9.13 h) and meals (3.94 / 3.95 / 3.98).
MT = Market Town; CT = Commute Town.

| Measure | Base | r2 (frozen) | R-Ni-1 | r3 |
| --- | --- | --- | --- | --- |
| MT `motivated` longest famished (h) | 704.4 ×3 | 700.0 / 700.0 / 683.9 | 688.0 / 440.7 / 631.9 | 485.9 / 591.9 / 587.1 — wanderer only, F-Ni-3 |
| MT `motivated` days eaten: Dev | 0 / 0 / 0 | 8 / 8 / 10 | 30 ×3 | 30 ×3 |
| MT `motivated` days eaten: wanderer | 30 ×3 | 1 / 1 / 2 | 2 / 12 / 4 | 10 / 6 / 6 (stranded until the F-Ni-3 fix) |
| MT `motivated` days eaten: everyone else | 29–30 | 29–30 | 29–30 | 30 |
| MT `motivated` meals/person/day | 4.46 / 4.43 / 4.45 | 4.22 / 4.32 / 4.26 | 4.81 / 4.99 / 4.86 | 5.02 / 4.90 / 4.94 |
| MT `motivated` sleep h/day (AC-Nc3-1) | — | 8.82 / 8.80 / 8.83 | 8.79 / 9.10 / 8.87 | 9.07 / 8.93 / 8.93 |
| MT `motivated` AC-Nc3-2 | — | — | 319 / 319 | 319 / 319 |
| CT `motivated` longest famished (h) | 21.9 / 23.7 / 22.2 | same as base | 17.6 / 12.3 / 10.8 | 17.6 / 17.1 / 10.0 |
| MT `rule` longest famished (h), AC-S35-8 | 8.7 / 8.5 / 9.0 | 4.1 / 4.7 / 3.1 | = r2 | 9.0 / 8.7 / 8.3, PASS (TV 316 / 331 / 325 ‰) |
| CT `rule` longest famished (h) | 0.2 / 0.4 / 0.4 | 0.4 / 0.4 / 0.3 | = r2 | 0.4 / 0.4 / 0.3, PASS |
| **Default MT (`rule` seats): wanderer days eaten** | **30 / 30 / 30** | — | = r2 | **30 / 30 / 30** |
| Late shifts, MT `rule` | 0 / 0 / 0 | 0 / 0 / **1** | 0 / 0 / **1** | 0 / 0 / 0 |
| Late shifts, CT `rule` | 0 / 0 / 0 | not run | 0 / 0 / 0 | 0 / 0 / 0 |
| Late shifts, MT `motivated` | 0 / **1** / not run | not run | 0 / 0 / 0 | 0 / 0 / 0 |
| Late shifts, CT `motivated` | not run | **1** / not run | 0 / 0 / 0 | 0 / 0 / 0 |
| Kill-and-resume (AC-S35-1 / AC-Ni-5) | — | PASS | — | PASS (heads 89 114 / 23 204) |
| Social Café byte identity (AC-Ni-4) | — | — | — | PASS: `decisions::with_no_decision_list_run_prints_what_the_base_printed`; no-posture Social Café and Lakeside unchanged |

**Notes on the table:**
- **The shipped world does not regress.** Under the default `rule` seats the wanderer eats on 30 of 30 days in base
  and in r3. The stranding point is reached there too: 20 / 14 / 17 `no-route` refusals in base, 10 / 16 / 25 in r3.
  But a `rule` seat is shoved or re-routed out of it, so he keeps eating. F-Ni-3 is a pre-existing defect that only
  the all-`motivated` errand pattern turns into starvation.
- **`rule` famished under r3** is 9.0 / 8.7 / 8.3 h, against r2's 4.1 / 4.7 / 3.1 h and base's 8.7 / 8.5 / 9.0 h.
  - The margins do not cause the rise (the sensitivity row below).
  - F2's late-and-hungry gate does. With the gate removed (single-margin build, `single_noF2_rule.txt`) the bound is
    4.1 / 4.4 / 3.1 h again.
  - A worker who is late for a shift in force no longer stops for food on the way, as the red team required. This
    returns `rule` seats to the base level, well inside the 24 h bound.
- The `motivated` numbers for every other seated person were 30 / 30 in r3c and are unchanged in r3e.
- Logs: `_evidence/ni-errand/r3e_*.txt|log`, `base_wanderer_rule.txt`.

### r3 fit sensitivity (red-team request before freeze)

The same 3 seeds × 2 towns × both controllers, with the errand's trip costed as `2·travel + lead_here` (single margin),
against the three-margin `2·lead(here→to) + lead_here`:

| Fit | Late shifts (MT rule / MT motivated / CT rule / CT motivated, seeds 1/7/42) | MT `rule` longest famished (h) | MT `motivated` (everyone but the wanderer) | CT `motivated` longest famished (h) |
| --- | --- | --- | --- | --- |
| three margins (r3e) | 0 in all 12 runs | 9.0 / 8.7 / 9.0 | 30 / 30 days | 17.6 / 17.1 / 10.0 |
| **single margin (r3f)** | **0 in all 12 runs** | 9.0 / 8.7 / 8.3 | 30 / 30 days | 17.6 / 17.1 / 10.0 |
| single margin, F2 gate removed (diagnostic only) | — | 4.1 / 4.4 / 3.1 | — | — |

**Conclusion.**
- The two extra margins buy no punctuality, so r3 adopts the single-margin form.
- They also cost almost no hunger: the famished stretch moves by at most 0.7 h.
- The 4 h → 9 h move against r2 comes from F2's late-and-hungry gate, which is kept.
- Both forms are equal when the way is not disclosed, because then travel and lead are both the cap.
- Logs: `_evidence/ni-errand/single_*.txt|log`.

**Expected acceptance with r3 after #693 (verified at C4):**
- AC-Ni-1 must pass for **everyone, the wanderer included**. There is no exception. This is re-run on the merge.
- Before that fix, the only AC-Ni-1 failure is the wanderer.
- AC-Ni-2 PASS (AC-S35-8, 0 late).
- AC-Ni-3 PASS (Commute Town improves).
- AC-Ni-4 PASS.
- AC-Ni-5 PASS.
- `motivated` punctuality (AC-Nc3-4) PASS in both towns; this also clears the base's late shift.


### C4 — r3 implementation (2026-12-06, on `origin/main @ a7559b9d`, with #677, #682, #693 and #565)

- [x] **Implementation, commit `1660691d`.** As §2.1.
  - `errand_fits`: the F2 gate first, then the single-margin round trip.
  - `obligation_in_force`: a shift in force (Option A).
  - The agenda-walk fit in `rule` (`paced.rs`) and `motivated` (`Choice::Agenda`), both needs-gated.
  - `FETCH_LINE` and `motivated`'s `fetch_from`.
  - `needs_first`: rules 2–4.
  - The host's pace and stride: `Option`, never defaulted.
- [x] **Unit validation.** rule-controller 109 tests, motivated 66, fmt and clippy `-D warnings` clean on both crates.
  New tests:
  - `fetch_tests::late_and_hungry_a_rule_seat_walks_to_no_shop_but_still_buys_here`: the rule seat's late-and-hungry
    case. A worker late for a shift in force, not yet there, with a stocked deli in `ways`, gets no walk. A buy here
    still happens. Off shift, the same errand walks.
  - `fetch_tests::the_errand_fit_counts_the_round_trip_once_and_the_commute_lead`: the exact edge with disclosed ways.
  - `commute_tests::the_agenda_walk_yields_to_a_shift_it_would_make_late_only_where_needs_are_disclosed`: rule.
  - `needs_tests::late_and_hungry_there_is_no_errand`: motivated. Late gives no errand and no habit override, even
    with food sold here.
  - `needs_tests::a_need_at_the_fetch_line_outranks_a_habit_while_food_is_reachable`.
  - `needs_tests::the_agenda_walk_yields_to_a_shift_it_would_make_late_only_where_needs_are_disclosed`: motivated.
  - `parameters_tests::the_fetch_line_is_a_parameter_defaulting_to_the_shared_line`.
  - `fetch_tests::an_errand_fits_only_while_the_commute_stays_ahead_of_it`: the edge rewritten.
- [x] **Mutations, each caught:**

  | Mutation | Caught by |
  | --- | --- |
  | M1: the F2 gate removed | both late-and-hungry tests (rule and motivated) |
  | M2: `lead_here`'s margin dropped (estimate for lead) | the fit-edge test |
  | M3: `needs_first` ignores the obligation | `late_and_hungry_there_is_no_errand` (the food-here case) |
  | M4a: motivated agenda-walk fit removed | its agenda-walk test |
  | M4b: rule agenda-walk fit removed | the rule agenda-walk test |
  | M5: the needs gate removed from rule's agenda walk | the rule agenda-walk test (the no-needs half) |
- [x] **Town acceptance on `1660691d`** (local macOS, `--ignored`; needs_town 299 s, needs_controllers 148 s, plus a
  12-run lateness sweep; logs in `_evidence/ni-errand/c4/`):

  | Criterion | Result | Verdict |
  | --- | --- | --- |
  | **AC-Ni-1** | MT all `motivated`: longest famished 11.5 / 11.7 / 10.9 h; **every** seated person, the wanderer included, eats on 30 of 30 days in every seed (main without N-i: 704.4 h, Dev 0 days). Meals 5.15 / 5.21 / 5.18 per person per day. | **PASS** |
  | **AC-Ni-2** | MT and CT all `rule`: AC-S35-8 rows pass; longest famished 9.0 / 8.7 / 8.3 h (MT), 0.4 / 0.4 / 0.3 h (CT); every shift present, 0 late in all 6 runs. | **PASS** |
  | **AC-Ni-3** | CT `motivated` longest famished 17.6 / 17.1 / 10.0 h (main 21.9 / 23.7 / 22.2); meals 3.94–3.98 (main 2.73–2.74). | **PASS** |
  | **AC-Ni-4** | `decisions` 7/7, including `with_no_decision_list_run_prints_what_the_base_printed`. | **PASS** |
  | **AC-Ni-5** | `the_same_seed_is_the_same_town_after_a_kill` (heads 90 087 / 23 737). | **PASS** |
  | Default (non-ignored) `needs_town` and `needs_controllers` | 4/4 and 2/2. | PASS |
  | **AC-Ni-6** | All `motivated` shifts: 0 late in 5 of 6 runs; **MT seed 7: 1 late** (Alice, day 25, 101 min). | **FAIL (D-Ni-1)** |

**D-Ni-1 (material: a frozen criterion fails for a cause outside N-i; escalated).**
- MT all-`motivated` seed 7 has one late shift, and it is **pre-existing on main**.
- `origin/main @ a7559b9d` without N-i is also late once at seed 7: Alice, day 16, 56 min.
- Both traces show the same mechanism:
  - Alice wakes at 04:45 and sets out for the café at 05:00.
  - Her walk ends `stalled` in the apartments three times (05:02, 05:17, 06:02), `stopped-short by 13`.
  - Dev is asleep at `(858, 407)`, by the apartments doorway (`(350, 350)` is where Alice stands).
- `motivated` sleepers lie anywhere. `rule` moves a sleeper clear of doorways (`needs.bed_clear_of_doors_mm`,
  D-Nc2-4), and `motivated` has no such step.
- N-i only moves which day it happens. Before #682/#693 merged, the r3 prototype happened to avoid it.
- This is finding **F-Ni-4**: `motivated` sleepers block doorways. It belongs to `motivated`'s bed behaviour (S35
  N-c3), not to the errand.
- **Proposed:** AC-Ni-6 becomes "no regression against main" (N-i: 1 late / 6 runs; main: ≥ 1 late at the same seed,
  same cause). F-Ni-4 is routed to its own fix.

**Also pre-existing, recorded:** MT all-`motivated` AC-Nc3-1 sleep is 9.63 / 9.61 / 9.62 h on N-i, against 9.72 /
9.72 / 9.75 h on main. Both exceed the 9.5 h bound. AC-Ni-1 does not include it, and N-i improves it.

- [ ] **Goldens: not recorded.** By the coordinator's order they come after #601 and #683, and the coordinator is
  told before recording. Known movers:
  - `[world market-town]` in `scripts/baselines.txt`;
  - `tools/cli/tests/fixtures/posture_life/market-town-seed-7-3-days.txt`;
  - the pre-N2 `run-seed-7-days-2.txt`;
  - the trial checklist's example numbers (and its zh-CN mirror).
- **Review:** `options.rs` 590 → 687 lines (over the 500 review trigger before N-i). `commute.rs` 404 → 458.
  `paced.rs` +20. The test files `fetch_tests.rs` (802) and `needs_tests.rs` (829) pass 800: the growth is N-i's
  scenario tests; no split is proposed in this PR. No new dependency, no contract or kernel change.

### C4 review fixes — red team `_reviews/729-20261206.md` (R1, R2, S1)

- [x] **S1 (made required by the coordinator).**
  - `commute::agenda_walk` is now the one place that decides where an agenda walk goes, shared by `rule`'s agenda
    band and `motivated`'s `Agenda` choice.
  - Where `needs` is disclosed:
    - an unreached obligation in force wins first;
    - then a punctual next part elsewhere that the walk would make me late for;
    - otherwise the agenda's place.
  - Without `needs` the walk is unchanged (I-Nc-1).
  - This implements §2.1 rule 1's intent ("an obligation keeps priority"); the frozen wording is unchanged.
  - The duplicated branch in `paced.rs` and `options.rs` is gone.
- [x] **New tests:**

  | Finding | Test |
  | --- | --- |
  | R1 | `needs_tests::an_errand_that_no_longer_fits_gives_the_agenda_back` |
  | R2 | `fetch_tests::a_night_shift_across_midnight_is_in_force_and_its_start_is_fitted` (22:00–06:00: in force at 23:00 and 02:00, off at 07:00, no room at 21:30) |
  | S1 | `commute_tests::an_unreached_obligation_in_force_outranks_a_later_part` (`rule`) and `needs_tests::an_unreached_obligation_in_force_outranks_a_later_part` (`motivated`) |

- [x] **Mutants killed:**

  | Mutant | Killed by |
  | --- | --- |
  | o.M2 (`needs_first` reset made a no-op) | R1's test |
  | c.M4 (`\|\|` → `&&` across midnight) | R2's test |
  | the obligation branch removed from `agenda_walk` | both S1 tests |

- [x] **Checks:** rule-controller 111 and motivated 68 tests pass; clippy `-D warnings` is clean on both crates.
  `options.rs` 687 → 681 lines, so the `context.rs` split stays a follow-up.
- [ ] **AC-Ni-6:** re-measured on the merged tree once #733 merges. Then main is merged in (never rebased), and AC-Ni-6
  is run for seeds 1, 7 and 42.

### C5 — merge of `origin/main` @ `83d5da726` (2026-12-24, commit `807d49aab`)

- [x] **Implementation.** Four source conflicts, resolved to §2.1; no frozen rule changed.
  - `ARC-391` (#845): the walk's estimate uses the walking speed my own observation discloses, not a stride in seconds.
    §2.1's formula stays as written; `estimate` and `lead` take the speed. `motivated`'s host context keeps the pace only.
  - `ARC-392`: `rule`'s agenda walk is a band of the joint initiative roll, not an early return. The band and the
    `leave` door band both ask `agenda_walk`, because both walk to the agenda's place (rule 1).
  - `docs/MODULE_SPEC.md` now states §2.1's rules and `nearest_food`; this PR had changed the behaviour and not the
    specification.
- [x] **Test added:** `fetch_tests::the_errand_fit_counts_the_walk_at_my_own_speed` (300 mm/s against the default).
- [ ] **Deterministic validation.** Type check of `mineworld-motivated` with its tests passed on the merge. NOT RUN: both
  crates' tests, clippy, `cargo check --workspace --all-targets`, the planted mutants, the town acceptance.
- [ ] **AC-Ni-6** with #733 and the walking speed.
- [ ] **Generated reference** (`docs/reference`): `motivated`'s `fetch_from`.
- [ ] **Goldens** of §3: once, last.

### C6 — merge of `origin/main` @ `eaeb8ba07` (#915), and finding F-Ni-5 (2026-12-27, measured on `613c9d1f0`)

- [x] **AC-Ni-6, Market Town:** 90 of 90 shifts, 0 late at seeds 1, 7 and 42. The late shift of D-Ni-1 is gone; main at `38e7d13c5`
  has none at seed 7 either.
- [ ] **AC-Ni-6, Commute Town:** 120 of 120, 0 late at seeds 1 and 7. **Seed 42: 1 late, FAIL** (Cy, day 21, 3 h 31 min). Main has none.
- [x] **AC-Ni-1 PASS**, everyone eats on 30 of 30 days in Market Town. AC-Nc3-3 PASS in all six runs (longest famished 17.6 h). AC-Nc3-1's
  sleep bound fails in Market Town as on main (9.68 / 9.71 / 9.71 h against 9.5 h, #730).
- **F-Ni-5 (material, caused by this PR; not fixed, it needs an answer).** §2.1 rule 3 holds a hungry person at a food source until they buy.
  Buying is weighed by the hour, and in the evening that weight is near zero: the person neither buys nor goes home, and cannot sleep
  there.
  - Cy went to the bakery at 20:45 on day 20, stood there until 08:15, went home at 08:30, fell asleep at 08:45 and slept through 09:00.
  - Nights with no sleep in Commute Town, days 1 to 28: 5, 3 and 1 of 112 at seeds 1, 7 and 42; main 0, 0 and 0. Market Town: none.
- [x] Unit tests and clippy on `dbbd3bed6`: `mineworld-rule-controller` 128 passed, `mineworld-motivated` 81 passed, clippy clean.
- [ ] Planted mutants: 18 of 20 caught. **Survived:** `rule`'s door path ignores the obligation; `motivated`'s errand though food is
  sold here. Each needs a test.
- [ ] Tests for the two survivors are written, **NOT RUN** (not compiled either; they go into the next build):
  `commute_tests::a_door_leads_to_an_unreached_obligation_and_not_to_the_agenda` and
  `needs_tests::food_sold_where_i_stand_leaves_no_errand_unless_it_is_sold_out`. Both mutants are to be planted again with them.
- [ ] NOT RUN: the `rule` towns, `cargo check --workspace --all-targets`, goldens.
- [x] Generated reference: `fetch_from`.

**F-Ni-5, three cures measured (2026-12-27; a local prototype on `dbbd3bed6`, not committed).** All `motivated`, 30 days, seeds 1 / 7 / 42.
*Whole*: the need keeps the agenda away only while the score that `eat` and `errand` share reaches the band of `stay`. *By degree*:
the agenda's score is lowered by the weight food has now. *Bedtime*: the need gives way once sleep is an hour off (`homeward`).

| | main | frozen | whole | by degree | bedtime |
| --- | --- | --- | --- | --- | --- |
| Nights without sleep, Commute Town | 0 / 0 / 0 | 5 / 3 / 1 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| Late shifts, Commute Town | 0 / 0 / 0 | 0 / 0 / 1 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| Longest famished, Commute Town (h) | not run | 17.6 / 11.8 / 13.6 | 8.1 / 8.3 / 9.7 | 9.0 / 8.9 / 11.3 | 8.1 / 8.3 / 9.7 |
| Longest famished, Market Town (h) | not run | 15.7 / 13.9 / 11.2 | 11.5 / 14.9 / 13.1 | 16.3 / 17.7 / 13.8 | 11.4 / 9.7 / 14.1 |
| Walks per person per day, Commute Town | 33.6 / 33.8 / 33.6 | 27.0 / 27.6 / 27.4 | 31.2 / 31.2 / 31.6 | 32.6 / 32.8 / 32.6 | 27.5 / 27.4 / 27.4 |
| Walks per person per day, Market Town | 11.1 / 10.9 / 10.9 | 12.4 / 13.0 / 12.7 | 13.3 / 13.0 / 13.8 | 14.8 / 14.4 / 14.2 | 12.3 / 12.7 / 12.5 |
| Sleep per day, Market Town (h; bound 9.5, #730) | not run | 9.68 / 9.71 / 9.71 | 9.73 / 9.78 / 9.75 | 9.76 / 9.76 / 9.76 | 9.75 / 9.75 / 9.74 |

In Market Town no version loses a night or is late, and everyone eats on 30 of 30 days (main: one person never eats).
`hungry_motivated_residents_buy_and_eat_at_mealtimes` (#600) passes with each cure.

### C7 — r4: one measure for "stay" and "buy" (2026-12-29), and the merge of `origin/main`

- [ ] `score::score_all` leaves `Agenda` out only while the best `eat` or `errand` score is within `top_band` of `stay`'s. The offer of
  `Agenda` itself (`options::choices`) no longer reads the need. The scores are the ones the choice is drawn from, so the
  prototype's second computation of the weight of food is gone.
- [ ] Tests: `needs_tests::food_nobody_eats_at_this_hour_gives_the_agenda_back`; `needs_town` gates "no night without sleep" in both
  towns (F-Ni-5).

### C8 — `rule` walks only to a shop next door (r5, **PROPOSED**, 2026-12-29: the operator has not ruled; not to be merged before)

§2's row 7 fallback and §2.1 rule 6's "`rule`'s row 7 fallback" would go. `motivated`'s errand stays. Reason: AC-S35-8's meal times.
All `rule`, Market Town, 30 days, seeds 1 to 12:

| Build | Distance of meals from ATUS, mean / worst (limit 350 per mille) | Longest famished, mean / worst | Meals a day |
| --- | --- | --- | --- |
| main (`e518a3777`) | 325.5 / 348 | 6.1 h / 7.3 h | 3.90 |
| this branch | 337.1 / 356 | 3.6 h / 4.1 h | 3.86 |
| this branch without the fallback | 325.2 / 348 | 6.1 h / 7.3 h | 3.91 |
| this branch without rule 1's walk to the agenda | 337.1 / 356 | 3.6 h / 4.1 h | 3.86 |

`rule` has no meal hours, so with every shop in reach it eats when it is hungry: more at 10:00 and 16:00, less at 12:00 and at 18:00 to
19:00. What stays open: a `rule` person whose day never passes a shop finds none.

- [x] Implementation: `fetch.rs`, its tests, `MODULE_SPEC.md`. `needs_town` gates "no night without sleep" for `rule` too.
- [ ] Validation: NOT RUN (type-checked only).
- [ ] Review.
