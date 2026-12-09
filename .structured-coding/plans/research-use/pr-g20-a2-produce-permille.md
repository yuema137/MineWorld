# PR G20-A2 — `employment`'s `produce_permille` (a mechanism for T5)

**Lifecycle.** `DRAFT PR design` under [`design-g20-mid-run-interventions.md`](design-g20-mid-run-interventions.md)
(DESIGN FROZEN, operator 2026-12-09, Q-G20-1b: approved, **under T5, not T6**). It needs its own freeze before
implementation. **Implemented by the GOV-a lane.**
**Base.** `origin/main @ 0d446145b`.
**Author.** Delegated Claude subagent, lane `exp-social-1`.

---

## 1. Outcome

An employer's output per shift can be scaled by configuration, also while a Provision is in force:

```yaml
# configure/employment.yaml
parameters:
  - { while: short-shifts, place: cafe, produce_permille: 500 }
```

T5 (scarcity and inequality) can then cut a shop's supply mid-run. That makes contention for food a manipulated
variable rather than a population side effect.

## 2. Change

- **New parameter** in employment's section: `produce_permille: u32 = 1000, 0 ..= 2000`, looked up with actor =
  employee and place = workplace, at the instant of `shift-ended`.
- **Computation.** At shift end, employment already computes each `produces` count prorated by time present. It then
  multiplies by `produce_permille / 1000` (integer arithmetic, rounded down). A kind whose result is 0 states no
  `items-produced` line, as today for a prorated 0.
- **Ownership (design N1).** `employment` only computes the count. The items are stated as `inventory`'s
  `items-produced` fact (through `produce`, ARC-26), and `inventory` owns the employer's stock. No other pack's
  state is written by employment.
- **Conditions.** `employment` already answers Provisions (`while:` on parameter entries, GOV-a), so no new
  machinery is needed.
- **No version bump; behaviour is unchanged unless the parameter is set** (GOV-a lane audit, 2026-12-09):
  - Adding the parameter changes employment's configured-section bytes only in worlds that configure employment.
  - Employment's `SystemVersion` is **not** bumped, so no shipped baseline moves.

## 3. Acceptance

1. **Default identity.** Worlds that do not set `produce_permille` produce byte-identical fact logs, and every
   shipped baseline is unchanged.
2. **Static.** With `{ place: cafe, produce_permille: 500 }`, the café's `items-produced` per full shift is half
   (rounded down) of the unscaled count, and the store's is unchanged.
3. **Conditional.** With `{ while: short-shifts, place: cafe, produce_permille: 500 }` and the Provision enacted on
   day 2, output halves from the first shift ending after enactment, and is unchanged before.
4. **Bounds.** 2 001, or a negative value, is refused at load with line and column. 0 gives no production.
5. **Replay.** Byte for byte.

## 4. Commit plan

- **C1.** The parameter, the computation and the bounds tests.
- **C2.** Acceptance tests 1–5, the docs (`employment` section reference), and the T5 note in
  `research-plan-social-sim.md`.

## 5. Not in scope

- Price responses to scarcity (economy).
- Price-aware buyers (G-11).
- Any T6 use (ruling: T5 only).
