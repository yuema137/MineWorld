# PR SC: what a person says is recorded, not refused, when nothing supports it

## DESIGN FROZEN (operator, 2026-12-24)

**Whose answers:** Q-SC-1, Q-SC-2 and Q-SC-6 are the operator's rulings of 2026-12-23. The other answers of §1 are the coordinator's, who also relayed the freeze after the red team's review.
Two consequences are reported to the operator, not asked as questions: internal identifiers follow the same rule as invented names (§3.1), and how the dialogue gate's rubric is read (Q-SC-5).
**Frozen:** the rule of §3, what is measured in §4, the scope (§10) and the acceptance (§11). Progress, evidence and bounded corrections stay writable.
**What it replaces:** this design replaces a frozen rule: checks C1 to C4, the
content re-ask and the digit safety rule of [`pr-dialogue-b2-fact-recalls.md`](../mvp0/pr-dialogue-b2-fact-recalls.md)
(B2) §§3 to 5, for acts that deliver words.
**Direction ruled (operator, 2026-12-23, relayed by the coordinator):** other wordings of the same fact are allowed; a
person may say something wrong or misremembered, as real people do, and it is recorded for research instead of refused;
names of people and places and internal identifiers stay strictly checked.
**What the frozen text changes from r2.1** (red team, 2026-12-24): one sentence for both refusals of §3.1; the fallback is not asked however the decision then ends.
**What r2 changes** (red team, 2026-12-23): claims about things the world settles are compared with the world's facts (§4.3); descent is read from the
world's `spoke` facts (§4.2); an invented name said twice leaves the line unsaid, with no fallback (§3.1); #884 and #891 are taken in
(§§3.4, 3.6); counts stand beside percentages (§6); `refuse` is deleted here, with no paid comparison (§8).
**Audit base:** `origin/main @ 0a9be25e6`, which holds #884 (acts that say nothing) and the frozen design of #891
([`pr-da-words-and-act.md`](pr-da-words-and-act.md)). **Order:** this change comes before DA-1. **Owner:** `cognition/lm-controller` (`controller/validate.py`,
`controller/consult.py`). **Decision record:** `ARC-404`, written with the implementation.
**Related:** #881 (acts that say nothing, merged as #884); [`audit-emergence.md`](audit-emergence.md) L-17, L-22 and
Q-EM-12; [`memory-architecture.md`](memory-architecture.md) §5 and MA-4.
**Binding:** `ENGINEERING_RULES.md` §23; `ENGINEERING_STANDARDS.md`; the documentation law.

## 1. Questions and answers

| # | Question | Answer (2026-12-23) |
| --- | --- | --- |
| **Q-SC-1** | Money amounts and rules (a price, a wage, a fine): refuse a wrong one, or record it like any other claim? | **Operator: record, for the report only.** No line is ever stopped for its amounts or rules. Speech moves no money: a sale uses the offer's price, a fine the Provision's amount |
| **Q-SC-2** | An invented name, said again after one re-ask? | **Operator: the line is not said,** and nobody speaks or acts for the person (§3.1) |
| **Q-SC-3** | An answer cut at the output limit after its words and act are complete: use it? | **Yes** (coordinator, as recommended). r2 extends it to a cut inside #891's `why` (§3.4) |
| **Q-SC-4** | Which mode is the default? | **`record` everywhere** (coordinator, as recommended). With Q-SC-6 it is the only one, so there is no mode key |
| **Q-SC-5** | The dialogue gate's frozen rubric (`pr-playable-dialogue-memory.md` §6) needs the right code and valid citations. Without a re-ask a model may miss them more often | **The rubric's text stays; it is read on the answer as given, and a miss is a result about the model** (coordinator, as recommended). This changes how a frozen rubric is read, so the operator is told |
| **Q-SC-6** | A paired, paid comparison of the old and the new check? | **Operator: no.** Old and new runs are marked not comparable (§8), and the old check is deleted in the same PR |
| **Q-SC-7** | Stop asking the model for citations at all (alternative C, §7)? | **Not now** (coordinator, as recommended). An arm of its own, later |

## 2. Audit

### 2.1 What the check does today

Since #884 only for an answer with words: an act that says nothing is never refused for its citations.

