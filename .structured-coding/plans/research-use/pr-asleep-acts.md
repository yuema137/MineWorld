# PR AA: what a person who is asleep can do, and what they count as doing

**Lifecycle:** `DRAFT r1` (2026-12-24). Not frozen, and nothing here is approved. The operator's questions are in §10.
**Base:** `origin/main` at `dc0273b48`. **Branch:** `docs/plan-asleep-acts` (this note; no code).
**Issues:** #907 (asleep at the workplace counts as present) and #908 (a person who collapsed cannot `wake`, but can walk).
**Related drafts:** #905 (what a sleeping person perceives), #906 (appointments). **Order of work:** §8.
**Proposed records:** `ARC-413` for #907 and `ARC-414` for #908, to be checked again when the code starts.

## 1. The question

Three rules about a sleeping person are missing or disagree:

| | Today | Where |
| --- | --- | --- |
| **#907** | Somebody asleep at their workplace is present for the shift, on time, and paid | `employment` compares places only (`system.rs`, `wake` and `entered_place`) |
| **#908** | Somebody who collapsed from exhaustion is refused `wake` (`Unavailable`) until the alarm, but `walk-to` or `talk` gets them up at once | `may_wake` in `systems/sleep`; choice D-PS1-5 of `pr-ps1-sleep-pressure.md`, gap G-PS-2 of `person-states.md` |
| **Found here** | A sleeper can also buy, eat, vote, give or send a message, and stays asleep while doing it. No pack that owns such an act looks at sleep, and only `arrived` and `spoke` wake somebody | read from the code; it never happened in the 15 sessions |

In this note, **collapsed** means asleep by `overcome-by-sleep`, and **asleep by choice** means by `sleep` or `sleep-until`.
Collapsing is off by default (`overcome_from_kss_tenths` has no value). It is on in the research worlds and in one test
world. So #908 changes nothing in the default towns, and #907 can.

## 2. What the recorded sessions show

`evidence/asleep-acts/asleep_acts.py` reads the 15 sessions of the v2.3 comparison. The output is beside it.

**#907.** Shifts that ended before the session did; "attended" takes the time asleep out and changes nothing else.

| | Market Town, 13 sessions | 30 people, 2 sessions |
| --- | --- | --- |
| Shifts ended | 195 | 100 |
| Recorded on time | 142 | 49 |
| of them awake at the start | 124 | 36 |
| of them asleep at the start, awake later | 14 (median 392 minutes late) | 12 (median 364 minutes late) |
| of them asleep all through the shift | 4 | 1 |
| How those asleep at the start had fallen asleep | 18 collapsed | 4 collapsed, 9 by choice |
| Fell asleep at work after the start | 0 | 5, all by choice |
| Time at work spent asleep | 93 of 910 hours (10 %) | 72 of 605 hours (12 %) |
| Wages paid for time asleep | 10 % | 12 % |

The 36 shifts of the issue also count shifts still running when a session ended.

**#908.** 92 accepted acts were chosen at a consult while asleep: 78 `walk-to`, 13 `wake` and 1 `talk`. All of them came from an `upcoming` consult, which #906 removes.

| | Market Town | 30 people |
| --- | --- | --- |
| Collapses | 93 | 11 |
| ended by the alarm | 64 | 8 |
| ended by an act of their own | 15 | 2 |
| ended by somebody speaking to them | 2 | 0 |
| still asleep when the session ended | 12 | 1 |

The 17 collapses in Market Town that ended early had lasted 281 minutes (median), with 286 still to go.

**What this means.** After #906, a model is hardly ever consulted while it sleeps, so #908 will rarely matter for model-driven
people. It still matters for a person at the keyboard, an outside agent over MCP, and any controller that acts without being
asked: they can walk out of a collapse. #907 matters more: one on-time shift in eight in Market Town was a sleeping one.

## 3. How games and life treat it

| | Somebody who collapsed | Source |
| --- | --- | --- |
| Stardew Valley | At 2 am or at −15 energy the character passes out, the day ends, and the player has no control until morning | [S1], [S2] |
| RimWorld | At 0 % rest a colonist may collapse and sleeps where they are. **The player can order them up: drafting wakes them at once** | [S3] |
| MineWorld's own plan | `person-states.md` G-PS-2: "a body overcome by sleep cannot walk or speak", in PS-4, through the health pack's `awareness` | in the repository |

