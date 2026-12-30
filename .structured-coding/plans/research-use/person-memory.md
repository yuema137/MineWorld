# Every person remembers: one memory model for all Controllers

## DESIGN FROZEN (operator, 2026-12-23)

**Amended: DESIGN FROZEN (operator approved 2026-12-29, items 14 and 22).** The operator's words: "全部同意" and "方向基本都同意，但是要注意generic 不要hardcode". The first of these answers another question and is quoted for the record; the second approves the items under one condition: generic, nothing hardcoded. The two amendments are Q-RM-6 and Q-RM-7 in §9. Q-RM-6 changes Q-RM-4 for a rule in force; Q-RM-7 changes the criterion of T-11.

The rulings were relayed by the primary coordinator and stand in §9. Frozen are the model of §3, the order of §4, and the scope, tests and stop conditions of §5.1 (MA-2a) and §5.2 (MA-1, reduced). MA-2b, MA-4, MA-5 and MA-6 get designs of their own. Nothing is implemented yet.

**Request (operator, 2026-12-23, translated):** "Think further about how to make this more generic, so that every person has
long-term memory", and also a world knowledge base people can search. This document is about what **one person remembers**. The
knowledge base is a separate design (#883); §3.8 states where the two meet.
**Audit base:** `origin/main @ 31d5ce1a8`; the `drive` Controller on its own branch (#871, `6f576bf3d`).
**Revision:** 4, 2026-12-23. Revision 2 reversed the order of work after the replay of §2.3; revision 3 makes the five corrections of its review and records the rulings; revision 4 is an addition after the freeze, asked for by the red-team check and by #883 (§11). **Evidence date:** 2026-12-23. Every behavioural figure is EXPLORATORY (trial build, no pre-registration).
**Extends:** [`memory-architecture.md`](memory-architecture.md) (AGREED DIRECTION; Q-MA-1 … Q-MA-11, stages MA-0 … MA-8). That document
keeps its text; where the two differ, this one holds: the place of MA-2, the order, and the size of MA-1 and MA-5.
**Decision records proposed:** `ARC-405` (recollection), `ARC-406` (memory home, schema 7). `ARC-401`, `ARC-402`, `ARC-410` and `ARC-411` are proposed by the companions below.
**Scripts and raw figures:** [`person-memory-replay/`](person-memory-replay/) (`replay.py`, `counts.py`, `own_lists.py`, `results-*.txt`).
**Companions, not repeated here:** `pr-da-words-and-act.md` (words and an act in one answer; **a person's own reason for an act**, #891) and
`pr-fn-felt-needs.md` (recurring needs, #882); [`pr-fr-worded-facts.md`](pr-fr-worded-facts.md) (owners word their facts, #861).
**Binding:** [`CORE_CONCEPTS.md`](../../../docs/CORE_CONCEPTS.md) §§4.6, 5, INV-1, INV-4, INV-11, INV-13;
[`ENGINEERING_RULES.md`](../../../docs/ENGINEERING_RULES.md) §23 (E-1 … E-9); [`ARCHITECTURE.md`](../../../docs/ARCHITECTURE.md) §9.3;
`ARC-25`, `ARC-27`, `ARC-43`, `ARC-86`, `ARC-87`, `ARC-98`, `ARC-100`, `DEP-58`.

---

## 1. The design in short

1. A person's memory has two parts. **Recollection** is what they hold of what they perceived: typed, small, the same for every Controller.
   **The memory home** is what a language model adds: exact words, episodes, interpretation, told-by beliefs, a self-narrative.
2. Recollection belongs to the **Person**. A new optional System Pack, `recollection`, owns it, as `relationships` owns familiarity. It survives a restart
   and a change of Controller because it is ordinary world state.
3. It stores one kind of row: *subject, slot, value, source, when, which facts*. "Bread at Everyday Mart: 2.67, I bought it there, day 1 22:36" is a row. So is "Ballot 1: I voted yes".
   A row records what the person perceived, and when. It never says how the world is.
4. **The pack that owns a fact declares what it teaches.** The recollection pack knows no price, vote or meal.
5. A row exists only if the person was in the fact's audience (`ARC-43`). What they see on a shelf becomes a fact of its own, stated to them alone.
6. A new value closes the old one. Rows that are not met again fade by a fixed rule, and forgetting wakes nobody. No model is involved.
7. Q-MA-8's ban stands: no Controller gets a private store. What changes is its conclusion, that such people *need* no memory.
8. **Build the recollection pack first (MA-2).** What brings own acts back is keeping them past midnight with room of their own; repairing the present store (MA-1 as first drafted) hardly does. The replay does **not** say who should keep them. The world should,
   because then everybody has them, not only LM people, they survive a change of Controller, and they are built once (§3.7). MA-1 stays as a smaller, independent PR.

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
Counted from the saves, the memory homes and the decision logs, with no model call. Each fact is counted once; revision 1 counted some of them once per person who perceived them.

**F-PM-4. A person's own acts are almost never in front of them.** Share of consults in which at least one shown memory line states one of the person's own acts of that kind:

| Own act | Market Town, acts < 24 h old | > 24 h old | Larkfield, < 24 h | > 24 h |
| --- | --- | --- | --- | --- |
| bought something | 6 % (of 2,651 consults) | 0 % | 10 % | 0 % |
| ate or drank | 9 % | 0 % | 10 % | 0 % |
| was late for work | 12 % | 0 % | 14 % | 0.1 % |
| voted | 10 % (of 777) | **0 %** (of 403) | — | — |

An act is matched by the fact a line cites, or by its own words in an episode line. Revision 1 matched wording alone and counted a few lines about other purchases.

**F-PM-5. One rule hides half of them, and there is no room for them anyway.** There are 3,870 pairs of a purchase and a later consult within 24 h. In 4 % the purchase was stated. In **52 %** it lay inside the range of an episode line that was shown and does not
mention it. In 43 % it had been merged at midnight or did not fit. Two lines of code cause the 52 %:

- `retrieve.py` `_recent` leaves out every record inside a shown episode's range, on the assumption that the episode line tells it;
- `compress/summarize.py` builds that line from a head, two counts and **one** gist, `(theirs or notable)[-1].gist`: the last thing *somebody else* did. A person's own act is never chosen while
  anybody else did anything.

```text
Day 2, 12:00–12:06, Station Hall: with Ivan Petrov; 14 notable moments, 6 mine; I talked with Ivan Petrov, … (9 exchanges)
```

One of those 14 moments, at 12:02, was "I voted yes on ballot 1."

**Revision 1 concluded that repairing this rule would bring the purchases back. That was wrong** (§2.3): the last-day section holds 1,000 bytes and never showed more than 22 lines, and it fills with the newest first.

**F-PM-6. After midnight nothing typed is left.** At the end of the five Market Town sessions the homes stated 0 of 96 purchases from earlier days, 8 of 34 votes, and 18 % of the lines said to a person (379 whole lines and 245 inside episode text, of 3,554).
The rest is a count. Larkfield: 0 of 131 purchases, 22 % of 2,820 lines.

**F-PM-7. What is shown often names nothing.** 23 % of last-day lines and 38 % of episode lines in Market Town say "someone", "an item" or "somewhere"; so do 7 % of the people lines. "I bought an item from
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

### 2.3 The replay: what each repair would have shown

`replay.py` feeds every seat's perceived facts through the memory home again, up to each recorded consult, and fills the memory section under each design. It uses the code of the build that recorded the sessions. With today's rules it reproduces
97.5 % of the 219,669 recorded lines in Market Town and 97.2 % of 194,669 in Larkfield. Every design sees the same 12,018 consults.

Share of consults in which at least one such own act is stated, Market Town (Larkfield in brackets). "Said I would" and "was answered" count only lines exchanged with a person who is **present** at the consult:

| Design | Bought, < 24 h | > 24 h | Voted, < 24 h | > 24 h | Said I would, < 24 h | > 24 h | Was answered, < 24 h | > 24 h | Mean bytes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Today | 6 (10) | 0 (0) | 10 | 0 | 46 (46) | 12 (9) | 43 (38) | 9 (22) | 3,386 (3,648) |
| D1: a line hides only what it says; equal lines become one | 9 (12) | 0 (0) | 17 | 0 | 54 (54) | 12 (9) | 47 (42) | 9 (22) | 3,411 (3,666) |
| **MA-1 as first drafted**: D1, an episode's best moment (D2), eight moments kept a day (D5) | **9 (12)** | **0 (0)** | 26 | 2 | 55 (53) | 11 (9) | 54 (41) | 12 (25) | 3,428 (3,683) |
| the same, ranked by importance | 1 (1) | 0 (1) | 23 | 21 | 36 (36) | 11 (9) | 74 (60) | 12 (25) | 3,432 (3,695) |
| the same, one line of each kind first | 35 (36) | 0 (1) | 49 | 15 | 50 (50) | 11 (9) | 46 (33) | 12 (25) | 3,456 (3,717) |
| D1 and D5, 400 of the 1,000 bytes for own acts first | 56 (56) | 0 (2) | 84 | 41 | 49 (48) | 11 (9) | 50 (37) | 12 (25) | 3,434 (3,697) |
| One row per subject, 600 bytes **inside** the 1,000 | 100 (100) | 98 (100) | 100 | 100 | 36 (37) | 12 (9) | 35 (30) | 9 (22) | 2,982 (3,284) |
| **One row per subject, 600 bytes added** | **100 (100)** | **98 (100)** | **100** | **100** | 46 (46) | 12 (9) | 43 (38) | 9 (22) | 3,532 (3,821) |
| a plain list of own acts, 600 bytes added | 100 (100) | 98 (89) | 100 | 100 | 46 (46) | 12 (9) | 43 (38) | 9 (22) | 3,552 (3,866) |
| one row per subject, only 400 bytes added | 100 (100) | 88 (91) | 95 | 82 | 46 (46) | 12 (9) | 43 (38) | 9 (22) | 3,521 (3,805) |
| rows, D1, and the newest words each way with everybody present, 600 bytes added | 100 (100) | 98 (100) | 100 | 100 | **67 (69)** | 27 (16) | 53 (45) | 14 (22) | 3,735 (4,036) |
| the same, but the words are picked: the last thing I said I would do, the last answer to my question | 100 (100) | 98 (100) | 100 | 100 | 100 (100) | 58 (40) | 98 (99) | 54 (61) | 3,746 (4,038) |

- **F-PM-11. For what I did, "hidden" becomes "did not fit".** MA-1 as drafted adds 3 percentage points for recent purchases and nothing after a day. D5's kept moments were not even shown, because the last-day section looks back 24 hours.
- **F-PM-12. What helps is keeping own acts past midnight and giving them room of their own.** That is most of the gain. A plain list of own acts, newest first, with no merging, holds 87 % of them in the same 600 bytes at the end of the third day in Market Town and 72 % in
  Larkfield (`own_lists.py`); 16 of 53 and 16 of 46 people have more than fits. Replayed, the plain list does about as well as rows on the first three days. One line per subject leaves only 3 and 5 people over, and will matter more as weeks pass. People did few such things: 1 to 6 subjects after three days in Market Town,
  0 to 6 in Larkfield. They take 146 more bytes on average. Ranking does not help: by importance, talk crowds out the acts. A reserved share of the present section gets half to four fifths of recent acts, loses purchases after a day, and costs some words.
- **F-PM-14. The replay does not say where to keep them.** The script built the rows from the LM seat's own perceived facts. A table in the model's store, or alternative B, would score the same. The reasons for a memory kept by the world are those of §3.7.
- **F-PM-13. Rows do nothing for words, and should not.** Showing the newest words with everybody present, and not only with the speaker, brings what I said I would do from 54 % to 67 % at 178 bytes. *Choosing* the right line brings nearly all of it. The choice here is a scan for English
  phrases ("I'll", "I will", a question mark). It marks the upper limit of what MA-4 can gain, and is not a proposal: choosing by meaning is interpretation.

**Limits.** **The 100 % is true by construction:** the script makes rows of exactly the acts it then looks for, and shows all that fit. The finding is that they fit, and that the present store does not hold them. It is no evidence about long runs. Three-day sessions; long runs will hold more rows than fit, and §7 measures that. An old lateness counts as not stated when a newer one replaced its row, though the row's count includes it: 52 % (55 %) after a day. The rows were built from typed facts by the script,
with names filled in. `perceived --json` omits owners' wordings, so those came from the logs. A statement on the page is not a statement used (F-PM-8).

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
first_at, last_at
days        on how many different world days it was perceived again
cites       the first and the newest fact's EventId; both hold the value
before      the value this one replaced, and when: one step, no longer chain
```

- **A row says what this person perceived, and when. It never says how things are.** "On day 1 at 22:36 the bread at the mart cost 2.67" stays true for ever, also after the price has changed. So no row can be false, no row is a belief, and INV-4 holds.
- `(holder, subject, slot, key)` is unique. A different value closes the old one into `before` and starts `days` at 1 again; the same value on another day adds one to `days`. Contradiction is a key collision, never a judgement.
- **Own deeds need no second table.** "I bought" and "it cost" are two slots that one purchase teaches; a reader shows them as one line when both cite the same fact. "How I voted on ballot 1" and "how often I was fined" are slots about the ballot and about me.
- `source` is the source type of MA-1 for typed facts. `told` is not in the list: what somebody *said* is never a typed row, only words in the home (MA-4; `pr-spoken-claims.md`, #886). A typed channel, such as a notice, is `read`.
- Not stored: a confidence number, the driver of the act, anything the person did not perceive.

### 3.3 Owners declare lessons

```rust
/// What a pack's facts teach a person who perceived them. Registered with the installed set, like `PerceptionProvider`.
pub trait LessonProvider {
    /// The slots this pack owns: value kind, key kind, how long a row is held, how it is worded.
    fn slots(&self) -> Vec<SlotDeclaration>;
    /// The kinds of fact `teaches` reads: the taught kinds the pack subscribes to (K-1).
    fn taught_by(&self) -> Vec<EventTypeId>;
    /// What `fact` teaches `learner`, who is already known to have perceived it. Usually nothing.
    fn teaches(&self, world: &WorldRead<'_>, fact: &EventEnvelope, learner: EntityId) -> Vec<Lesson>;
}
```

- The recollection pack asks the audience rule first, then the owner. An owner cannot teach somebody who was not there.
- **A shelf seen on entering is a fact.** When a person enters a place where goods are on sale, `economy` states `goods-seen` to that person alone: the place, its posted hours, and each kind on sale with its price. The ordinary route then teaches the rows, and
  every row cites the fact that holds its value. An earlier draft let the pack read the shelf at the arrival fact. That value would have been in no fact, and would have depended on the order in which packs apply one fact. I found no reason
  against the fact: in the recorded sessions a person enters a shop 0.4 to 0.8 times a world day, and the largest shop sells 6 kinds. A change seen while inside is taught by `price-set` and `sold`, as they are perceived today.
  `goods-seen` prompts no thought, since the arrival already does. The memory home holds it as ambient, so it takes no line of the last-day section. It lists at most 32 kinds, in item order, and says how many more there were.
- A slot is worded by its owner through FR-1's Wording, with typed references that the reader resolves to names it knows. The pack holds no sentence.
- Adding "I know which door is locked" is one slot in the pack that owns doors, and no edit here (change amplification, `CLAUDE.md` §4 rule 5).

First slots:

| Pack | Slots |
| --- | --- |
| `economy` | `price-at` (item, shop), `on-sale-at` and `hours-of` (from `goods-seen`), `i-bought` (item), `i-was-paid` |
| `consumption` | `i-ate` (item), from `meal-ended`, for food and not for drinks; the newest row says when I last ate |
| `governance` | `my-vote` (ballot) and `provision-in-force`, both lasting; `ballot-result` |
| `employment` | `i-was-late`, `i-was-fined` (rule), `terms-that-bind-me` (rule), `works-at` (somebody I saw on shift). In MA-2b |
| `presence` | `last-seen` (a person entering a place; not every step on a street) |

**The terms that bind me are a slot of their own.** "I was fined" says what happened once, and "provision in force" says that the town has a rule. Neither says what the rule costs me. In the recorded sessions the amount of the lateness fine stood in 64 % of the six employees' prompts on day 1 and in
12 % on day 3 (#883, E-K1). `terms-that-bind-me` has the subject *myself*, the rule as its key, and the employer's resolved terms as its value: whether lateness costs money, the grace minutes, the amount for each started minute, and the most a shift. The source is `read`.
Only a person those terms bind gets the row, and only from a fact they perceived that holds these values. The notice is a sentence, so nothing is parsed out of it: where `employment` has the terms posted, it also states them, typed, to exactly the same people. Where nothing is posted, nobody learns
them, as today. New terms, or the end of the rule, replace the value. The row is held like an ordinary thing, 30 days. The ruling names votes and fines as lasting, not the terms behind a fine; whether they should be is a question for MA-2b's design, which also fixes the typed fact.

**"I last ate at 12:05" is this design's.** `consumption` teaches it from the fact that ends a meal, which only the eater perceives. It cites that fact like every row. The instant that `needs` keeps (#882) is a state of the body for the course of hunger, not a memory, and is not shown as one. `conversation` and `relationships` keep what they own. Whether their stores later become lessons is a clean-up, not part of this design.

### 3.4 How it is used

| Reader | Use |
| --- | --- |
| Any Controller | the component `recollection` on their own entity in the Observation. Disclosed to the holder only |
| LM seat | a section "What I did and know" of at most 600 bytes. 200 of them are reserved for rows whose subject is present, is named in the words just heard, or is on offer here; my own deeds and rows whose subject is myself have the rest, those of lasting slots first, then the newest. Of the rest, a row of a lasting slot, such as a rule in force, comes before what is only seen (measured in §10.1; it settles the first part of G-PM-8). **Of `i-ate` only the newest row is shown** ("I last ate at …"): it has one row per food, so a person who bought and ate six foods would otherwise fill the section with meals. `SlotDeclaration` says so for a slot (*newest only*), so the reader names no slot. The other rows stay in the component. What one part does not use, the other may. (With 400 bytes and the newest first, the replay loses 18 % of older votes.) What I did or what was done to me, where the home also shows it as a line of its own, is shown once, as the row (corrected 2026-12-24: the home's line was kept before, and says "an item" where the row says bread); what I only witnessed may stand in both |
| `rule` | where the pack is installed, its fetch rule reads `on-sale-at`; with no row it walks to a shop whose posted sign says food, as `drive` does. **Where it is not installed, it shops by `shop-stock` exactly as today** (§3.9) |
| `motivated`, `drive` | walk filters and considerations over a row's presence and value; `drive`'s "own experience" sentence (its deferred candidate kind) quotes the slot's Wording |
| Outside agent | the same component through its tools, so it also knows what "its" person learned before it connected |
| Human | the same data in a client panel, later. A player who takes over Alice may read what Alice knows |

A row states what was perceived and when. It never says what to do (E-5). A price seen two days ago is shown as two days old.

### 3.5 Forgetting

```text
held for    held_days(slot) × min(days, 8) world days after last_at, and never more than held_at_most_days, 365 by default
            held_days: 30 by default, 180 for a slot its owner declares lasting (a vote, a fine)
```

- **Looking twice is not learning twice.** `days` counts world days, so eight looks at one shelf in a morning count once. A price met on eight different days is held for 240 days, and one glance for 30.
- **Forgetting wakes nobody.** A row leaves only while a fact is being reduced. **The moment is the first fact of a taught kind that the person perceives on a new world day.** A taught kind is an event kind that some installed slot learns from, so the pack hears it anyway and subscribes
  to nothing more. It need not teach this person anything. The component keeps the day of the last such clearing. Between two facts nothing changes, so no instant is published, no thought is prompted (E-4), and `drive` sees the same rows at every consult rhythm.
  A person who perceives no such fact for a week forgets when they next do, so a row may outlive its time by that much.
- **At most `rows_max` rows a person** (128). When one more is learned, the slot that holds the most rows gives up its row with the oldest `last_at` (equal slots: the first by slot id). Rows of lasting slots go only when no other is left. So a hundred prices can never push out a vote.
- **A row pushed out leaves a trace:** the fact `recollection-dropped {person, slot, subject, cites}`. Its audience is nobody (`SystemInternal`): a person must not perceive what they have just forgotten. It is there for tools, as `relationships` states `acquaintance-forgotten` for its cap. A row that expired states nothing, as familiarity that decays. Which facts taught
  rows that are gone can be derived from the log at any time (`mineworld recollection --forgotten`); §3.10 has the wording this needs in CORE_CONCEPTS.
- Repetition lengthens memory, time ends it, and what the owner calls lasting is held longer. The shape follows Ebbinghaus's curve as replicated by Murre & Dros 2015. The numbers are **authored, not fitted**; a study that depends on them sets and reports them.
- Every scope can be tuned or removed: slots by id, `held_days`, `held_at_most_days`, `rows_max`, a per-class scale, the pack itself.

People here fade but do not misremember a value. Talk of the Town mutates beliefs at random (§6). That is a later option for a study that asks for it (G-PM-2).

### 3.6 A change of Controller

Recollection is the Person's, so an LM person whose seat falls back to `rule` still knows the shops they visited, a player who takes over inherits it, and the LM reads afterwards what happened in between. The home continues
from its cursor, as today. MA-1 adds, for the home, which acts its own consults chose, so an act by the fallback can be told from a decision (§5.2 D2). Reports mark it; the person's memory shows the act without a reason and never claims one. The gravest case is closed: by the operator's ruling of 2026-12-23 the fallback no longer votes for people a model controls.

### 3.7 Why world state, and not a store per Controller: does Q-MA-8 change?

**The ban stays; its premise falls.** Q-MA-8 ruled: no memory home for `rule` and `motivated`, because a private store would be a second history. Q-EM-10 later ruled that `rule` must remember its shops, and E-9 that every Controller kind keeps the
memory it needs. Both hold if the memory is the Person's and not the Controller's.

**Q-12 refined Q-MA-8:** such a Controller "may hold state only as a pure function of [its] own seeded Observations", "rebuilt on replay and never stored". Recollection *is* stored, in every snapshot. It does not break Q-12, because Q-12 limits what a
**Controller** may hold, and the holder here is a System. Alternative B is the one that follows Q-12 to the letter. This design leaves Q-12's path, and does not merely extend it; Q-RM-1 was asked and ruled in those words.

**What decides for the world** is not the replay (F-PM-14). It is that everybody has the memory, `rule` and `drive` people, agents and humans included; that it survives a change of Controller; and that it is built once.

| | **A. System Pack (recommended)** | B. A shared fold in the host | C. The Python home for everybody | D. A small memory in each pack (today) |
| --- | --- | --- | --- | --- |
| What | §§3.1 to 3.6 | a Rust library folds each person's perceived facts in every host process, and rebuilds them at start | rule people run a cognition process | `economy` remembers shops, `conversation` remembers `said`, and so on |
| Second history? | No: a reduction of the log, in its journal and digest, citing EventIds. The log wins | No: a derived cache. But it is outside the digest, so two hosts can differ unseen, unless they also compare a digest of their own | Yes, in the ruling's sense | No |
| Determinism and replay | the world's own; every golden file checks it | must be kept equal across four hosts (`run`, lockstep, server, tools) | the home is deterministic, but a model-free world would need Python | the world's own |
| Restart | from the snapshot | the whole log is folded again. This is done today for joined seats: about 373,000 facts for 300 days of a small town | a file per process | from the snapshot |
| A shelf seen on arrival | taught by `goods-seen` | the same | the same | the same |
| New Controller | nothing to do | nothing to do inside one host | lost, or a handover protocol | nothing to do |
| Cost | save bytes; one more pack; the text of §3.10; one builder method in the kernel | no save bytes and no contract change | a process and about 0.26 of the unshared store per person | each new topic is new code |
| INV-4 risk | another System could read a person's memory. Refused: the pack exposes no read contract, and a test enforces it (MA-2 T-9) | none | none | the same as A, spread over packs |

**Why the companion's argument does not apply.** It keeps a person's *reason* out of the world, because private thought must not become world state. Agreed. Recollection holds no thought: only a reduction of perceived facts that are already in the world.
`relationships` and `ConversationHistory` are the precedents, and §5.3 names this class: "System-owned person state".

**When B would be better:** if save size or the INV-4 boundary weighs more than one checked mechanism. The row, the lesson trait, the forgetting rule and the shelf's fact are the same in both, so B can replace A without changing a pack that teaches.

**Kernel.** `SystemDeclaration::subscribing_to` takes a Rust type. The pack must subscribe to kinds it learns from the installed set, so the builder needs one method that takes an `EventTypeId`. The archive of #883 needs the same, for the same reason: it reacts to facts of packs it does not know at compile time. Each side only has to say which kinds its providers read (`taught_by` here). It is **one small PR of its own, K-1**, before both (§4). The kernel learns no new idea.

### 3.8 Where it meets the other designs

- **A person's own reason for an act** and "I have arrived; I came to get something to eat" belong to `pr-da-words-and-act.md`, in the Controller's home, keyed by the act's fact. This design adds no purpose, plan or intention slot. MA-5 therefore shrinks to
  **promises between people**, after the Agreement pack exists.
- **World knowledge base** (`shared-knowledge.md`, #883): looking something up is an act, and each entry read reaches the person as its own fact. **What a person read leaves exactly one row, and nothing else:** "I read this title, day 3", source `read`, by the ordinary lesson route (#883 §6.3).
  Its content never becomes a row. An entry is prose and may be false; taught as a price or an opening hour, it would replace what the person saw for themselves. The words are in an LM person's home only. The archive never reads anybody's memory, and memory never queries the archive. Its *filers* and these *lessons* are the same idea, the owner describing its own fact, for two readers. They stay two declarations,
  because what is published and what one person learns differ, but they should share the subscription and the typed references. PR K-1 adds the kernel's method for both.
- **What people say** (`pr-spoken-claims.md`, #886): a claim somebody utters is recorded with the utterance. It reaches the listener as words. It never becomes a row here.
- **Wording:** FR-1 and FR-2. Recollection stores values, never sentences, so a wording fix also repairs old memories.

### 3.9 Worlds with and without the pack

A world that does not install the pack is unchanged to the byte: no `goods-seen`, `shop-stock` disclosed as today, and `rule` shopping by it. `economy` gains one world setting, `stock_known: everywhere | where-seen`, default `everywhere`. This setting alone switches `goods-seen` on: a world with the pack and `everywhere` states none. The loader refuses `where-seen` in a world
without the pack, since its `rule` people could then not shop at all. Research worlds get the pack and `where-seen` first. The bundled worlds follow by a decision of their own, with golden files recorded again. Until then `shop-stock` stays a declared exception to E-9 there.

> **Note, 2026-12-29 (operator, item 28c; #962).** `goods-seen` has a switch of its own, `goods_seen: on | off`, default `off`, so that it can be used before `rule` people shop by what they saw. `stock_known: where-seen` requires it to be on. "This setting alone switches `goods-seen` on" no longer holds.
> The owner, `economy`, and the names of the slots stay; `looked-at` is added. How many kinds one look lists is the parameter `goods_seen_kinds`, 32 by default. Design: [`pr-drive-remembers-shops.md`](pr-drive-remembers-shops.md) §4.2.

### 3.10 What changes in CORE_CONCEPTS

Five places in CORE_CONCEPTS and two in ARCHITECTURE. This is the full text, approved with Q-RM-1. MA-2a's first commit edits CORE_CONCEPTS **once, for both designs**: #883's paragraph for §5.3 ("A published text is neither the truth nor anybody's memory") goes into the same edit, in #883's words, once its question Q-SK-1 is ruled. It uses the terms defined here, so it cannot land first.

| Place | Today | Proposed |
| --- | --- | --- |
| §4.6, table, kind (iv) | "episodes, consolidated summaries, beliefs, a self-narrative, intentions"; owner "none: Controller-side" | two rows. **(iv-a) recollection**: what the Person perceived, and when, as typed values; owner: the System that keeps it; forgets by a pure rule in its reduction. **(iv-b) interpretation**: the present text |
| §4.6, rule 2 | "Memory (iv) never becomes world truth by being written." | unchanged for (iv-b). Added: "Recollection (iv-a) is world state *about a Person*: it records that they perceived something. It is never evidence of how the world is, and no System but its owner reads it." |
| §5.3, opening | "Memory belongs to cognition, not to the world." | "What a person **makes** of what they perceived belongs to cognition, not to the world. **That** they perceived it, and for how long they hold it, is state of the Person, and a System may own it (place 1 below)." |
| §5.3, forgotten set | "Whichever place forgets, what the person no longer holds is recorded as the forgotten set" | "Place 2 **records** the forgotten set, since nothing else could reproduce it. Place 1 forgets by a pure rule, so its forgotten set is **derived** from the Event Log and that rule; it states a fact when a limit, not time, removes something." |
| §5.3, forgotten Event IDs | "A forgotten Event ID is never shown to the person again and is never cited by anything the person says" | "An Event ID is **forgotten** when **neither** place holds it any more. A forgotten Event ID is never shown …" (rest unchanged). A language-model person has two places: the home may have dropped a purchase that a row still cites, and the row may then be shown and cited |
| `ARCHITECTURE.md` §9.3, coverage and "Forgetting is not deletion of truth" | "no remembered line's citation intersects the forgotten set"; "join the seat's forgotten set" | "no line **of the memory home** cites an ID in **the home's** forgotten set". A recollection row is not a line of the home and keeps its own citations |

**What #886 must accept.** Its checks and its `claims` report resolve a citation against the lines the person was shown. A row of "What I did and know" is such a line, citable by its words, also when the home no longer holds the fact. A value that stands on a row counts as `shown`. A row
about my own act supports what I say *I did*. It never supports a claim that somebody told me something (today's rule for lines of my own, unchanged).

`relationships` and `ConversationHistory` already work as the fourth row says, so that change also corrects the text for them. Elsewhere in §4.6, "memory (iv)" becomes (iv-b), as in the rule on private opinions. `Recollection` becomes a defined term in §4.6. INV-4, INV-11 and INV-13 are unchanged.

## 4. What to build first

| Order | PR or stage | Why here | Reaches |
| --- | --- | --- | --- |
| 1 | **K-1**: the kernel builder takes an `EventTypeId` | a few lines; both this design and #883 need it | — |
| 2 | **MA-2a**: the pack, taught by `economy`, `consumption` and `governance`, and the section "What I did and know" for LM seats | own acts are kept past midnight with room of their own, for everybody. In §2.3 nothing else brings back purchases after a day | everybody |
| 3 | **MA-2b**: `goods-seen`; `rule` shops by what it saw (Q-EM-10); `employment` and `presence` teach | removes privileged knowledge from worlds that install the pack; gives `drive` its own experience | everybody |
| beside 2 | **MA-1, reduced**: D1, the newest words with everybody present, provenance, the edges of a talk | independent of the pack, so another lane can build it at the same time. Its effect is on words: said I would 46 % → 67 % | LM people |
| 4 | **MA-4** told-by beliefs, and what I undertook, chosen by meaning | the last row of §2.3 shows what is to be gained: 67 % → at most 100 % | LM people |
| 5 | **MA-5**, reduced to promises between people | needs Agreements, and runs long enough to see a promise broken | everybody |
| 6 | **MA-6** reflection and self-narrative | reflection over today's memory would summarise counts | LM people |

**Changed from revision 1 and from the agreed order:** MA-2 now goes before MA-1, and MA-1 loses D2, D5 and D7. A stop-gap for LM seats only, the 400-byte share, needs no world change. It would be thrown away when the pack arrives and still loses purchases after a day. It is
worth building only if the pack is refused or #861 is delayed.

## 5. PR designs

### 5.1 PR MA-2a: the `recollection` pack and its first readers (`ARC-405`)

**Depends on** FR-1 (Wording, #861) and K-1. It no longer depends on #871: forgetting publishes no instant (§3.5).

| ID | Decision |
| --- | --- |
| D1 | `systems/recollection`: component `Recollection` per Person (rows of §3.2, sorted), one reducer, one disclosure to the holder. No action. Facts: its configuration and `recollection-dropped` |
| D2 | `LessonProvider` and its types live beside `PerceptionProvider`; the installed set collects the providers |
| D3 | Learners are found through `presence::audience::admits` at the fact, so live, resumed and offline agree. `Public` facts teach only when their slot says so: otherwise every price change would write a row for everybody |
| D4 | Slots: `price-at`, `i-bought`, `i-was-paid` (`economy`); `i-ate` (`consumption`), *newest only* in the section; `my-vote`, `ballot-result`, `provision-in-force` (`governance`) |
| D5 | LM seats: a section "What I did and know", at most 600 bytes, 200 of them reserved for rows about what is on offer, present or spoken of here (§3.4). Its lines are citable, also when the home has forgotten the fact (§3.10). The memory part stays inside its 6,000 byte ceiling (largest replayed: 5,255) |
| D6 | `configure/recollection.yaml`: `rows_max`, `held_days` per slot, `held_at_most_days`, per-class scale, slots off. Values and sources generated into the reference |
| D7 | `mineworld recollection SAVE --person P --at T [--forgotten]` prints rows with their facts. Read only |
| D8 | The text of §3.10 goes into CORE_CONCEPTS in the first commit, together with #883's paragraph if it is ruled by then: one edit for both |

**Integration checkpoint (real binary, no model):** three `rule` people, one shop, one ballot, 40 days.

```text
Ann buys bread → rows price-at(bread, mart) = 2.67 and i-bought(bread); Ben, who stands there, gets price-at; Carl, at home, gets nothing
the price changes while Ann is away → her row still says 2.67; Ben, who was there, holds the new price
Ann buys again → the new value, `before` = 2.67, days = 1
Ann eats the bread → i-ate(bread); "I last ate at …" cites `meal-ended`; Ben, beside her, gets no such row
Ann votes yes → my-vote(ballot 1) = yes, still held on day 40
kill and resume at the price change, on the day rows expire and between two facts of one dispatch → byte-identical save
Ann's seat changes from rule to motivated on day 5 → her rows are the same bytes before and after
day 40, no bread since → the bread rows are gone from her Observation; the purchase still resolves in the log; `--forgotten` names it
```

| Test | Proves | Mutant |
| --- | --- | --- |
| T-1 | the checkpoint above | — |
| T-2 | a secret value in a fact outside a person's audience never reaches a row, an Observation or a prompt | `admits` skipped |
| T-3 | a row for another holder is never disclosed | holder check removed |
| T-4 | decisions are identical at every consult rhythm on a day rows expire, and no thought is prompted by forgetting | rows filtered by the time of the consult |
| T-5 | ten looks in one morning hold a price 30 days, not 240 | `days` counts repeats |
| T-6 | 200 prices do not push out a vote; each pushed-out row states `recollection-dropped`, which no person perceives | the oldest row of any slot goes |
| T-7 | a hostile provider (4 KiB values, 10,000 lessons, undeclared slots) is refused by name; bounds hold | a missing bound |
| T-8 | a world without the pack is byte-identical to today, `shop-stock` included; with it, removing one slot changes no other row | — |
| T-9 | the component's type is private to the pack, and a dependency test fails when any other System names it or depends on the crate | an added dependency |
| T-10 (corrected 2026-12-24) | `memory_quality.py agree`, on saves of this build, `rule` people, at least 3 seeds and 40 days, compared on days 2, 8, 30 and 40: every `i-bought`, `i-ate` and `my-vote` row equals the one worked out from `mineworld perceived`, with no code shared with the pack. At least one row must have been forgotten by day 40, else INCONCLUSIVE. Not covered here: other slots, votes' 180 days, the 128-row limit, language-model people | a day counted twice; a row not dropped after its days; another shop not starting the days again |
| T-10b (split off 2026-12-24) | the section still states an own act when a crowd of newer prices is held: `test_newer_prices_do_not_push_an_own_act_off_the_page` in `cognition/lm-controller/tests/test_memory_quality.py`, judged as gate M-1 judges it | the section filled newest first with prices |
| T-11 | 100 people, 30 days: time per fact, save growth and snapshot size, against `AC-SAVE-1` (0.5 MiB a day; since Q-RM-7 against `MEM-SAVE-ADDED`, what the pack adds). The town is made by `tools/worldgen/town.py` from `worlds/_specs/larkfield.yaml`, for no shipped world has 100 people. Two arms that differ in any fact but the pack's own are INCONCLUSIVE | — |
| T-12 | gate M-1 on 30-day `rule` runs (§7) | the 200 reserved bytes given to own acts |
| T-13 | a purchase the home has forgotten is still shown from its row, and a citation of it resolves; one that neither holds does not | the row filtered by the home's forgotten set |

**Correction of T-10** (coordinator, 2026-12-24; wording by the red team). As frozen it asked for the real pack on the recorded sessions. That cannot be run: those saves have no `recollection`, and the loader refuses a save whose systems differ. The new test claims less. It shows that the pack applies the rules to three slots. It does not repeat the shares of §2.3 with the real pack. The 128-row limit and the 180 days of a vote are tested in the pack itself (`systems/recollection/tests/bounds.rs`, `tests/town.rs`). Gate M-1 and its thresholds do not change.

**Stop if** a System needs to read `Recollection`; the save growth gate cannot be met by lowering `rows_max` or by teaching fewer kinds; or a disclosure of 128 rows slows a hosted client's updates measurably (then only rows relevant to the place are pushed, and the rest is asked for).

### 5.2 PR MA-1, reduced: the memory home shows what it holds (schema 7, `ARC-406`)

| ID | Decision |
| --- | --- |
| D1 | **A line hides only what it says.** `_recent` leaves out a record only when a shown line contains that record's gist, no longer whenever it covers its range. Equal gists of one day become one line with a count and the newest time |
| D2 | **Which acts I chose.** One row per fact of my own whose cause is an `ActionId` my consults submitted: the consult and its resolved recalls. This replaces the capped `SaidFrom` log (the agreed MA-1). An own act without a row was made by another driver. Inspection and exports say so |
| D3 | **Source type** (`mine`, `happened-to-me`, `witnessed`, `told-by`, `read`) per held fact, from the envelope and the renderer |
| D4 | **Words with everybody present.** The newest line each way with each person here, the speaker first, at most 600 bytes. Today only the speaker's words have a section |
| D5 | **A talk keeps its edges** (#824): an episode stores the first and last instant of each conversation it holds, from the pack's own facts |

**Dropped from revision 1:** the episode's best moment and the kept daily moments, because the replay shows no use for them once rows exist; and the longer line, because FR-1 already allows 320 bytes, more than the 280 that #883 asks for.

- **Paths:** `memory/retrieve.py`, `memory/home/schema.py`, `compress/episodes.py`, a new `memory/provenance.py`, `controller/provenance.py` (moved), `inspect/`.
- **Unchanged:** the 6,000 byte ceiling (largest replayed with rows and words: 5,803), the 20 MiB bound, coverage, rebuild identity, no model call. A schema 6 home is rebuilt from the perceived stream, never migrated.
- **Prompt change:** yes, for LM seats; the golden prompt renders are recorded once. Runs are compared only within one build. D1 and D4 can be switched off, so each can be an experiment arm.

| Test | Proves | Mutant |
| --- | --- | --- |
| T-1 | Bob's second day, from a recorded stream: a record an episode only counts is offered to the last-day section | `_recent` hides by range again |
| T-2 | ten equal arrivals take one line, and an older distinct record then fits | no folding |
| T-3 | with three people present, the newest words with each are shown, the speaker's first, and no line twice | only the speaker's words |
| T-4 | an act by the fallback has no row, one by a consult has, also after kill and resume | the link kept in process memory |
| T-5 | a talk across midnight still has its start | the edge facts dropped |
| T-6 | the 30-day rebuild is byte-identical and every bound holds; nightly at 300 days | a tie broken by insertion order |
| T-7 | §7's tool on the recorded sessions: at least the share of §2.3 for words | — |

**Stop if** a section cannot stay under the ceiling, or provenance needs a fact the wire does not carry (`caused_by` and `provenance` are on `PerceivedEvent` today).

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

MA-2a brings `cognition/lm-controller/tools/memory_quality.py`, which reads saves of its own build made by `rule` people (T-10 to T-12); the recorded sessions cannot be used for the pack (T-10, corrected 2026-12-24). The rest of this paragraph is the tool for the memory home, which comes with MA-1.

The tool of §2.3 becomes part of the repository. It reads a **recorded session** (save, homes, decision logs) and needs no model. It derives questions from the log ("what did P last pay for bread, and where?"), and checks the stored rows and the lines shown at each recorded consult. After a change it re-runs ingestion,
retention and retrieval over the same stream, so two designs are compared on the same days.

| ID | Measure | Today | Gate |
| --- | --- | --- | --- |
| M-1 | own acts stated when I am asked anything, by age (1, 2, 7, 30, 100 days) and kind | 6 % bought, 10 % voted (< 24 h); 0 % after | **the gate, on 30-day `rule` runs** (below). It is not measured on the recorded sessions: their saves have no `recollection` and the loader refuses them (T-10, corrected 2026-12-24) |
| M-2 | words with a person present: what I said I would do, and answers I got | 46 %, 43 % (< 24 h) | at least 60 % and 50 % in Market Town after MA-1. "Hidden by a shown line" is no longer a gate: it can reach 0 while nobody sees more |
| M-3 | currency: when a stored statement is out of date, the present value is shown with it | in 22 of 1,186 consults after a vote, an outdated "I haven't voted" of one's own was among the memory lines | 100 % for typed slots after MA-2a |
| M-4 | "I do not know": no line about anything not perceived, or faded | exact for facts today | 100 % |
| M-5 | lines with a name for everything the person knows by name | 23 % and 38 % nameless | reported (FR-2) |
| M-6 | what I was told: held as words, as a belief, or as a count | 18 % as words after a day | reported; MA-4 |
| M-7 | attribution: own, told, seen, read | not recorded | 100 % structural |
| M-8 | one person, two Controllers: equal recollection for an equal history | — | byte-identical |
| M-9 | bytes and tokens per person per world day, per part | §8 | bounds as gates |

- **Gate M-1.** It runs with `i-ate` on; the replay of §2.3 had no such rows. Three seeds of a 30-day `rule` world of 12 people, with shops and a ballot on day 1. At noon and at 18:00 of days 8 and 30 the tool builds the section "What I did and know" for every person, as an LM seat would get it there. No model runs. It counts the newest own act per subject; of what a person ate, only the newest, since only that one is shown.
  - acts 7 days old or younger: at least 80 % stated;
  - votes and fines from day 1, on day 30: at least 95 %;
  - other acts of 7 to 30 days: at least 50 %;
  - in a shop, when a row about something on offer there is held: at least 95 % show one.

  The thresholds are chosen, not derived, and stand before the first run. If one is missed, the section's split or size is changed and the result is reported with both figures. The threshold is not moved.
- **Long horizons without cost:** `rule` and `drive` worlds of 30, 100 and 300 days for M-1, M-3, M-4, M-8 and M-9. The recorded LM sessions are 3 days long and say nothing about weeks. A 14-day LM session is the smallest that would; it is a paid run and is **not** requested here.
- **What only a live model shows:** whether people *use* what they are shown. Reported from the next approved session, never gated: contradictions of one's own recorded acts (Bob's case), answers that state a value on the page, meals after passing a shop they know.
- **Conditions of the first language-model run with `recollection`** (coordinator, 2026-12-24). T-12 shows that the page states what `rule` people did. It is **no proof that a model uses it**, and no report may cite it as such. The run is not requested here and has a budget and an approval of its own. Its plan states, and its report gives, beside the points above:
  - **How full the section is:** at each consult, its bytes, and whether a row the person held found no room in the 600 bytes; the share of consults where that happened, per person and world day. `rule` people repeat a few purchases, so T-12 says little about this. Every run states its `think_every_minutes`: people who think only at occasions (0, the default since `ARC-398`) do less and hold fewer rows. Two scripted people held at most 5 and 8 rows in two days without the hourly thought, and 10 and 11 with it (one session each, 2026-12-24), so figures of runs with different settings are not compared.
  - **Whether decisions use the rows:** the share of decisions with the section on the page whose recalls cite a fact that a row of the section states, by slot; and, among spoken lines that state a value on the page, how many agree with the row. A fact that another section also showed is counted apart. An uncited use is not seen, so the share is a lower bound, and no use found is reported as such.
  - Both are counted from the decision logs and the save's facts by `mineworld-memory recollection`, tested on a real session of two scripted seats before the run.
  - **What the count cannot show.** The prompt tells people never to quote a line of their own acts, and those are most of the section. A person who obeys cites only what they saw or were told, so the tool counts the two kinds of row apart, and a share near zero for own acts says nothing about their use. The values people speak are the only sign of it, and only prices and hours are read, in English. What somebody said earlier themself counts as another part of the page, so a value said twice is counted apart from then on.
  - **A second measure, for the use nobody cites** (coordinator, 2026-12-24): stored decisions of the run are asked again **with** the section and **without** it, and the answers are compared. It needs its own budget and approval, and its harness is that of the sleep replay (stored requests, arms, draws, one log it resumes from); only the arm and the reading of the answers are new.
    - **Both arms are sampled afresh**, the same number of times, the arms of one decision together, so that an early stop leaves them balanced. The stored answer is never one of the two sides: it is one draw, taken at another time.
    - **"Without" is the page the person would have had without the pack.** The section leaves, and what gave way to it returns: a line of "The last day" that a row of their own replaced, and a line of "People I know" cut for room. Leaving them out would take the act from the page altogether and overstate the section. `with_recollection` records the lines it removed and their places in the decision log (`gave_way`), and `without_recollection` puts the page back exactly. A page logged before that record is refused: it may lack a line, and nothing says so.
    - **Which decisions**, drawn by a fixed rule before the first call and the same number for each person: those with a row of an own act on the page, half of them when somebody has just spoken to the person. The two halves are reported apart; a figure over both weights them back to how often each occurs in the run.
    - **What is compared:** the share of each kind of act and its target; in spoken lines, the share that tells of an own past act or a price, and of those, how many agree with the rows and how many contradict them. The reader of the answers does not see the arm. **The main figure**, named now: among decisions just after somebody spoke to the person, the share whose answer states an own past act or a price as the rows have it, with the section minus without it. Everything else is description, and "agrees" and "contradicts" are also given per decision, not only per line, since the section may change how often people speak of the past at all.
    - **The figure** is the mean over people of each person's difference, with a 95 % interval from resampling **people**, not decisions: decisions of one person are not independent. What each outcome will mean, with the least difference that counts, is written down before the first call. An interval that holds zero is reported as "no difference shown", not as "the section is not used".
    - **Money:** a fixed ceiling, checked before every call against what was spent and the most that all open calls can cost. The run stops there and reports what it has.
    - **What leaks:** the page without the section still holds what the person said and did while they had it, so part of its effect stands in both arms and the difference is understated.
    - It shows what the section changes in one decision. It says nothing of what follows over days.
- **Declared before the run:** measures, slots and seeds. `held_days` is never tuned on M-1.

## 8. Cost

Measured basis: 75 calls per LM person and world day in Market Town, 50 in Larkfield; about 3,700 input tokens per call; the memory section is 3,058 bytes at the median. Tokens are estimated at 3 bytes each. Price: that of the recorded sessions, which cost US$0.024 per person-day.

| Per person and world day | MA-2 | MA-1, reduced |
| --- | --- | --- |
| Model calls | 0 | 0 |
| Input tokens, LM people | 146 bytes, about 50 tokens, more a call as replayed: 3,700. At most 600 bytes: 15,000 (+5 %) | 178 bytes, about 60 tokens: 4,500. At most 15,000 |
| Input tokens, all others | 0 | — |
| Bytes | rows are replaced, not added: at most 128 × about 150 B = 19 KB per person in all. `goods-seen` (MA-2b): about 0.4 KB a day in the log | about 1 KB in the home |

| People | LM tokens a world day, both PRs: as replayed | at most | LM cost a world day, at most | Recollection in a snapshot, uncompressed ceiling | `goods-seen` over 300 days, uncompressed |
| --- | --- | --- | --- | --- | --- |
| 12 | 98,000 | 360,000 | US$0.04 | 230 KB | 1.4 MB |
| 30 | 250,000 | 900,000 | US$0.09 | 580 KB | 3.6 MB |
| 100 | 820,000 | 3,000,000 | US$0.30 | 1.9 MB | 12 MB |

The ceiling is far away in small towns: in the recorded sessions people learned a median of 3 prices (at most 10) and did 4 such own acts a day. At 100 people the pack adds 0.051 MiB a day to the save, all of it in the snapshots; the time per fact is **not measured** yet (T-11, §11). MA-4 will cost model calls; it is budgeted per world day (MA-3) in its own design.

## 9. Rulings (operator, 2026-12-23)

| ID | Question | Ruling | Cost |
| --- | --- | --- | --- |
| Q-RM-1 | Should every person have a small long-term memory of their own, kept by the world, whoever controls them? It records what they saw or did, and when, never that something is true | **Yes.** It changes the sentences of §3.10 and leaves Q-12's "never stored" | One pack, one kernel method; at most 19 KB per person in a save |
| Q-RM-2 | Should what a person saw or did live there, and what they were told or concluded stay in the language model's own store? | **Yes**; follows from Q-RM-1 (coordinator) | None extra |
| Q-RM-3 | Build that memory first? | **Yes**, settled with Q-RM-1. The repair of the model's store alone brings recent purchases from 6 % to 9 % of consults. A list of one's own deeds, kept past midnight, brings nearly all, and it is built where every person has it and where it survives a change of Controller | Three PRs for the memory, one for the repair; golden prompts recorded twice. At most 30,000 input tokens per LM person a day, about US$0.003 |
| Q-RM-4 | How long does a person remember something they never meet again? | **30 days for ordinary things, 180 for votes and fines, longer if met again on other days, at most a year.** Every world can configure all of it | None |
| Q-RM-5 | Should a person's memory say that the fallback acted for them? | **Withdrawn.** By separate rulings of the same day the fallback no longer votes for a person a model controls, nor fines an employee in an employer's name, and `rule` no longer votes for a person whose human or outside agent has left. What remains, a meal or a walk, is marked in reports only (§3.6) | — |
| Q-RM-6 (item 14) | Is a rule in force held as long as a vote, and does it stand before prices somebody saw? | **Yes** (2026-12-29). It changes Q-RM-4, which held a rule as an ordinary thing for 30 days | The section leaves less room for prices (§10.1) |
| Q-RM-7 (item 22) | Is the save growth of T-11 judged by what the pack adds, at most 0.5 MiB a world day? | **Yes** (2026-12-29). It changes the criterion of T-11, which was the growth of the whole save | **The criterion was changed after the result was seen.** By the old one T-11 failed |

### 9.1 Items 14 and 22 against "generic, nothing hardcoded"

| | Q-RM-6: a rule in force | Q-RM-7: save growth |
| --- | --- | --- |
| Names in code | none. The pack that owns a fact declares its slot *lasting*; `governance` does so for `provision-in-force`. `recollection` and the section know the word *lasting* and no slot, provision or fact | none |
| Numbers | `lasting_held_days` of `recollection`'s section: 180 days by default (Q-RM-4), 1 to 3,650, stated by each world | the budget `MEM-SAVE-ADDED`: 0.5 MiB a world day, the value `AC-SAVE-1` uses (`ARC-89`). It is a criterion of a measurement, no value any program reads |
| In terms of kinds | any pack gets the same place in the section by declaring a slot lasting | the save of a town with the pack, less the save of the same town without it, over the days run. Any town will do; the size of the town is reported with it |
| Proof on another world | a made town with another provision and `lasting_held_days: 12` | a town made by `tools/worldgen/town.py`, no bundled one |

- **A repealed rule** keeps its row, now saying that it was repealed, and that row is lasting too: the owner declares a slot, not a value. It takes one line until it is forgotten, and it too stands before prices. That goes a little beyond the approved words, which speak of rules in force.
- **Saves:** the change raises `recollection` to version 2. A save of a world that lists the pack, made before, is refused by name; no bundled world lists it.
- **Not changed:** what a world's people see today. No bundled world lists `recollection`.

## 10. Gaps and risks

| ID | Item |
| --- | --- |
| G-PM-1 | A correct line does not guarantee a correct answer (F-PM-8). Only a live run shows by how much MA-1 and MA-2 reduce contradictions |
| G-PM-2 | People forget but never misremember a typed value |
| G-PM-3 | A person's own old statement that has become false still comes back as words. M-3 shows the present value beside it; nothing deletes the words |
| G-PM-4 | After weeks a person may hold more rows than the 600 bytes show. Own acts alone fill them for 3 of 53 and 5 of 46 people after three days. Which rows come first then decides what they seem to remember. Gate M-1 measures it |
| G-PM-5 | The replay's rows were made by the script, not by the pack. T-10, as corrected on 2026-12-24, shows that the pack follows the rules for three slots. The figure itself is not repeated with the pack |
| G-PM-6 | Two people cannot yet compare what they know. Told-by beliefs (MA-4) and typed hearsay by `drive` come first |
| G-PM-7 | The size of `access_anchor` (#724) is not touched. MA-1 adds no anchor rows |
| G-PM-8 | A rule in force ranks by age, as a price somebody saw, and leaves the section after about two days where people see many prices. Measured 2026-12-24 on 389 pages of a three-day session of two scripted people, with a rule put on them: missing on 238. No own act and no vote was missing there. Nor does any pack teach a row for a fine or a wage deduction. To be settled, with the operator's word on how long a rule in force is held, before a world lists the pack |

### 10.1 A rule in force in the section: the orders compared (G-PM-8, 2026-12-24)

A three-day session of two scripted people in Market Town, without a language model, in which a ballot passed. On the 359 decisions made while the person held the rule, the section was built from the same rows in three orders. All three give the person's own acts their place first; they differ in what comes next.

| After the person's own acts | Rule missing | Pages with a price in question left out |
| --- | --- | --- |
| what is in question, then by age (before the change) | 107 | 0 |
| **lasting rows, then what is in question (as built)** | 0 | 54 |
| what is in question, then lasting rows | 54 | 0 |

- No own act was left out in any order. "In question" means present, on offer, or named in the words just heard. On each of the 54 pages at least one row in question was still shown.
- **Why the rule comes first:** it is one line, and a price in question can be seen again in the shop.
- **Three tries.** In the first the ballot failed, 4 to 5. In the second it passed, but the needs settings of that town left the section with room, and no order lost the rule. The third, above, uses the shipped needs settings.
- **What was set for the trial:** the rule-driven voters were given an opinion on this ballot, and the share it needs was lowered from 50.1 % to 40 %. The votes (4 yes), the count and the rule in force came from the world.
- **What it does not show:** it is one town, two people and three days, and says nothing about whether a model uses the line. Own acts that fill the section alone would still leave the rule out; that did not happen here.

## 11. Ledger (live)

| Item | State |
| --- | --- |
| Red-team review of revision 1 | [x] 2026-12-23: right direction, not ready to freeze (P1 to P6) |
| Revision 2: P1 to P6 answered | [x] §§2.2, 2.3, 3.2, 3.3, 3.5, 3.7, 3.9, 3.10, 4, 5 |
| Red-team review of revision 2 | [x] 2026-12-23: pass after five bounded corrections (S1 to S5) |
| Revision 3: S1 to S5 made | [x] §§1, 2.3, 3.3 to 3.5, 3.7, 3.10, 5.1, 7 |
| Red-team check of the corrected places | [x] 2026-12-23: pass, with one addition (`i-ate` in the section and in M-1) |
| Revision 4: that addition; from #883: the one row a reading leaves, the slot for terms that bind a person (MA-2b), one CORE_CONCEPTS edit | [x] §§3.3, 3.4, 3.8, 3.10, 5.1, 7. Relayed by the coordinator; no ruling of §9 changes |
| Operator rulings (Q-RM-1 to Q-RM-4) | [x] 2026-12-23, §9 |
| Freeze | [x] 2026-12-23 |
| K-1 | [x] merged 2026-12-24, #894 |
| T-10 corrected: a test that cannot be run is replaced by a narrower one, and T-10b split off | [x] 2026-12-24, §§5.1, 7, 10; coordinator, wording by the red team. No ruling of §9 and no threshold changes |
| MA-2a, #912 | [ ] merged 2026-12-25, not accepted: T-1 to T-10b and T-12 PASS; T-11 FAIL as frozen; its growth passes under Q-RM-7, its time per fact is not measured yet. No world may list `recollection` before T-11 is complete and Q-RM-6 is built |
| T-10 | [x] PASS, 2026-12-24: 12 people of Market Town, seeds 101, 102 and 103, 40 days each, compared on days 2, 8, 30 and 40: 653 rows expected, 0 different, 16 forgotten by day 40. The binary was built from `110279953`, before `main`'s #902 changed how a walk's clock ends; the pack and the world are the same since |
| T-11 | [ ] **FAIL as frozen, in both arms**, 2026-12-26: a made town of 100, 30 days, seed 101, one complete run an arm, binary of `110279953`. Save growth 3.525 MiB a day with the pack and 3.474 without, limit 0.5; newest snapshot 231,395 and 213,696 bytes; 1,644,713 facts in both, the same kind by kind. The pack adds 0.051 MiB a day, all of it in the snapshots. The limit was ruled for Market Town, which has 12 people (`ARC-89`), and the town of 100 is over it without the pack. **Under Q-RM-7 the growth passes: 0.051 of 0.5 MiB a day (`MEM-SAVE-ADDED`). The criterion was changed after the result was seen, and has to be read so** |
| T-11, time per fact | [ ] INCONCLUSIVE: the machine was short of memory (swap between 17 and 38 GB), and the job was stopped after the first run of each arm. **The repeat, planned before it runs:** the same town and seed, 10 days, a binary of `main`, in a quiet hour; four runs in turn (without, with, without, with). Reported: all four times, the quicker of each arm per fact, the spread within each arm, and swap and load before, after and once a minute. It is INCONCLUSIVE if the difference between the arms is no larger than the spread within one, or if swap or load moved much. No limit for the time was set, so the repeat gives a figure and no verdict |
| T-12, gate M-1 | [x] PASS, 2026-12-24, on the three saves of T-10, code of `25ef14ec3`: acts of the last 7 days 372 of 372; votes of day 1 on day 30 66 of 66; other acts of 7 to 30 days 9 of 9; in a shop, something on offer 51 of 51; the largest section 600 bytes. The third figure rests on 9 acts, and the people are `rule` people: no proof that a model uses the page (§7) |
| Red-team review of MA-2a's code | [x] 2026-12-24, three readings: the world part matches this design; the corrections of the measuring tool, the section and the tests are made and were read again |
| MA-1, reduced | [ ] |