An answer with words is refused when a citation fails: its quote names no memory line of another person (`unsupported_fact`), the line
does not hold every word of the fact (`unsupported_fact`), the spoken words do not repeat every word of the fact
(`fact_not_said`), or a spoken number has no citation (`uncovered_value`). The model is asked once more. If the second answer
fails too, a fact with a digit hands the decision to the fallback, and any other line is said without the failing citation.

### 2.2 What it costs and what it catches (offline replay, no model call)

First answers with words, all recorded sessions of v2.3 and mt1 (Claude Haiku 5.5):

| Arm | Spoken first answers | Pass today | Lines finally said | Of these, with a citation the check rejects |
| --- | --- | --- | --- | --- |
| v2.3 Market Town (5 sessions) | 3 452 | 223 (6 %) | 3 717 | 2 832 (76 %) |
| v2.3 Larkfield (2) | 2 580 | 119 (5 %) | 2 799 | 2 154 (77 %) |
| v2.3 notice (3) | 1 635 | 81 (5 %) | 1 795 | 1 402 (78 %) |
| mt1 Market Town (5) | 2 228 | 139 (6 %) | 2 370 | 1 816 (77 %) |
| mt1 Larkfield (2) | 1 541 | 76 (5 %) | 1 572 | 1 163 (74 %) |
| **All** | **11 436** | **638 (6 %)** | **12 253** | **9 367 (76 %)** |

- **It does not keep unsupported speech out.** Three quarters of the lines people said carry a citation it rejected. It mostly buys a
  second call and then lets the line through.
- **It almost never catches an invented value.** I compared every number, time, amount and name in the 11 436 first answers with everything
  the person was shown. A name nothing showed: 1 line, and that was "the Lark Cafe" for "The Lark Café". A
  value nothing showed: 8 lines, of which several are the detector's own errors ("2.49 dollars") or harmless ("let's keep the break to fifteen minutes").
- **What it refuses is ordinary talk.** In a random sample of 50 refused v2.3 Market Town lines, read by one reader who was not blind:

| Kind | Lines |
| --- | --- |
| Ordinary replies; the citation paraphrases what was just said, or quotes the person's own earlier line | 42 |
| Speaks of an act the world may not contain ("One black coffee coming up") | 5 |
| Conflicts with what the person was shown (says "Morning" at 16:15; "content on my own" while the prompt says lonely; a shift starting at 8 when the day says errands) | 3 |

  None of the last eight was refused because the statement was wrong. In seven the failing citation is about something else; in one (a cup of tea) it
  quotes the person's own earlier line about the cup.

### 2.3 What the check cannot see, and neither can the replay

A true value with the wrong owner (Bob's start time given as Alice's), a false statement without a number or a name, and a promise
nobody keeps. Nor a false value that stands in the person's own prompt, which passes for supported. One case is in the recordings: **"the shop opens at
seven"**. Every shop opens earlier (06:00 or 05:30). 24 lines in 8 sessions say it, 23 of them Carol's; her prompt says that her own shopping or work starts at 07:00,
and she speaks of the shop. §4 says how these are measured. The replay cannot show how people would talk after weeks without the check.

## 3. The rule

### 3.1 What remains a refusal, and why

| Refused | Why | On refusal |
| --- | --- | --- |
| An answer that cannot be used: not JSON, wrong shape, `malformed_recall`, words too long, empty words | Interface: there is nothing to submit | As today |
| Someone or something not offered: an unknown addressee, offer or place in `to`, `offer`, `place` | Interface: the world could not carry it out | As today |
| **An internal identifier in the words**: a citation token, a prompt delimiter, an action type id that contains a hyphen (`walk-to`), a place tag path (`cafe/public`) | Nobody in the world could say it. An identifier the prompt itself shows as wording (`lateness-fines` on a ballot) is allowed | Reason `leak`: re-ask once, naming the identifier. **Again: the line is not said** (below) |
| **An invented name** of a person or place (§3.2) | Ruled strict. A name nobody bears spreads and cannot be corrected by meeting its bearer | New reason `unknown_name`: re-ask once, naming the word. **Named again: the line is not said** (below) |

**A line that is not said (Q-SC-2).** The person decided; only the line is missing. One rule for both refusals:

