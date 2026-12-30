# PR AA: what a person who is asleep can do, and what they count as doing

**Lifecycle:** `DESIGN FROZEN (operator approved 2026-12-29, item 10)`, relayed by the coordinator. The operator's words, in this order:
"全部同意" ("agree to all"), and, about the page that asks these questions with their recommendations, "方向基本都同意，但是要注意generic 不要hardcode"
("I agree with practically all the directions, but take care that it is generic, do not hardcode"). Every question below is therefore answered as
recommended, under one condition: no name of a person, place or world in the code, and every number that a world could want different is a named
setting with a default, a unit and a source. Scope, invariants and acceptance are frozen; progress and evidence stay writable.
**Earlier rulings changed:** D-PS1-5 of `pr-ps1-sleep-pressure.md` (a collapse refuses `wake` alone) now refuses every act; `ARC-396` item 2 (a refusal
is worded by the pack that provides the act) gets the exception of §4.2.
**r4 (2026-12-29):** the employee is also told the money they lost (D3), as the approved question says; the acts that get a sleeper up are a setting (D6), which r3 had as a list in the code; AC-AA-18 proves
the rules in a composition of its own. r3 (2026-12-24) took in the red team's six corrections and its four of the re-read.
**New public contract:** `Restrains`, declared by `System::restraint`, and the read `World::restrained`, in the kernel
(§4.2, Q5). It is frozen with this design or not at all.
**Base:** `origin/main` at `dc0273b48`. **Branch:** `docs/plan-asleep-acts` (this note; no code).
**Issues:** #907 (asleep at the workplace counts as present) and #908 (a person who collapsed cannot `wake`, but can walk).
**Related drafts:** #905 (what a sleeping person perceives), #906 (appointments). **Order of work:** §8.
**Proposed records:** `ARC-413` for #907 and `ARC-414` for #908, to be checked again when the code starts.

## 1. The question

The rules about a sleeping person are missing or disagree:

| | Today | Where |
| --- | --- | --- |
| **#907** | Somebody asleep at their workplace is present for the shift, on time, and paid | `employment` compares places only (`system.rs`, `wake` and `entered_place`) |
| **#908** | Somebody who collapsed from exhaustion is refused `wake` (`Unavailable`) until the alarm, but `walk-to` or `talk` gets them up at once | `may_wake` in `systems/sleep`; choice D-PS1-5 of `pr-ps1-sleep-pressure.md`, gap G-PS-2 of `person-states.md` |
| **Found here** | A sleeper can also buy, eat, vote, give or send a message, and stays asleep while doing it. No pack that owns such an act looks at sleep, and only `arrived` and `spoke` wake somebody | read from the code, by the author and the red team; it never happened in the 15 sessions |
| **Found here** | Somebody who collapses, or chooses `sleep`, while walking walks on, and their own next stride wakes them | read from the code, as above; it did not occur in the sessions |

In this note, **collapsed** means asleep by `overcome-by-sleep`, and **asleep by choice** means by `sleep` or `sleep-until`.
Collapsing is off by default (`overcome_from_kss_tenths` has no value). It is on in the research worlds and in one test
world. So the refusal of #908 changes nothing in the default towns. #907 and the two findings can.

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

**#908.** 92 accepted acts were chosen at a consult while asleep: 78 `walk-to`, 13 `wake` and 1 `talk`. All of them came
from an `upcoming` consult, which #906 removes.

| | Market Town | 30 people |
| --- | --- | --- |
| Collapses | 93 | 11 |
| ended by the alarm | 64 | 8 |
| ended by an act of their own | 15 | 2 |
| ended by somebody speaking to them | 2 | 0 |
| still asleep when the session ended | 12 | 1 |

The 17 collapses in Market Town that ended early had lasted 281 minutes (median), with 286 still to go.

**What this means.** After #906, a model is hardly ever consulted while it sleeps, so #908 will rarely matter for
model-driven people. It still matters for a person at the keyboard, an outside agent over MCP, and any controller that acts
without being asked: they can walk out of a collapse. #907 matters more: one on-time shift in eight in Market Town was a
sleeping one.

## 3. How games and life treat it

