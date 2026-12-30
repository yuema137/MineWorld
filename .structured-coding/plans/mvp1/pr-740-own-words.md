# PR plan: residents without a model answer with something of their own

## DESIGN FROZEN (operator approved 2026-12-29, item 38)

- **Approval, in the operator's words:** "全部同意" (all agreed), and on the progress page that holds item 38:
  "方向基本都同意，但是要注意generic 不要hardcode" (I agree with the direction of basically all of it, but mind that it is
  generic, do not hardcode).
- **What follows from the second sentence:** every sentence is a setting of the decision list, with today's English as default.
  The rule knows parts of a day and lines heard, and no word of any world.
- **Earlier rulings it changes:** the wording of `docs/MVP.md` A-5, which then holds for the hosted `--agent` only; Q-MC-3 of
  [`mt-conversation.md`](../research-use/mt-conversation.md), "keep `rule` byte-identical (echo included) as the declared baseline", with what rests on it: the two
  sentences in [`pr-mt2-drive-occasions.md`](../research-use/pr-mt2-drive-occasions.md) and invariant I-MC2-5 of [`pr-mc2-drive-conversation.md`](../research-use/pr-mc2-drive-conversation.md).
  Kept from Q-MC-3: `rule` stays out of mixed arms with language models, and the rule controller stays the reference for `AC-15`.

**Lifecycle:** `DESIGN FROZEN`, revision 3 (2026-12-29), implemented in #1266. Revision 4 below is implemented there as well and is not approved yet;
the PR lands only after the operator's answer. The red team read revision 1 and asked for corrections: a short memory, the
rulings of MC and MT-2, a seventh test, the chance to answer as a setting, and the price of silence. They are in, and it passed. Revision 3 adds seats that fall back,
and that the price of silence is measured before the build may land.

**Issue:** #740. **Owner:** `cognition/rule-controller` (`act.rs`), used by `rule` and `motivated`.

## The problem

`act.rs::reply_to` builds every answer from the line just heard and somebody else's newest line, each cut at 80 characters:
`I remember you. You said "…". Earlier, … said "…" to me.` An answer to an answer quotes the quotation. In one run, 402 of 443
answers were a quotation of a quotation. With a language model as partner it becomes an echo that goes on for hours, and what is passed on to a third person is chosen
by the lowest id, not by the speaker.

## Revision 4: whoever comes back is greeted (NOT approved yet, asked 2026-12-29)

Measured as the contract asks, the build of revision 3 did not land: silence that means only "nothing new" was no rare case. Eight seeds of 30 days each:

| | Market Town: before | rev. 3 | rev. 4 | Social Café: before | rev. 3 | rev. 4 | Lakeside: before | rev. 3 | rev. 4 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| conversations a day | 53 | 53 | 53 | 118 | 120 | 119 | 101 | 103 | 101 |
| nobody answers, only because there is nothing new | – | 11 % | 0 | – | 15 % | 0 | – | 24 % | 0 |
| only one of the two speaks, for any reason | 31 % | 42 % | 32 % | 30 % | 46 % | 31 % | 26 % | 50 % | 26 % |
| both speak, and only greetings | 0.3 % | 1.0 % | 11.4 % | 0.2 % | 1.1 % | 14.9 % | 0.2 % | 1.2 % | 23.2 % |
| whoever greeted first greets a second time | – | – | 7.8 % | – | – | 10.8 % | – | – | 16.6 % |
| longest exchange, lines | 38 | 8 | 7 | 38 | 8 | 8 | 44 | 7 | 8 |
| lines in a conversation | 3.7 | 2.7 | 2.9 | 3.7 | 2.6 | 2.9 | 3.9 | 2.4 | 2.8 |
| lines that contain a quotation, of 240 days | 33,664 | 0 | 0 | 76,565 | 0 | 0 | 69,659 | 0 | 0 |

**The smallest correction.** When everything is told and the speaker's line comes after a silence of theirs longer than the one that ends a talk in this
world, the answer is a greeting, drawn like any other. Their next line in the same talk gets nothing. One example, the same two neighbours in the same second:

- before: "Nice to see you." – "I remember you. You said "Nice to see you.". Earlier, someone else said "Hello again." to me."
- revision 3: "Nice to see you." – no answer
- revision 4: "Nice to see you." – "Good morning."