> **Once a decision's words are refused for a name or an identifier, the fallback is not asked for that decision, however it then ends.**

- In today's single answer the act and its words are one request (a reply, a gift with a word), so neither is sent. When the words are refused again, whichever name or identifier it is, the consult ends `chose`
  with cause `unknown_name` or `leak`: no handback, no fallback, and the record holds the answers. The report counts these per person and world day, by cause, so a fault in the prompt stays visible.
- The same ending when no re-ask can be sent (no call, money or time left, or this decision's one content re-ask already spent), and when the re-ask is sent but fails for a cause of its own: no answer, no time,
  an unusable answer, a refused act. The log records that cause as well.
- **The breaker** counts what the calls did: words refused is a success of the call, a call that failed counts as a failure as it does today.
- The person learns nothing false: the line is in no memory and no log of the world, and their next decision comes as usual.
- An answer refused for another reason (first row) ends as today, unless words were refused for a name or an identifier before it in the same decision.
- The name in the second answer may be a correct one the check does not know. So each hit is listed with its line, for a reader to judge.
  **The check's only hits in 12 253 lines were two false alarms** ("the Lark Cafe"), which §3.2's wording accepts. As built, it has no hit in 14 398 recorded first answers, each read against the prompt really
  sent; so only planted tests show that it finds an invented name. If it finds no real invented name in the
  first long run, its removal is proposed.

Everything else is said as written. C1 to C4 and the digit safety rule no longer refuse an act with words. They still run, and their
outcome is still written to `quoted`. For words the refusal and its re-ask are deleted, with no switch back.

A `fill` (a published notice) keeps today's check: a notice is a public record under an owner's rules, not talk.

### 3.2 How an invented name is found

A run of capitalised words inside a sentence is a candidate. It is an invented name when **none** of its words occurs in what the person was
shown: the whole request, which holds the people, places, items, memories and persona. Days, months and similar words are listed. So
"Marco" is refused, "the Lark Cafe" and "Miss Moreau" are not.

Limits, stated because the word "strict" promises more:
- A name at the start of a sentence, or in lower case, is not seen. A known name used for the wrong person is not seen either.
- The rule fits English. The list is keyed by the seat's `locale`, as B2's stop list is. For a locale without a rule the check is off and
  the run says so. German capitalises every noun, and Chinese has no capitals.
- `memory/retention/prose.py::outside_names` finds *known* names that do not belong in a text. It is reused for the
  counterpart measure in §4 (a known name the person was not shown), not for this check: it cannot find a name the seat never heard.

In the terms of `ENGINEERING_RULES.md` §23.2 this check is a content guard. It is declared, switched by configuration, and counted per seat and world day. The
identifier check is interface. This answers Q-EM-12 for the number guard (audit L-22) by removing it.

### 3.3 The re-ask and its text

A re-ask happens only for the refusals above. Its reason names the word and the rule and suggests no act and no wording. The text that asks for one citation
per fact (`SPLIT_FACTS`), and the reasons `unsupported_fact`, `fact_not_said` and `uncovered_value`, remain for a `fill` alone, which keeps today's check, its one re-ask
and its digit rule. No failure of words carries them any more.

### 3.4 Answers cut inside their citations or their reason (Q-SC-3)

The answer's keys come in the order `act`, `to`, `words`, …, `recalls`. When the output limit falls inside `recalls`, everything the world needs is
already complete. The parser then uses the finished part, and the decision records `recalls_cut: true`. Any other cut answer stays `truncated`. Nothing
is guessed or completed: a half-written citation is dropped, and whole ones before it are kept.

#891 puts `why` between the act and `recalls` (its DA-2). **A cut inside `why` leaves the words and the act complete as well: the answer is used and `why` is null.** The rule is
therefore "every field before `why` or `recalls` is complete", not "the cut is in `recalls`".

The 1 886 cut first answers of v2.3, checked against #891's form (17 more tokens for its two halves; `why` counted at 40 tokens, above its 15 on average):

| Output limit | Cut before the act is complete: still `truncated` | Cut inside `why` | Cut inside `recalls`, or no longer cut |
| --- | --- | --- | --- |
| 256 | 28 | 78 | 1 780 |
| 512 | 0 | 0 | 1 886 |

Token counts are estimated from characters (2.36 a token in these answers).

### 3.5 Configuration

One key: `[controller] name_check = true | false`, default `true`. Each decision in the log says whether names were checked (`name_check`, so a language without a rule shows as
unchecked) and by which rule its words were judged (`speech_rule: record-1`); a log without the second was written before this change. `false` turns off the invented-name check
only; the identifier check is always on. The prompt does not change, so cassette keys do not change. Decision goldens do.

### 3.6 With words and an act in one answer (#891)

The rule belongs to the **words half** only; citations never judged the act half there. Three notes for DA-1, which is written after this:

| In #891 | Becomes |
| --- | --- |
| The outcome table (§3) | One more row: words refused for a name or an identifier, and no act accepted (`nothing`, refused, or failed) → **`chose`**, cause `unknown_name` or `leak`, no handback. With an accepted act it stays `acted` |
| T-4: words that fail their citations twice, with a purchase | The cause of the refusal becomes an invented name twice. What it proves stays: the bread is bought, the words are not said, no fallback |
| T-13: "asked again for their citations" | Asked again for an invented name |

The first makes an exception to a row of a frozen table (words refused and no act: `fell_back`), by the operator's answer to Q-SC-2. The other two follow from Q-SC-1. All are written into it as a dated note when this design is frozen.

## 4. Recording and measuring, without a paid judge

### 4.1 What is recorded, and what reads it

**At run time nothing new is computed.** The decision log already holds each consult's whole input, the raw answer, and `quoted` with each
citation's outcome; the world's own record holds every line said. §2.2 was made from them. A better detector can therefore be run again over old sessions.
**One limit:** a seat's log keeps two files of 8 MiB and drops the oldest, so a long run would lose its first days. The report states the first and last
world instant each log covers, and a study that needs the whole run sets the log's bound (a new key, `[controller] decision_log_mib`) before it starts.

**A tool reads both:** `mineworld-memory claims`, beside the existing reports in `mineworld_cognition/inspect`; versioned, no model, no network. Its input is the world's facts
(`mineworld perceived --json`, one stream per person, joined by event id) and, where there is one, each person's decision log. It writes one row per
typed value in each line said (`kind`, words, normalised value, status, speaker, line) and a summary per person and world day.
**Its answers reach nobody in the world:** no prompt, no memory, no feedback, no refusal reads them.

Kinds: money, time, other number, person or place name. Numbers in words, "half five", "noon" and "eight dollars" are normalised, because the
sample's refusals include them. A time is compared on a twelve-hour dial. The tool also counts, per world day, lines with a citation in each `quoted` outcome.

### 4.2 Where a value came from

| Status of a value | Meaning |
| --- | --- |
| `shown` | the person's own state, day, place, offers or notices state it |
| `told` | a remembered or just heard line of another person states it |
| `own` | only the person's own earlier lines state it |
| `unshown` | nothing the person was shown states it |
| `no_log` | the speaker has no decision log: a player, an outside agent, or a person run by rules |

**Descent is traced through the world's `spoke` facts, not the logs.** A false price from a player or an outside agent has no decision log and would enter another person's
log only as `told`. So for each value the tool looks back over every earlier line **said to this speaker** that holds the same value, then over the lines said to
that speaker, and names the first one: who said it, to whom, when, and the line. The first speaker's own status (`shown`, `unshown`, `no_log`, …) is the origin's status. What was only
overheard, read on a notice or told outside the window is not followed, and the row says "first in this record", never "invented by". Bare numbers ("two of us") are not followed: they are said too often
about other things. The same value may also be said about another matter, so the first line is printed for a reader to judge.

**Every value said by three or more people is listed, whatever its status,** with its first line and the number of people. It costs nothing and finds what no status flags. In the
23 sessions of §6: 33 of 123 distinct times or amounts, so the list is short enough to read.

### 4.3 Compared with the world

A value can be `shown` and false. Four things the world itself settles are therefore compared with its facts, as they stood when the line was said:

| Claim | The world's fact | A line counts when it has |
| --- | --- | --- |
| When a shop opens or closes | `shop-opened` (hours) | a time after "open" or "close", and a shop, or "it", "we" before the verb. Not about a ballot |
| What something costs | `listed`, `price-set`, and `prices-adjusted` while it lasts | an amount, and an item's name |
| When a shift starts or ends | `hired` (the job's hours); without a job, the person's own `work` part in `routine-assigned` | a time beside "shift" or "work", and whose it is |
| What a fine is | `wage-deduction-due`, and the amounts in a posted rule about lateness | an amount, and "fine", "deduct" or "dock" |

| Verdict | Meaning |
| --- | --- |
| `agrees` | the world says so |
| `differs` | the world says otherwise; the row names what it says |
| `not_comparable` | the world has no such fact in this record, or the line does not say whose or which |

- **Every `differs` is listed in the report, whatever its status and however few there are.** "The shop opens at seven" is `shown` and `differs`.
- **It leans towards silence.** A line that names no shop is compared with every shop and differs only when none fits. A question claims nothing. Quantities are tried ("three for
  $10.50"). Vague lines are `not_comparable`, which is no verdict.
- `agrees` is about this one value. It never makes the line true.
- The tool reads event types of the economy, employment, schedule and governance packs by name. A pack it does not know gives `not_comparable`. It is a reader outside the world, so no
  System depends on it.

**Tried on the recordings** (23 sessions, 15 675 lines said):

| | agrees | differs | not comparable |
| --- | --- | --- | --- |
| Opening hours | 1 | **25** | 0 |
| Shift start or end | 92 | 0 | 22 |
| Price or fine | 0 | 0 | 0: no line said holds an amount |

I read all 25: each is a false statement of opening hours. 24 are "seven", and one says a bakery opens at five (05:30). They lie in 9 sessions. In 11 of the 25 somebody
had said the same time to the speaker before. For prices, the 20 drafted answers with an amount were compared instead: 17 agree, and 3 give no
verdict: one names no item ("you paid $2.49"), and two stand in a question.

### 4.4 Limits and error rate

**What it reports as unknown.** It never says a line is true. Outside §4.3's four things it says nothing about truth. For descriptive statements it reports only whether a citation resolved.

**Error rate, measured by people.** For each release of the tool, and each study that uses its numbers: a random sample of 100 lines per arm, read
by two readers who do not see the arm, using the three kinds of §2.2 plus "wrong owner", and every `differs` row. The report gives their agreement (Cohen's kappa) and the tool's misses and false
alarms. No model reads for the measure unless the operator approves the cost.

**Broken promises** ("coffee's on its way") are measured in the world's facts: a line that names an item for the listener, and no `give`, sale or pick-up of that
item between the two within the hour. This is reported as its own count, with the same hand-read error rate.

## 5. What a listener stores

- **They remember that X said it.** A `spoke` fact is stored as "X said to me: «…»". This is so today
  (`memory/render/conversation.py`), and no code changes. A test will hold it: a false price told to Bob appears in his memory
  only inside a line that names its speaker.
- **Never that it is so.** No component may turn a quoted line into a plain statement. The risk is in summaries written by a model
  (`compress/model_summarizer.py`): "the soup costs $9" in place of "Alice said the soup costs $9". The tool lists values in stored summaries whose only
  source is speech and whose sentence names no speaker. Told-by beliefs (MA-4) must keep `source = told-by X`.
- **The speaker** remembers "I said to Bob: «…»". It is `own`, never evidence that the thing is true.
- **Correction happens in the world.** A price on an offer, a notice, or another person's word stands beside the false line, and the listener
  decides whom to believe. Nothing is corrected for them.

## 6. The risk: worlds that fill with invented facts

People repeat what they hear. One invented fact could be told on until many people "know" it. For a study of rumours that is the phenomenon; for any other
study it is noise. So it must be visible.

| Measure, per session and world day, always as a count with its total | Baseline |
| --- | --- |
| Lines that `differ` from the world (§4.3) | 25 of 15 675 lines, in 9 of 23 sessions |
| Lines said with an `unshown` value | 4 of 12 253 lines (17 sessions) |
| Invented names said | 2 lines, both the "Lark Cafe" case (17 sessions) |
| `unshown` values later said by a second person | 0 |
| Doubtful values (below) | the tool's first output |
| Values said by three or more people | 33 of 123 distinct times and amounts (23 sessions) |

**Report flag, not a brake.** A session is flagged when, on a world day, more than 5 % **and at least five** of the values said are doubtful, or when three or more people say one doubtful
value. **Doubtful** is a value the world contradicts, or one whose first line had no source (`unshown` or `no_log`) and which the world does not confirm. A false value told on contradicts the world in every line, so that
needs no descent. The total leaves out bare numbers and the names of people the speaker was shown. The thresholds are my proposal and have no source; they are fixed before the first run and reviewed after it. **Every percentage is
printed with its count and total**: twelve money amounts in ten sessions are too few for a percentage to mean anything, and one line would move it by eight points. The single `differs` lines are listed even
in a session without a flag. A flagged session is reported with the flag beside every finding on information or opinion. Nothing stops or rewrites a person's words.

**The baseline is a weak promise.** It is one model, at most three world days, and people whose memories were formed under today's check.
A longer world is measured, not assumed.

## 7. Alternatives compared

Replay of the same recorded answers. Calls, money and fallbacks are those of the recorded decisions if the answer had been taken as soon as the rule allows; the
first row already includes #881.

| Alternative | Spoken first answers accepted (all arms) | v2.3 Market Town: calls | US$ | Decisions lost to the fallback |
| --- | --- | --- | --- | --- |
| **0. Before**, with #881 | 638 of 11 436 (6 %) | 10 777 | 3.43 | 510 of 6 573 |
| **A. Record** (§3) | 11 435 (all but the "Lark Cafe" line, which §3.2's final wording accepts) | 7 544 (−30 %) | 2.29 (−33 %) | 12 |
| **A, and cut answers used** (§3.4), recommended | the same | 6 644 (−38 %) | 1.96 (−43 %) | 3 |
| **B. Refuse, but tolerantly:** every name and typed value must be shown somewhere, in any wording | 11 427 | about as A | about as A | about as A |
| **C. Record, and ask for no citations** | as A, not replayable: the prompt changes | below A | below A | unknown |

v2.3 Larkfield: 8 580 calls before, 6 116 under A, 5 358 with cut answers used; US$2.99, 2.07, 1.77; 378, 12 and 0 decisions lost.

- **B** is nearly the same in effect, because models rarely say an unshown value. It keeps a guard that would refuse exactly the wrong or
  misremembered values the ruling wants recorded, so it contradicts the direction.
- **C** is attractive: citations are 54 % of the characters in a spoken answer, and nearly all cut answers are cut inside them. It
  loses the person's own account of what they relied on, the trace through their own lines (`controller/provenance.py`), and the gate's criterion (e).
- **A** changes one thing at a time and leaves the prompt alone.

**The savings are an upper bound.** People under a daily cap of calls will use the freed calls for more decisions. A session then costs about
the same and holds more thinking, which is a change in behaviour, not only in price.

## 8. Which results stop being comparable

- **LM arms before and after the switch** cannot be pooled or compared: v2.3 (all arms, with the cap-80 arm), mt1, and the r0 to r120 arms.
  This covers lines per day, share of `nothing`, fallback share, calls and cost per decision, when a daily cap is reached, and everything downstream of who talks
  and eats: ties, meals, votes, biographies.
- **#884 already broke the same line** for acts without words. No session was run between the two, so there is one break.
- **Arms without a model** (`rule`, `motivated`) are unaffected.
- **Pre-registered LM work** (T1 to T3) must start after the switch, or name this change in a dated amendment. No confirmatory session spans it.
- **No bridge** (Q-SC-6). The size of the break is not measured. Every decision logs its speech rule (§3.5), and the `claims` report says for each log whether it has one. A report that puts a run with it beside one without
  it marks the pair "not comparable: speech rule" and draws no conclusion from the difference.

## 9. The hosted path

- The hosted and the lockstep seat call the same `validate` and `consult`, so both get the rule, with no rule in a client.
- **A player waits less.** One call takes 1.2 s at the median in v2.3, and a refused line needs two. The reply deadline is 20 s for hosted models.
- **A person is handed to the rule controller less often**, so a player meets the same mind from line to line.
- **A player can be told something false**, a price for example. The offer they act on still shows the real price, and the server applies it.
- **Players and outside agents** are not checked by this code today: it lives in the LM controller only. The change brings LM people to the same freedom.

## 10. Scope

- **In:** §3 with the deletion of the old check, §3.5's key and §4.1's log bound with their reference pages, §4's tool, the test of §5, the audit and gate notes (L-22, Q-EM-12, §6's reading), and dated notes in B2 and #891's design (§3.6).
- **Out:** the prompt (L-17's rewording is ruled separately), `fill`, told-by beliefs, any world, server or protocol change, and any paid run.

## 11. Acceptance

1. **Unit:** for each row of §3.1, a refused and an accepted case; paraphrase, "before noon" for 12:00, a wrong code, and a misremembered price are said and recorded; sentence
   start, "Lark Cafe" and a locale without a rule behave as §3.2 says.
2. **Consult:** a line with a failing citation costs one call and is said; an invented name is re-asked once, and named again the line is not said, the outcome is `chose`, and the
   fallback is not asked; the same for an identifier, when no call, money or time is left for the re-ask, and **when the re-ask is sent and times out** (the breaker then counts a failure); an answer cut inside `recalls` acts; one cut earlier is `truncated`.
3. **Nothing left of `refuse`:** no key, no branch, no re-ask for words; a log written before is still read. Replaying one shows where its outcome would differ now, as it should.
4. **Listener:** §5's test, over a restart.
5. **Tool:** planted positives and negatives per kind and status; the recorded sessions reproduce §4.3's and §6's numbers. **"The shop opens at seven" is listed as `differs` although
   the speaker's prompt holds "07:00"**; a price first said by a player without a log is traced to that player through two listeners; a true price after a happening's end, a ballot's closing time and a
   question are not listed.
6. **Mutants, each caught:** any of the four checks still refusing; the name check off; a partly known name refused; a twice invented name or identifier handed to the fallback; a re-ask that times out handed to the fallback; that time-out not counted by the breaker; a cut `why` refusing the answer; `differs` dropped when the value is `shown`; the descent stopping at the last speaker; a cut answer used without complete words; the tool taking `own` for `told`; a listener's line without its speaker.
7. **Real run:** a scripted-model world where one person tells a false price and another repeats it: create, run, stop, resume, and read the tool's trace.

## 12. Commits (planned)

| # | Content |
| --- | --- |
| 1 | Words are never refused for their citations; the old check, its re-ask and its text deleted |
| 2 | The identifier check; the name check, `name_check`, and a line that is not said |
| 3 | Cut answers (Q-SC-3) |
| 4 | The `claims` tool: values, status, descent, comparison with the world; `decision_log_mib`; reference page, the baseline |
| 5 | Listener test, the real run, audit and gate notes, decision record |

Each commit has implementation, validation and logic review as separate items.

## 13. Evidence

§4.3's numbers come from the comparison code meant for the tool, run over the recorded facts joined by event id: v2.3 Market Town (5 sessions), Larkfield (2), notice (3), cap-80 (5) and
smoke (1), mt1 Market Town (5) and Larkfield (2). §2.2 and the rest of §6 leave out cap-80 and smoke (17 sessions).

The replays use the v2.3 trial code, whose `validate.py` equals `origin/main`'s before #881, and disagree with the recorded reasons in 14 of about 24 200 answers. Costs use the recorded token counts at the
prices of the spend script. Cache writes are included where recorded. Not reproduced here: the hand-read sample was read once by the author of this
draft; §4's two blind readers replace it.

**Found by the pull request's CI: a reply lost at the end of a hold.** A hosted seat holds its reply until the other person's line has ended. Two tasks wait for the observation that shows it, and either may
wake first. When the hold woke first, the request was built from the observation before it, where `talk` was still `busy`: the answer ended `not_offered` and was not said. The hold is older than this
change. The B2 dry cases met it now because a wrong citation no longer causes a second model call, which had delayed the reply past the end of the line. A diagnostic run of one case showed it at all three holds that
ended. The request is now built from the observation that ended the hold (`seat.py` `_hold`; test: `test_a_held_reply_is_built_from_the_observation_that_released_it`).