| | Somebody who collapsed | Source |
| --- | --- | --- |
| Stardew Valley | At 2 am or at −15 energy the character passes out, the day ends, and the player has no control until morning | [S1], [S2] |
| RimWorld | At 0 % rest a colonist may collapse and sleeps where they are. **The player can order them up: drafting wakes them at once** | [S3] |
| MineWorld's own plan | `person-states.md` G-PS-2: "a body overcome by sleep cannot walk or speak", in PS-4, through the health pack's `awareness` | in the repository |

[S1] stardewvalleywiki.com/Day_Cycle, [S2] stardewvalleywiki.com/Energy, [S3] rimworldwiki.com/wiki/Rest. All three are
player-written wikis, read on 2026-12-24. RimWorld's rule fits a player who commands a group from above. Here the player
*is* the person, so Stardew Valley is the closer case. I found no study to cite on how hard a collapsed person is to wake,
so D8 keeps today's rule there.

## 4. Two seams

**Requirements:** `employment` does not learn what sleep is, no pack that owns an act names `sleep`, and the kernel learns
nothing about sleep.

There are two questions, and they belong to two owners. *Does this person take part in what goes on here?* is about being at
a place, so it is presence's. *May this person make this request?* is about every act, also a message or a vote that has no
place, so it is dispatch's.

### 4.1 Taking part: one contract with #905

#905 gives presence a catalog in which a pack says whose senses are closed. The same shape answers our question: who is
closed now, what a fact changes, one registration. So there is **one trait with two answers**, and not a second catalog:

```rust
/// What a pack may close for a person for a while.
pub enum Closed {
    /// They learn only facts they take part in (#905).
    Senses,
    /// They do not take part in what goes on where they are: work, walking.
    TakingPart,
}

/// A pack that closes something for people. Pure: its answers depend on the arguments alone.
pub trait ClosesPeople: Send + Sync {
    fn closed_by(&self) -> SystemId;
    /// What the pack has closed in `world` now, and why.
    fn closed_in(&self, world: &WorldRead<'_>) -> Vec<(EntityId, Closed, RejectionCode)>;
    /// What `fact` closes or opens. Usually nothing.
    fn change(&self, fact: &EventEnvelope) -> Vec<ClosedChange>;
    /// The kinds of fact for which `change` can answer, for a System that must react (`ARC-62`).
    fn kinds(&self) -> Vec<EventTypeId>;
    /// The words for one of the pack's reasons, as the person would say them: "I was asleep".
    fn words(&self, reason: &RejectionCode) -> Option<&'static str>;
}
```

- The two answers stay separate. `sleep` closes `TakingPart` for every sleep. It closes `Senses` only where
  `perceives_while_asleep` is false. So a world in which sleepers hear does not put them to work.
- `mineworld_presence::takes_part(world, person)` returns yes, or no with the reasons. Nothing closed means yes. With
  `sleep` removed, everybody takes part.
- The three-valued answer of r1 is gone: whether a sleeper can get up matters only to acts, so it belongs to §4.2.

**What changes in #905.** That design was approved the same day (item 9) and is written with this trait from its first commit. `kinds` and `words` are added by
AA-1, their first reader:

| #905 | becomes |
| --- | --- |
| D3: trait `ClosesSenses`, `closed_in` gives people, `SensesChange::{Closed, Opened}(person)` | the trait above. `Whereabouts` keeps (pack, person, what) and uses `Senses` only |
| `sleep`'s entry answers with `senses_closed` | the same, and `TakingPart` for every `alarm-set` and `woke` |
| D12's condition: a fact that a reader judges must not itself open or close senses | the same words for both answers |
| `ARC-408` | names both answers. Its default, its parameter, D1, D2, D4 to D9 and all its tests stay as they are |

The trait is in no save, so adding the two methods costs no migration.

### 4.2 Acts: a System may refuse an actor's act

**A new public kernel contract:** one trait, one declaration, one read.

```rust
/// A System that may refuse a person's act, whoever provides the act.
pub trait Restrains {
    /// Whether `actor` may make an act of this type now. A refusal names a code of this System's own.
    fn restrains(&self, world: &WorldRead<'_>, actor: EntityId, action: &ActionTypeId) -> Result<(), Rejection>;
}

// in `System`: the only declaration. Read at installation, as `own_will` is.
fn restraint(&self) -> Option<&dyn Restrains> { None }

// in `World`: the one read. The first refusing System, in registration order, and its reason.
pub fn restrained(&self, actor: EntityId, action: &ActionTypeId) -> Option<(SystemId, Rejection)>;
```