[S1] stardewvalleywiki.com/Day_Cycle, [S2] stardewvalleywiki.com/Energy, [S3] rimworldwiki.com/wiki/Rest. All three are
player-written wikis, read on 2026-12-24. RimWorld's rule fits a player who commands a group from above. Here the player *is* the
person, so Stardew Valley is the closer case. I found no study to cite on how hard a collapsed person is to wake, so §5 keeps
today's rule there.

## 4. The seam

**Requirements:** `employment` does not learn what sleep is, the kernel learns nothing, and no pack that owns an act names
`sleep`.

### Does the seam of #905 serve?

Its shape does, its answer does not. #905 has presence own a catalog, `ClosesSenses`, in which `sleep` says whose senses are
closed. Presence and its callers never name `sleep`. But that answer cannot be reused for work and acts:

- It follows the parameter `perceives_while_asleep`. In a world that sets it to `true`, sleepers would be at work again.
- It has two values. #908 needs three: awake, asleep by choice, collapsed.
- It is made for readers that have facts only. Work and acts are judged inside the world, where the state can be read.

So there is a second catalog in presence, beside the first, with the same registration and the same rules (`ARC-39`,
`ARC-62`):

```rust
/// How far a person takes part in what goes on around them.
pub enum Engagement {
    /// As usual.
    Engaged,
    /// Not taking part, but able to end that by an act of their own. The refusal says why.
    Disengaged(Rejection),
    /// Not taking part, and unable to act until it ends. The refusal says why.
    Held(Rejection),
}

/// A pack that can keep a person from taking part. Pure, and `Engaged` where its state is absent.
pub trait LimitsEngagement: Send + Sync {
    fn limited_by(&self) -> SystemId;
    fn engagement(&self, world: &WorldRead<'_>, person: EntityId) -> Engagement;
    /// The kinds of fact with which the answer changes, for owners that must react.
    fn kinds(&self) -> Vec<EventTypeId>;
    /// Whom `fact` concerns, and whether they take part from then on.
    fn change(&self, fact: &EventEnvelope) -> Option<(EntityId, bool)>;
}
```

`mineworld_presence::engagement(world, person)` gives the strongest answer of all listed packs. `sleep` answers
`Disengaged` for a sleep by choice and `Held` for a collapse. With `sleep` removed, everybody is `Engaged`.

| Alternative | Verdict |
| --- | --- |
| `employment` and the owners of acts read `Asleep` | Declined: every one of them would learn what sleep is |
| `sleep` states facts for each of them ("stopped working") | Declined: `sleep` would learn what work is |
| Hosts or controllers refuse the act | Declined: a world rule outside the world, once per host |
| A kernel hook that asks every pack before any act | Declined by the requirement. It would be the smallest change (one place), so it is named here |
| Wait for the health pack's `awareness` (PS-4) | Declined as a condition: that pack is not on main. PS-4 needs the same check in the same owners, so `health` can become a second entry of this catalog |

## 5. #907: who is at work

**D1.** An employee attends their shift while they are at the workplace **and** `Engaged`. `present` in `shift-started` and
`present_since` in `Employment` take that meaning. Their schemas do not change.

**D2.** `employment` reacts to the catalog's kinds (`subscribing_to_kinds`, `ARC-62`) through `change`. For an employee on
shift who is at the workplace, "takes part" is treated like arriving and "takes part no longer" like leaving. No new state.

| Case | What happens |
| --- | --- |
| Asleep there when the shift starts, wakes later | Late from the shift's start until they wake, by the ordinary rule: grace, notice, warning, final warning |
| Asleep there all through the shift | Absent, stated at the end of the shift as today |
| Arrives awake, falls asleep during the shift | Not late. The time asleep is not worked. Leaving early has no complaint today either |
| Wakes during the shift | Working again from that second |
| Woken and collapses again | Two spans worked, one complaint at most |

**D3. Pay and goods.** Both follow the seconds worked, so time asleep earns nothing and produces nothing. No new rule.

