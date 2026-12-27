# PR design: a ballot says in plain words what the rule would do (BT)

**Lifecycle:** `DESIGN FROZEN (operator, 2026-12-24)`, with the number of employees shown. **BT-a is implemented (§9); BT-b is not
started.**
**Requested by:** the operator, 2026-12-24, ruling on the cheaper rival named in `shared-knowledge.md` §2.4 (#883): a ballot
should say in plain words what the rule would do, as a small design of its own.
**Audit base:** `origin/main @ 9111f067d`, and FR-1 (#861, open) at `704c1f346`, cited as `[FR-1]`. FR-1 must be merged first.
**Binding:** `ENGINEERING_RULES.md` §23 (E-1 … E-9); `CORE_CONCEPTS.md` INV-13; `ARC-62`, `ARC-129`, `ARC-380`, `ARC-396`;
FR-1's invariants I-FR-1 … I-FR-9.
**Proposed record:** `ARC-412` (who words the effects of a provision). It was unused in the repository on 2026-12-24.

## 1. Outcome

Today a voter reads: "Ballot 1 open until 09:00: enact lateness-fines; I have not voted".

With this design, in a world that switches it on, the voter also reads:

> If it passes, for 2 employees at The Daily Bean: a shift started late or missed costs $0.05 for each started minute, at most
> $3.00 a shift.
> Now, for the same 2 employees: nothing is deducted for lateness.

- Every eligible voter reads the same words, employee or not, as long as the ballot is open.
- The numbers are those that would really apply, and the sentence means what the rule does. Both are tested (§6).
- The text says what changes, and nothing about how to vote.
- It is off by default, because it shows staff terms to every voter.

**Not in scope:** arguments for or against; the terms on a `propose` offer or after a ballot has closed; the archive (#883);
values chosen by voters.

## 2. Audit

| Fact | Source |
| --- | --- |
| People voted on a fine whose terms non-employees could never read. One said she wanted to read the full text first | `shared-knowledge.md` §1.2, E-K2 |
| `governance` knows a provision's id, title and state. It does not know what the provision changes, and depends on no System | `systems/governance/src/lib.rs` |
| `employment` links `mineworld-governance` for its types. The reverse link would be a cycle | `systems/employment/src/provisions.rs` |
| The terms under any set of provisions are already computable: `parameters_held(world, person, job, held)` | `[FR-1]` `systems/employment/src/interactions.rs` |
| The words for those terms exist once, for a notice to the staff they bind: `Terms::words` | `[FR-1]` `systems/employment/src/terms.rs` |
| `groups()` leaves out employees for whom no notice topic is set, because it serves the notice only | same file |
| An eligible voter is disclosed a `ballots` record: number, provision, change, closing time, whether they voted. It is computed when read; the ballots' state is in Processes | `systems/governance/src/component.rs`, `rules.rs` |
| Three packs can answer a provision: `employment`, `conversation`, `motivation` (`CONDITIONS = true`) | `[FR-1]`, each `interactions.rs` |
| A wording is one line of at most 280 bytes, with typed references | `[FR-1]` `contracts/src/wording.rs` |

**Three errors in the existing words.** The notice says: "a shift started late by more than {2} costs {0} for each started
minute, at most {1} a shift". A ballot that copied it would misinform voters.

| What it says | What the rule does | Source |
| --- | --- | --- |
| It "costs" money | Only where the employer has **no manager**. Where there is one, the manager is offered `penalize`, up to the amount, and may do nothing | `lateness.rs`, `consequences` |
| "Late by more than 10 minutes", "for each started minute" | Minutes are counted **from the end of the grace**. 15 minutes late with a grace of 10 costs 5 minutes ($0.25), not 15 ($0.75) | `system.rs`, `entered_place` |
| Only a shift "started late" | A **missed** shift is charged too, for its whole length. The grace is not taken off | `system.rs`, `wake`; `lateness.rs`, `complaint` |

§3.3 words all three rightly, and BT-a corrects the notice with the same clause (§8).

## 3. Design

### 3.1 Owners

| Part | Owner |
| --- | --- |
| Whether a ballot shows effects, to whom, and when | `governance` |
| What a provision would change, and the words for it | the pack whose rule changes (I-FR-1) |
| How a reader sees names and money | the reader, as for every wording |

`governance` publishes a trait and an extension catalog (`ARC-62`, as `DecayCurve` in `relationships`):

```rust
/// What a pack's rules would change if a provision were enacted or repealed. Pure: reads the world, states nothing.
pub trait ProvisionEffects: Send + Sync {
    /// `None` when this pack's section does not name `provision`, or the pack is not in this world.
    fn effects(&self, world: &WorldRead<'_>, provision: &ProvisionId, change: Change) -> Option<Effects>;
}

pub struct Effects {
    /// One complete line for each group of people affected alike.
    pub lines: Vec<Wording>,
    /// False when the provision also changes something of this pack's that no line describes.
    pub complete: bool,
}
```

`systems/installed` gets one `extension` line listing the three packs. `governance` still depends on no System, and the kernel
and contracts are untouched.

**Alternatives declined.**

| Alternative | Why not |
| --- | --- |
| The author writes the terms into `governance.yaml` | A second copy of the numbers. It would drift from the applied rule |
| `governance` reads employment's parameters | The dependency is a cycle, and the meaning would sit in the wrong module |
| Terms inside the public `ballot-opened` fact | It reaches everybody, also those who may not vote; it becomes history, and goes stale if staff change before the close |
| Terms in the two `vote` offers | The same text twice, and it would press the offers past the 280-byte limit |

### 3.2 The switch

One optional key per provision in `configure/governance.yaml`:

```yaml
provisions:
  lateness-fines:
    title: Fines for lateness
    show_effects: true     # default false. Shows voters what the provision would change, staff terms included
```

It belongs to the provision because the author decides for each rule whether its terms may be shown.

### 3.3 The words, written once

`employment` gets **one** function that turns resolved terms into a clause. It has no title and no "if", so that every use can
frame it. Its only choice of voice is "their manager" or, in a notice to the staff themselves, "my manager".

| Case | Clause |
| --- | --- |
| No fine: the deduction is off, or its amount or cap is 0 | "nothing is deducted for lateness" |
| No manager, no grace | "a shift started late or missed costs {0} for each started minute, at most {1} a shift" |
| No manager, a grace | "a shift started more than {2} late costs {0} for each started minute after that, or for every minute of a missed shift, at most {1} a shift" |
| A manager, no grace | "for a shift started late or missed, their manager may deduct up to {0} for each started minute, at most {1} a shift" |
| A manager and a grace | "for a shift started more than {2} late, their manager may deduct up to {0} for each started minute after that, or for every minute of a missed shift, at most {1} a shift" |

| Use | Frame | Who sees it | Switch |
| --- | --- | --- | --- |
| Notice (`[FR-1]`) | My employer's rule: while "…" is in force, *clause*. | the employees it binds | `announce_topic` |
| Ballot (this design) | **Two wordings.** "If it passes, for *n* employees at {place}: *clause*." and "Now, for the same *n* employees: *clause*." One person is "1 employee" and "the same employee" | voters, while the ballot is open | `show_effects` |
| Public record (#883, KB-1) | While "…" is in force, for *n* employees at {place}: *clause*. | whoever looks it up | `publish_terms` |

**Length.** A wording holds 280 bytes. The longest clause has 169. The longest ballot lines have 211 and 204 bytes, so they fit.
The notice does not always: with a title of 80 bytes, the most `governance` allows, it reaches 292, and a notice over the limit
is refused. As read, the notice also has a frame of its own: "Posted on *topic*: ", or, 17 bytes longer, "A notice on *topic*
was taken down: ". The room is reckoned with the **longer** one, since both hold the same text. So the notice shortens the
**title**, ending in "…", to the room that is left. With no room for ten bytes of it, the frame is "My employer's rule:
*clause*.", which with a topic of 64 bytes, the longest allowed, reaches exactly 280. The clause, its numbers and the counts are
never shortened. KB-1 gives its frame the same rule.

**The grouping is shared too.** The core returns, for each employee, the terms with and without the provision, and whether a
manager decides.

- **Managers are left out**, as today: they are never fined.
- It looks up each employer's manager once, not once for each employee: the lines are computed for every voter at every
  observation.
- It does not filter by notice topic. The notice does that itself, and still goes to exactly the people who get it today.
- The ballot groups by employer, workplace, both clauses and the manager case. KB-1 reuses the same core.

**Why two switches and not one.** They expose terms to different people: voters for a few hours, or anybody for good. A study
also needs each without the other. Neither implies the other, and both are off by default. The clause and the grouping are
shared; only the frame and the switch differ.

### 3.4 What a voter perceives

`ShownBallot` gains `effects: Vec<Wording>`, left out when empty. `governance` fills it when it answers an eligible voter, from
the catalog, only for an open ballot on a provision with `show_effects`.

- **Two lines, always in this order:** "If it passes, …", then "Now, …". For a repeal the two clauses change places. The form is
  the same for both changes, so neither looks like the normal case.
- **Live, not frozen at opening.** The voter sees what is true now, and nothing extra is saved. The terms can change while a
  ballot is open, when another provision passes. The count cannot today, since people are hired only at genesis; if hiring comes
  later, the count follows.
- **The same for every voter.** An employee sees the same line as anybody else.
- **Order and size.** Largest group first, then by employer and workplace id. At most four groups a ballot, two lines each;
  beyond that, one line gives the number of further groups.
- **What counts as a change** is decided by `employment`, on what the clauses say and not on raw parameters:

  | Case | Shown |
  | --- | --- |
  | The two clauses differ for an employee | the group's two lines |
  | They are the same, for example a changed amount while there is no fine before or after | no lines for that employee |
  | They are the same for everybody | one line, from `employment`: "If it passes, what is deducted for lateness stays the same for every employee." |
  | The grace changes and there is no fine before, after or both | also `complete: false`: the grace still decides who is recorded as late, and no clause says so |
  | `window_days`, `warning_at` or `final_at` changes | also `complete: false` |
  | Only `announce_topic` changes | nothing. It says where terms are posted, and is no rule for staff |
  | A **manager's** own grace, window or thresholds change | also `complete: false`, even where the lines for staff state the new grace: no line is about the manager (*clarified 2026-12-24*) |

  The comparison names every field of `EmploymentParameters`, so a field added later does not compile until it is placed in this
  table.
- **Honest about gaps.** If a pack returns `complete: false`, governance adds one line: "It also changes rules that are not
  described here." If there are no other lines, it says "It changes rules that are not described here." `conversation` and
  `motivation` return no lines and `complete: false` until they have words of their own.
- **No pack answers.** The line is "No rule in this world is tied to it." It is true only while every pack that can answer is in
  the catalog, so BT-a includes the gate of §6.
  *Clarified 2026-12-24:* a host that registers no catalog cannot know this. There the line is "It changes rules that are not
  described here."
- **`governance` knows no employees.** Every sentence that speaks of employees or lateness comes from `employment`.
- **Names.** A place is a typed reference. A voter who never learned its name reads "somewhere", as in every wording. The
  documentation of `show_effects` says: "Where a rule applies to a single employee, voters may recognise that person." The count
  stays, because it tells a voter how far the rule reaches. The amounts are terms of a rule, not anybody's wage.

**It is information, not advice.** No text says or implies which vote is better, that voting is needed, or that a person should
read it. The `vote` offers do not change. A changed line is no reason to consult anybody: it gives no thinking occasion.

**Every Controller gets the same record (E-8).** A language-model person reads the lines under the ballot's own line, with names
and money filled in by the reader that exists. `rule` and `drive` people ignore them, so their votes do not change. Human
players and outside agents receive the record at once; PR BT-b words it in their views.

**Memory.** The lines are part of what is in front of the person, not a fact that happened. After the ballot closes they are
gone, unless the person spoke of them. Reading terms later is the archive's part (#883).

### 3.5 Known limits

None of these needs words on the ballot.

- **Two employers at one workplace** (*recorded 2026-12-24*). Their groups stay apart, in the order of §3.4, but the line names
  the place and not the employer, because Organizations have no names until FR-3. A voter then reads two groups at one place.
- **The rule in force when somebody is late applies,** not the one in force at the vote.
- **Another provision may pass after somebody has voted.** The "Now" line follows; the vote is already cast.
- **A fine that cannot be paid moves no money.** `economy` states `deduction-unpaid`.
- **A standing notice can hold old numbers.** When a second provision changes the same terms, FR-1's notice for the first is not
  posted again (recorded with FR-1). Staff can then read a notice that differs from the ballot's "Now". This design does not
  repair it.

## 4. Saves and compatibility

- Nothing new is saved. The lines are computed when read, and no fact or Process holds them.
- `governance-configured` leaves the new key out when it is false. So **with the switch off, facts, digests, observations and
  prompts are byte-identical, and older saves resume.** The one exception is the staff notice of commit 2, whose text is part of a
  fact. No declaration changes: a catalog is not part of a save.
- Switching it on for a saved world changes that world's configuration, and is refused as drift, like any such edit.
- Changing a sentence of the ballot changes no digest and no replay (I-FR-2). It does change a language model's input, so the wording
  fingerprint covers each case of §3.3. Runs with the switch on and off are not comparable, and a report must state the setting.
- A save keeps the notices already posted in it, with their old text. Commit 2 changes only notices posted afterwards.

## 5. Invariants

| ID | Invariant |
| --- | --- |
| **I-BT-1** | With `show_effects` off, everything is byte-identical to today, except the text of staff notices, which commit 2 corrects |
| **I-BT-2** | Only an eligible voter of an open ballot is shown effects |
| **I-BT-3** | A line means what the rule does: worked out by hand for a given lateness, it gives the amount the rule charges, or the most a manager may deduct |
| **I-BT-4** | One clause function serves every statement of these terms. No other module writes them |
| **I-BT-5** | No line recommends, evaluates or urges |
| **I-BT-6** | A provision that changes something undescribed says so |
| **I-BT-7** | All voters of a ballot are shown the same lines, whoever drives them |

## 6. Tests and mutants

All run without a model.

| Test | Mutant it must catch |
| --- | --- |
| Switch off, in a world that posts no terms: configuration fact, digest, observation and prompt equal the recorded ones; a save from before resumes | the key always written |
| A voter without a job reads the terms; a Person outside the electorate gets no record; nobody sees them after the close | electorate check removed for effects |
| **Meaning, no grace:** 15 minutes late at $0.05 costs $0.75, by the sentence and by the rule | the lines computed from the provisions now in force |
| **Meaning, grace 10:** 15 minutes late costs $0.25, not $0.75; 10 minutes late costs nothing | "after that" left out, or the grace not shown |
| **Missed shift**, without and with a manager, cap out of reach: charged, or offered to the manager, for the whole shift; a 40-minute shift with a grace of 10 costs $2.00, not $1.50. Eight hours at $0.05 reach the cap and cost $3.00 | the cap ignored; "or missed" left out; the grace taken off a missed shift |
| Repeal: "Now" holds the fine, "If it passes" holds none | the clauses not exchanged |
| An employer with a manager: "may deduct"; the manager is not counted | the manager case ignored; managers counted |
| A café and a street with different amounts: two lines, each with its own count and amount | the first employee's terms used for all |
| Employees with no `announce_topic` are counted | the notice's topic filter kept in the core |
| Another provision passes while the ballot is open: "Now" follows it | effects stored at opening |
| **What counts as a change:** each row of the table in §3.4 | raw fields compared; `complete` always true; `announce_topic` counted as a rule |
| A provision answered only by `conversation`: "It changes rules …", without "also", and not "No rule …" | the pack left out of the catalog; "also" always written |
| **Longest case of every frame** (ballot, notice), with an 80-byte title and the longest clause; the notice both as **posted** and as **withdrawn**, with a topic of 64 bytes: at most 280 bytes, with every number still in it | room reckoned with "Posted on" only; the notice's title not shortened; the end of the sentence cut instead |
| A changed line gives no thinking occasion | the record compared whole when looking for occasions |
| The rule and drive golden decisions are unchanged with the switch on | a Controller reading `effects` |
| **Notice:** exact text for each of the five clauses; the same people get it as before | one case left on the old words |
| **Every frame and clause as an exact recorded text**, for enact and for repeal, for 1 and for 2 employees | any changed word, such as "should" put into a frame |
| Restart while the ballot is open: the same lines | — |

The meaning tests work out the expected amount from the sentence by hand and write it as a number. They never call the function
under test for it.

A gate test in `systems/installed` lists every pack whose section allows `while:` and refuses one missing from the catalog. A
pack added later therefore cannot leave a silent gap.

**Acceptance:** a small headless town, with scripted seats, switch on: a ballot opens, a voter without a job is shown the line, a
save and restart happens before the close, the provision is enacted, and the next late shift is charged what the line said.

**No paid run.** Whether people vote differently is a research question. It belongs to the redesign of EX-K1 (#883 §11.1), where
"the ballot states its terms" can be an arm. This design claims no effect on behaviour.

## 7. Size and split

| PR | Content | Estimate |
| --- | --- | --- |
| **BT-a** | the trait, catalog and switch (`governance`); the shared clause and grouping core (`employment`); two short implementations (`conversation`, `motivation`); the installed line and gate; the reader's lines; schema, `ARC-412` | about 350 lines of code, 500 of tests |
| **BT-b** | the ballot with its lines in the 2D and 3D clients, by one shared module, and in the outside-agent view | about 250 lines |

BT-a commits:
1. The shared clause and core. Every notice keeps its text.
2. **The staff notice corrected** (§8), with its recorded texts and the wording fingerprint, and nothing else.
3. The trait, switch and record.
4. The reader and gates.

**When commits 1 and 2 land.** Before the **first arm** of a comparison between language-model runs, never between two arms: the
notice is part of what those people read. Those runs start from **new worlds**, since a save keeps its old notices. If the rest of
BT-a is not ready by then, commits 1 and 2 land first, as their own PR.

Cost for a language-model person: two short lines for each affected group, in each prompt while a ballot is open.

**Order.** After FR-1. Independent of KB-1: whichever lands first adds the clause and the core, and the other reuses them.

**Stop conditions.** Stop and report if the kernel or a contract must change, if `governance` needs to depend on a System, or if
the switch-off case is not byte-identical.

## 8. Decisions

**Approved by the operator, 2026-12-24:** this design, with the number of employees shown. Per world, off by default, plain
information. One consequence was named in the question: where a rule applies to a single employee, voters may recognise that
person. It is off unless the world's author switches it on.

**Settled by the coordinator, 2026-12-24: the staff notice is corrected here.** FR-1 (#861) merges as it is. BT-a's commit 2 then
puts the shared clause into the notice and corrects all three errors of §2:
- employees who have a manager read "my manager may deduct";
- with a grace, the minutes count "after that";
- a missed shift is named, **for every employer**. So the notice changes also where there is no manager.

The date at which this must land is in §7.

**Ruled by the operator, 2026-12-26: "nothing is deducted for lateness"** is what §3.3 says where there is no fine. The frozen
text said "lateness costs no money". That was untrue: whoever comes late still loses the pay of the minutes they missed. The
lines of §3.4 say "what is deducted for lateness" in place of "the cost of lateness" for the same reason.

## 9. Execution record: BT-a (2026-12-24)

| Commit of §7 | Implementation | Validation | Logic review |
| --- | --- | --- | --- |
| 1 shared clause and core | [x] | [x] with the whole PR, not on its own head: it does not land alone | [x] |
| 2 staff notice corrected | [x] | [x] as above; recorded texts and fingerprint | [x] |
| 3 trait, switch, record | [x] | [x] | [x] |
| 4 reader and gates | [x] | [x] | [x] |

**Details the design did not state.** The trait carries the answering pack's id, as the catalog's key. A manager's own hidden
change, a host without a catalog and two employers at one workplace are the clarifications of 2026-12-24 in §§3.4 and 3.5.

**Saves.** A Market Town with `governance` and `employment` was saved by a binary without BT-a while a ballot was open. BT-a's
binary resumed it to day 4. All 14,821 facts, the journal and the snapshots equal the other binary's own uninterrupted run, and
`replay` verifies the save. The manifests differ only in the random instance number. An old save keeps the notices already posted.

**Decisions.** `rule`, `motivated` and `drive` people live the same two days with the switch on and off; only
`governance-configured` differs (`tools/cli/tests/governance_vote.rs`). `drive` (MT-2) landed first, so this PR checks it.

**Mutants.** 28 planted one at a time, each restored: 28 caught. In the first round one that grouped everybody at a workplace
survived, because no test had colleagues on different terms;
`colleagues_on_different_terms_are_different_groups` was added and catches it. The 26th keeps the lines
of the first reading. Two rows of §6 have their test but no planted mutant: the grace taken off a missed shift in the rule itself,
and a Controller that reads `effects`. The last two take every change for an enactment, in the record a voter reads and in its
lines. Review found that no test held the first; `a_repeal_says_the_fine_stands_now` now does.
