# PR plan: residents without a model answer with something of their own

## DESIGN FROZEN (operator approved 2026-12-29, item 38)

- **Approval, in the operator's words:** "全部同意" (all agreed), and on the progress page that holds item 38:
  "方向基本都同意，但是要注意generic 不要hardcode" (I agree with the direction of basically all of it, but mind that it is
  generic, do not hardcode).
- **What follows from the second sentence:** every sentence is a setting of the decision list, with today's English as default.
  The rule knows parts of a day and lines heard, and no word of any world.
- **Earlier rulings it changes:** the wording of `docs/MVP.md` A-5, which then holds for the hosted `--agent` only; Q-MC-3 and
  invariant I-MC2-5 of [`pr-mc2-drive-conversation.md`](../research-use/pr-mc2-drive-conversation.md), "`rule` bytes and goldens unchanged". `AC-15` is kept.

**Lifecycle:** `DESIGN FROZEN`, revision 1 (2026-12-29). Nothing is implemented. The red team has not read it yet.

**Issue:** #740. **Owner:** `cognition/rule-controller` (`act.rs`), used by `rule` and `motivated`.

## The problem

`act.rs::reply_to` builds every answer from the line just heard and somebody else's newest line, each cut at 80 characters:
`I remember you. You said "…". Earlier, … said "…" to me.` An answer to an answer quotes the quotation. In one run, 402 of 443
answers were a quotation of a quotation. With a language model as partner it becomes an echo that goes on for hours, and what is passed on to a third person is chosen
by the lowest id, not by the speaker.

## What a resident answers

A resident tells their own day, one thing for each line they are told, and then stops:

| Line from this speaker, since the current part of my day began | Answer | Default sentence |
| --- | --- | --- |
| first | what my day says now, and until when | `My day says {label}, until {until}.` |
| second | what comes next | `After that: {next_label}, from {next_from}.` |
| third | that there is no more | `That is all I have to tell at the moment.` |
| fourth and later | nothing, until a new part of my day begins | |

- **The source is what the person can already see:** their own `agenda` with the next part (`ARC-280`), and their own
  `ConversationHistory`. No new state, no new fact, no System touched. The controller stays without memory (`ARC-27`), so a run
  that is stopped and continued answers the same.
- **Which answer is due** is a count: the lines I remember from this speaker that began at or after my agenda's `since`. Each speaker
  has their own count.
- **An answer that cannot be filled is left out and the next moves up.** Without a next part the second line gets the closing sentence.
  Without an agenda, as in a world without `schedule`, the first line gets it, and every remembered line counts.
- **Whether I answer at all** stays as it is: only a line that became answerable in this consult, only where the world offers
  `talk`, and by chance (`rule`: 75 in 100; `motivated`: its scored yes or no). A line that by chance got no answer still counts, so a sentence can be skipped. That is
  accepted: to know what was really said would need a record of one's own lines (`said`, MC-2), which refuses older saves.
- **Nothing is quoted.** No word of a line that was heard enters an answer, so nothing can nest and no echo can start.
- **Two residents** who answer every line reach the closing sentence and stop. The chain is at most seven lines after a greeting: three answers
  each, and one that stays unanswered.
- `history` keeps at most 32 lines and forgets old ones. Somebody who talked with many others in between may tell the
  same thing again. That is accepted.

## Settings

New block `conversation` in the parameters of `rule` and of `motivated` (`decisions.yaml`), the same type for both:

```yaml
conversation:
  greetings: ["Good morning.", "…"]          # 1 to 32 sentences; default: today's six
  tells:                                     # 0 to 8, in this order; default: the three above
    - "My day says {label}, until {until}."
    - "After that: {next_label}, from {next_from}."
    - "That is all I have to tell at the moment."
```

- **The names in braces are the whole vocabulary:** `label`, `until`, `next_label`, `next_from`. An unknown name, an empty sentence, or one that cannot fit an
  `Utterance` is refused when the list is read, with the sentence and the reason. The longest filling is the longest label `AgendaLabel` allows.
- **How many tells there are is the length of the list,** not a number in the code. An empty list means a resident never answers.
- Times are `HH:MM` on the world's clock.
- A label is the author's free word ("work", "meet", "wander"), so the default sentences put it where any word fits. A world may write its own, in
  any language.