- **The silence is the world's own number,** conversation's `gap`. No list states a second one: the host reads the world and tells the model
  (`DecisionModel::in_a_world`), with the least `gap` that can apply to that person, so that nobody is left without an answer.
- **A greeting takes time, and a gap may be shorter.** In one talk somebody is silent for the gap before my answer and also while I say it. So the
  silence that opens a new talk is the gap plus the longest of my own greetings at the world's speaking rate, one or two seconds with the shipped lists.
  Without it, two who answer everything would greet each other for ever where `gap` is shorter than a greeting (found in review; the table above was
  measured before this and with the gap alone).
- **It looks at times, not at words,** so it needs no way to tell a greeting from another line.
- **Known flaw, accepted.** The one who greeted first can greet a second time: "Nice to see you." – "Good morning." – "Busy in here today." To them the greeting back
  is a line after a silence, and a person is shown only what they heard, not what they said. It ends there; how often it happens is in the table. Avoiding it would change conversation's contract.
- A model with no tells still never answers.

## What a resident answers

A resident tells their own day, one thing for each line they are told, and then stops:

| Line from this speaker, since the current part of my day began | Answer | Default sentence |
| --- | --- | --- |
| first | what my day says now, and until when | `My day says {label}, until {until}.` |
| second | what comes next | `After that: {next_label}, from {next_from}.` |
| third | that there is no more | `That is all I have to tell at the moment.` |
| fourth and later, after a silence of theirs that ends a talk in this world | a greeting back (revision 4) | one of `greetings` |
| any other fourth and later | nothing, until a new part of my day begins | |

- **The source is what the person can already see:** their own `agenda` with the next part (`ARC-280`), and their own
  `ConversationHistory`. No new state, no new fact, no System touched. The controller stays without memory (`ARC-27`), so a run
  that is stopped and continued answers the same.
- **Which answer is due** is a count: the lines I remember from this speaker that began at or after my agenda's `since`. Each speaker
  has their own count.
- **An answer that cannot be filled is left out and the next moves up.** Without a next part the second line gets the closing sentence.
  Without an agenda, as in a world without `schedule`, the first line gets it, and every remembered line counts.
- **Whether I answer at all** stays as it is: only a line that became answerable in this consult, only where the world offers
  `talk`, and by chance (`rule`: `answers_percent` below; `motivated`: its scored yes or no). A line that by chance got no answer still counts, so a sentence can be skipped. That is
  accepted: to know what was really said would need a record of one's own lines (`said`, MC-2), which refuses older saves.
- **Nothing is quoted.** No word of a line that was heard enters an answer, so nothing can nest and no echo can start.
- **Two residents** who answer every line reach the closing sentence and stop. With n tells that is at most 2n + 1 lines, the greeting included: seven for
  three. (When all is told, at most three greetings.) This holds while no new part begins in either day; a new part starts a new count.
- **The count needs a memory longer than the list of tells.** A world sets how many lines somebody remembers (conversation's `remembered`, 1 to 64, default 32,
  also per class of listener). With as many tells as remembered lines the count would never pass the last one, and two residents
  would repeat a sentence to each other. So the host, which knows both, refuses such a pair when it loads: `remembered` must be larger than the number of
  tells for everybody driven by `rule` or `motivated`, and for every seat that falls back to one of them, as a seat with a language model does. The refusal names the person or class and both numbers.
- **Lines of others can still push the count back.** Somebody who talks with several people in a world with a short memory may tell the same
  thing again. It is accepted: they have forgotten that they told it. Such an exchange ends by chance, as every exchange does today, and the longest one is measured.

## Settings

New block `conversation` in the parameters of `rule` and of `motivated` (`decisions.yaml`). The sentences are the same type for both; `answers_percent` belongs to `rule`, because `motivated` decides by its scores:

