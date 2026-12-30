# PR: somebody shoved awake is recorded as shoved, not as having acted (#957)

## DESIGN FROZEN (operator approved 2026-12-29, item 31)

The operator's words, about every item of the progress page: "全部同意", and "方向基本都同意，但是要注意generic 不要hardcode".
Approved as recommended: a reason of its own for being shoved awake; saves are refused once; somebody shoved who cannot move
wakes as well.
**Earlier rulings this changes:** the table of waking reasons in [`ARC-283`](../../../docs/decisions/ARC-283.md) and finding F-Na-4
in [`pr-s35-na-sleep.md`](../mvp0/pr-s35-na-sleep.md), which count a shove as the sleeper's own arrival (`acted`).

**Issue:** #957. **Owner:** `sleep`. **Audit base:** `origin/main` at `a3cf69248`.
**Binding:** `ARC-28` (a pack decodes another's fact through its published type), `ARC-35` check 2, `ARC-330` R4, `BD-7`,
`ENGINEERING_RULES.md` §23.
**Lands:** in the one save window, with `sleep` at version 5 for all changes of that window. Code: draft PR #1227, written before
this document on the coordinator's order; it is reviewed against this text.

---

## 1. The cause

A shove moves the sleeper by an `arrived` whose own person is the sleeper. `sleep` reads that as "the sleeper acted" and states
`woke` with `acted`. How long they slept is right; the reason is false. And a shove against somebody who cannot move, because a wall
is behind them, states no `arrived`, so the sleeper sleeps on.

No shove happened in the paid sessions, so no recorded result is touched.

## 2. The change

| Trigger | `reason` | Today |
| --- | --- | --- |
| `person-shoved` names the sleeper as the person shoved, moved or not | `shoved` | `acted`, or no waking |
| the sleeper's own `arrived` or `spoke` | `acted` | the same |
| an `arrived` of somebody else that moves the sleeper aside | none, they sleep on | the same |

- **Wire.** `woke.reason` gains the value `shoved`, last in the list. No field is added, in the fact, the record or the section.
- **Words.** The sleeper reads "Somebody shoved me and I woke after 2 h of sleep." Who it was, `person-shoved` says, as it does today
  to everybody in the place.
- **Order.** Facts are reduced generation by generation (`BD-7`), and the `arrived` of the person shoved stands in the same
  generation as `person-shoved`, after it. So `sleep` ends the sleep at `person-shoved` itself and states one `woke`; the `arrived`
  finds nobody asleep. Without this there would be two.
- **Where the type lives.** `person-shoved` is a type of `bodies`, which links a market pack; the rule controller links `sleep` and may
  not reach one (`ARC-35` check 2). The type moves into a vocabulary crate of `bodies`, `mineworld-bodies-facts`, as
  `mineworld-needs-facts` does it. Its bytes, its owner and the version of `bodies` stay as they are.
- **No dependency.** `sleep` hears the fact and does not require `bodies`. A world without `bodies` has no shoves and changes nothing.

**Declined.**

| Way | Reason |
| --- | --- |
| Read the shover from the `arrived`, as a second participant | `bodies` and `movement` read that mark as giving way (`ARC-330` R4) and would state and plan other things. It would also miss a shove that moves nobody |
| A general reason `moved` | false for the shove that moves nobody |
| `sleep` links `bodies` | the rule controller would reach a market pack |

## 3. Not in this design

- Whether a shove is offered at all against somebody asleep, and whether `rule` draws such an act by chance. #957 stays open for it.
- Another pack that moves a sleeper by an `arrived` of their own, without a shove: the reason stays `acted`, today's rule. No pack
  does it today. The one that first does says which reason is right.

## 4. Acceptance

| Id | Criterion |
| --- | --- |
| AC-SA-1 | A sleeper shoved out of place: one `woke`, `shoved`, with the hours slept; not asleep afterwards; the sleep's Process has ended |
| AC-SA-2 | The same with a wall behind them, where no `arrived` is stated |
| AC-SA-3 | A sleeper moved aside by a passer-by sleeps on; one who walks or speaks wakes with `acted` |
| AC-SA-4 | After stop and resume the record is the same; a save written before is refused by name |
| AC-SA-5 | The rule controller reaches no market pack |

Planted mistakes that must fail, each in a test that passes without it: the shove does not wake; it wakes only who moved; the reason stays `acted`; `woke` stated twice; the
Process is left running; the shover wakes in place of the person shoved.

**Which records move.** Those that print the version of `sleep`, and runs in which a sleeper is shoved. Baselines and the stored saves
are recorded once in the window, by the lane that leads it.

## 5. Generic: the condition of the approval, point by point

| | |
| --- | --- |
| 1. Names | none: the rule names an act and no person, place or world |
| 2. Numbers | none |
| 3. Kinds | the rule is told in a fact of `bodies`, for every sleeper and every place |
| 4. Data | none |
| 5. Proof | the tests run in a town of their own, none of the bundled ones |
| 6. No abstraction | one value in a list; no general "who woke me" |
| 7. Changed by the condition | nothing |

## 6. Ledger

| Id | Step | Implementation | Validation | Review |
| --- | --- | --- | --- | --- |
| C1 | `mineworld-bodies-facts` | [x] draft #1227 | [ ] | [ ] |
| C2 | `sleep` hears it; `shoved`; words; `ARC-283` note | [x] draft #1227 | [ ] | [ ] |
| C3 | baselines and stored saves | N/A here: the save window records them once | | |