**D4. What people perceive.** The employee gets the ordinary `late-for-shift` when they wake, so they read it awake. The
manager gets the same fact, as for any other lateness. Neither fact says "asleep": the complaint says how late, and a manager
who is in the room sees the sleeper anyway. The manager is told wherever they are, which is today's rule for every
lateness and is not changed here.

**D5. The switch.** A parameter of `configure/employment.yaml`, `attendance: engaged | place`. The default is `engaged`;
`place` is today's rule. It names no sleep.

## 6. #908: what a sleeper can do

**D6. One rule: an act needs the person.** Who asks what:

| Act | Asleep by choice | Collapsed |
| --- | --- | --- |
| `wake` | accepted, as today | refused, as today |
| `walk-to`, `move`, `talk` | accepted and wakes them, as today: getting up and doing it | **refused** |
| every other act (buy, eat, vote, give, send …) | **refused**: wake first | **refused** |

`movement` and `conversation` refuse only `Held`. The other owners refuse everything but `Engaged`. The refusal is the one in the
answer: `sleep`'s own codes `asleep` and `overcome-by-sleep`. `wake` gives `overcome-by-sleep` too, instead of the bare
`Unavailable`, so a person reads one reason for everything.

**D7. Dispatch and offer agree.** The check is one line at the start of the `validate` of each pack that owns acts: bodies,
consumption, conversation, economy, employment, governance, group-activity, item-transfer, messages, movement, notices,
posture and price-survey. All of them depend on presence already. The same function answers in their offers. A test in the
installed set walks **every** act the build provides with a collapsed person and expects the refusal, so a new pack that
forgets the line fails.

**D8. A walk in progress stops.** Today somebody who collapses while walking keeps walking, and their next `arrived` wakes
them (read from the code; it did not occur in the sessions). `movement`'s stride clock asks the same function before each
stride and ends the walk of a `Held` person where they are (`walk-ended`, `stopped`).

**D9. Others can still wake them.** Being spoken to wakes a collapsed person, as today, where `woken_by_talk` holds, and so does
a shove. They can then act, and collapse again after 15 minutes if they are still as tired (`overcome_refractory_minutes`).

**D10. No switch.** Collapsing is itself optional and off by default. A world that does not want it leaves it off.

**What a player at the keyboard sees.** The view is dimmed, and the panel says since when they sleep and when the alarm
rings, as today. After a collapse, "Wake up…" and every other act are shown as refused, with the reason "You collapsed from
exhaustion and cannot get up yet". A walking key does nothing but show that reason. A player alone in a world can fast-forward
to the alarm. In a shared world they wait, or somebody speaks to them. A player asleep by choice can walk or speak as
today. For anything else they press "Wake up…" first. An MCP agent reads the same refusals.

## 7. What changes elsewhere

| | #907 | #908 |
| --- | --- | --- |
| Saves | `employment` hears more kinds of fact, and its section has a new parameter. A world with `employment` saved before is refused by name | `sleep`'s version rises, so a world with `sleep` saved before is refused by name. No stored state changes shape |
| Offline readers | unchanged: facts keep their schemas | unchanged |
| Goldens | Those of worlds with `employment` are made again once. Shifts, wages and goods differ only where somebody slept at work. Each such line is explained in the PR | Those that contain a sleeper's offers change, because these are now shown as refused |
| Default towns | `rule` must still make 180 of 180 shifts, `motivated` at least 900 ‰ (AC-LE2-1, AC-LE2-4) | nobody collapses there |
| v2.3.1 report | **Not comparable** for shifts on time, late and absent, wages, goods and everything bought with them. Counted by the new rule, its own sessions give 124 on-time shifts instead of 142, and 36 instead of 49 | **Not comparable** for sleep lengths and shifts: 17 people got up from a collapse by an act of their own, hours before the alarm |

The recount is arithmetic on old sessions: people who lose pay or get a complaint would have acted differently.

## 8. Two PRs, in this order

One PR would touch 15 packs for two different reasons, so it is split:

1. **AA-1, #907:** the catalog in presence, `sleep`'s entry, D1 to D5 in `employment`.
2. **AA-2, #908:** D6 to D9: the check in 13 packs, the stride clock, `sleep`'s codes and their words in every client language.

