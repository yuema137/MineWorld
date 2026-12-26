# MT-2b: a notice, a ballot or a changed rule makes a model person think

**Status:** approved to build by the coordinator, 2026-12-24, after the red team's review (§9), under E-4 as the operator
amended it on 2026-12-13 (PR #849). No operator freeze of this document is claimed. Decision: `ARC-415`. Follows MT-2 (#871, merged) and DA-3 (#924). Source: `audit-emergence.md` §7.1
item 2 (Q-EM-1), `docs/ENGINEERING_RULES.md` §23 E-4.

## 1. What is missing

A model person is asked for a decision when somebody speaks to them, a known person arrives, a feeling changes, a walk
ends, their day moves on, they were late or (DA-3) they got something. A notice, a ballot, a wage, a fine and the end of
a talk, activity or shift are remembered, but raise no thought.

## 2. What the stored sessions say

Thirteen Haiku sessions of v2.3 (429 person-days). For each fact that reached an awake person, how soon that person was
asked anyway. The ranges are over the three groups of sessions (`v23-mt`, `v23-notice`, `v23-cap80`).

| Fact | Cases | within 1 min | within 5 min | within 15 min |
| --- | ---: | ---: | ---: | ---: |
| wage or other transfer, end of shift, fine | 383 | 100 % | 100 % | 100 % |
| notice posted or taken down | 12 | 17 % | 33 % | 50 % |
| ballot opened | 117 | 38–45 % | 48–65 % | 48–71 % |
| ballot closed | 114 | 36–55 % | 36–65 % | 44–68 % |
| rule passed or repealed | 64 | 30–41 % | 38–53 % | 43–59 % |
| end of a talk | 2,818 | 3–4 % | 10–12 % | 30–33 % |

- **Wages, fines, shift ends:** something else raises a thought at the same moment, and memory already shows the fact. In
  all 13 stored fines the person thought within the minute, was shown the amount and the reason, and said nothing. This
  change will not make people talk about fines, and no report may say so.
- **Notices, ballots, rules:** about 30 to 60 % of the people are not asked within a quarter of an hour.
- **Ends of talks:** nearly always a new thought.
- **Items** are not in the table and not told here (§4, rule 6). The five `v23-mt` sessions have 22 gifts and 45 of 120
  items that the rule stand-in got for somebody, about 13 a session; telling them would have added more thoughts than all
  notices, ballots and rules.

| Session of 11 people, 3 days | More thoughts | Share | Cost | 20 sessions of the paid arms |
| --- | ---: | ---: | ---: | ---: |
| notices, ballots, rules | 9–11 | under 1 % | US$0.006 | US$0.12 |
| ends of talks | 196–232 | +17 % | US$0.10–0.12 | US$2.4 |

US$0.000523 a thought, from the five `v23-mt` sessions (6,625 thoughts, US$3.464). First order only: a thought may lead
to another. After a talk that is likely, because the two people are still together and can start the next one. The arms
are planned at US$14 with a stop at US$17.

## 3. Scope

**This PR, before the paid runs:** facts that somebody tells me (§4). Python only.

**Not this PR:** ends of talks and group activities. They are on the approved list, so they are put off and not refused,
and the operator is told. Reasons: 95 % of the added calls, a possible loop of talks, and their packs do not word these
facts yet (FR-4, FR-5). They get their own free measurement first.

**Named limits**, alike in every arm, for the registration of the paid runs:

- The end of a talk or of a group activity raises no thought of its own; in v2.3 the next thought after a talk came after a
  median of 31 to 35 minutes.
- An invitation raises none (`invited` has no wording). No model person was invited in `v23-mt`.
- A letter raises none: when it reaches a home, the addressee perceives no fact. That is a gap in `messages`.
- A hosted seat that was away is not told what happened meanwhile: a history that is sent again carries no wordings
  (`ARC-396`). Memory holds the facts.

## 4. The rule

A fact I perceive is told to me when all of these hold:

1. Its owner worded it for me (`fact.wording`). That wording is the line I am told.
2. It is about me (I am a subject or a participant), or about nobody (a matter of the town), or it was sent to named
   people and I am one of them. Somebody else's vote is about them, so it is not told.
3. It does not come from a request of mine (its id is not among the events of an accepted request of my seat).
4. It raised no other trigger. Lateness keeps its own line.
5. It is news: I had not perceived it before, and it is not older than my first observation, which only sets the
   baseline. At the start of a world everybody is hired and rules may be in force already.
6. It is no part of an item changing hands: not `sold`, not `items-transferred`, not the money of the same request. That is
   DA-3's (`received`), and telling it here would give arms 0 and 2 what arm 4 tests.
7. Its kind is not in `LEFT_OUT` (`controller/told.py`), a short list in code, each with its reason: the two item kinds;
   `listed`, `price-set`, `voted`, `withdrawn`, whose doer knows of them; `shift-started`, which the day's plan tells and
   which is not on the approved list (coordinator, 2026-12-24).

**What my stand-in did for me** when no model answered counts as mine: it may join a thought and never raises one. Else a
model that fails would be asked again for each act of its stand-in, and fail again. A lockstep seat recognises it by its
instant: the stand-in acts at the very instant of the failed thought. Another person's request at that same instant is
taken for it too; its fact then joins the next thought instead of raising one. Such a fact can wait until the next
waking, so its time always stands in front. A hosted seat never gets such a fact with a
wording.

**A new wording must not decide by itself who thinks.** `ARC-396` calls a wording presentation. A test compares the
wordings of all packs with the kinds told and the kinds left out, and fails when a kind is in neither. The PR that words a
new kind puts it into `LEFT_OUT`; it moves out once the thoughts it raises in a stored run have been counted.

**Waiting.** As DA-3: it joins a thought that waits already, displaces nothing, and stays behind a person's words until it
is offered again. Several facts of one moment are one thought with one line each. What was told is kept until a model has
answered. A line that is told late has its time in front. What happened while I slept is told when I wake, with its time.

**`drive`** needs no change. It is already asked after every fact its person perceives, and decides from motives only: a
notice changes no motive.

**Text.** The owner's sentence and nothing else: no cue, no "you may want to", no hint that one can vote.

**Setting.** `[controller] notice_told`, default off, as `notice_received`. Off: prompts, requests and logs are the same
bytes as before.

**Counted per seat, by kind** (the log's `counters`, `told`): facts told, facts in a consult that they raised, facts in a
consult that something else raised, and facts still waiting. Absent when there is nothing to count.

**No cap and no reminder.**

## 5. What the rule tells today

- **Town and notices:** ballots opened, passed over and closed; rules passed or repealed; notices posted and taken down.
- **Work and money:** wage due or unpaid; deduction due or unpaid; money that changed hands other than for an item; end of
  a shift; being hired; lateness, unless its own trigger tells it. In the stored sessions these met another thought every
  time.

## 6. Tests

| Test | Must fail when |
| --- | --- |
| every worded kind is told or left out | a new wording would make people think unseen |
| somebody else's affair, my own act (answer or fact first, lockstep and hosted), an unworded fact: nothing told | rule 1, 2 or 3 is dropped |
| a purchase and a gift, with DA-3 off and on: nothing told here | rule 6 is dropped |
| a fact older than the first observation, and one in it: nothing | the baseline is dropped |
| a wage and a ballot at one instant: one thought, two lines | they are not joined |
| a person speaks first: their words first, then the notice; nothing lost | the notice displaces words or is dropped |
| no model answered: told with its time, beside the next thought only | the notice is lost, or asked at every step |
| answers that are never of use, and a stand-in that posts a notice: no added thought | the stand-in's acts raise thoughts |
| asleep: nothing; on waking one thought with times | sleep is not read |
| a resumed run tells the same and keeps the same state as an unbroken one; a hosted seat keeps what it heard | state is not saved |
| setting off: nothing told, no key in the state or the log | a changed default |

26 planted faults, one for each condition and each saved state: all caught (`test_notice_told.py`).

Free run: Market Town with the ballot, scripted model, off and on, same seeds. Report thoughts per kind and what else changed.
Where the `notices` pack is on, also report how many thoughts raised by a notice end in a notice: a second loop is possible
there. The paid world has no `notices` pack.

## 7. Place

`controller/told.py` beside `received.py`. What both share about waiting, telling again and being kept is in
`controller/telling.py`. `seat.py` and `lockstep.py` are large already (1,084 and 795 lines) and only call the two.

## 8. Settled questions

- A ballot or a passed rule told to the whole town is "a new fact in the Person's Observation that the Person could notice"
  (E-4, item 1), so it needs no new approval; the coordinator tells the operator.
- On in every paid arm, arm 0 too, since all arms share one world. The runs are not comparable with v2.3 anyway, because of
  `answer_tokens`.

## 9. Review of the draft (red team, 2026-12-24)

Four changes asked for, all made: items and their payment (rule 6), the stand-in's acts, the first observation (rule 5),
and the test on wordings with the start of a shift as a listed exception. Limits added: invitations.

## 10. The free run (code of `57d87bb6f`)

Market Town of the paid arms, 11 people, 3 days, seed 101, one run each way. A scripted model that never votes, and that
fails in 9 % of the thoughts, as Haiku did.

| Kind of fact | Raised a thought | Joined one |
| --- | ---: | ---: |
| ballot opened | 7 | 4 |
| ballot closed | 0 | 11 |
| wage due | 0 | 13 |
| money received | 0 | 13 |
| end of a shift | 0 | 15 |

**Wages and shift ends join the thought that happens anyway, as intended.** `told` raised 7 thoughts in the session, 0.21 a
person a day. In all there were 931 thoughts with it and 935 without, so any other change is within the small differences
between two runs. Three of the 7 came within a minute of another thought, each about something else (an arrival, a
feeling, the day's plan). No fine, notice or passed rule occurred in this run, so it says nothing about those.
