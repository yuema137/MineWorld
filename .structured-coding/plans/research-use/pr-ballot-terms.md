# PR design: a ballot says in plain words what the rule would do (BT)

**Lifecycle:** `DRAFT` (r2, 2026-12-24: the correction of the staff notice is decided, §8). Not frozen, and nothing is implemented.
**Requested by:** the operator, 2026-12-24, ruling on the cheaper rival named in `shared-knowledge.md` §2.4 (#883): a ballot
should say in plain words what the rule would do, as a small design of its own.
**Audit base:** `origin/main @ 9111f067d`, and FR-1 (#861, open) at `704c1f346`, cited as `[FR-1]`. FR-1 must be merged first.
**Binding:** `ENGINEERING_RULES.md` §23 (E-1 … E-9); `CORE_CONCEPTS.md` INV-13; `ARC-62`, `ARC-129`, `ARC-380`, `ARC-396`;
FR-1's invariants I-FR-1 … I-FR-9.
**Proposed record:** `ARC-412` (who words the effects of a provision). It was unused in the repository on 2026-12-24.

## 1. Outcome

Today a voter reads: "Ballot 1 open until 09:00: enact lateness-fines; I have not voted".

With this design, in a world that switches it on, the voter also reads:

> If it passes: for 2 employees at The Daily Bean, a shift started late costs $0.05 for each started minute, at most $3.00 a
> shift. Now: lateness costs no money.

- Every eligible voter reads the same words, employee or not, as long as the ballot is open.
- The numbers are those that would really apply. They come from the lookup that charges the fine.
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

**A finding about the existing words.** The notice says a late shift "costs" money. That holds only for an employer **without a
manager**. Where there is a manager, a lateness only opens the *possibility* of a deduction: the manager is offered `penalize`,
up to the amount, and may do nothing (`lateness.rs`, `consequences`). A voter told "costs" would be misinformed. §3.3 words the
two cases differently, and BT-a corrects the notice (§8).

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
| Deduction off, or its amount or cap is 0 | "lateness costs no money" |
| On, no manager | "a shift started late costs {0} for each started minute, at most {1} a shift" |
| On, with a manager | "for a shift started late, their manager may deduct up to {0} for each started minute, at most {1} a shift" |
| With a grace | "started late" becomes "started late by more than {2}" |

| Use | Frame | Who sees it | Switch |
| --- | --- | --- | --- |
| Notice (`[FR-1]`) | My employer's rule: while "…" is in force, *clause*. | the employees it binds | `announce_topic` |
| Ballot (this design) | If it passes: for *n* employees at {place}, *clause*. Now: *clause*. | voters, while the ballot is open | `show_effects` |
| Public record (#883, KB-1) | While "…" is in force: for *n* employees of {place}, *clause*. | whoever looks it up | `publish_terms` |

The grouping is shared too. Its core returns, for each employee whose terms the provision changes, the terms before and after
and whether a manager decides. The notice then keeps only those with a topic. The ballot groups by employer, workplace, both
sets of terms and the manager case. KB-1 reuses the same core.

**Why two switches and not one.** They expose terms to different people: voters for a few hours, or anybody for good. A study
also needs each without the other. Neither implies the other, and both are off by default. The clause and the grouping are
shared; only the frame and the switch differ.

### 3.4 What a voter perceives

`ShownBallot` gains `effects: Vec<Wording>`, left out when empty. `governance` fills it when it answers an eligible voter, from
the catalog, only for an open ballot on a provision with `show_effects`.

- **Before and after, always in this order:** "If it passes: … Now: …". For a repeal the two clauses change places. The form is
  the same for both changes, so neither looks like the normal case.
- **Live, not frozen at opening.** If somebody is hired while the ballot is open, the count changes. The voter sees what is true
  now, and nothing extra is saved.
- **The same for every voter.** An employee sees the same line as anybody else.
- **Order and size.** Largest group first, then by employer and workplace id. At most four group lines a ballot; beyond that, one
  line gives the number of further groups.
- **Nobody affected.** The line is "If it passes: no employee's terms change now."
- **Honest about gaps.** If any pack returns `complete: false`, governance adds: "It also changes other rules, which are not
  described here." `employment` returns false when the warning thresholds or the window change too. `conversation` and
  `motivation` return no lines and `complete: false` until they have words of their own.
- **No pack answers.** The line is "No rule in this world is tied to it."
- **Names.** A place is a typed reference. A voter who never learned its name reads "somewhere", as in every wording. A group of
  one can be recognised; `show_effects` accepts that, and the key's documentation says so.

**It is information, not advice.** No text says or implies which vote is better, that voting is needed, or that a person should
read it. The `vote` offers do not change. A changed line is no reason to consult anybody: it gives no thinking occasion.

**Every Controller gets the same record (E-8).** A language-model person reads the lines under the ballot's own line, with names
and money filled in by the reader that exists. `rule` and `drive` people ignore them, so their votes do not change. Human
players and outside agents receive the record at once; PR BT-b words it in their views.

**Memory.** The lines are part of what is in front of the person, not a fact that happened. After the ballot closes they are
gone, unless the person spoke of them. Reading terms later is the archive's part (#883).

## 4. Saves and compatibility

- Nothing new is saved. The lines are computed when read, and no fact or Process holds them.
- `governance-configured` leaves the new key out when it is false. So **with the switch off, facts, digests, observations and
  prompts are byte-identical, and older saves resume.** No declaration changes: a catalog is not part of a save.
- Switching it on for a saved world changes that world's configuration, and is refused as drift, like any such edit.
- Changing a sentence changes no digest and no replay (I-FR-2). It does change a language model's input, so the wording
  fingerprint covers each case of §3.3. Runs with the switch on and off are not comparable, and a report must state the setting.

## 5. Invariants

| ID | Invariant |
| --- | --- |
| **I-BT-1** | With `show_effects` off, everything is byte-identical to today |
| **I-BT-2** | Only an eligible voter of an open ballot is shown effects |
| **I-BT-3** | The amounts shown equal those the rule would apply in that state, because both come from one lookup |
| **I-BT-4** | One clause function serves every statement of these terms. No other module writes them |
| **I-BT-5** | No line recommends, evaluates or urges |
| **I-BT-6** | A provision that changes something undescribed says so |
| **I-BT-7** | All voters of a ballot are shown the same lines, whoever drives them |

## 6. Tests and mutants

All run without a model.

| Test | Mutant it must catch |
| --- | --- |
| Switch off: configuration fact, digest, observation and prompt equal the recorded ones; a save from before resumes | the key always written |
| A voter without a job reads the terms; a Person outside the electorate gets no record; nobody sees them after the close | electorate check removed for effects |
| Enact, then come late with no manager: the deduction equals the clause applied to that lateness | the lines computed from the provisions now in force |
| Repeal: "Now" holds the fine, "If it passes" holds none | the clauses not exchanged |
| An employer with a manager: "may deduct" | the manager case ignored |
| A café and a street with different amounts: two lines, each with its own count and amount | the first employee's terms used for all |
| Employees with no `announce_topic` are counted | the notice's topic filter kept in the core |
| Another provision passes while the ballot is open: "Now" follows it | effects stored at opening |
| A provision that also changes `warning_at`: the "other rules" line appears | `complete` always true |
| A provision answered only by `conversation`: the "other rules" line, and not "no rule" | the pack left out of the catalog |
| A changed line gives no thinking occasion | the record compared whole when looking for occasions |
| The rule and drive golden decisions are unchanged with the switch on | a Controller reading `effects` |
| The notice: without a manager its text equals the recorded one; with a manager it says "my manager may deduct" | the manager case ignored in the notice |
| Clauses and frames contain none of a fixed list of advising words, such as "should", "fair" or "better" | "should" put into a frame |
| Restart while the ballot is open: the same lines | — |

A gate test in `systems/installed` lists every pack whose section allows `while:` and refuses one missing from the catalog. A
pack added later therefore cannot leave a silent gap.

**Acceptance:** a small headless town, with scripted seats, switch on: a ballot opens, a voter without a job is shown the line, a
save and restart happens before the close, the provision is enacted, and the next late shift is charged what the line said.

**No paid run.** Whether people vote differently is a research question. It belongs to the redesign of EX-K1 (#883 §11.1), where
"the ballot states its terms" can be an arm. This design claims no effect on behaviour.

## 7. Size and split

| PR | Content | Estimate |
| --- | --- | --- |
| **BT-a** | the trait, catalog and switch (`governance`); the shared clause and grouping core (`employment`); two short implementations (`conversation`, `motivation`); the installed line and gate; the reader's lines; schema, `ARC-412` | about 300 lines of code, 400 of tests |
| **BT-b** | the ballot with its lines in the 2D and 3D clients, by one shared module, and in the outside-agent view | about 250 lines |

BT-a commits: (1) the shared clause and core, with every notice's text unchanged; (2) **the notice corrected for employees who
have a manager**, with its recorded text and the wording fingerprint, and nothing else; (3) the trait, switch and record; (4) the
reader and gates. If the rest of BT-a is not ready before the next language-model runs, commits 1 and 2 land first as their own
PR. Cost for a language-model person: one or two lines in each prompt while a ballot is open.

**Order.** After FR-1. Independent of KB-1: whichever lands first adds the clause and the core, and the other reuses them.

**Stop conditions.** Stop and report if the kernel or a contract must change, if `governance` needs to depend on a System, or if
the switch-off case is not byte-identical.

## 8. Open points

**For the operator:** only the freeze of this design. Its reach was already ruled: per world, off by default, plain information.

**Settled by the coordinator, 2026-12-24: the staff notice is corrected here.** FR-1's notice tells employees who have a manager
that lateness "costs" money, though the manager may decide not to deduct (§2). FR-1 (#861) merges as it is. BT-a corrects the
notice in **a commit of its own** (§7), so that those employees read "my manager may deduct". It must land **before the next
language-model runs**, because the notice is part of what those people read. For an employer without a manager the notice does
not change.
