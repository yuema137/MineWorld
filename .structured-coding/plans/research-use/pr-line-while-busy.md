# PR plan: a line said while I am talking to somebody else can still be answered

## DESIGN FROZEN (operator approved 2026-12-29, item 51)

- **Approval, in the operator's words:** "全部同意" (all agreed), and on the progress page that holds item 51: "方向基本都同意，但是要注意generic
  不要hardcode" (I agree with the direction of basically all of it, but mind that it is generic, do not hardcode).
- **What follows from the second sentence:** nothing here is a number or a word of ours. How long a line stays open is the world's own silence gap.
- **Earlier rulings it changes:** I-MC2-5 of [`pr-mc2-drive-conversation.md`](pr-mc2-drive-conversation.md) and the first non-goal of
  [`pr-mt2-drive-occasions.md`](pr-mt2-drive-occasions.md). Both got a dated note.

**Lifecycle:** `DESIGN FROZEN`; built on `main` at `b87b0228d`, `ARC-429`. **Issue:** #888, with the audit and all counts.
**Owners:** `systems/conversation` (what is told), `cognition/rule-controller` (`rule`, and the reading that `motivated` shares), `cognition/motivated`.
**Binding:** `ENGINEERING_RULES.md` §23 (E-4), `ARC-27`, `ARC-392`, `ARC-393`, `ARC-417` (told and not declared).

## The problem

Ivan speaks to Wes, and before he has finished Wes begins a line to Alice. Ivan's line ends while Wes still speaks, and is lost: `rule` and `motivated` consider a line at one
instant only, the end of that line, and at that instant Wes may not speak. In free runs of 30 days this happened to 24 to 127 lines, about 1 in 100 of
all, and to more than 1 in 3 of those said while the listener was in an exchange with a third person.

The controller keeps no memory (`ARC-27`), so it has to see that the line is still open. It cannot: a person perceives what they heard, not what they said.

## What changes

**1. The world tells each of the two about their running conversations.** `conversation` discloses `conversations` to a person about themself:

```text
[ { "with": PersonId, "until": WorldTime } ]     my conversations that still run, ascending by `with`;
                                                 until: when the latest line of it ends, whoever says it
```

- The pack holds both facts already (`ConversationState`). A pair that is parted is not listed. With no running conversation there is no record.
- **It is not declared and not stored** (as `place-uses`, `ARC-417`), so saves open. It is told to nobody else.
- No name, no count, no judgement: not "you have not answered".

*Correction, 2026-12-29, when it was built (the coordinator agreed).* "Not declared, as `place-uses`" cannot be done by
`conversation`: `presence` drops every record of another pack whose type is not declared, and `place-uses` passes only because
`presence` itself adds it. Declaring a type would refuse older saves. So the same list is a field of the record the person already
gets about what was said to them, `conversation-history`; it is computed when it is told and never stored, as `to_tags` is in a
doorway. One difference: somebody to whom nobody has said anything gets no list. There is no line to answer then.

**2. When a line can be answered.** One reading in `cognition/rule-controller/src/read.rs`, used by `rule` and by `motivated`, in place of `answerable_now`:

| | |
| --- | --- |
| **open** | the newest line I heard from somebody whose conversation with me still runs, when its end is that conversation's `until`. So nobody has said anything after it |
| **my turn again** | one second after my own last line ended. Its end is the latest `until` of a running conversation in which the newest line I heard from the other ends at another instant: that latest line is my own |
| **answerable from** | the later of today's instant (`answerable_from`: the end of the line, one second after it began at the earliest) and *my turn again* |
| **considered** | at the consult in whose window that instant lies: after the last consult, up to now. The world must offer `talk` to the speaker, as today |

A line said to somebody who is free is considered at the same instant as today. A line stays open as long as the conversation runs, which is the world's
`gap` of silence; no other limit is needed.

*Correction, 2026-12-29, when it was built.* The third row misses the most common case. I speak to Alice, she answers at the second
my line ends, and one second later I am asked: the latest line between us is then hers, nothing says that mine ended, and
Ivan's line would be lost after all. But two lines of one pair never overlap, so her line began when mine had ended, or later. Its
beginning therefore counts as an end of my line to her. Only the lines of that one conversation are read so, never a third person's. If she
answers 20 s later, Ivan's line was considered at the true end already, for until she spoke the latest line was mine; it is looked
at once more after her beginning, with the same draw. A line is considered at its own end, and again one second after each such
instant. At the very second in which my own line ends I take up nobody's line, until the person I spoke to has had the
first turn. When they are asked before me and have begun to answer in that second, they have had it, and I may turn to the other at once
(added 2026-12-29: the first hosted run of that case showed it). To wait there as well would be wrong: their beginning looks the same when I
had said nothing, and then nobody would ask me again a second later.

*Correction of the first sentence, 2026-12-29.* It said "Ivan speaks to Wes while Wes is still talking to Alice". The world refuses that:
a line to somebody who is speaking is `Busy` (`floor.rs`, `ARC-393`). The lost line is one that began first, while Wes was only listening.