- **One declaration.** Returning the trait is the declaration. There is no second flag that could be forgotten or say
  something else. It is kept beside the `SystemDeclaration` and not in it, as `own_will` is (`ARC-407`), so it is not written
  into a save. The world's composition report names every System that restrains.
- **One read, three users.** Dispatch asks it after it has found the provider and before the provider's `validate`. Presence
  asks it for the offers it lists, before the owner's own refusal, once per type of act in an observation. The words of the
  refusal come from the System that it names. So there is one order and one answer.
- **Who words it.** The refusing System supplies the words, in the answer and in the offer, for every act. Today `ARC-396`
  item 2 sends a refusal to the pack that *provides* the act. `economy` would then be asked to word `overcome-by-sleep`,
  which it does not know, and a person would read nothing. AA-2 amends that item: a refusal by restraint is worded by the
  pack that restrains.

**What a restraining System must keep to:**

- **It ends without an act of that person.** Whatever it refuses must end by a Process with an end, or by a fact that
  somebody else can cause. The kernel cannot prove this, so the contract demands it, and each restraining pack tests it with
  **every** act refused, also across a restart. For `sleep`, every sleep ends by its alarm. Because each System keeps to it
  alone, two Systems that refuse each other's ways out still both end.
- **It says why,** with a code of its own, never a bare `Unavailable`.
- **It raises its `VERSION`** when it begins, stops or changes what it restrains, because no save shows that.

**Limits.** It can only refuse. It sees the actor and the type of the act, not the payload and not the target: what may be
done *to* somebody is the question of the pack that provides the act. With several refusals the first in registration order
is given; that order is part of the composition, so the answer is the same in every run. A disabled System is not asked. It
has no effect on facts that a System states itself, such as a wage.

| Way | For | Against |
| --- | --- | --- |
| **A. `Restrains` in the kernel** (chosen) | One place. It holds for every act, also from a pack outside this repository that has never heard of it (`MODULE_SPEC.md` §3.2 supports such packs). Offer and dispatch cannot disagree. `sleep` alone holds the table of D6 | A new public kernel contract, to be frozen with this design |
| B. One line in the `validate` and the offers of 13 packs, asking presence (r1) | No kernel change | Thirteen owners edited for one capability. A pack that forgets the line lets a collapsed person act, and nobody notices. Our test can walk only the acts of this build. Presence would answer for messages and votes, which have no place |
| C. A catalog in presence that dispatch does not know | No kernel change | Presence can grey out the offers, but it is not asked at dispatch. A client or an agent that sends the act anyway is let through |
| D. The packs or the hosts read `Asleep` | none | Everybody learns what sleep is, or the rule lives outside the world |

What the kernel learns is *a System may refuse an actor's act, and says why*. Dispatch and permission are already its
business. It does not learn why anybody is refused. `health` can use the same trait for its `awareness` (PS-4 of
`person-states.md`).

## 5. #907: who is at work

**D1.** An employee attends their shift while they are at the workplace **and** take part. `present` in `shift-started` and
`present_since` in `Employment` take that meaning.

**D2.** `employment` hears the catalog's kinds (`subscribing_to_kinds`, `ARC-62`) and reads `change`. For an employee on
shift who is at the workplace, taking part again is treated like arriving, and no longer taking part like leaving.

| Case | What happens |
| --- | --- |
| Asleep there when the shift starts, wakes later | Late from the shift's start until they wake, by the ordinary rule: grace, notice, warning, final warning |
| Asleep there all through the shift | Absent, stated at the end of the shift as today |
| Arrives awake, falls asleep during the shift | Not late. The time asleep is not worked. Leaving early has no complaint today either |
| Wakes during the shift | Working again from that second |
| Woken and falls asleep again | Two spans worked, one complaint at most |

**D3. Pay and goods.** Both follow the seconds worked, so time asleep earns nothing and produces nothing. **The person is
told why.** `wage-due` gives only an amount, so the explanation is in `shift-ended`, which is stated in the same second:

- `shift-ended` gains `unpaid`: the total of seconds at the workplace that did not count, stated once, and the list of
  reasons. If two packs close the same person at once, no second is counted twice. `Employment` keeps the running count for
  the shift in progress.
