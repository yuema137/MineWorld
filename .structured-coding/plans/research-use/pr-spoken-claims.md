# PR SC: what a person says is recorded, not refused, when nothing supports it

## DRAFT (r1, 2026-12-23), not frozen

**Status:** draft for the red team and the operator. It authorizes no code. It would replace a frozen rule: checks C1 to C4, the
content re-ask and the digit safety rule of [`pr-dialogue-b2-fact-recalls.md`](../mvp0/pr-dialogue-b2-fact-recalls.md)
(B2) §§3 to 5, for acts that deliver words.
**Direction ruled (operator, 2026-12-23, relayed by the coordinator):** other wordings of the same fact are allowed; a
person may say something wrong or misremembered, as real people do, and it is recorded for research instead of refused;
names of people and places and internal identifiers stay strictly checked.
**Audit base:** `origin/main @ bebee38d4`. **Owner:** `cognition/lm-controller` (`controller/validate.py`,
`controller/consult.py`). **Decision record:** the next free `ARC` number when implementation starts.
**Related:** #881 (acts that say nothing, already ruled); [`audit-emergence.md`](audit-emergence.md) L-17, L-22 and
Q-EM-12; [`memory-architecture.md`](memory-architecture.md) §5 and MA-4.
**Binding:** `ENGINEERING_RULES.md` §23; `ENGINEERING_STANDARDS.md`; the documentation law.

## 1. Questions for the operator

