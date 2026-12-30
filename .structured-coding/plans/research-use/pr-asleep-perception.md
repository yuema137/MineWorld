# PR design: what a sleeping person perceives (G-29)

**Lifecycle:** `DESIGN FROZEN (operator approved 2026-12-29, item 9)`, relayed by the coordinator. The operator's words, in this order:
"全部同意" ("agree to all"), and, about the page that asks these questions with their recommendations, "方向基本都同意，但是要注意generic 不要hardcode"
("I agree with practically all the directions, but take care that it is generic, do not hardcode"). Every question below is therefore answered as
recommended, under one condition: no name of a person, place or world in the code, and every number that a world could want different is a named
setting with a default, a unit and a source. Scope, invariants and acceptance are frozen; progress and evidence stay writable.
**Earlier rulings changed:** none. The interim rule D-LDL-6 of `pr-lm-daily-life.md` ends here, as it said it would.
**r6 (2026-12-29):** the trait of D3 is written at once in the wider form of #909, which was approved the same day (item 10); T14 proves the rule in a
composition of its own. Before that: r5, red-teamed at `78c14178a` and `47724d6b0`, all corrections taken in.
**Issue:** #904. **Audit row:** D-7 in `audit-emergence.md`. **Origin:** D-LDL-6 and §11 (G-29) of `pr-lm-daily-life.md`.
**Audit base:** `origin/main @ c3ffca954`, read again at `3bec128b7`: `audience.rs` is unchanged. MA-2a (#912, `recollection`) and MT-2 (#871, `drive`)
are merged since. Work on open branches is named where it is cited.
**Binding:** `ENGINEERING_RULES.md` §23 (E-1 … E-9); `CORE_CONCEPTS.md` INV-13; `ARC-25`, `ARC-39`, `ARC-43`, `ARC-62`,
`ARC-63`, `ARC-370`.
**Proposed record:** `ARC-408` (a pack may close a person's senses). It was unused in the repository, on its remote
branches and in its plans on 2026-12-24, and in the records of `main` on 2026-12-29.

## 1. Outcome

A person who is asleep no longer learns what goes on around them. Three rules hold, whoever or whatever drives the person:

| While I am asleep | Do I learn of it? |
| --- | --- |
| Something happens around me and I have no part in it: people come and go, talk to each other, buy things; the weather changes; a ballot closes | No |
| Something happens to me or is addressed to me: a line spoken to me, somebody moves me aside, a wage, a notice I subscribed to, my own alarm | Yes, as today; but not at what time it came (D13) |
| A letter is put in my mailbox | No, as today. I find it when I wake at home |
| I wake | I see the world as it is now, and I learn everything from then on |

- Nothing is delivered late. What I slept through reaches me only if the world still shows it, or somebody tells me.
- What wakes a person does not change: the alarm, their own act, and a line spoken to them (`woken_by_talk`).
- The rule belongs to `sleep`. A world can switch it off, for everybody or for some people or places.
- What happened is still recorded in full; only who learned it changes. Two packs build state from what a person perceived, so
  their facts change too: `price-survey` and `recollection` (§3.7).

**Not in the first version** (§7): noise that wakes people, half-heard speech, dreams, hiding who is in the room from the
sleeper's screen, acts offered to sleepers (#810), and dormant or destroyed persons.

## 2. Audit

### 2.1 How perception works today

| Fact | Source |
| --- | --- |
| `admits(whereabouts, fact, observer)` decides who learns a fact. `Public` reaches everybody. `Place` reaches participants, subjects and everybody in the place. Neither sleep nor lifecycle is asked | `systems/presence/src/audience.rs` |
| The function reads the envelope, and of payloads only presence's own `arrived`. It names no other pack's event type | same file, module text |
| `Whereabouts` is a fold over facts. A fold from the first fact must equal the seed read from the world | same file |
| Five readers outside the simulation must agree: live server, lockstep run, resumed stream (backfill from a save), `mineworld perceived`, and MT-2's consults | `tools/cli/src/perceive.rs`, `lockstep/hearing.rs`, `history.rs`, `perceived.rs`, `run/occasions.rs` |
| Two readers sit **inside** the simulation, and their answers become facts: `price-survey` states `price-noted` for each surveyor who perceived a `sold`; `recollection` writes rows and states `recollection-dropped`. Both seed `Whereabouts` from the world while a fact is handled | `systems/price-survey/src/witness.rs`; `systems/recollection/src/system.rs` |
| Two of the outside readers see facts only. They have no world state to ask | `history.rs`, `perceived.rs` |
| The Observation lists everybody in my place with what they disclose, asleep or not | `systems/presence/src/observe.rs`, `present_with` |
| `sleep` depends on `presence`. The reverse would be a cycle | `systems/sleep/src/system.rs`, `declaration` |
| A sleep begins with `fell-asleep` (to the place) and `alarm-set` (to the sleeper alone), and ends with `woke`. `Asleep` exists exactly between them. A chosen sleep and being overcome by sleep state the same facts | `systems/sleep/src/{event,component,system}.rs` |
| `spoke` is recorded before the `woke` it causes, so the listener is still asleep when the line is judged | same |
| The LM controller drops `arrived` triggers while its newest Observation says I am asleep, and counts them (`asleep_dropped`). The facts are still stored in the seat's memory | `cognition/lm-controller/…/controller/seat.py`, `lockstep.py` |
| Two later readers in the LM controller already wait for waking: what I hold is compared only between two moments awake (`received.py`), and what was told to me in my sleep is told when I wake, "with its time in front" (`told.py`) | `cognition/lm-controller/…/controller/` |
| A letter never reaches a sleeper as a fact. `letter-delivered` is internal. At home the recipient's Observation shows the envelope, asleep or awake (the limit of D6): from whom, and when it was posted, not when it was put there | `systems/messages/src/{event,component}.rs` |
| ENGINEERING_RULES §23.2 (a) already names "a sleeping Person perceives nothing" as an example of a world rule. No pack implements it | `docs/ENGINEERING_RULES.md` |

### 2.2 How much reaches sleepers

Counted over the 15 sessions of the v2.3 social simulation, 647.6 person-days
(`evidence/asleep-perception/count_asleep.py`, output beside it; `check_asleep.py` reads what each person really learned and gives the same 7,623):

| Count | Value |
| --- | --- |
| Facts learned, all people | 157,687 |
| … by people while asleep | 8,957 |
| … that this design would hold back | 7,623: 4.8 % of all, 85 % of those learned asleep |
| Of these: others arriving | 1,840 |
| lines between other people, overheard asleep | 569 |
| daylight and weather | 1,552 |
| others falling asleep or waking | 1,537 |
| ballots opened, closed or passed over | 58 |
| provisions enacted or repealed | 13 |
| sales | 24 |
| Ballots that closed at 23:00 while somebody slept | 12 of 13. Of the 156 cases of one person and one ballot, 29 (19 %) were asleep |

So the leak is mostly comings and goings. Two kinds matter for findings: overheard speech, because it can carry a rumour to
somebody who could not have heard it, and ballot results, because §3.6 must answer for them.

**A newer session shows the same.** `da-arm2-s900`, one day, 11 people, 17 sleeps (`check_asleep.py`, output in `da-arm2-s900.txt`): 1,227 facts were learned
asleep, the `alarm-set` of each sleep not counted, and **1,164 of them, 95 %, do not name the sleeper**. The largest kinds are lines between others (373), arrivals (316), others falling
asleep (89) and waking (83).

They are also read. On the 998 pages of that session, replayed on #1087, 192 lines on 52 pages are about others while the reader slept, and 78 of
them (41 pages) tell of somebody else waking or falling asleep (count of the memory's owner, issue #904). Example: Erin sleeps from 18:00 to 02:00, and
her memory holds "Alice Moreau fell asleep at The Flats." for 00:26.

### 2.3 Research, and what it supports

| Finding | Source | Use here |
| --- | --- | --- |
| Words heard during sleep were not remembered on waking: people "did not explicitly remember words processed during sleep and failed to distinguish them from new words". A trace showed only in indirect measures | [R1] | Bystander speech teaches a sleeper nothing |
| During sleep the brain still responds differently to one's own name | [R2]; [R3] by title | What is addressed to the sleeper is treated differently from what is not. This is today's `woken_by_talk` |
| During non-REM sleep the auditory cortex still responds to sound. Areas the authors link to conscious perception are less active | [R4] | The same |
| How loud a sound must be to wake somebody differs with the signal and falls during the night | [R5], [R6] | Waking by noise needs loudness, sleep depth and time. The world has none of the three for sounds, so it is left out |
| After 10 minutes of sleep, people had lost much of what they heard in the last minutes before it | [R7], [R8] | Not built. It would remove knowledge a person had while awake, which is the memory's question |

We read the abstracts of [R1], [R2] and [R4]–[R8]. [R3] has no abstract in the index and is cited by its title only. The research supports "a bystander's
speech is not remembered". That *no* sight or public event reaches a sleeper is our simplification, not a measured fact.

### 2.4 How other simulators treat sleepers

| Simulator | Rule | Source |
| --- | --- | --- |
| Generative Agents (Park et al., 2023) | Sleep is only the text of the current action. `perceive` does not look at it, so a sleeping agent keeps storing nearby events. Two checks on the word "sleeping" stop conversations and reactions | [S1] |
| NetHack 3.7 | One state, `Unaware`, asked where messages are made: what an unconscious player hears becomes "You dream that you hear …". Whether a sleeping monster wakes depends on distance, line of sight, stealth and chance | [S2] |
| Dwarf Fortress | Noise nearby troubles sleep or wakes the dwarf | [S3], a player-written wiki |

Generative Agents has the gap we have now: the controller suppresses the reaction, and memory still learns the fact. NetHack
shows the shape chosen here: one state, asked at the point where the world tells somebody something.

## 3. Design

### 3.1 The rule

**D1.** While a pack has *closed* a person's senses, the person learns a fact only if they take part in it:

| Audience of the fact | Senses open | Senses closed |
| --- | --- | --- |
| `SystemInternal` | nobody | nobody |
| `Participants` | the participants | the same |
| `Entities(S)` | exactly S | the same |
| `Place(p)` | participants, subjects, everybody in p | **participants and subjects** |
| `Public` | everybody | **participants and subjects** |

The rule reads the envelope alone. It needs no list of event types, so a new pack's facts obey it with no edit. It makes no
difference between sight and hearing, because a fact does not say how it is perceived.

**D2. Exact edges.** A fact is applied to the fold before it is judged, as today.

| Moment | Result |
| --- | --- |
| Facts recorded before my `alarm-set` | learned: I was awake |
| My own `fell-asleep`, `alarm-set`, `woke` | learned: I take part in them |
| A line to me that wakes me | learned, though `woke` comes after it: I am a participant |
| Facts recorded after my `woke`, in the same second or later | learned |
| Another sleeper beside me wakes | not learned |

### 3.2 Who owns it

| Option | Verdict |
| --- | --- |
| **A. Presence knows sleep**: `admits` asks whether the observer is asleep | Declined. Presence would have to name a pack that depends on it. The next state of this kind (unconscious, away from the world) would be another edit in presence |
| **B. `sleep` closes the senses through a catalog that presence owns** | **Recommended.** Presence keeps the one audience rule and learns only that a person's senses are closed. `sleep` says when. `ARC-39` and `ARC-62` have this shape already, for arrivals |
| C. Each pack states a narrower audience when somebody sleeps | Declined. Every pack would need to know who is asleep. The log would lose who *could* have learned the fact |
| D. The hosts filter: server, lockstep, offline | Declined. Five places for one rule, and a world rule outside the packs |
| E. Each controller drops what it should not know | Declined. This is the patch D-7. Memory still learns, and every controller needs its own copy |

**D3. The seam**, in `systems/presence/src/audience.rs`:

```rust
/// What a pack may close for a person for a while.
pub enum Closed {
    /// They learn only facts they take part in (this design).
    Senses,
    /// They do not take part in what goes on where they are (#909).
    TakingPart,
}

/// A pack that closes something for people. Pure: its answers depend on the arguments alone.
pub trait ClosesPeople: Send + Sync {
    /// The pack that answers.
    fn closed_by(&self) -> SystemId;
    /// What the pack has closed in `world` now, and why: the seed of a fold that starts in a running world.
    fn closed_in(&self, world: &WorldRead<'_>) -> Vec<(EntityId, Closed, RejectionCode)>;
    /// What `fact` closes or opens. Usually nothing.
    fn change(&self, fact: &EventEnvelope) -> Vec<ClosedChange>;
}
```

- The two further methods of #909 (`kinds` and `words`) have no reader before `employment` reads the catalog, and are added there. This PR reads `Senses` only.
- `Whereabouts` keeps the set of (pack, person) whose `Senses` are closed, beside each person's place. It asks the catalog in
  `from_world` and in `apply`. `admits`, `perceived_by` and all their callers keep their signatures.
- `senses_open(world, person)` answers the same question for a pack that addresses the surroundings to each person (§3.8, #1010).
- Senses are open only when no pack closes them. Two packs that close the same person do not undo each other.
- The catalog is registered once per process by the installed set, as one `extension` line beside `ArrivalResolver`. The
  offline readers load the pack too, so they have it.
- `SleepSystem::install` refuses a world in a process where the catalog was never registered, as `ARC-39` requires of
  resolvers. A rule that is silently missing would be worse than an error.
- With `sleep` removed, no entry answers and every person perceives as today.

**D4. The choice is written on the sleep, not looked up later.** The offline readers have facts only, and the parameter of §3.3
may depend on a person's class or place, which needs world state. So `sleep` decides once, when the person falls asleep:

- `alarm-set` and `Asleep` gain `senses_closed: bool`. It is written only when true, as `how` is, so an absent field means
  "perceives as before".
- `change` reads it from `alarm-set`, and `closed_in` reads it from `Asleep`. Fold and seed agree by construction.
- A change to the parameter while somebody sleeps applies to their next sleep.
- Nobody is shown the choice: `alarm-set` reaches the sleeper alone, and the disclosed `asleep` record does not include
  `senses_closed`, not even for the sleeper.

### 3.3 The switch

**D5.** One parameter in `configure/sleep.yaml`, for everybody or scoped by actor class or place, as the others are:

```yaml
parameters:
  - { perceives_while_asleep: false }   # default. true: a sleeper learns what somebody awake there would learn
```

**Default: `false`, the realistic rule.** The reasons: §23.2 already describes the world this way; research and game worlds
share one rule; and with the controller's drop removed (§3.5), a world that left the switch at `true` would consult a sleeping
model about every arrival. The alternative is Q1.

Separate switches for sight and speech, which `pr-lm-daily-life.md` §11 proposed, are not added: a fact does not say whether it
was seen or heard. `woken_by_talk` already decides about speech to the sleeper.

### 3.4 What the sleeper's Observation shows

**D6. The Observation does not change.** It still lists the people in the room.

- Both clients draw the room from it, and it carries the sleeper's own offers, such as `wake`.
- It is the state now. It teaches the person memory nothing, because rows come from facts only (`person-memory.md` §3.2).
- A model is no longer consulted because of bystanders. If it is consulted for another reason while asleep, it still reads who is there.

This is an accepted limit, and it is Q2. A controller that looks at the Observation can still see who is present while it sleeps.
So the first version **falls short of §23.2**, which says that a sleeping person perceives nothing.

### 3.5 Controllers

**D7.** The interim rule D-LDL-6 is removed in the same PR, with no replacement: both drops in `seat.py` and `lockstep.py` and the
`asleep_dropped` counter. The two report scripts keep reading the counter from old logs. An arrival heard while awake may still
prompt one thought just after falling asleep, as anything heard awake does.

**D8. The `publish-notice` filler learns the new day from what it sees, by one rule.** Today the fact `day-began` prompts it, at
midnight, also in the clerk's sleep. The new rule replaces that trigger for everybody:

> The filler is due at the first Observation in which I am awake and whose `calendar-day` differs from the last day handled.

- A clerk awake at midnight is prompted at the first Observation after it. A clerk asleep then is prompted after waking.
  Several days slept through give one prompt.
- The place a person is in discloses `calendar-day`. A world without `calendar` never prompts, as today.
- A seat's first Observation sets the last day handled and prompts nothing.
- The day is handled at that Observation even if the filler is not listed then. Today such a day is lost in the same way.
- The last day handled is saved with the seat: in `SeatState` for lockstep, beside the other daily state, and in the seat's `meta`
  table for a hosted seat. A restart between midnight and waking therefore neither loses the prompt nor repeats it.

**D11. Three kinds of consult while asleep remain, and are accepted by name.** Counted with `evidence/asleep-perception/consults_asleep.py`
from what each consult's own Observation said about sleep:

| Consult while asleep | When | How often in the 15 sessions |
| --- | --- | --- |
| `upcoming` | a part of my day that I must be on time for is near, and I am not there. It is asked again at intervals. Nothing in `upcoming_due` (`triggers.py`) looks at sleep | 218, of 575 in all |
| `complaint` | `late-for-shift` names me, as the employee or as the manager, while I sleep | 2. The fact reached a sleeper 3 times, each time an employee asleep at the start of their own shift |
| `spoken_to` | a line to me in a world where `woken_by_talk` is false | 0: no bundled world sets it to false |

**`upcoming` is not changed here.** It comes from the Observation, not from a learned fact, so D1 cannot stop it. Its owner is Q-EM-3
(`audit-emergence.md`), which removes the trigger as a whole.

We looked for a way to make the other two wait until waking by the general rule. That rule would be: *asleep, I learn nothing, and on waking I
see what the world still shows*. It is simpler than D1 and closer to §23.2. It is not in this version, because not everything addressed
to a person is still there in the morning:

| Learned asleep today | Still shown on waking? |
| --- | --- |
| a notice | yes: the notice board, while the notice is valid |
| a wage paid | the balance only, not that it was the wage |
| my own lateness | that I was late, in my `employment` record; not how late, nor what follows |
| a deduction for it, and the rule that caused it | **no**. An employee who sleeps through a shift would be fined and never told why, against E-3 |
| the complaint, as the manager | only as the open lateness I may penalize, so nothing where deductions are off |
| what was said to me | no, and it should not be |

Holding the thought back in the controller until waking is no way out either: that is suppression in a controller, the kind of patch
this PR removes (§23.2 (c), form 3).

The strict rule therefore needs a standing record of the last lateness and its cost in `employment`, and a decision on what
`recollection` keeps of a wage paid in the night. That is a change in two more packs. It is the natural next step (§7).

| Controller | Effect |
| --- | --- |
| `rule`, `motivated` | They decide from the Observation, so their acts change only where the Observation holds a price book or a memory built from perceived facts |
| `drive` | It asks `admits`, so a sleeper is not consulted about bystanders. Nothing to change |
| `lm` | Fewer facts in memory, no thought about arrivals while asleep, D8 |
| Outside agents | The event feed is quiet about others. The room stays visible. Resuming a stream gives the same facts |

**What a sleeping player sees, in 2D and 3D.** The room, with people and objects in their present places, still moving. No speech
bubbles and no notices about other people. Lines spoken to the player and their own events appear as before.

The clients read these public or place facts, and lose them while the player sleeps:

| Fact | Reader | Without it |
| --- | --- | --- |
| `object-moved` | 2D `scene/objects.gd`, 3D `object_view.gd` | the object goes to its new place, from the Observation, without its exact path |
| `stopped-short` | 3D `slice_link.gd`, for the player's own body | nothing is lost: it names the player |
| every type in the presentation's `events` table | 2D `scene/speech.gd` | no bubble or notice, which is intended |

**D13. In the morning I know what came for me, and not at what time.** Somebody who slept cannot know that their wage came at 03:10. So the rule of D1 says
*whether* I learn a fact, and this one says how exactly:

| What came in the night | What I know in the morning | What I do not know |
| --- | --- | --- |
| A letter | An envelope lies in my mailbox: from whom, and when it was posted, as on a postmark | When it was put there. **Already so today** |
| A wage | The money is there, and that it was paid to me | The time it came |
| A notice I subscribed to | It is on my board, with the time that is written on it | When it reached me |
| My own letter could not be sent or delivered (`message-not-sent`, `message-undeliverable`) | That it failed, and why | When that was stated |
| My lateness, or a deduction | That I was late, and what it cost me | When it was stated |
| The words or the push that woke me | What, from whom and when: I woke at that moment | |
| I was moved aside and slept on | Nothing in words (#1087 gives `gave-way` no line); I see where I lie | Who it was, and when |

- **Rule:** what I learned between my `alarm-set` and my `woke` is told with "While I slept:" and no time of day. A sleep that has not ended counts
  too: `upcoming` consults a sleeper, whose page has no `woke` yet. Three exceptions, because there the person does know the time:
  1. **The second of my `woke`.** I was awake to it. (Not "the fact that caused `woke`": after a shove that is an `arrived`, and the shove is another fact.)
  2. **What followed from my own request.** A person who gets up and walks off has `walk-started` one second before `woke`. "While I slept: I set out
     walking" would be false.
  3. **A line that says by itself when the thing happened.** `conversation-ended` is stated after a silence, so it can come after I fell asleep, but its line gives
     the first and the last words. It gets neither the prefix nor the fact's instant in front.
- The two kinds that begin and end the time are named once, in that one function (`alarm-set` and `woke`, by their published types); the words stand with the
  controller's other words.
- It is read from my own facts alone, so it needs no list of the kinds that it words and no new field. It is decided **when a page is written**, not when a fact is stored:
  whether a fact shares the second of `woke` is known only later.
- **Where:** one function that says when something was, for every place that writes a time of a perceived fact in front of what a person reads: `told.py`; the memory's lines
  (`memory/retrieve.py`, `memory/scopes/anchored.py`); the rows of `recollection` (`controller/recollection.py`); and the head of an episode
  (`compress/summarize.py`), whose first and last times are taken from what was learned awake. An episode with nothing learned awake says "Day 2, while I slept".
- **Not reached by it:** the fact on the wire keeps its instant, because the order of facts and every citation need it. So an outside agent can read the instant in its
  event feed, and a player who watches the night on the screen sees the message when it comes. The next step of D11 (asleep, one learns nothing at all) would end that too.
- How often: 9 wages due, 10 payments and 3 latenesses in the 15 sessions; none in `da-arm2-s900`. It is rare, and wrong each time. In `da-arm2-s900`
  37 facts named a sleeper before the second of waking. Only 5 have a line, 3 of exception 2 and 2 of exception 3, so there the rule must change nothing.

### 3.6 Learning of a public result after waking

**D9. Through channels that exist, with nothing sent on waking.** For a ballot that closes at 23:00:

| Channel | What a sleeper has in the morning | State |
| --- | --- | --- |
| `provisions`, shown to every person | whether the rule is in force now | exists |
| `ballots` | the ballot is no longer among the open ones | exists |
| A notice on a topic they subscribed to | what the notice says. It is addressed to them, so it reaches them, and it stays on their board while valid | exists, if somebody posts one |
| Other people | what somebody tells them | exists |
| The town's records | the result, by going there and looking it up | planned: KB-1, `shared-knowledge.md` |

The outcome is therefore not lost: the rule is in force or it is not. **The count of votes is lost** to a sleeper until somebody
tells them or KB-1 exists. The `shared-knowledge.md` plan files ballot results as its first content, so this design adds no
second store in `governance`. The alternative is Q3.

Weather, daylight, the day, and announced happenings are visible as state where the person is. **A happening that begins somewhere else
while I sleep** leaves the list of announced ones and is then shown only at its place. I learn of it by going there or by being
told. A ballot that fails in the night leaves the same trace as one that was never held, unless I knew of it.

### 3.7 Readers inside the simulation

**D12.** `price-survey` and `recollection` ask the same rule while a fact is being handled, and state facts from the answer. A sleeping
surveyor therefore stops noting sales, the `price-noted` facts disappear from the log, and what a price clerk later publishes may
change. That is intended: a clerk cannot note a sale in their sleep. No bundled world enables `price-survey`.

Both readers take the state from the world at that moment. This is correct only under one condition, which the seam's documentation
and `ARC-408` state: **a kind of fact that such a reader judges must not itself open or close anybody's senses.** Otherwise the answer
would depend on which pack handles the fact first. It holds today: only `alarm-set` and `woke` change senses, `price-survey` judges
`sold`, and `recollection` judges none of the two.

### 3.8 The neighbours

| | What it decides | How it meets this design |
| --- | --- | --- |
| #909 (#907, #908, and acts of sleepers in general, which covers #810) | what a sleeper can do and counts as doing | It widens the trait of D3 by a second answer, *takes part*. Whichever is built first writes the trait in the wider form. No rule here changes |
| #1087 | the words for falling asleep and waking | "Alice fell asleep at The Flats." stays right and is then read only by people who were awake. "I woke …" is my own fact and is learned |
| #1065 | a page may say "Talking to somebody asleep wakes them" | Stays true. The line that wakes is learned by the sleeper, because it is addressed to them (D2). "Good night" and falling asleep in one answer: the line comes before `alarm-set`, so its speaker learns it too |
| #957 | a shove wakes, and the world records `acted` | `person-shoved` names the sleeper, so they learn it. The true reason in `woke`, and whether a sleeper may be shoved, stay with #957, which has no design yet |
| #1010 | a person perceives the shelves of an open shop (`goods-seen`, to them alone) on entering, and each time the shelf changes while they are inside | **Somebody asleep in the shop does not learn that the shelf changes. On waking they see the shelf as it is then.** The rule of this design is the authority, and #1010 follows it when it is built. D1 alone does not hold the fact back, because it is addressed to each person: a fact about the surroundings. So a pack that addresses the surroundings to each person asks presence whether that person's senses are open, and states nothing if not; `goods-seen` is stated once more when they wake in an open shop |
| #977 | people sleep at home or as an invited guest; the end of an invitation is an occasion for the guest, asleep too | That end states no fact (`ARC-416`), so D1 and D13 do not apply and nothing is told on waking. The occasion can consult a sleeping `drive` seat. The measure of D-7 counts language-model consults and is not touched. `invited-to-stay` goes to a guest who is awake |

### 3.9 Dormant and destroyed persons

**D10. Not in the first version.** No shipped pack makes a person dormant or destroys one: `World::destroy_entity` has no caller
outside tests, and nothing sets `Dormant`. A change of lifecycle is also not a fact today, so the offline readers could not know of
it, and the five readers would disagree. The design that lets persons leave a world (A-1, #687) must state such a fact. Its pack
can then close the person's senses through the same catalog.

## 4. Consequences

| Area | Change |
| --- | --- |
| Log | `alarm-set` gains one field when senses are closed. Facts that are built from what a person perceived disappear for sleepers: `price-noted`, and later `recollection-dropped` (D12). No other fact is added or removed |
| Saves | The resolved `sleep` section gains a field, so its schema and `sleep`'s version each rise by one **from the number this PR finds at its merge**. #977 has raised them (`sleep` is at version 4 on `main`, 2026-12-29), and #909 raises the version when `sleep` begins to restrain. One shared number would name two different layouts, and a separate one costs nothing in one sitting. A world with `sleep` that was saved before is refused by name, as in `ARC-370`. Old saves can still be read offline, and give the same perceived facts as before, because the field is absent |
| Committed saves | `visitor-in-flats/market-town` is made again, once, by the last PR of the save window. `pre-fe-save` and `pre-n2-market-town` exist to be refused and stay |
| Goldens | Fingerprints of histories in which somebody sleeps change once, and those of worlds with `price-survey` also because sales are no longer noted asleep. A golden of `mineworld perceived` changes only where somebody slept. Every changed line is explained in the PR by a held-back fact or by the new field |
| Person memory (`recollection`, `ARC-405`) | It asks `admits` for each fact, so it needs no edit. A sleeper gets no `price-at` row from a sale beside them, and no `ballot-result` or `provision-in-force` row from a ballot that closes in the night. Their Observation still shows the rule in force. Forgetting happens at the first *perceived* taught fact of a day, so for a sleeper it moves to after waking |
| Order of work (coordinator) | MA-2a and #871 are on main, so it can be built once it is approved. **It lands in the one save window**, after the last paid run of the present comparison, together with the other changes that refuse older saves (#909, #1063, #1010, #957 and others, as far as they are approved and built). Never between two arms. Rows are state computed from this rule, so a later change of the rule needs a new `sleep` version |
| Experiments | Sessions before and after cannot be compared on who knew what. Reports state the switch |
| Specifications | `ARC-408`; `ARC-43` gets a pointer; `CORE_CONCEPTS.md` (Visibility): one sentence that senses can be closed; `MODULE_SPEC.md` §8.1 and `server/PROTOCOL.md` §5.8: the table of §3.1; the reference of `sleep.yaml` |
| Audit | Row D-7 asked for "consults while asleep = 0". It becomes: "Consults while asleep of any kind other than `complaint`, `spoken_to` and `upcoming` = 0, with the drop removed. Those three are counted and reported by kind." The row closes on that measure and stays linked to the next step of D11 |

**Emergence rules (§23).** The rule is class (a), owned by one pack and declared with its parameter (E-2). It chooses nothing for the
person. A person perceives the effect as an ordinary consequence of sleep (E-3). It removes a patch (E-1).

## 5. Work

One PR, four commits, in the order of work of §4:

1. `presence`: the catalog, the closed set in `Whereabouts`, the rule of D1. With no entry registered, all output is byte-identical.
2. `sleep`: the parameter, the field, the entry, the installed-set line, `ARC-408`, the specifications.
3. `lm-controller`: remove D-LDL-6, D8, and D13.
4. The remade save and goldens, each with its reason.

## 6. Acceptance

| ID | Test | Mutant it must catch |
| --- | --- | --- |
| T1 | Ann sleeps and Ben is awake in one room; both are surveyors. Cat enters, talks to Ben, buys bread. Ben learns all of it and gets a `price-noted`; Ann learns nothing and gets none | the `Place` row of D1 removed |
| T2 | A ballot closes while Ann sleeps: she does not learn `ballot-closed`. After waking, her Observation shows the provision in force | the `Public` row removed |
| T3 | Ben talks to Ann: she learns the line, wakes, and learns the next arrival. With `woken_by_talk: false` she learns the line and sleeps on | participants also cut |
| T4 | A sleeper who is moved aside learns it. Their wage and a subscribed notice reach them | subjects or `Entities` cut |
| T5 | One history with a sleeping surveyor, sleeps, wakes, an involuntary sleep and a restart in mid-sleep: live server, lockstep, resumed stream and `mineworld perceived` give the same facts to every person, and the seed equals the fold after every fact | `closed_in` returns nobody |
| T6 | `perceives_while_asleep: true` gives today's perceived facts and an `alarm-set` with today's bytes. A scoped entry closes one class only | the scope ignored |
| T7 | LM seat, scripted model: arrivals beside a sleeper cause no consult and are not in the seat's memory, with the controller's drop gone. With a complaint, a near part of the day and, with `woken_by_talk: false`, a line to the sleeper: only the three kinds of D11 are consulted asleep, and each is counted | the rule off by default |
| T8 | A clerk asleep at midnight is prompted exactly once after waking, also with a restart between midnight and waking, in lockstep and hosted. A clerk awake at midnight is prompted exactly once, also with a restart just after | the last day handled not saved; the fact kept as a second trigger |
| T9 | `mineworld perceived` on a save made before this change prints what it printed before | an absent field read as closed |
| T10 | Removability: a world without `sleep` runs and gives today's bytes | |
| T11 | A process that never registers the catalog refuses a world with `sleep`, and names the reason | the check removed |
| T13 | An employee is asleep when their wage is paid at 03:10, and wakes at 07:00. Their page says "While I slept:" before it, and nowhere 03:10. A line at 04:00 that woke somebody is told with 04:00. A letter delivered in the night is no fact to its recipient, and the envelope is there on waking. The head of the episode does not say 03:10 either. "I set out walking", one second before `woke`, keeps its time. A talk that ended before the sleep, stated during it, shows the time of its last words and no prefix. A consult in mid-sleep reads the same words | the time kept; the time also taken from the line that woke them; each of the three exceptions removed; the head of the episode left out |
| T14 | T1, T3 and T5 run in a composition of the test's own, no bundled world, with its own people and places, and with other values than the defaults: `perceives_while_asleep: true` for one class of place and `woken_by_talk: false` for one class of person. A test pack that is not `sleep` closes `Senses` of one person by a fact of its own: that person learns as D1 says, and presence was not edited for it | `sleep`'s kinds of fact written into presence; a scope ignored |
| T12 | By hand, once in the 2D and once in the 3D client: sleep in a room where people talk, walk and move an object. The picture is as §3.5 says, and the line that wakes the player is shown | |

**On the first session after the merge**, `mineworld perceived --person KEY --json` is exported for each person, and
`evidence/asleep-perception/check_asleep.py` reads the files. It counts what a sleeper was given that names them in no way, from what
they really learned, and it must be 0. On the 15 old sessions it gives 7,623. (`count_asleep.py` cannot serve here: it judges again by the old
rule.) `consults_asleep.py` on the next language-model session gives D-7's measure: it
fails if any kind other than the three was consulted asleep. No paid model run is made for this PR.

**Stop and ask** if a fact is found that a sleeper must learn and that names them neither as participant nor as subject; if the
kernel would have to change; or if a client turns out to draw state from public events instead of the Observation. The
readers known today are the `day-began` filler of D8 and the client readers listed in §3.5.

## 7. Left out, and why

| Left out | Reason |
| --- | --- |
| Noise that wakes people | The world has no loudness, and thresholds differ with the sound and the time of night [R5], [R6]. It needs its own design with `sleep` as the owner |
| Half-heard speech, dreams | Nobody has asked for them, and [R1] says such words are not remembered |
| Forgetting the last minutes before sleep | [R7], [R8]. A question for the memory design |
| **Next step:** asleep, one learns nothing at all | D11. It needs a standing record of a lateness and its cost first |
| A line to a sleeper who is not to be woken | With `woken_by_talk: false` the line is still learned and remembered word for word, as today. **This is a known departure from [R1]** |
| Learning of a wage or a notice only after waking | It reaches the sleeper at once, as today. D13 takes the time out of what they read; the fact keeps its instant |
| Acts offered to sleepers (#810) | What one may *do* asleep is a different rule from what one perceives. It gets its own small design |
| Dormant and destroyed persons | §3.9 |
| `sleep` disabled during a run while somebody sleeps | Disabling is not a fact, so a fold cannot see it. The person's senses would stay closed until the pack is enabled again and they wake. The implementation states this limit in the pack's documentation |

## 8. Questions for the operator, answered

**Answered 2026-12-29 as recommended (items 9a, 9b and 9c of the page): Q1 on by default, and a world can switch it off; Q2 yes, for now; Q3 yes, that is enough.**

| ID | Question | Recommendation | Cost of the recommendation |
| --- | --- | --- | --- |
| **Q1** | Please confirm: the rule is on by default, and a world can switch it off | On. ENGINEERING_RULES §23.2 already says a sleeping person perceives nothing | Recorded histories in which somebody sleeps change once, so their goldens are made again. Saves of worlds with sleep must be made again; that would also be so with the rule off |
| **Q2** | May a sleeper's screen, and what an agent reads, still show who is in the room? | Yes, for now. The clients draw the room from it, and a player needs it to find "wake up" | It still falls short of §23.2: a controller that looks at the room while asleep can see who is there |
| **Q3** | Somebody sleeps through a ballot's close. Is it enough that they see in the morning whether the rule is in force, and learn the count from others or, later, from the town's records? | Yes. No message on waking | Until the records exist, the count, or that a ballot failed, may never reach them |

## 9. Sources

- [R1] Andrillon, Kouider. *Implicit memory for words heard during sleep.* Neuroscience of Consciousness, 2016. doi:10.1093/nc/niw014
- [R2] Perrin, García-Larrea, Mauguière, Bastuji. *A differential brain response to the subject's own name persists during sleep.* Clinical Neurophysiology, 1999. doi:10.1016/s1388-2457(99)00177-7
- [R3] Oswald, Taylor, Treisman. *Discriminative responses to stimulation during human sleep.* Brain, 1960. doi:10.1093/brain/83.3.440
- [R4] Portas et al. *Auditory processing across the sleep-wake cycle.* Neuron, 2000. doi:10.1016/s0896-6273(00)00169-0
- [R5] Bruck, Ball, Thomas, Rouillard. *How does the pitch and pattern of a signal affect auditory arousal thresholds?* Journal of Sleep Research, 2009. doi:10.1111/j.1365-2869.2008.00710.x
- [R6] Ferrara, De Gennaro, Casagrande, Bertini. *Auditory arousal thresholds after selective slow-wave sleep deprivation.* Clinical Neurophysiology, 1999. doi:10.1016/s1388-2457(99)00171-6
- [R7] Wyatt, Bootzin, Anthony, Bazant. *Sleep onset is associated with retrograde and anterograde amnesia.* Sleep, 1994. doi:10.1093/sleep/17.6.502
- [R8] Wyatt, Bootzin, Allen, Anthony. *Mesograde amnesia during the sleep onset transition.* Sleep, 1997. doi:10.1093/sleep/20.7.512
- [S1] `joonspk-research/generative_agents`, `persona/cognitive_modules/{perceive,plan}.py` (`main`, read 2026-12-24)
- [S2] NetHack 3.7, `src/pline.c` (`You_hear`), `src/monmove.c` (`disturb`), `include/hack.h` (`Unaware`) (read 2026-12-24)
- [S3] Dwarf Fortress Wiki, *Sleep* (read 2026-12-24)

## 10. Ledger

| Item | State |
| --- | --- |
| Red-team review at `78c14178a` | [x] L1 … L5 and three smaller points, all taken in. L3: the consults that remain are accepted by name (D11) |
| Re-read at `47724d6b0` | [x] one correction (`upcoming`, D11), taken in; then ready for the operator's answers |
| r4: `main` at `3bec128b7`, the newer session, D13 (what one knows in the morning), §3.8 (the neighbours), the save window | [x] red team: N1 to N4, all taken in (r5); no further look needed. #1010's shelves: decided by the coordinator, 2026-12-29 |
| Operator rulings Q1 … Q3 | [x] 2026-12-29, as recommended |
| r6: the trait in the form of #909, T14 for the condition "generic, not hardcoded" | [ ] red team |
| Implementation (§5) | [ ] |

**Bounded findings while building**

- *D8, the clerk's prompt after a night.* Waking is itself something a language-model seat notices, and of two such occasions the
  newer replaced the older. A clerk who slept through midnight would so never have been prompted at all; a line said to them at
  waking had the same effect. The occasion now waits with the seat until a consult that tells it begins: it joins "I notice that I am awake
  again", and it comes after what somebody says. What waits is saved beside the last day handled. T8 has both cases.
- *D13, the nights are kept as one row of the seat's memory*, written with the facts they come from, and not worked out again from
  `alarm-set` and `woke`, which may be forgotten before the facts between them. Only a sleep that closed the senses counts, so in a
  world with `perceives_while_asleep: true`, and in memory from before this change, every time stays as it was.
