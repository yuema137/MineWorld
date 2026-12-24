# PR design: what a sleeping person perceives (G-29)

**Lifecycle:** DRAFT. Not reviewed, not approved. Nothing is implemented.
**Issue:** #904. **Audit row:** D-7 in `audit-emergence.md`. **Origin:** D-LDL-6 and §11 (G-29) of `pr-lm-daily-life.md`.
**Audit base:** `origin/main @ c3ffca954`. Work on open branches is named where it is cited.
**Binding:** `ENGINEERING_RULES.md` §23 (E-1 … E-9); `CORE_CONCEPTS.md` INV-13; `ARC-25`, `ARC-39`, `ARC-43`, `ARC-62`,
`ARC-63`, `ARC-370`.
**Proposed record:** `ARC-408` (a pack may close a person's senses). It was unused in the repository, on its remote
branches and in its plans on 2026-12-24.

## 1. Outcome

A person who is asleep no longer learns what goes on around them. Three rules hold, whoever or whatever drives the person:

| While I am asleep | Do I learn of it? |
| --- | --- |
| Something happens around me and I have no part in it: people come and go, talk to each other, buy things; the weather changes; a ballot closes | No |
| Something happens to me or is addressed to me: a line spoken to me, somebody moves me aside, a wage, a letter, a notice I subscribed to, my own alarm | Yes, as today |
| I wake | I see the world as it is now, and I learn everything from then on |

- Nothing is delivered late. What I slept through reaches me only if the world still shows it, or somebody tells me.
- What wakes a person does not change: the alarm, their own act, and a line spoken to them (`woken_by_talk`).
- The rule belongs to `sleep`. A world can switch it off, for everybody or for some people or places.
- The log keeps every fact. Only who learned it changes.

**Not in the first version** (§7): noise that wakes people, half-heard speech, dreams, hiding who is in the room from the
sleeper's screen, acts offered to sleepers (#810), and dormant or destroyed persons.

## 2. Audit

### 2.1 How perception works today

| Fact | Source |
| --- | --- |
| `admits(whereabouts, fact, observer)` decides who learns a fact. `Public` reaches everybody. `Place` reaches participants, subjects and everybody in the place. Neither sleep nor lifecycle is asked | `systems/presence/src/audience.rs` |
| The function reads the envelope, and of payloads only presence's own `arrived`. It names no other pack's event type | same file, module text |
| `Whereabouts` is a fold over facts. A fold from the first fact must equal the seed read from the world | same file |
| Five readers must agree: live server, lockstep run, resumed stream (backfill from a save), `mineworld perceived`, and MT-2's consults (#871) | `tools/cli/src/perceive.rs`, `lockstep/hearing.rs`, `history.rs`, `perceived.rs`; #871 `run/occasions.rs` |
| Two of the five read facts only. They have no world state to ask | `history.rs`, `perceived.rs` |
| The Observation lists everybody in my place with what they disclose, asleep or not | `systems/presence/src/observe.rs`, `present_with` |
| `sleep` depends on `presence`. The reverse would be a cycle | `systems/sleep/src/system.rs`, `declaration` |
| A sleep begins with `fell-asleep` (to the place) and `alarm-set` (to the sleeper alone), and ends with `woke`. `Asleep` exists exactly between them. A chosen sleep and being overcome by sleep state the same facts | `systems/sleep/src/{event,component,system}.rs` |
| `spoke` is recorded before the `woke` it causes, so the listener is still asleep when the line is judged | same |
| The LM controller drops `arrived` triggers while its newest Observation says I am asleep, and counts them (`asleep_dropped`). The facts are still stored in the seat's memory | `cognition/lm-controller/…/controller/seat.py`, `lockstep.py` |
| ENGINEERING_RULES §23.2 (a) already names "a sleeping Person perceives nothing" as an example of a world rule. No pack implements it | `docs/ENGINEERING_RULES.md` |

### 2.2 How much reaches sleepers

Counted over the 15 sessions of the v2.3 social simulation, 647.6 person-days
(`evidence/asleep-perception/count_asleep.py`, output beside it):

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
/// A pack that closes a person's senses for a while. Pure: its answers depend on the arguments alone.
pub trait ClosesSenses: Send + Sync {
    /// The pack that answers.
    fn closed_by(&self) -> SystemId;
    /// Whose senses the pack has closed in `world` now: the seed of a fold that starts in a running world.
    fn closed_in(&self, world: &WorldRead<'_>) -> Vec<EntityId>;
    /// What `fact` changes. Usually nothing.
    fn change(&self, fact: &EventEnvelope) -> Option<SensesChange>;
}

pub enum SensesChange { Closed(EntityId), Opened(EntityId) }
```

- `Whereabouts` keeps the set of (pack, person) that are closed, beside each person's place. It asks the catalog in
  `from_world` and in `apply`. `admits`, `perceived_by` and all their callers keep their signatures.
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
- `alarm-set` reaches the sleeper alone, so nobody else learns of the choice.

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
- It is the state now. It teaches the coming person memory nothing, because rows come from facts only (`person-memory.md` §3.2).
- A model is no longer consulted because of bystanders. If it is consulted for another reason while asleep, it still reads who is there.

This is an accepted limit, and it is Q2: a controller that polls the Observation can still see who is present while it sleeps.

### 3.5 Controllers

**D7.** The interim rule D-LDL-6 is removed in the same PR, with no replacement: both drops in `seat.py` and `lockstep.py` and the
`asleep_dropped` counter. The two report scripts keep reading the counter from old logs. An arrival heard while awake may still
prompt one thought just after falling asleep, as anything heard awake does.

**D8. One controller must learn the new day in another way.** The `publish-notice` filler is prompted by the fact `day-began`, at
midnight. A clerk who sleeps then would never be prompted again. Today that clerk is consulted in their sleep. The filler will
instead be due at the first Observation after waking whose `calendar-day` differs from the last day it handled. The place the
clerk is in discloses that record. A clerk who is awake at midnight is prompted as today.

| Controller | Effect |
| --- | --- |
| `rule`, `motivated` | They decide from the Observation, so their acts do not change |
| MT-2 `drive` (#871) | It asks `admits`, so a sleeper is not consulted about bystanders. Nothing to change |
| `lm` | Fewer facts in memory, no thought about arrivals while asleep, D8 |
| Outside agents, human players | The event feed is quiet while asleep. The room stays visible. Resuming a stream gives the same facts |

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

The same holds for other public facts: weather, daylight, the day, prices and happenings are visible as state where the person is.

### 3.7 Dormant and destroyed persons

**D10. Not in the first version.** No shipped pack makes a person dormant or destroys one: `World::destroy_entity` has no caller
outside tests, and nothing sets `Dormant`. A change of lifecycle is also not a fact today, so the offline readers could not know of
it, and the five readers would disagree. The design that lets persons leave a world (A-1, #687) must state such a fact. Its pack
can then close the person's senses through the same catalog.

## 4. Consequences

| Area | Change |
| --- | --- |
| Log | No fact is added or removed. `alarm-set` gains one field when senses are closed |
| Saves | The resolved `sleep` section gains a field, so its schema goes from 2 to 3 and `sleep`'s version from 3 to 4. A world with `sleep` that was saved before is refused by name, as in `ARC-370`. Old saves can still be read offline, and give the same perceived facts as before, because the field is absent |
| Committed saves | `visitor-in-flats/market-town` is made again. `pre-fe-save` and `pre-n2-market-town` exist to be refused and stay |
| Goldens | Fingerprints of histories in which somebody sleeps change once. A golden of `mineworld perceived` changes only where somebody slept. Every changed line is explained in the PR by a held-back fact or by the new field |
| Person memory (MA-2a, `ARC-405`) | It asks `admits` for each fact, so it needs no edit. A sleeper gets no `price-at` row from a sale beside them, and no `ballot-result` or `provision-in-force` row from a ballot that closes in the night. Their Observation still shows the rule in force. Forgetting happens at the first *perceived* taught fact of a day, so for a sleeper it moves to after waking |
| Order with MA-2a | Either may merge first. The second one regenerates the goldens. Rows are state and are computed from this rule, so the rule must not change without a new `sleep` version |
| Experiments | Sessions before and after cannot be compared on who knew what. Reports state the switch |
| Specifications | `ARC-408`; `ARC-43` gets a pointer; `CORE_CONCEPTS.md` (Visibility): one sentence that senses can be closed; `MODULE_SPEC.md` §8.1 and `server/PROTOCOL.md` §5.8: the table of §3.1; the reference of `sleep.yaml` |
| Audit | Row D-7 closes when T7 and T8 have been measured |

**Emergence rules (§23).** The rule is class (a), owned by one pack and declared with its parameter (E-2). It chooses nothing for the
person. A person perceives the effect as an ordinary consequence of sleep (E-3). It removes a patch (E-1).

## 5. Work

One PR, four commits:

1. `presence`: the catalog, the closed set in `Whereabouts`, the rule of D1. With no entry registered, all output is byte-identical.
2. `sleep`: the parameter, the field, the entry, the installed-set line, `ARC-408`, the specifications.
3. `lm-controller`: remove D-LDL-6, and D8.
4. The remade save and goldens, each with its reason.

## 6. Acceptance

| ID | Test | Mutant it must catch |
| --- | --- | --- |
| T1 | Ann sleeps and Ben is awake in one room. Cat enters, talks to Ben, buys bread. Ben learns all of it, Ann nothing | the `Place` row of D1 removed |
| T2 | A ballot closes while Ann sleeps: she does not learn `ballot-closed`. After waking, her Observation shows the provision in force | the `Public` row removed |
| T3 | Ben talks to Ann: she learns the line, wakes, and learns the next arrival. With `woken_by_talk: false` she learns the line and sleeps on | participants also cut |
| T4 | A sleeper who is moved aside learns it. Their wage and a subscribed notice reach them | subjects or `Entities` cut |
| T5 | One history with sleeps, wakes, an involuntary sleep and a restart in mid-sleep: live server, lockstep, resumed stream and `mineworld perceived` give the same facts to every person, and the seed equals the fold after every fact | `closed_in` returns nobody |
| T6 | `perceives_while_asleep: true` gives today's perceived facts and an `alarm-set` with today's bytes. A scoped entry closes one class only | the scope ignored |
| T7 | LM seat, scripted model: arrivals beside a sleeper cause no consult and are not in the seat's memory, with the controller's drop gone | the rule off by default |
| T8 | A clerk asleep at midnight is prompted once after waking; a clerk awake at midnight once at midnight | the fact alone as the trigger |
| T9 | `mineworld perceived` on a save made before this change prints what it printed before | an absent field read as closed |
| T10 | Removability: a world without `sleep` runs and gives today's bytes | |
| T11 | A process that never registers the catalog refuses a world with `sleep`, and names the reason | the check removed |

`evidence/asleep-perception/count_asleep.py` runs again on the first session after the merge; `held_back` must be 0. No paid model
run is needed.

**Stop and ask** if a fact is found that a sleeper must learn and that names them neither as participant nor as subject; if the
kernel would have to change; or if a client turns out to draw state from public events instead of the Observation. The audit
searched the controllers, the clients and the SDK for the public event names and found only the `day-began` reader of D8.

## 7. Left out, and why

| Left out | Reason |
| --- | --- |
| Noise that wakes people | The world has no loudness, and thresholds differ with the sound and the time of night [R5], [R6]. It needs its own design with `sleep` as the owner |
| Half-heard speech, dreams | Nobody has asked for them, and [R1] says such words are not remembered |
| Forgetting the last minutes before sleep | [R7], [R8]. A question for the memory design |
| A line to a sleeper who is not to be woken | With `woken_by_talk: false` the line is still learned, as today |
| Reading a letter or notice only after waking | It reaches the sleeper at once, as today, so a memory may date it at 03:00 |
| Acts offered to sleepers (#810) | What one may *do* asleep is a different rule from what one perceives. Q4 |
| Dormant and destroyed persons | §3.7 |
| `sleep` disabled during a run while somebody sleeps | Disabling is not a fact, so a fold cannot see it. The person's senses would stay closed until the pack is enabled again and they wake. The implementation states this limit in the pack's documentation |

## 8. Questions for the operator

| ID | Question | Recommendation | Cost of the recommendation |
| --- | --- | --- | --- |
| **Q1** | Is the rule on by default? | Yes. A world can switch it off | Histories with sleep change once. Existing saves of worlds with sleep must be made again. That second cost is the same if it is off by default |
| **Q2** | Should a sleeper's screen, and what an agent reads, still show who is in the room? | Yes, for now | A controller that looks at the room while asleep can see who is there. It learns no fact from it |
| **Q3** | Somebody sleeps through a ballot's close. Is it enough that they see in the morning whether the rule is in force, and hear the count from others or, later, look it up in the town's records? | Yes. No message on waking | Until the records exist, the count may never reach them |
| **Q4** | #810: sleepers are still offered acts such as posting a notice. A separate small design with one general rule: asleep, one is offered only what `sleep` offers? | Yes, separately and after this one | Until then a sleeping clerk can post a notice, though D8 no longer prompts it at midnight |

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
| Red-team review of this draft | [ ] |
| Operator rulings Q1 … Q4 | [ ] |
| Implementation (§5) | [ ] |