```yaml
conversation:
  answers_percent: 75                        # 0 to 100, `rule` only; default 75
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
- **`answers_percent`** is the constant `ANSWERS` of today, with its reason: below 100, so that an exchange can end and people get on with their day.
- A label is the author's word ("work", "meet", "wander"), so the default sentences put it where any word fits. A world may write its own
  sentences in any language. The label itself stays a short name of `a-z`, `0-9` and `-`, whatever the sentence around it.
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
- **Silence lasts.** Greetings are lines too and go on. After three lines a colleague says nothing more to you for the rest of the shift, whether you are a player, a resident
  or somebody with a language model. Under the ruling on being ignored (not one word in a whole conversation) a later conversation in the same shift would count
  as ignored, although the person has merely nothing new to tell. This build does not change that ruling. How often it happens is measured before the build may land (see "Tests").
- Recorded runs with `rule` or `motivated` change and are recorded again. No System gets a new version, so saves still open; a run continued across the change goes on with the new
  answers.

## Tests

Several tests find an answer by its quotation: `reply_consults.rs`, `hosted_replies.rs`, `run_restart.rs`, `social_composition.rs`, `agenda_tests.rs`, `paced_tests.rs`. A seventh, `tools/launch/tests/launcher/living.rs`,
says up to four lines and takes any answer; the fourth would never get one, so by chance it would fail in 1 of 64 runs instead of 1 of 256. It speaks to a second
resident instead of a fourth time to the first. The others have to find
it by who speaks to whom and when, and by the sentences of the setting. What each asserts stays as strict: an answer comes at the line's end, once, and also after a restart.

| Test | Fault it must catch |
| --- | --- |
| three lines from one speaker get the three tells in order, the fourth none | the count left out |
| two speakers have their own counts | one count for all |
| a new part of the day begins: the first tell again, with the new label | `since` ignored |
| no next part, no agenda, no `schedule` in the world | a sentence with an empty place |
| no 12 characters in a row from a heard line in any answer, over 30 days of a bundled town | quoting |
| two residents with `answers_percent: 100`: the exchange ends after at most 2n + 1 lines, for n = 3 and n = 1 | an endless exchange |
| `remembered: 2` with three tells is refused by name, also when only one class of listener has it, and when only a model's seat falls back to `rule`; with one tell it loads and the exchange ends | the count that never passes the last tell |
| stopped at every line and continued: the same history | hidden memory |
| `--agent` still says both conversations (`ac15_one_alice.rs`, unchanged) | the wrong controller changed |
| **nothing hardcoded:** a small world made for the test, not a bundled one, with other names and labels, two tells and one greeting in another language, `answers_percent: 100`: exactly these sentences are said, and the third line gets no answer | any sentence, the number three, or 75, in the code |
| all told: a line after 41 s of silence is greeted back in a world whose `gap` is 40, one after 40 s is not, the next line is not, and with no tells nobody is; through the real program with a `gap` of 30 minutes | the number 300 in the code, or a greeting for every line |
| unknown name in braces, empty sentence, one that is too long: refused by name | a fault only seen while running |

**Measured before and after, 8 seeds of 30 days in two bundled towns:** lines a day, answers that contain a quotation (402 of 443 before, 0 after), longest
exchange, how many pairs know each other after 30 days, and in how many conversations somebody spoke and got not one word back. Reported, without a target, except the 0.

**The price of silence, measured before the merge,** in a bundled town and in the small world made for the test:

1. conversations a person has in a day;
2. how many of the meetings within one part of the day pass without a word from the one spoken to;
3. how many of those are counted as "ignored" only because that person had nothing new to tell. Not counted here: an answer left out by chance, asleep, or out of reach.

If the third is more than a rare case, the build does not land. The number goes back with the smallest correction. One candidate, tried in the same measurement: a
greeting that opens a conversation does not use up a line. It would need a way to tell a greeting from other lines that does not look at the words.

## Execution contract

- **Base:** `main`, a fresh branch. Base commit: 2ec63d0e9. It does not wait for the save window, because no save breaks.
- **Paths:** `cognition/rule-controller`, `cognition/motivated`, the tests named above, recorded runs, the place where the host reads the decision list beside the world (for the refusal), `docs/MVP.md` A-5, `docs/MODULE_SPEC.md` §5.1, `docs/reference/decisions.md`
  with its schema, a new decision record, dated notes in `mt-conversation.md`, MT-2, MC-2 and the experiment findings. No System, no kernel, no client.
- **Commits:** (1) the setting with its refusals, greetings moved, nothing said differently; (2) the tells in `rule` and `motivated`; (3) the tests that looked for quotations;
  (4) the test of the other world, measurements, records. Each with its tests.
- **Stop and ask** when a System or a save would have to change, when `AC-15` cannot stay as it is, when a bundled town falls silent for a whole day, or when people are often counted as ignored only because somebody had nothing new.
- **Bounded corrections while building:** `living.rs` asks for a line in every act. It keeps doing so with a decision list of its own (`answers_percent: 100`) in the test's copy
  of the world, instead of a second resident.
- No model calls and no spending.