**Why one second later.** At the second in which my line ends, the person I spoke to is asked. Were I asked in the same second and stood before them in the list of
people, I would begin to speak to somebody else, and they would find me busy: their answer would be lost in place of the other. So they have the first turn. Listening does
not keep me from speaking, so I can turn to the other while they answer, and their line is then open until I have finished. The second is that of `answerable_from`
(nothing is answered at its own instant), not a new number.

**When the derived end is wrong.** Two lines of a pair never overlap and a line lasts at least a second, so equal ends mean one line. But a line that I heard and that is not in my
history (`remember: off`, or `remembered` smaller than the number of talkers) is taken for mine. Then another open line comes up a second time, with the same draw.
If both lines end in the same second, the other one waits for my next consult. None is lost for good unless that comes after the gap.

**3. A person is asked one second after their own line ends.** `addresses` answers with that instant for the speaker too. The host needs no change; `occasion_lookback`, which
tells a resumed run how far to look back, grows by the same second. §23 E-4 names the end of
one's own activity as a moment to think.

**4. The one who finished first is answered first.** The open lines are taken by the instant they ended, then by id. Today the lowest id is taken and the others are lost.

**5. The yes or no belongs to the line, not to the instant.** The draw is made from the seed, the listener, the speaker and the instant the line began. So a line
that got a "no" from `rule` gets no second chance when it comes up again, after I answered somebody else. For `motivated` the draw stays and the score is taken anew: a no becomes a yes
only when the person's own wish to answer has grown meanwhile. The draw has a salt of its own.
When the first line gets a no, or has no answer, the next open one is looked at in the same consult.

**The limit, accepted.** A line has one instant, and another only when the listener has said a line of their own while it is still open. So it can still pass unanswered when, at its
instant, the listener does something else, such as eating, or answers an invitation, when its speaker is talking to a third person, or when its speaker is out of reach for a moment.

*A second limit, found in review, 2026-12-29 (accepted by the coordinator).* The end of my own line is told only while that conversation runs. If it is
over before I am asked, because the other left without a word while I spoke or because it had run the length the world allows, Ivan's line is lost
as before. In the histories of `rule` from before this change this would concern 0 of 30,225 lines (Social Café, Lakeside and Market Town, seed 7, 30 days each).
That does not cover worlds that set a longest length, nor people who take leave: there it can happen. `evidence/line-while-busy/count.py` counts such lines
apart ("my own conversation was over"). If the count after the build shows them in a town, the other way is to tell a parted pair as well until the gap has passed.

## What stays

- `RuleController`, which `--agent` connects from outside, keeps its own memory of what it answered.
- `drive` and seats with a language model decide as before. They receive the record, and no page shows it. The case with a model is #1189.
- No act is refused or allowed otherwise. No fact, no process and no setting changes.

## Generic

- `conversation` owns what a conversation is; the reading knows two people and two instants. No name, no phrase, no number.
- `gap`, speaking speed and reach are the world's own settings. The test world has other names and another `gap` than the default.
- `drive` can read the same record when MC-2 is built. MC-2's `said` record, a list of my own lines, stays planned for another purpose: what I already told somebody. It
  would solve this too, but it is stored and refuses older saves.

## Compared

| Way | Verdict |
| --- | --- |
| The controller remembers the line | no: it holds no state, so that a stopped run goes on the same (`ARC-27`) |
| Consider every line of the last N seconds | no: it answers what it already answered or let pass, and N would be a number of ours |
| Nobody may speak to somebody who is being spoken to | no: the loss moves to the third person |
| Put "with me: until" on the history | no: it changes a declared component, and older saves are refused |
| **Tell the running conversations** | **chosen** |

## What it costs

- One more consult for every line said by somebody with `rule` or `motivated`. At that consult their other choices come up too, as at any consult: the initiatives are rates over the time since the last one, so their number does not grow (`ARC-392`).
- **All recorded histories of these two change**, also where no line was lost, because the draw of an answer is made otherwise. Runs before and after cannot be compared line by line. The recordings are made again.
- **#740 changes the same recordings.** The two builds should reach `main` directly after each other, so that baselines are recorded once.

**Counted on histories from before the change** (seed 7, 30 days, `evidence/line-while-busy/count.py`). "Then" applies the new rule to the old history, so it
shows how many lines get a moment at which they can be answered, not how many are answered. The counts of the build itself are made when it runs.

| Town | Lines | Never considered, now | Then | Said during an exchange with a third person | Never considered, now | Then |
| --- | --- | --- | --- | --- | --- | --- |
| Social Café | 13,126 | 164 | 16 | 295 | 106 | 1 |
| Lakeside | 11,789 | 139 | 15 | 256 | 91 | 0 |
| Market Town | 5,310 | 89 | 59 | 54 | 19 | 0 |