| # | Question | Recommendation |
| --- | --- | --- |
| **Q-SC-1** | Money amounts and rules (a price, a wage, a fine): refuse a wrong one, or record it like any other claim? | **Record, counted as their own class.** Speech moves no money: a sale uses the offer's price, a fine the Provision's amount. The listener can be misled, as in life, and can check the offer or the notice. Refusing an amount the prompt does not show is cheap (1 line in 11 436, and that one was the detector's mistake), so the stricter answer is available if preferred. |
| **Q-SC-2** | An invented name: after one re-ask, hand the decision to the fallback, or let the line through and record it? | **Hand it to the fallback.** This is the ruled strictness. It never happened in the replay. It is still a content guard, so it is switched, counted and reported (§3.2). |
| **Q-SC-3** | An answer cut at the output limit inside its citations, with the act and the words already complete: use it? | **Yes.** Today it is asked again. It is 1 886 of the 1 887 cut first answers, and 12 % of v2.3's first answers. |
| **Q-SC-4** | Which mode is the default? | **`record` everywhere**, playable and research, so that both run the same rules. `refuse` (today's check) stays for one comparison, then is deleted. |
| **Q-SC-5** | The dialogue gate's frozen rubric (`pr-playable-dialogue-memory.md` §6) needs the right code and valid citations. Without a re-ask a model may miss them more often. | **Keep the rubric, run the gate in `record`,** and report a miss as a result about the model. It needs a re-freeze of §6's reading, not of its text. |
| **Q-SC-6** | A paired comparison of the two modes, 5 Market Town sessions each, about US$6 in total at v2.3 prices? | **Yes, before `refuse` is deleted.** Not spent without approval. |
| **Q-SC-7** | Stop asking the model for citations at all (alternative C, §7)? | **Not now.** It would save more, but it changes the prompt and removes the only record of what a person believed they were relying on. Compare it later in an arm of its own. |

## 2. Audit

### 2.1 What the check does today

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
nobody keeps. §4 says how these are measured. The replay cannot show how people would talk after weeks without the check.

## 3. The rule

### 3.1 What remains a refusal, and why

| Refused | Why | On refusal |
| --- | --- | --- |
| An answer that cannot be used: not JSON, wrong shape, `malformed_recall`, words too long, empty words | Interface: there is nothing to submit | As today |
| Someone or something not offered: an unknown addressee, offer or place in `to`, `offer`, `place` | Interface: the world could not carry it out | As today |
| **An internal identifier in the words**: a citation token, a prompt delimiter, an action type id that contains a hyphen (`walk-to`), a place tag path (`cafe/public`) | Nobody in the world could say it. An identifier the prompt itself shows as wording (`lateness-fines` on a ballot) is allowed | As today's `leak`: re-ask once, then the fallback |
| **An invented name** of a person or place (§3.2) | Ruled strict. A name nobody bears spreads and cannot be corrected by meeting its bearer | New reason `unknown_name`: re-ask once, naming the word, then the fallback (Q-SC-2) |

Everything else is said as written. C1 to C4 and the digit safety rule no longer refuse an act with words. They still run, and their
outcome is still written to `quoted`, so old and new logs can be compared.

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
per fact (`SPLIT_FACTS`) goes with the refusals it served.

### 3.4 Answers cut inside their citations (Q-SC-3)

The answer's keys come in the order `act`, `to`, `words`, …, `recalls`. When the output limit falls inside `recalls`, everything the world needs is
already complete. The parser then uses the finished part, and the decision records `recalls_cut: true`. Any other cut answer stays `truncated`. Nothing
is guessed or completed.

### 3.5 Configuration

`[controller] speech_check = "record" | "refuse"`, default `record` (Q-SC-4), and `[controller] name_check = true | false`, default
`true`. Both are written into the run's manifest line of the decision log. The prompt does not change, so cassette keys do not change. Decision
goldens do.

## 4. Recording and measuring, without a paid judge

**At run time nothing new is computed.** The decision log already holds each consult's whole input, the raw answer, and `quoted` with each
citation's outcome. §2.2 was made from it. A better detector can therefore be run again over old sessions.
**One limit:** a seat's log keeps two files of 8 MiB and drops the oldest, so a long run would lose its first days. The report states the first and last
world instant it covers, and a study that needs the whole run sets the log's bound (a new key, `[controller] decision_log_mib`) before it starts.

**A tool reads the log:** a `claims` report beside the existing ones in `mineworld_cognition/inspect`, versioned, no model, no network. It writes one row per
typed value in each line said (`kind`, words, normalised value, status) and a summary per person and world day.

| Status of a value | Meaning |
| --- | --- |
| `shown` | the person's own state, day, place, offers or notices state it |
| `told` | a remembered or just heard line of another person states it |
| `own` | only the person's own earlier lines state it |
| `unshown` | nothing the person was shown states it |

Kinds: money, time, other number, person or place name. Numbers in words, "half five", "noon" and "eight dollars" are normalised, because the
sample's refusals include them. The tool also counts, per world day, lines with a citation in each `quoted` outcome.

**What it reports as unknown.** It never says a line is true. For descriptive statements it reports only whether a citation resolved.

**Error rate, measured by people.** For each release of the tool, and each study that uses its numbers: a random sample of 100 lines per arm, read
by two readers who do not see the arm, using the three kinds of §2.2 plus "wrong owner". The report gives their agreement (Cohen's kappa) and the tool's misses and false
alarms. No model reads for the measure unless the operator approves the cost.

**Broken promises** ("coffee's on its way") are measured in the world's facts: a line that names an item for the listener, and no `give`, sale or pick-up of that
item between the two within the hour. This is reported as its own count, with the same hand-read error rate.

## 5. What a listener stores

- **They remember that X said it.** A `spoke` fact is stored as "X said to me: «…»". This is so today
  (`memory/render/conversation.py`), and no code changes. A test will hold it: a false price told to Bob appears in his memory
  only inside a line that names its speaker.
- **Never that it is so.** No component may turn a quoted line into a plain statement. The risk is in summaries written by a model
  (`compress/model_summarizer.py`): "the soup costs $9" in place of "Alice said the soup costs $9". The tool of §4 lists values in stored summaries whose only
  source is speech and whose sentence names no speaker. Told-by beliefs (MA-4) must keep `source = told-by X`.
- **The speaker** remembers "I said to Bob: «…»". It is `own`, never evidence that the thing is true.
- **Correction happens in the world.** A price on an offer, a notice, or another person's word stands beside the false line, and the listener
  decides whom to believe. Nothing is corrected for them.

## 6. The risk: worlds that fill with invented facts

People repeat what they hear. One invented fact could be told on until many people "know" it. For a study of rumours that is the phenomenon; for any other
study it is noise. So it must be visible.

| Measure, per session and world day | Baseline in the 17 recorded sessions |
| --- | --- |
| Share of lines said with an `unshown` value | 4 of 12 253 |
| Invented names said | 2 lines, both the "Lark Cafe" case |
| `unshown` values later said by a second person | 0 |
| Share of values in lines said whose earliest source is an `unshown` value (its descent, traced through `told`) | not yet measured |

**Report flag, not a brake.** A session is flagged when more than 5 % of the values said on a world day descend from an `unshown` one, or when one invented value is
said by three or more people. The two thresholds are my proposal and have no source; they are fixed before the first run and reviewed after it. A flagged session is
reported with the flag beside every finding on information or opinion. Nothing stops or rewrites a person's words.

**The baseline is a weak promise.** It is one model, at most three world days, and people whose memories were formed under today's check.
A longer world is measured, not assumed.

## 7. Alternatives compared

Replay of the same recorded answers. Calls, money and fallbacks are those of the recorded decisions if the answer had been taken as soon as the rule allows; the
first row already includes #881.

| Alternative | Spoken first answers accepted (all arms) | v2.3 Market Town: calls | US$ | Decisions lost to the fallback |
| --- | --- | --- | --- | --- |
| **0. Today**, with #881 | 638 of 11 436 (6 %) | 10 777 | 3.43 | 510 of 6 573 |
| **A. Record** (§3) | 11 435 (all but the "Lark Cafe" line, which §3.2's final wording accepts) | 7 544 (−30 %) | 2.29 (−33 %) | 12 |
| **A, and cut answers used** (§3.4), recommended | the same | 6 644 (−38 %) | 1.96 (−43 %) | 3 |
| **B. Refuse, but tolerantly:** every name and typed value must be shown somewhere, in any wording | 11 427 | about as A | about as A | about as A |
| **C. Record, and ask for no citations** | as A, not replayable: the prompt changes | below A | below A | unknown |

v2.3 Larkfield: 8 580 calls today, 6 116 under A, 5 358 with cut answers used; US$2.99, 2.07, 1.77; 378, 12 and 0 decisions lost.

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
- **#881 already breaks the same line** for acts without words. If both land before the next sessions, there is one break instead of two.
- **Arms without a model** (`rule`, `motivated`) are unaffected.
- **Pre-registered LM work** (T1 to T3) must start after the switch, or name `speech_check` in a dated amendment. No confirmatory session spans it.
- **The bridge** is Q-SC-6: the same world and seeds under both modes. It estimates the size of the break. It does not repair old results.

## 9. The hosted path

- The hosted and the lockstep seat call the same `validate` and `consult`, so both get the rule, with no rule in a client.
- **A player waits less.** One call takes 1.2 s at the median in v2.3, and a refused line needs two. The reply deadline is 20 s for hosted models.
- **A person is handed to the rule controller less often**, so a player meets the same mind from line to line.
- **A player can be told something false**, a price for example. The offer they act on still shows the real price, and the server applies it.
- **Players and outside agents** are not checked by this code today: it lives in the LM controller only. The change brings LM people to the same freedom.

## 10. Scope

- **In:** §3, §3.5's keys and their reference page, §4's tool, the test of §5, the audit and gate notes (L-22, Q-EM-12, §6's reading), and a dated note in B2.
- **Out:** the prompt (L-17's rewording is ruled separately), `fill`, told-by beliefs, any world, server or protocol change, and any paid run.

## 11. Acceptance

1. **Unit:** for each row of §3.1, a refused and an accepted case; paraphrase, "before noon" for 12:00, a wrong code, and a misremembered price are said and recorded; sentence
   start, "Lark Cafe" and a locale without a rule behave as §3.2 says.
2. **Consult:** a line with a failing citation costs one call; an invented name is re-asked once and then handed back; an answer cut inside `recalls` acts; one cut earlier is `truncated`.
3. **`refuse` mode** gives the same bytes as before for every recorded answer (the replay used for #881: 24 039 spoken answers and failures identical).
4. **Listener:** §5's test, over a restart.
5. **Tool:** planted positives and negatives per kind and status; the 17 recorded sessions reproduce §6's baseline.
6. **Mutants, each caught:** any of the four checks still refusing; the name check off; a partly known name refused; a cut answer used without complete words; the tool taking `own` for `told`; a listener's line without its speaker.
7. **Real run:** a scripted-model world where one person tells a false price and another repeats it: create, run, stop, resume, and read the tool's trace.

## 12. Commits (planned)

| # | Content |
| --- | --- |
| 1 | `speech_check`, `record` mode in `validate` and `consult`; `refuse` byte-identical |
| 2 | The identifier and name checks |
| 3 | Cut answers (Q-SC-3) |
| 4 | The `claims` tool, its reference page, the baseline |
| 5 | Listener test, the real run, audit and gate notes, decision record |

Each commit has implementation, validation and logic review as separate items.

## 13. Evidence

The replays use the v2.3 trial code, whose `validate.py` equals `origin/main`'s before #881, and disagree with the recorded reasons in 14 of about 24 200 answers. Costs use the recorded token counts at the
prices of the spend script. Cache writes are included where recorded. Not reproduced here: the hand-read sample was read once by the author of this
draft; §4's two blind readers replace it.