- The six greetings are a constant in the code today (`GREETINGS`). They move into the setting, because they are the same kind of thing. The draw that
  chooses among them stays, so with the default nobody greets differently.
- A list that states no `conversation` block keeps the digest it has today, as `governance` does.

## What stays

- **`RuleController`**, which `--agent` connects to a hosted world from outside, keeps `reply_to`. `AC-15` and A-5 are shown with it: only a person who holds both conversations
  can say that sentence. `QUOTED_AT_MOST` and `SOMEONE` stay with it and leave the shared path.
- `drive` is not touched. MC-2 gives it its own choice of what to say.
- A-5 becomes: "The hosted rule controller (`--agent`) recalls earlier conversation from the perceived log (…). Residents of a town without a
  model answer with their own day (#740)." The rest of the row is unchanged.

## Compared

| Way | Verdict |
| --- | --- |
| Quote only the innermost words | no: the echo goes on, only shorter |
| Quote, but never a line that quotes | no: a model as partner still gets its own words back |
| **Tell one's own day, then stop** | **chosen** |
| Take over MC-2's contents (feelings, hearsay, questions) | no: needs its `said` record and its choice by bands; `drive` gets them |
| A sentence generator (Tracery or similar) | no: three sentences with four names do not need a grammar |

## What it costs

- Residents say less, so knowing each other grows more slowly through talk.
- A town without a model no longer passes on what somebody said. That was an accident of the wording, but experiments that used `rule` as a carrier of news cannot be compared
  with new ones. The findings that name it get a dated note.
- A player who speaks to the same resident a fourth time within one part of the day gets no answer.
- Recorded runs with `rule` or `motivated` change and are recorded again. No System gets a new version, so saves still open; a run continued across the change goes on with the new
  answers.

## Tests

Several tests find an answer by its quotation: `reply_consults.rs`, `hosted_replies.rs`, `run_restart.rs`, `social_composition.rs`, `agenda_tests.rs`, `paced_tests.rs`. They have to find
it by who speaks to whom and when, and by the sentences of the setting. What each asserts stays as strict: an answer comes at the line's end, once, and also after a restart.

| Test | Fault it must catch |
| --- | --- |
| three lines from one speaker get the three tells in order, the fourth none | the count left out |
| two speakers have their own counts | one count for all |
| a new part of the day begins: the first tell again, with the new label | `since` ignored |
| no next part, no agenda, no `schedule` in the world | a sentence with an empty place |
| no 12 characters in a row from a heard line in any answer, over 30 days of a bundled town | quoting |
| two residents with chance set aside: the chain ends after at most seven lines | an endless exchange |
| stopped at every line and continued: the same history | hidden memory |
| `--agent` still says both conversations (`ac15_one_alice.rs`, unchanged) | the wrong controller changed |
| **nothing hardcoded:** a small world made for the test, not a bundled one, with other names and labels, two tells and one greeting in another language: exactly these sentences are said, and the third line gets no answer | any sentence, or the number three, in the code |
| unknown name in braces, empty sentence, one that is too long: refused by name | a fault only seen while running |

**Measured before and after, 8 seeds of 30 days in two bundled towns:** lines a day, answers that contain a quotation (402 of 443 before, 0 after), longest
exchange, and how many pairs know each other after 30 days. Reported, without a target, except the 0.

## Execution contract

- **Base:** `main`, a fresh branch. The base commit is recorded here at the first commit. It does not wait for the save window, because no save breaks.
- **Paths:** `cognition/rule-controller`, `cognition/motivated`, the tests named above, recorded runs, `docs/MVP.md` A-5, `docs/MODULE_SPEC.md` §5.1, `docs/reference/decisions.md`
  with its schema, a new decision record, a dated note in MC-2 and in the experiment findings. No System, no kernel, no client.
- **Commits:** (1) the setting with its refusals, greetings moved, nothing said differently; (2) the tells in `rule` and `motivated`; (3) the tests that looked for quotations;
  (4) the test of the other world, measurements, records. Each with its tests.
- **Stop and ask** when a System or a save would have to change, when `AC-15` cannot stay as it is, or when a bundled town falls silent for a whole day.
- No model calls and no spending.