- `shift-ended` also gains `unpaid_amount`, the money they would have been paid for that time: the wage for the time worked and the time unpaid together,
  less the wage for the time worked, by the function that makes `wage-due` (`wage_for`). So the two amounts always add up to the wage of the whole time.
  An employer without a wage leaves it out, and the words of the money with it.
- `shift-started` gains the reason when the employee is at the workplace and does not take part.
- `employment` takes the words from the catalog (`words`), so it names no sleep. A code that no installed pack can word is
  shown as "for another reason".
- All new fields are left out when there is nothing to say. The schema versions of both facts rise from 1 to 2. Facts from
  before are read and worded as today.

| Sentence | Today, for somebody asleep at work | From now on |
| --- | --- | --- |
| `shift-started`, to them | "My shift at the café began; I was not there." | "My shift at the café began; I was there but did not work: I was asleep." |
| `shift-ended`, some work done | "… ended; I was there for 2 h of it." | "… ended; I worked 2 h of it. I was there for another 3 h, which is not paid, 36.00 less: I was asleep." |
| `shift-ended`, no work done | "… ended; I was not there." | "… ended; I did not work any of it. I was there for 5 h, which is not paid, 60.00 less: I was asleep." |
| `late-for-shift`, absent, to them | "I did not come to my shift at the café on …" | "I did not work my shift at the café on …" |
| `late-for-shift`, absent, to the manager | "Bob did not come to their shift at the café on …" | "Bob did not work their shift at the café on …" |

The money is worded as an amount of the world's own currency, like every other amount.

The last two are used for every absence. They are true in both cases, and they do not tell a manager something about sleep
that they may not have seen. The clients' word lists change with them. The model seat words a lateness itself:
`complaint_line` in `controller/triggers.py` says "did not come to" too. It changes in the same commit, or a sleeper would
read both sentences.