What remains is nearly all the first limit: at its moment the listener did something else, such as eating.

**Counted on the build itself, 2026-12-30** (seed 7, 30 days, the same three towns, each played with the program before and after the change):

| Town | Lines, before and after | Never considered | Of those said during an exchange with a third person | Longest exchange |
| --- | --- | --- | --- | --- |
| Social Café | 13,126 → 13,122 | 164 → 14 | 106 of 295 → 5 of 486 | 38 → 27 |
| Lakeside | 11,789 → 12,040 | 139 → 13 | 91 of 256 → 1 of 442 | 44 → 26 |
| Market Town | 5,310 → 5,746 | 89 → 61 | 19 of 54 → 0 of 130 | 26 → 22 |

- **"The listener was talking": 0 in all three towns.** Before: 92, 83 and 15, and 57, 40 and 12 more in which the listener spoke to somebody else at that very second.
- **"The speaker was talking to somebody else": 5, 1 and 0; before, 0.** The condition above asks for no more than before, so here is the reason, read from the lines of Social Café.
  The listener was talking when each of them ended, so the old rule loses such a line as well, under that cause. Now it gets a second moment, but by then the speaker had turned to somebody else. The one in Lakeside was not looked at: that save was not kept.
- **"My own conversation was over": 0** (the second limit). Such a line has not come up in these towns.
- **What is left** is the first limit: at the moment of the line the listener did something else (9, 12 and 61).
- **"A no that became a yes" was first counted as 22, 19 and 8, by a fault of the script.** At the second in which my own line to somebody else ends, that person has the first turn and nothing is decided about the others; the script took it for a no.
  Counted rightly it is 0 in Social Café and 1 in Market Town, where the listener said a "Good morning." of their own 51 s later. Lakeside was not counted again.
- Saves made by the program before the change were continued by the new one in all three towns.

## Tests

| Test | Fault it must catch |
| --- | --- |
| `systems/conversation`: each of the two is told of their running conversation, with the end of the latest line, whoever said it; nobody else is; nothing once it ended or the pair parted | the record told of others; a parted pair listed; the start of the line in place of its end |
| the two cases of #888, turned round: Bob's line ends while I still speak to Sue, and I consider it when I have finished; Bob's and Sue's lines end in the same second, and both are considered | today's code |
| a line answered is not answered again; one that got a "no" gets none later, over 64 seeds, also after I spoke to somebody else | the draw made from the instant; an answered line taken as open |
| the silence gap has passed, or the pair is parted: never considered | a line open for ever |
| three wait: they are answered in the order in which their lines ended | the lowest id first |
| Wes ends a line to Alice while Ivan waits, with Wes before and after Alice in the list of people: both Alice and Wes answer | the consult at the end of the line itself |
| a run stopped at the very second my line ends, and continued: I am still asked | the look-back not grown |
| with `remember: off`, two talkers: nobody's line is lost by the wrong end, and `rule` answers no line twice | the derived end trusted |
| a consult that comes while I speak, and one a second later: considered once, whatever the pace (60, 900, 1 s) | the window counted from the line's end alone |
| the same history when the run is stopped at every line and continued | hidden memory |
| `motivated`: the same cases; with an unchanged score a no stays a no | a second copy of the reading; a new draw |
| **nothing hardcoded:** a small world of its own, with other names, two people and a stranger, and a `gap` of 40 s in place of the default: a line 39 s old is open, one 41 s old is not | the default gap, or five minutes, in the code |
| a save made before the change opens and goes on | the record declared |
| the page of a seat with a language model is byte for byte the same | the record shown |

**Counted before and after,** 30 days in the three bundled towns with the script of the audit: lines never considered, of all and of those said during an exchange
with a third person; answers; the longest exchange; a no that became a yes. The lost ones are counted by cause:

| Cause | Condition for landing |
| --- | --- |
| the listener was talking | **0**, except where the speaker left or the conversation ended |
| the speaker was talking to somebody else | no more than today |
| the instant went to another act or an invitation; the speaker was out of reach | reported |

If one of the first two fails, the build does not land before the reason is known.

## Execution contract

- **Base:** `main`, after or together with #740. A fresh branch. The base commit is recorded here at the first commit.
- **Paths:** `systems/conversation/src/{component,system}.rs` and tests; `cognition/rule-controller/src/{read,paced}.rs`; `cognition/motivated/src/model.rs`; `cognition/decision/src/model.rs` (`occasion_lookback`); their tests; `tools/cli/tests/reply_consults.rs`;
  recorded histories; `docs/MODULE_SPEC.md` (the record); a new decision record; the module text in `paced.rs`, which says today that a line lies in exactly one window.
- **Commits:** (1) the record, with nothing decided otherwise; (2) the reading, the own line's end, order and draw, in both models; (3) recordings, counts, documents. Each with its tests.
- **Stop and ask** when a save would be refused, when a contract, the host or a client would have to change, or when an exchange no longer ends.
- No model calls and no spending.
