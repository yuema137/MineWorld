# Every person remembers: one memory model for all Controllers

## DRAFT: for the operator's rulings. Not frozen; nothing here is implemented.

**Request (operator, 2026-12-23, translated):** "Think further about how to make this more generic, so that every person has
long-term memory", and also a world knowledge base people can search. This document is about what **one person remembers**. The
knowledge base is a separate design (#883); §3.8 states where the two meet.
**Audit base:** `origin/main @ 31d5ce1a8`; the `drive` Controller on its own branch (#871, `6f576bf3d`).
**Evidence date:** 2026-12-23. Every behavioural figure is EXPLORATORY (trial build, no pre-registration).
**Extends:** [`memory-architecture.md`](memory-architecture.md) (AGREED DIRECTION; Q-MA-1 … Q-MA-11, stages MA-0 … MA-8). That document
stays as it is until the questions of §9 are ruled.
**Decision records proposed:** `ARC-405` (recollection), `ARC-406` (memory home, schema 7). `ARC-401`, `ARC-402`, `ARC-410` and `ARC-411` are proposed by the companions below.
**Companions, not repeated here:** `pr-da-words-and-act.md` (words and an act in one answer; **a person's own reason for an act**) and
`pr-fn-felt-needs.md` (recurring needs), both in #882; [`pr-fr-worded-facts.md`](pr-fr-worded-facts.md) (owners word their facts, #861).
**Binding:** [`CORE_CONCEPTS.md`](../../../docs/CORE_CONCEPTS.md) §§4.6, 5, INV-1, INV-4, INV-11, INV-13;
[`ENGINEERING_RULES.md`](../../../docs/ENGINEERING_RULES.md) §23 (E-1 … E-9); [`ARCHITECTURE.md`](../../../docs/ARCHITECTURE.md) §9.3;
`ARC-25`, `ARC-27`, `ARC-43`, `ARC-86`, `ARC-87`, `ARC-98`, `ARC-100`, `DEP-58`.

---

## 1. The design in short

1. A person's memory has two parts. **Recollection** is what they hold of what they perceived: typed, small, the same for every Controller.
   **The memory home** is what a language model adds: exact words, episodes, interpretation, told-by beliefs, a self-narrative.
2. Recollection belongs to the **Person**. A new optional System Pack, `recollection`, owns it, as `relationships` owns familiarity. It survives a restart
   and a change of Controller because it is ordinary world state.
3. It stores one kind of row: *subject, slot, value, source, when, how often, which facts*. "Bread at Everyday Mart: 2.67, I bought it there, day 1 22:36" is a row.
   So is "Ballot 1: I voted yes".
4. **The pack that owns a fact declares what it teaches.** The recollection pack knows no price, vote or meal.
5. A row exists only if the person was in the fact's audience (`ARC-43`), or saw the state on arriving at a place.
6. A new value closes the old one. Unrepeated rows fade at a computed instant. No model is involved.
7. Q-MA-8's ban stands: no Controller gets a private store. What changes is its conclusion, that such people *need* no memory.
8. **Build MA-1 first** (repair what the memory home hides and drops), **then MA-2 as the recollection pack**. MA-4 follows, then what is left of MA-5, then MA-6.

## 2. Audit

### 2.1 What each Controller can remember today

| Controller | Within a day | Over days | After a restart | After a change of Controller |
| --- | --- | --- | --- | --- |
| LM seat | its home: last-day records, episodes, people met (`memory/retrieve.py`) | episode lines, people counts, the first 4 exchanges per person (`forgetting/consolidate.py`) | kept: the home file and its cursor | the home stays with the seat and catches up from the perceived stream. Nobody else can read it |
| `rule`, paced (`mineworld run`) | nothing of its own; reads `ConversationHistory` (32 lines) and `relationships` | only what those two Systems keep | the same, since `decide` is a pure function (`ARC-27`) | the same |
| `rule`, reactive (hosted) | also which line it answered (`rule-controller/src/lib.rs`, `answered`) | nothing more | `answered` is lost; replaced by the binding instant (`since`) | the same |
| `motivated` | nothing of its own | as `rule` | the same | the same |
| `drive` (#871) | nothing of its own. It may walk again to a shop it found sold out (its gap G-MT2-5) | as `rule` | the same | the same |
| Outside agent over MCP | an inbox of 512 perceived facts (`clients/agent/.../inbox.py`) and its own notes, outside MineWorld | its own business | the inbox is lost; the reliable stream can be read again from a cursor | nothing passes on |
| Human | their own head, and what the client shows now | the same | the same | nobody taking over learns what they saw |

Three facts behind the table:

- **F-PM-1. The shop memory ruled in Q-EM-10 is not built.** `rule` still reads `shop-stock`, which tells everyone the stock of every shop everywhere
  (`rule-controller/src/fetch.rs`). That is privileged knowledge under E-9.
- **F-PM-2. An in-process Controller receives no facts at all.** `presence::observe` leaves `events` empty (`systems/presence/src/observe.rs`). `rule`, `motivated` and
  `drive` could not remember an event even if they were allowed to.
- **F-PM-3. The direction has already been ruled once.** The frozen `drive` conversation design defers "my own experience" "until a world-side, holder-only memory of one's own
  facts exists", "a pack of its own" (`pr-mc2-drive-conversation.md`, Q-MC2-1, on the `drive` branch). This document is that memory.

Meanwhile each pack grows its own small memory: 32 heard lines, a frozen `said` record, acquaintances, soon visited shops. Each has its own bound and forgetting rule.

### 2.2 What language-model people lose: the recorded sessions

Sources: seven recorded sessions of the v2.3 trial, 3 world days each. Market Town: 5 sessions, 55 LM seats, 6,625 consults. Larkfield: 2 sessions with about 30 people each.
Counted from the saves, the memory homes and the decision logs, with no model call.

**F-PM-4. A person's own acts are almost never in front of them.** Share of consults in which at least one shown memory line states one of the person's own acts of that kind:

| Own act | Market Town, acts < 24 h old | > 24 h old | Larkfield, < 24 h | > 24 h |
| --- | --- | --- | --- | --- |
| bought something | 8 % (of 2,651 consults) | 3 % | 15 % | 9 % |
| ate or drank | 16 % | 5 % | 19 % | 17 % |
| was late for work | 9 % | 7 % | 12 % | 2 % |
| voted | 11 % (of 783) | **0 %** (of 403) | — | — |

The pattern matches today's wording of each fact. A better-worded act would be found by this count only after its pattern is updated.

**F-PM-5. The main cause is a rule, not a shortage of space.** Of 15,470 pairs of a purchase and a later consult within 24 h, 7 % were stated. **52 % were hidden because an episode
line that covers them was shown**, and that line does not mention them. 40 % did not fit, or had been merged at midnight. Two lines of code cause the 52 %:

- `retrieve.py` `_recent` leaves out every record inside a shown episode's range, on the assumption that the episode line tells it;
- `compress/summarize.py` builds that line from a head, two counts and **one** gist, `(theirs or notable)[-1].gist`: the last thing *somebody else* did. A person's own act is never chosen while
  anybody else did anything.

```text
Day 2, 12:00–12:06, Station Hall: with Ivan Petrov; 14 notable moments, 6 mine; I talked with Ivan Petrov, … (9 exchanges)
```

One of those 14 moments, at 12:02, was "I voted yes on ballot 1."

**F-PM-6. After midnight nothing typed is left.** At the end of the five Market Town sessions the homes still stated 0 of 395 purchases from earlier days, 8 of 34 votes, and 17 % of the lines
said to a person (1,524 whole lines, 761 inside episode text, of 13,176). The rest is a count.

**F-PM-7. What is shown often names nothing.** 23 % of last-day lines and 38 % of episode lines say "someone", "an item" or "somewhere"; so do 7 % of the people lines. "I bought an item from
someone for 249" was soup, 2.49 dollars, at the café. 18 % of the last-day section's bytes repeat a line already in it ("I arrived at High Street", up to ten times). FR-1 and FR-2 repair the names.
They do not repair F-PM-5 or F-PM-6.

**F-PM-8. Old words outlive the truth.** Bob, Market Town, seed 101:

| When | What happened | What he was shown |
| --- | --- | --- |
| day 2 12:00 | he tells Ivan "I haven't voted" (true) | — |
| 12:02 | the fallback `rule` votes *yes* for him | — |
| 16:01 | "I went for enacting the lateness fines. Being late to a shift is a real problem …" | "I have voted", without the choice. **He guessed his own vote**, happened to be right, and gave a reason nobody had |
| day 3 12:17 | "I haven't voted on the lateness-fines ballot yet" (false) | "I have voted", and his own line of day 2 12:00, which he quoted as proof |

The first exchanges with a person are kept for good, so that line keeps coming back while the vote is gone. In 22 of 1,186 consults after a person's own vote, a line of theirs saying they had not voted was shown.
Note the limit: the correct statement was on his page and he still erred. Showing the truth is necessary. It is not proved sufficient.

**F-PM-9. Purposes and promises.** Plans to eat that come to nothing are the companion's subject (its F-DA-3, F-DA-4). On promises to others the runs are too short to judge: a word scan found one debt, promised
40 times in one talk at the end of a session and never repaid.

**F-PM-10. A conversation loses its edges** (#824): the midnight pass keeps the lines and drops the pack's `conversation-started` and `conversation-ended` facts.

## 3. One memory model

### 3.1 Two parts

| | **Recollection** | **Memory home** |
| --- | --- | --- |
| Holds | what I last knew of a thing, and what I did or had done to me | exact words, episodes, chapters; later told-by beliefs and a self-narrative |
| Who has it | every Person in a world that installs the pack | LM seats |
| Owner | the `recollection` System | the Controller |
| Written by | owners' declared lessons, from facts the person perceived | the host; a model may propose, within a budget |
| Forgets | by a pure rule in the reduction (§5.3 place 1) | by the seat's memory policy (§5.3 place 2) |
| Replay | re-executed with the world, checked by its digest | rebuilt from the perceived stream |
| New Controller | continues, with nothing to hand over | starts empty, or continues if the seat returns |

The line between them is **interpretation**. A typed fact teaches by rule, and any Controller can use it. A sentence teaches only somebody who can read it. So nothing that needs a language model enters
Recollection, and nothing any person could know by rule stays only in a model's home.

This moves one agreed item. MA-2 placed host-extracted beliefs in the Python home. They would then serve LM seats only, and the same extraction would be written a second time in Rust for everybody else.

### 3.2 One row

```text
subject     a typed reference: a person, place, item kind, organization, ballot, provision, or myself
slot        <namespace>.<slug>, declared by the pack that owns the fact          e.g. economy.price-at, governance.my-vote
key         for a slot with one value per something: the item at a shop          optional, declared by the slot
value       the owner's typed value; bounded to 64 bytes encoded
source      mine | happened-to-me | witnessed | read
first_at, last_at, count
cites       the first and the newest fact's EventId
before      the value this one replaced, and when: one step, no longer chain
```

- `(holder, subject, slot, key)` is unique. A different value closes the old one into `before`; the same value raises `count` and `last_at`. Contradiction is a key collision, never a judgement.
- **Own deeds need no second table.** "What I last ate", "how I voted on ballot 1", "how often I was fined" are slots about me or about the ballot.
- `source` is the source type of MA-1 for typed facts. `told` is not in the list: a sentence is interpreted in the home (MA-4). A typed channel, such as a notice, is `read`.
- Not stored: a confidence number, the driver of the act, anything the person did not perceive.

### 3.3 Owners declare lessons

```rust
/// What a pack's facts teach a person who perceived them. Registered with the installed set, like `PerceptionProvider`.
pub trait LessonProvider {
    /// The slots this pack owns: value kind, key kind, how long a row is held, how it is worded.
    fn slots(&self) -> Vec<SlotDeclaration>;
    /// What `fact` teaches `learner`, who is already known to have perceived it. Usually nothing.
    fn teaches(&self, world: &WorldRead<'_>, fact: &EventEnvelope, learner: EntityId) -> Vec<Lesson>;
    /// What `learner` sees of this pack's public state on arriving at `place`: a shop's shelf and its posted hours.
    fn seen_at(&self, world: &WorldRead<'_>, learner: EntityId, place: PlaceId) -> Vec<Lesson>;
}
```

- The recollection pack asks the audience rule first, then the owner. An owner cannot teach somebody who was not there.
- `seen_at` runs at the arrival fact, so what a person knows of a shelf does not depend on when their Controller was asked. It is the general form of Q-EM-10's shop memory.
- A slot is worded by its owner through FR-1's Wording, with typed references that the reader resolves to names it knows. The pack holds no sentence.
- Adding "I know which door is locked" is one slot in the pack that owns doors, and no edit here (change amplification, `CLAUDE.md` §4 rule 5).

First slots:

| Pack | Slots |
| --- | --- |
| `economy` | `price-at` (item, shop), `on-sale-at` (seen on the shelf), `hours-of`, `i-bought` (item), `i-was-paid` |
| `consumption` | `i-last-ate` |
| `governance` | `my-vote` (ballot), `ballot-result`, `provision-in-force` |
| `employment` | `i-was-late`, `i-was-fined` (rule), `works-at` (somebody I saw on shift) |
| `presence` | `last-seen` (a person entering a place; not every step on a street) |

`conversation` and `relationships` keep what they own. Whether their stores later become lessons is a clean-up, not part of this design.

### 3.4 How it is used

| Reader | Use |
| --- | --- |
| Any Controller | the component `recollection` on their own entity in the Observation. Disclosed to the holder only |
| LM seat | a section "What I know" of at most 800 bytes: rows whose subject is present, is named in the words just heard, or is on offer here; then the newest own deeds. Not shown twice when the home also has it |
| `rule` | its fetch rule reads `on-sale-at` in place of the global `shop-stock`; with no row it walks to a shop whose posted sign says food, as `drive` does |
| `motivated`, `drive` | walk filters and considerations over a row's presence and value; `drive`'s "own experience" sentence (its deferred candidate kind) quotes the slot's Wording |
| Outside agent | the same component through its tools, so it also knows what "its" person learned before it connected |
| Human | the same data in a client panel, later. A player who takes over Alice may read what Alice knows |

A row states what was perceived and when. It never says what to do (E-5). A price seen two days ago is shown as two days old.

### 3.5 Forgetting

```text
held_until = last_at + held_days(slot) × min(count, 8)          integer world seconds; the pack may scale it per class of person
```

- After `held_until` the row is not disclosed, and the next write to that person removes it. No fact is recorded, as with `relationships` (`ARC-86`).
- `held_until` is also published on the host-only occasion channel of #871, because `drive` must see the same view at every consult rhythm.
- At most `rows_max` rows per person (default 128). Beyond it the row with the earliest `held_until` goes.
- Repetition lengthens memory, time ends it, and what the owner calls lasting (a vote, a fine) is held longer. The shape follows Ebbinghaus's curve as replicated by Murre & Dros 2015. The numbers (30 days by default, 180 for
  lasting slots) are **authored, not fitted**; a study that depends on them sets and reports them.
- Every scope can be tuned or removed: slots by id, `held_days`, `rows_max`, a per-class scale, the pack itself. A world without the pack is valid, and bundled worlds do not change until one installs it.

People here fade but do not misremember a value. Talk of the Town mutates beliefs at random (§6). That is a later option for a study that asks for it (G-PM-2).

### 3.6 A change of Controller

Recollection is the Person's, so an LM person whose seat falls back to `rule` still knows the shops they visited, a player who takes over inherits it, and the LM reads afterwards what happened in between. The home continues
from its cursor, as today. MA-1 adds, for the home, which acts its own consults chose, so an act by the fallback is no longer indistinguishable from a decision (§5.1 D3).

### 3.7 Why world state, and not a store per Controller: does Q-MA-8 change?

**The ban stays; its premise falls.** Q-MA-8 ruled: no memory home for `rule` and `motivated`, because a private store would be a second history. Q-EM-10 later ruled that `rule` must remember its shops, and E-9 that every Controller kind keeps the
memory it needs. Both hold if the memory is the Person's and not the Controller's.

| | **A. System Pack (recommended)** | B. A shared fold in the host | C. The Python home for everybody | D. A small memory in each pack (today) |
| --- | --- | --- | --- | --- |
| What | §§3.1 to 3.6 | a Rust library folds each person's perceived facts in every host process, and rebuilds them at start | rule people run a cognition process | `economy` remembers shops, `conversation` remembers `said`, and so on |
| Second history? | No: a reduction of the log, in its journal and digest, citing EventIds. The log wins | No: a derived cache. But it is outside the digest, so two hosts can differ unseen | Yes, in the ruling's sense | No |
| Determinism and replay | the world's own; every golden file checks it | must be kept equal across four hosts (`run`, lockstep, server, tools) | the home is deterministic, but a model-free world would need Python | the world's own |
| Restart | from the snapshot | the whole log is folded again. This is done today for joined seats: about 373,000 facts for 300 days of a small town | a file per process | from the snapshot |
| A shelf seen on arrival | read at the arrival fact | not in any fact; it would depend on when the Controller was asked | the same problem | possible |
| New Controller | nothing to do | nothing to do inside one host | lost, or a handover protocol | nothing to do |
| Cost | save bytes; one more pack; a text change in §§4.6 and 5.3; one builder method in the kernel | no save bytes and no contract change | a process and about 0.26 of the unshared store per person | each new topic is new code |
| INV-4 risk | another System could read a person's memory. Refused: the pack exposes no read contract, and a dependency on it is an architecture error | none | none | the same as A, spread over packs |

**Why the companion's argument does not apply.** It keeps a person's *reason* out of the world, because private thought must not become world state. Agreed. Recollection holds no thought: only a reduction of perceived facts that are already in the world.
`relationships` and `ConversationHistory` are the precedents, and §5.3 names this class: "System-owned person state".

**When B would be better:** if save size or the INV-4 boundary weighs more than one checked mechanism. The row, the lesson trait and the forgetting rule are the same in both, so B can replace A without changing a pack that teaches. The shelf would need its own fact.

**Kernel.** `SystemDeclaration::subscribing_to` takes a Rust type. The pack must subscribe to kinds it learns from the installed set, so the builder needs one method that takes an `EventTypeId`. The kernel learns no new idea.

**Text changes that come with A:** CORE_CONCEPTS §4.6 kind (iv) splits into *recollection* (owner: its System) and *interpretation* (Controller-side), and §5.3 names recollection in place 1. `Recollection` becomes a defined term. INV-4 is unchanged.

### 3.8 Where it meets the other designs

- **A person's own reason for an act** and "I have arrived; I came to get something to eat" belong to `pr-da-words-and-act.md`, in the Controller's home, keyed by the act's fact. This design adds no purpose, plan or intention slot. MA-5 therefore shrinks to
  **promises between people**, after the Agreement pack exists.
- **World knowledge base** (`shared-knowledge.md`, #883): looking something up is an act, and each entry read reaches the person as its own fact. What they keep of it is a row with source `read`, by the ordinary lesson route, plus
  the fact in an LM person's home. The archive never reads anybody's memory, and memory never queries the archive. Its *filers* and these *lessons* are the same idea, the owner describing its own fact, for two readers. They stay two declarations,
  because what is published and what one person learns differ, but they should share the subscription and the typed references. Whichever is built first adds the kernel builder method once.
- **Wording:** FR-1 and FR-2. Recollection stores values, never sentences, so a wording fix also repairs old memories.

## 4. What to build first

| Order | Stage | Why here | Reaches |
| --- | --- | --- | --- |
| 1 | **MA-1, widened**: the home shows what it holds, keeps a day's telling moments, knows where a talk began, and which acts were chosen | 52 % of the missing purchases are in the store and hidden by one rule. Python only, no world change, no paid run to prove it | LM people |
| 2 | **MA-2 as the pack**: 2a pack, trait, `economy`, `consumption`; 2b `governance`, `employment`, `presence`, the LM section; 2c `rule` uses remembered shops and the global `shop-stock` ends (Q-EM-10) | the only step that gives everybody a memory; also carries `drive`'s own experience | everybody |
| 3 | **MA-4** told-by beliefs in the home, with the same row and source `told-by <person>` | how opinion and rumour spread. 83 % of what people were told on earlier days is only a count, so this needs a stored text to quote: step 1's kept lines | LM people |
| 4 | **MA-5**, reduced to promises between people | needs Agreements, and runs long enough to see a promise broken | everybody |
| 5 | **MA-6** reflection and self-narrative | it builds on 1 to 3. Reflection over the present memory would summarise counts | LM people |

The agreed order (MA-1, MA-2, MA-4, …) does not change. The content of MA-1, the place of MA-2 and the size of MA-5 do.

## 5. PR designs

### 5.1 PR MA-1: the memory home shows what it holds (schema 7, `ARC-406`)

| ID | Decision |
| --- | --- |
| D1 | **A line hides only what it says.** `_recent` leaves out a record only when a shown line contains that record's gist, no longer whenever it covers its range. Equal gists of one day become one line with a count and the newest time |
| D2 | **An episode tells its most important moment, whoever did it.** The gist is chosen by the host's importance, then own before others, then newest. The two counts stay |
| D3 | **Which acts I chose.** One row per fact of my own whose cause is an `ActionId` my consults submitted: the consult and its resolved recalls. This replaces the capped `SaidFrom` log (the agreed MA-1). An own act without a row was made by another driver. It is reported in the inspection tool and the exports. What the person sees is Q-RM-5 |
| D4 | **Source type** (`mine`, `happened-to-me`, `witnessed`, `told-by`, `read`) per held fact, from the envelope and the renderer |
| D5 | **Telling moments.** `consolidate` gains `moments_per_day` (8) and `per_kind` (2). Each day's most important notable records, at most two of one event kind, stay as records until their episode merges into its chapter (8 weeks). `per_kind` keeps talk, which scores highest, from taking every place. `0` is today's rule exactly |
| D6 | **A talk keeps its edges** (#824): an episode stores the first and last instant of each conversation it holds, from the pack's own facts |
| D7 | **A line's length is its renderer's choice**, 160 bytes by default and at most 280, inside the same section budgets. The knowledge-base design asks for this: a looked-up rule cut at 160 bytes loses its terms |

- **Paths:** `memory/retrieve.py`, `memory/home/schema.py`, `compress/{episodes,summarize}.py`, `forgetting/consolidate.py`, a new `memory/provenance.py`, `controller/provenance.py` (moved), `inspect/`.
- **Unchanged:** the 6,000 byte ceiling, the 20 MiB bound, coverage, rebuild identity, no model call. A schema 6 home is rebuilt from the perceived stream, never migrated.
- **Prompt change:** yes, for LM seats; the golden prompt renders are recorded once. Runs are compared only within one build. D1, D2 and D5 can be switched, so each can be an experiment arm.

| Test | Proves | Mutant |
| --- | --- | --- |
| T-1 | Bob's second day, from a recorded stream: "I voted yes on ballot 1" is shown at 16:01 and on day 3 | `_recent` hides by range again |
| T-2 | ten equal arrivals take one line, and an older distinct record then fits | no folding |
| T-3 | an episode with a vote and later small talk tells the vote | `(theirs or notable)[-1]` |
| T-4 | a day of 60 lines and one purchase keeps the purchase | `per_kind` ignored |
| T-5 | an act by the fallback has no row, one by a consult has, also after kill and resume | the link kept in process memory |
| T-6 | a talk across midnight still has its start | the edge facts dropped |
| T-7 | the 30-day rebuild is byte-identical and every bound holds; nightly at 300 days | a tie broken by insertion order |
| T-8 | the measures of §7 on stored recordings; M-1 and M-2 improve over the stored baseline | — |

**Stop if** a section cannot stay under its present budget, or provenance needs a fact the wire does not carry (`caused_by` and `provenance` are on `PerceivedEvent` today).

### 5.2 PR MA-2a: the `recollection` pack, taught by `economy` and `consumption` (`ARC-405`)

**Depends on** FR-1 (Wording) and #871 (occasion channel).

| ID | Decision |
| --- | --- |
| D1 | `systems/recollection`: component `Recollection` per Person (rows of §3.2, sorted), one reducer, one disclosure to the holder, no action, no fact of its own except its configuration |
| D2 | `LessonProvider` and its types live beside `PerceptionProvider`; the installed set collects the providers. The kernel's builder method comes in its own commit |
| D3 | Learners are found through `presence::audience::admits` at the fact, so live, resumed and offline agree. `Public` facts teach only when their slot says so: otherwise every price change would write a row for everybody |
| D4 | Slots of `economy` and `consumption` from §3.3, `seen_at` for the shelf and the hours |
| D5 | `configure/recollection.yaml`: `rows_max`, `held_days` per slot, per-class scale, slots off. Values and sources generated into the reference |
| D6 | `mineworld recollection SAVE --person P --at T` prints rows with their facts. Read only |

**Integration checkpoint (real binary, no model):** three `rule` people, two shops, 10 days.

```text
Ann buys bread at the mart → row price-at(bread, mart) = 2.67, i-bought(bread)
the mart changes the price while Ann is away → her row still says 2.67; Ben, who was there, holds the new price
Ann returns → the new value, `before` = 2.67
kill and resume at the price change, at a fade instant and between two facts of one dispatch → byte-identical save
Ann's seat changes from rule to motivated on day 5 → her rows are the same bytes before and after
day 40 without another visit → the row is gone from her Observation; the purchase still resolves in the log
```

| Test | Proves | Mutant |
| --- | --- | --- |
| T-1 | the checkpoint above | — |
| T-2 | a secret value in a fact outside a person's audience never reaches a row, an Observation or a prompt | `admits` skipped |
| T-3 | a row for another holder is never disclosed | holder check removed |
| T-4 | `drive`'s decisions are identical at every consult rhythm over a fade | `held_until` not published |
| T-5 | a hostile provider (4 KiB values, 10,000 lessons, undeclared slots) is refused by name; bounds hold | a missing bound |
| T-6 | a world without the pack is byte-identical to today; with it, removing one slot changes no other row | — |
| T-7 | 100 people, 30 days: time per fact, save growth and snapshot size, against `AC-SAVE-1` | — |

**Stop if** a System needs to read `Recollection`; the save growth gate cannot be met by lowering `rows_max` or by teaching fewer kinds; or a disclosure of 128 rows slows a hosted client's updates measurably (then only rows relevant to the place are pushed, and the rest is asked for).

## 6. Prior work

Opened for this document on 2026-12-23. The earlier document's list (checked 2026-12-05) is not repeated.

| Source | What it shows | Use here |
| --- | --- | --- |
| Ryan, Summerville, Mateas & Wardrip-Fruin 2015, *Toward Characters Who Observe, Tell, Misremember, and Lie* ([AAAI](https://cdn.aaai.org/ojs/12825/12825-52-16341-1-2-20201228.pdf), read in full) | Town characters without a language model hold belief facets: owner, subject, type, value, **predecessor**, evidence with source, place, time and decaying strength. Observation, statement, lie, mutation, forgetting | **The closest relative.** We take the facet, the predecessor, evidence and fading. We leave out random mutation and confabulation for now. They store whether a belief is accurate; we never do |
| MEME, Jung et al. 2026, [2605.12477](https://arxiv.org/abs/2605.12477) (abstract) | Six memory systems: 3 % on questions where a changed fact changes another, 2 % where an old answer becomes uncertain, although plain recall was adequate | Our measures M-3 and M-4. Evidence that text memory alone does not keep state current |
| Singh 2026, [2606.22030](https://arxiv.org/abs/2606.22030) (abstract) | Weighted belief updating is hardly better than last-write-wins, unless evidence conflicts and sources differ in reliability | Last-write-wins for typed facts. Weigh sources only in MA-4 |
| Belief Memory, Liao et al. 2026, [2605.05583](https://arxiv.org/abs/2605.05583) (abstract) | Several candidate beliefs with probabilities, against self-reinforcing error | Reference for MA-4 |
| Kumiho, Park 2026, [2603.17244](https://arxiv.org/abs/2603.17244) (abstract) | Formal belief revision over immutable versions; needs two database servers and model calls at write | Confirms closing instead of deleting. Not adopted |
| SodaMem, Wan et al. 2026, [2608.08055](https://arxiv.org/abs/2608.08055) (abstract) | Every fact carries a source span and three times; SUPERSEDES edges | The same shape, written by a model |
| Agent Zero Memory, Wu & Zhu 2026, [2608.29606](https://arxiv.org/abs/2608.29606) (abstract) | Timeline, entity graph and curated facts side by side; answers may cite only opened evidence | Supports two parts instead of one store |
| ID-RAG, Platnick et al. 2025, [2509.25299](https://arxiv.org/abs/2509.25299) (abstract) | Identity kept apart from memory is recalled better | Persona stays with its own System; MA-6 |

**Tools** (project pages opened 2026-12-23; verdicts under [`REUSE_POLICY.md`](../../../docs/REUSE_POLICY.md), extending `DEP-58`; no new dependency)

| Tool | Now | Verdict |
| --- | --- | --- |
| Graphiti | Apache-2.0; an LLM is required at ingest; a graph database is required, now with one embedded option | Method already adopted (validity, closing). Code declined: the server objection is weaker than on 2026-12-05, the LLM one is not |
| Mem0 | Apache-2.0; an LLM is required. Its new algorithm only **adds**: no update, no delete | Declined. Our earlier objection to DELETE no longer applies; model-written storage still does |
| Letta | Apache-2.0; the former API server is retired, and work continues in an agent harness | Declined, as before |
| Mnemosyne | MIT; one SQLite file with FTS5; an LLM is optional; validity dates; embeddings for vector search | The nearest to our home, but single-owner. No audience rule, no replay identity. Declined; ours already does this part |

No tool was found that gives many people in one replayable world separate memories limited to what each perceived. That part is ours to build, and it is small: a table, a trait and a reducer.

## 7. Measuring memory quality

A tool reads a **recorded session** (save, homes, decision logs) and needs no model. It derives questions from the log ("what did P last pay for bread, and where?"), and checks the stored rows and the lines shown at each recorded consult. After a change it re-runs ingestion,
retention and retrieval over the same stream, so two designs are compared on the same days.

| ID | Measure | Today | Gate |
| --- | --- | --- | --- |
| M-1 | own acts stated when I am asked anything, by age (1, 2, 7, 30, 100 days) and kind | 8 % bought, 11 % voted (< 24 h); 3 %, 0 % after | reported; must not fall |
| M-2 | acts held but hidden by a shown line | 52 % of purchases (< 24 h) | **0** after MA-1 |
| M-3 | currency: when a stored statement is out of date, the present value is shown with it | in 22 of 1,186 consults after a vote, an outdated "I haven't voted" of one's own was among the memory lines | 100 % for typed slots after MA-2b |
| M-4 | "I do not know": no line about anything not perceived, or faded | exact for facts today | 100 % |
| M-5 | lines with a name for everything the person knows by name | 23 % and 38 % nameless | reported (FR-2) |
| M-6 | what I was told: held as words, as a belief, or as a count | 17 % as words after a day | reported; MA-4 |
| M-7 | attribution: own, told, seen, read | not recorded | 100 % structural |
| M-8 | one person, two Controllers: equal recollection for an equal history | — | byte-identical |
| M-9 | bytes and tokens per person per world day, per part | §8 | bounds as gates |

- **Long horizons without cost:** `rule` and `drive` worlds of 30, 100 and 300 days for M-1, M-3, M-4, M-8 and M-9. The recorded LM sessions are 3 days long and say nothing about weeks. A 14-day LM session is the smallest that would; it is a paid run and is **not** requested here.
- **What only a live model shows:** whether people *use* what they are shown. Reported from the next approved session, never gated: contradictions of one's own recorded acts (Bob's case), answers that state a value on the page, meals after passing a shop they know.
- **Declared before the run:** measures, slots and seeds. `held_days` is never tuned on M-1.

## 8. Cost

Measured basis: 75 calls per LM person and world day in Market Town, 50 in Larkfield; about 3,700 input tokens per call; the memory section is 3,058 bytes at the median. Tokens are estimated at 3 bytes each. Price: that of the recorded sessions, which cost US$0.024 per person-day.

| Per person and world day | MA-1 | MA-2 |
| --- | --- | --- |
| Model calls | 0 | 0 |
| Input tokens, LM people | about 0: the same byte budgets, other lines | at most 270 per call × 75 = 20,000 (+7 %), about US$0.002 |
| Input tokens, all others | — | 0 |
| Bytes | about 1 KB in the home for 8 moments; at most 60 KB at 8 weeks | rows are replaced, not added: at most 128 × about 150 B = 19 KB per person in all |

| People | LM tokens a world day, upper bound | LM cost a world day | Recollection in a snapshot, uncompressed ceiling |
| --- | --- | --- | --- |
| 12 | 240,000 | US$0.024 | 230 KB |
| 30 | 600,000 | US$0.06 | 580 KB |
| 100 | 2,000,000 | US$0.20 | 1.9 MB |

The ceiling is far away in small towns: in the recorded sessions people learned a median of 3 prices (at most 10) and did 4 such own acts a day. Snapshot growth and the time per fact at 100 people are **not measured** (MA-2a T-7). MA-4 will cost model calls; it is budgeted per world day (MA-3) in its own design.

## 9. Operator questions

| ID | Question | Recommendation | Cost |
| --- | --- | --- | --- |
| Q-RM-1 | Should every person have a small memory that belongs to the *person* and is kept by the world, so that it stays whoever controls them? (Q-MA-8's ban on private Controller stores stays) | **Yes** (A in §3.7). B, a cache in each host, keeps saves smaller but is harder to check and cannot remember a shelf | One pack, one kernel builder method, two paragraphs of CORE_CONCEPTS; at most 19 KB per person in a save |
| Q-RM-2 | Should MA-2's beliefs from typed facts live there, and no longer in the language model's own store? | **Yes.** Otherwise the same thing is built twice. Beliefs from *words* stay with the model | None extra |
| Q-RM-3 | Build MA-1 (widened) first, then MA-2? | **Yes.** MA-1 needs no world change and no paid run | Two to four PRs; golden prompts recorded once for MA-1 and once for MA-2b |
| Q-RM-4 | May an unrepeated memory fade after 30 days by default (180 for things like a vote or a fine), as authored values any world can change? | **Yes.** They are declared as authored, not as findings | None |
| Q-RM-5 | When the fallback acted for a person, should that person's memory say so ("I did this without thinking about it")? | **No; mark it only in reports.** The line would be the framework speaking about somebody's mind. The better cure is that a fallback does not vote for people, which is a separate decision | None. Until then such votes stay reported as inputs, not opinions |

## 10. Gaps and risks

| ID | Item |
| --- | --- |
| G-PM-1 | A correct line does not guarantee a correct answer (F-PM-8). Only a live run shows by how much MA-1 and MA-2 reduce contradictions |
| G-PM-2 | People forget but never misremember a typed value |
| G-PM-3 | A person's own old statement that has become false still comes back as words. M-3 shows the present value beside it; nothing deletes the words |
| G-PM-4 | `rows_max` treats all slots alike. A person who sees hundreds of prices could lose a vote before its time. Watch in T-7; a share per slot is the remedy |
| G-PM-5 | An act of the last 24 h was counted by its wording today (F-PM-4). The §7 tool must match by cited fact, not by words |
| G-PM-6 | Two people cannot yet compare what they know. Told-by beliefs (MA-4) and typed hearsay by `drive` come first |
| G-PM-7 | The size of `access_anchor` (#724) is not touched. MA-1 adds no anchor rows |

## 11. Ledger (live)

| Item | State |
| --- | --- |
| Red-team review | [ ] not started |
| Operator rulings (Q-RM-1 to Q-RM-5) | [ ] open |
| Freeze | [ ] not frozen |