AA-1 comes first: it is small, it corrects numbers we report, and AA-2 needs its catalog. Both come after #905 (same files in
presence and `sleep`) and can come before or after #906. All of them should be on main before the first arm of the next
language-model comparison, never between two arms. Saves of worlds with `sleep` and `employment` then break once per release
and not in the middle of a study.

## 9. Acceptance

| | What must hold | Mutant that must be caught |
| --- | --- | --- |
| AC-AA-1 | Asleep at work at the start, awake 40 minutes later: one `late-for-shift` with `late_by` 2,400 s at that second, and pay for the rest only | presence judged by place alone; lateness stated at the start |
| AC-AA-2 | Asleep all through: absent, no pay, no goods | a sleeper counted from the shift's start |
| AC-AA-3 | Falls asleep during the shift for an hour: no complaint, one hour less worked and paid, also across a restart in that hour | the span not closed; a second complaint on waking |
| AC-AA-4 | `attendance: place` gives today's facts byte for byte | the parameter ignored |
| AC-AA-5 | With `sleep` not installed, `employment` runs and gives today's facts. Its crate does not depend on `sleep` (`cargo tree`), and its source does not name it | a dependency added |
| AC-AA-6 | A pack in the test set that is not `sleep` can disengage a person, and `employment` obeys it | `sleep`'s kinds written into `employment` |
| AC-AA-7 | Every act the build provides is refused `overcome-by-sleep` to a collapsed person, at dispatch and in the offer alike | the line missing in one pack; the offer still open |
| AC-AA-8 | Asleep by choice: `walk-to` and `talk` are accepted and wake; `buy`, `eat` and `vote` are refused `asleep`; after `wake` they are open | `Disengaged` treated as `Held`, and the reverse |
| AC-AA-9 | Somebody who collapses while walking stops, stays asleep until the alarm, and is not woken by their own stride | the stride clock not asking |
| AC-AA-10 | Speaking to a collapsed person wakes them where `woken_by_talk` holds | the listener's side refused as well |
| AC-AA-11 | A sleep that ends in the same second as a shift starts counts as attended, in either order of the two facts | the answer read before `woke` is reduced |

Left out: a complaint for leaving early or napping; waking harder after a long time awake; the manager learning of lateness only
when they could perceive it; `awareness` from the health pack.

## 10. Questions for the operator

| | Question | Recommendation |
| --- | --- | --- |
| Q1 (#907) | Somebody asleep at their workplace now counts as at work and is paid. Should they count as at work only while awake? They would be late until they wake, and time asleep would not be paid. In the last report this concerns 31 of 191 on-time shifts, and 10 to 12 % of the wages. | **Yes.** It is what the shift means, and our punctuality numbers become honest |
| Q2 (#907) | Somebody who comes on time and then falls asleep at work: no pay for that time, but no complaint? | **Yes.** Going home early brings no complaint today either. A rule about sleeping on the job can come later, as a rule people can vote on |
| Q3 (#908) | Somebody who collapsed from exhaustion cannot get up before their alarm, but today they can simply walk away. Should they be unable to do anything until they wake? A player would have to wait or fast-forward. This only concerns worlds that turn collapsing on. It changes an earlier decision. | **Yes.** Otherwise the collapse has no effect on anybody who tries to walk |
| Q4 (#908) | Should speaking to them, or pushing them, still wake them? | **Yes,** as today. That is how people are woken, and they collapse again if they are still too tired |
| Q5 (new) | Somebody who went to sleep normally can today buy, eat or vote without waking up. Should they have to wake first? Walking and speaking would still wake them by themselves. | **Yes.** Nobody shops in their sleep, and the check costs nothing extra in the second PR |

## 11. Ledger

| Item | Implementation | Validation | Logic review |
| --- | --- | --- | --- |
| Count (`asleep_acts.py`) | [x] | [x] run over the 15 sessions, output committed; the time at work rebuilt from the facts agrees with every recorded shift | [ ] red team |
| AA-1 (#907) | [ ] | [ ] | [ ] |
| AA-2 (#908) | [ ] | [ ] | [ ] |