**D4. When it is perceived.** Somebody who wakes during the shift gets their `late-for-shift` at that moment, awake. **An
absence is stated at the end of the shift, when they may still be asleep.** It is addressed to them, so #905 lets it
through, and a model-driven person is then consulted while asleep (`complaint`, one of the kinds that #905 accepts by name).
After AA-2 somebody who collapsed cannot act on it before they wake (D6). They still know of it then. The manager gets the
same complaint, wherever they are. That is today's rule for every lateness and is not changed here.

**D5. The switch.** A parameter of `configure/employment.yaml`, `attendance: engaged | place`. The default is `engaged`;
`place` is today's rule, for comparison with old runs. It names no sleep.

## 6. #908: what a sleeper can do

**D6. `sleep` declares a restraint, and it alone holds this table:**

| Act | Asleep by choice | Collapsed |
| --- | --- | --- |
| `wake` | allowed | refused, `overcome-by-sleep` |
| `walk-to`, `move`, `talk` | allowed, and wakes them: getting up and doing it | refused, `overcome-by-sleep` |
| every other act, known or not | refused, `asleep`: wake first | refused, `overcome-by-sleep` |

- **The acts that get a sleeper up are a setting of `sleep`,** in `configure/sleep.yaml`, for everybody or scoped as its other parameters are:

  ```yaml
  parameters:
    - { gets_up_by: [walk-to, move, talk] }   # default. Kinds of act that a sleeper by choice may make, and that wake them
  ```

  A world with another way of moving adds its kind there and touches no code. An entry that is no kind of act, or that stands there twice, is refused by
  name. A list that a world writes replaces the default. The same list holds for every controller, for a player and for an outside agent, so nobody gets up
  by an act that another may not use (E-8).
- **How `sleep` learns that they got up.** From facts: `walk-started`, `spoke`, and presence's `arrived`, which every pack that puts a person somewhere
  states, also one that `sleep` has never heard of. So a new way of moving wakes its sleeper when it first puts them somewhere, without an edit.
  **Limit, stated beside the setting:** an act that says nothing and moves nobody is done asleep if a world lists it. It belongs on no list.
- An act that is not listed is refused `asleep`, with the reason, and is open after `wake`. So a pack nobody told `sleep` about still works.
- *Not built:* that a pack declares by itself that its act gets a person up. It would be one more public contract; #1223 keeps that thought, for this list and
  for the like one of #1065.
- This also closes a gap in `end-conversation`: a farewell without words states no `spoke`, so today a sleeper can take
  leave and stay asleep.
- `may_wake` loses its own check for a collapse. The reason a person reads is one and the same for every act.

**D7. Walking and sleep.** Two repairs, by one rule: nobody walks who does not take part.

- `movement`'s stride clock asks `takes_part` before each stride. If the answer is no, the walk ends where the person is
  (`walk-ended`, `stopped`). This covers a collapse during a walk, and also somebody who chooses `sleep` while walking:
  today their own next stride wakes both within about a second.
- `sleep` wakes a person also on their own `walk-started`, not only on `arrived`. Otherwise the stride clock would end the
  walk of a sleeper who gets up by `walk-to` before the first stride. `sleep` takes the type of that fact from `movement`'s
  crate, as it does with `spoke` (`ARC-28`). `movement` still knows nothing of sleep.

**D8. Others can still wake them.** Being spoken to wakes a collapsed person, as today, where `woken_by_talk` holds, and so
does a shove: those are acts of somebody else. They can then act, and collapse again after 15 minutes if they are still as
tired (`overcome_refractory_minutes`).

**D9. No switch for the refusal.** Collapsing is itself optional and off by default.

### The player at the keyboard

**D10. Skipping comes first.** Today a player who collapses could not skip the time. The fast-forward starts only after the
player's own accepted `sleep-until` (`STARTS` in `clients/shared/host/advance.gd`), and a collapse is not a request. The
server's side is ready: its `sleep` adapter asks only that the person is asleep. So AA-2 begins with a button **"Skip to
when I wake"** in the asleep panel of the 2D client and in the needs display and World tab of the 3D client. It is shown
whenever the player is asleep and no advance runs, so also after an ordinary `sleep`. It is its own commit, with tests,
before the refusal of D6.

| Where they play | What they can do after a collapse |
| --- | --- |
| Alone: a world started with `--solo`, by a client that holds the admin token | Press "Skip to when I wake", or wait |
| Alone without `--solo`, by a client that holds the token | The skip is refused (`not_solo`). The World tab can run time up to 24 times faster |
| Without the token | Nothing can be sped up: the World tab's speed control needs it too. As on a shared server |
| **A shared server** | The skip is refused (`not_solo`), because time is the same for everybody. They wait, are woken by somebody who speaks to them or pushes them, or leave the seat and come back later |

**The wait on a shared server is long.** At the default `time_scale: 1`, a world hour is a real hour. The 17 interrupted
collapses in Market Town were set to last about nine and a half hours (the sum of the two medians of §2). A shared world
that turns collapsing on should know this. `MODULE_SPEC.md` says it beside `overcome_from_kss_tenths`.

**What they see.** The view is dimmed and the panel says since when they sleep and when the alarm rings, as today. Every act
is shown as refused, with the reason "You collapsed from exhaustion and cannot get up yet". Both clients move the player's
figure before the server answers. From now on they read the refused `move` offer and do not start: a walking key shows the
reason and nothing moves. A player asleep by choice can walk or speak, which gets them up; for anything else they press
"Wake up…" first. An MCP agent reads the same refusals.

## 7. What changes elsewhere

| | #907 | #908 |
| --- | --- | --- |
| Contracts | presence's trait of #905 has a second answer; `shift-started` and `shift-ended` are version 2 | **`Restrains`, `System::restraint` and `World::restrained`, new and public in the kernel**; `ARC-396` item 2 amended |
| Saves | A world with `employment` saved before is refused by name: it hears more kinds of fact, `Employment` keeps the unpaid time, and its section has a new parameter. **Its list of kinds comes from the build's catalog, so a later `health` entry breaks its saves once more** | `sleep`'s version rises and its section gains `gets_up_by`, so a world with `sleep` saved before is refused by name. The packs that own acts keep their versions |
| Offline readers | old facts are read as before | unchanged |
| Goldens | those of worlds with `employment` are made again once. Shifts, wages and goods differ only where somebody slept at work, and each such line is explained in the PR | those that contain a sleeper's offers, because these are now shown as refused, and those in which somebody goes to sleep while walking |
| Default towns | `rule` must still make 180 of 180 shifts, `motivated` at least 900 ‰ (AC-LE2-1, AC-LE2-4) | nobody collapses there. People asleep by choice may no longer buy, eat or vote before they wake |
| v2.3.1 report | **not comparable** for shifts on time, late and absent, wages, goods and everything bought with them. Counted by the new rule, its own sessions give 124 on-time shifts instead of 142, and 36 instead of 49 | **not comparable** for sleep lengths and shifts: 17 people got up from a collapse by an act of their own, hours before the alarm |

The recount is arithmetic on old sessions: people who lose pay or get a complaint would have acted differently.

## 8. Two PRs, in this order

**AA-1, #907**

1. Presence: the second answer (§4.1), and `sleep`'s entry. No output changes.
2. `employment`: D1, D2, D5.
3. `employment`: D3, with the words and the clients' word lists. Goldens, `ARC-413`, specifications.

**AA-2, #908**

1. **One failing test for each of the two bugs found by reading:** a sleeper buys and stays asleep; somebody who collapses
   while walking walks on and is awake a second later. If one of them does not fail, the design is corrected before anything
   else.
2. "Skip to when I wake" in both clients (D10).
3. Kernel, presence and the SDK's `Wordings`: `Restrains`, `World::restrained`, dispatch, offers, the words, the composition
   report. No System declares it yet, so no output changes.
4. `sleep`: D6 and waking on `walk-started`. `movement`: the stride clock (D7).
5. Clients: the refused `move`, the two reasons in every language. Goldens, `ARC-414`, the amendment of `ARC-396`,
   `CORE_CONCEPTS.md` §§12 and 13, `MODULE_SPEC.md`.

AA-1 comes first: it corrects numbers we report, and the stride clock needs `takes_part`. Both come after #905, and before
or after
#906. Both parts of this design refuse older saves. They are finished and reviewed on their own and land in the one save window, with the other changes of that
kind. A paid comparison runs on a pinned copy of the program, so no arm of it can meet them.

## 9. Acceptance

| | What must hold | Mutant that must be caught |
| --- | --- | --- |
| AC-AA-1 | Asleep at work at the start, awake 40 minutes later, `grace_minutes: 0`: one `late-for-shift` with `late_by` 2,400 s at that second, and pay for the rest only | presence judged by place alone; lateness stated at the start |
| AC-AA-2 | Asleep all through: absent at the shift's end, no pay, no goods | a sleeper counted from the shift's start |
| AC-AA-3 | Falls asleep during the shift for an hour: no complaint, one hour less worked and paid, also across a restart in that hour | the span not closed; a second complaint on waking |
| AC-AA-4 | In that case the employee's next prompt gives the time worked, the hour not paid, and that they were asleep. The sentences of D3 are pinned word for word, for them and for the manager | the reason dropped; the old sentence "I was not there" |
| AC-AA-5 | `attendance: place` gives today's facts, apart from the schema number of the two facts | the parameter ignored |
| AC-AA-6 | Without `sleep`, `employment` runs and gives today's facts. Its crate does not depend on `sleep` (`cargo tree`), and its source does not name it | a dependency added |
| AC-AA-7 | A test pack that is not `sleep` closes `TakingPart` with its own reason and words. `employment` obeys it and uses its words | `sleep`'s kinds or words written into `employment` |
| AC-AA-8 | `perceives_while_asleep: true`: a sleeper hears, and is still not at work | the two answers mixed up |
| AC-AA-9 | A collapsed person is refused every act this build provides, **and an act of a pack outside this repository**, with one reason, at dispatch and in the offer alike | the method not asked in the offer; not asked at dispatch |
| AC-AA-10 | A test System that is not `sleep` restrains one act of one person: refused, with its reason; others are not affected; a disabled System is not asked | the kernel asks only the first System; asks disabled ones |
| AC-AA-11 | Asleep by choice: `walk-to` and `talk` are allowed and wake; `buy`, `eat`, `vote` and a farewell without words are refused `asleep`; after `wake` they are open. `move` too is tested by itself: allowed, and awake afterwards | an unknown act allowed; one of the three missing; a double or malformed entry of `gets_up_by` accepted |
| AC-AA-12 | The worded reason of a refused `buy`, and of a refused act of an outside pack, is the sentence of `sleep`, in the answer and in the offer | the words asked of the pack that provides the act |
| AC-AA-13 | With every act refused, a collapse still ends at its alarm, also when the world is restarted in between. No refusal of `sleep` is a bare `Unavailable` | the alarm not set; the code left out |
| AC-AA-14 | Collapses while walking, or chooses `sleep` while walking: stops, sleeps until the alarm. A sleeper who chooses `walk-to` wakes and arrives | the stride clock not asking; `walk-started` not heard |
| AC-AA-15 | Speaking to a collapsed person wakes them where `woken_by_talk` holds; so does a shove | the restraint applied to the other person's act |
| AC-AA-16 | A sleep that ends in the same second as a shift starts counts as attended, in either order of the two facts | the answer read before `woke` is reduced |
| AC-AA-17 | Both clients, against a real server: after a collapse the button starts an advance that ends `woke`; without `--solo` it shows why not; a walking key moves nothing and shows the reason | the figure walks before the answer |

| AC-AA-18 | A composition of the test's own, no bundled world, with its own people, workplace and shift hours, another wage and other values than the defaults (`grace_minutes`, `overcome_from_kss_tenths`): AC-AA-1, AC-AA-3, AC-AA-4 and AC-AA-9 hold there, and `unpaid_amount` follows that wage. A test pack brings its own way of moving, which `sleep` does not know: refused `asleep` by default; with its kind in `gets_up_by` it is allowed and the person is awake once it has moved them; with a list that leaves out `walk-to`, `walk-to` is refused | a wage, an hour, a name, a level or a kind of act written into the code |
| AC-AA-19 | `unpaid_amount` and the amount of `wage-due` add up to the wage of the whole time, also where the wage does not divide evenly; without a wage no money is worded | the unpaid time rounded on its own |

Left out: a complaint for leaving early or napping; waking harder after a long time awake; the manager learning of lateness
only when they could perceive it; `health` as a second entry; a skip on shared servers.

## 10. Questions for the operator, answered

**Answered 2026-12-29 as recommended (items 10a to 10e of the page): Q1 to Q5 yes.** The page says of Q2 that the employee is told how much money they lost and
why, and of Q3 that shared worlds are advised to leave collapsing off.

| | Question | Recommendation |
| --- | --- | --- |
| Q1 (#907) | Somebody asleep at their workplace now counts as at work and is paid. Should they count only while awake? They would be late until they wake, and time asleep would not be paid. In the last report this concerns 31 of 191 on-time shifts, and 10 to 12 % of the wages. | **Yes.** It is what the shift means, and our punctuality numbers become honest |
| Q2 (#907) | Somebody comes on time and then falls asleep at work. No pay for that time, but no complaint? At the end of the shift they are told how much was not paid, and that it was because they slept. | **Yes.** Going home early brings no complaint today either |
| Q3 (#908) | Somebody who collapsed from exhaustion cannot get up before their alarm, but today they can simply walk away. Should they be unable to do anything until they wake, or until somebody speaks to them or pushes them? For a player this can mean nine hours. Alone, they could skip it with a button that we build first. On a shared server they would really have to wait. Only worlds that turn collapsing on are concerned. | **Yes.** Otherwise a collapse has no effect on anybody who tries to walk. A shared world for players should leave collapsing off |
| Q4 (new) | Somebody who went to sleep normally can today buy, eat or vote without waking up. Should they have to wake first? Walking and speaking would still get them up by themselves. | **Yes.** Nobody shops in their sleep |
| Q5 (#908) | For this, the core of the framework gets one new general rule: any module may refuse what a person is about to do, and must say why. The core itself learns nothing about sleep. It is a public interface that others will build on, so it needs your agreement. | **Yes.** The alternative is a check in 13 modules, and a module made by somebody else could forget it |

## 11. Ledger

| Item | Implementation | Validation | Logic review |
| --- | --- | --- | --- |
| Count (`asleep_acts.py`) | [x] | [x] run over the 15 sessions, output committed; the time at work rebuilt from the facts agrees with every recorded shift to within 2 minutes | [x] red team: output reproduced |
| Design r3 | [x] six corrections, and four of the re-read | N/A: documents only | [x] red team: freeze subject to the operator's answers, once the four are in |
| r4: answers, `unpaid_amount`, the condition "generic, not hardcoded" | [x] | N/A: text | [ ] red team |
| AA-1 (#907) | [ ] | [ ] | [ ] |
| AA-2 (#908) | [ ] | [ ] | [ ] |
