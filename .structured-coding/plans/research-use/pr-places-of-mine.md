# PR PM: what I can do at places that are mine, and a prompt that leaves the choice open

## DESIGN FROZEN

**Frozen 2026-12-26. Implemented: slice a in #953, slice b in #980 (2026-12-26 to 2026-12-28).**

**Design revision:** r3 (2026-12-24), as two red-team reviews left it (§12). Scope, invariants, contracts and acceptance are frozen; progress and evidence stay writable.

**Approved by / evidence:** the operator, 2026-12-26, relayed by the coordinator: yes to every question of §11, all as recommended (items 17a to 17f). On 2026-12-28 the operator granted the second replay (item 23, at most US$1.00), on whose three marks the merge depended.

| Question | Ruling, 2026-12-26 |
| --- | --- |
| Q1 (17a) | Both faults are repaired in every run from now on |
| Q2 (17b) | Each pack may say what a person can do at the places that are their own, also when they are elsewhere |
| Q3 (17c) | Wes reads that he can sleep at The Flats |
| Q4 (17d) | `go` joins the acts that the rules name, in the same change |
| Q5 (17e) | The replay of the final wording is granted, at most US$0.50. Its marks were fixed before the first call (§9, AC-5). Slice b was to be built only if it passes. **It failed one mark** (§9.1). A second replay, of the text the code writes, passed all three on 2026-12-28 (§9.2), with a small effect left at midday |
| Q6 (17f) | The dialogue test reports how often memories are quoted and no longer fails because of it. Its results before and after cannot be compared |

**Timing:** everything that changes the prompt lands before the paid comparison, in one step.

**State:** slice a has code behind a switch that is off (#953). The first replay failed one of its three marks by 0.06 points (§9.1). **The second replay asked the text the code writes and passed all three (§9.2, 2026-12-28).** The first replay did not test the exact text the code writes: 41 % of the entries in its lists of places read otherwise (2,593 of 6,372, §9.1). The wording is unchanged since the first replay.
**Audit base:** `origin/main @ 77d9ea4c7`. Open work read at: #871, #939, #912, #935, #937, #906.
**A public contract changes (slice b):** `mineworld_presence::PerceptionProvider`, which every System Pack implements, gains two methods with empty defaults, and presence discloses one new record. No pack must change. The kernel, `contracts/`, the wire frames, the protocol version and saves do not change.
**Relates to:** `ARC-34`, `ARC-281`, `ARC-363`, `ARC-396`, `ARC-402`; #945; [`audit-emergence.md`](audit-emergence.md) Q-EM-3, Q-EM-5; [`mt-conversation.md`](mt-conversation.md) Q-MC-5 and §7; [`pr-lm-daily-life.md`](pr-lm-daily-life.md) D-LDL-1. Slice b needs an ARC record; its number is taken when the code starts.
**Binding:** `ENGINEERING_RULES.md` §23; `CORE_CONCEPTS.md` INV-13; `ENGINEERING_STANDARDS.md` §8.

---

## 1. Problem and outcome

67 of 115 person-sessions driven by a language model did not sleep in their first 24 hours. 59 of them were asked while sleepy, with their home on the list of places, and did not set out. Two faults are ours:

- **Left out.** The seat learns that it may sleep only where it stands: `sleep` offers itself there, or refuses with `PermissionDenied`. Nothing says that one can sleep at home.
- **Told.** Every prompt says: `when it says nobody, choose "nothing"`. That is an instructing line, a patch by §23.2 (c) 4.

A replay of 239 stored night prompts of 63 of these people, three answers each, gave the share that sets out for home ([plan](evidence/places-of-mine/replay-plan.md), [table](evidence/places-of-mine/replay-table.txt)):

| Prompt | Home, % of answers, mean over people |
| --- | --- |
| as stored | 2.8 |
| with the fact | +11.5 points [7.4, 16.0] |
| without the line | +4.9 [2.0, 8.1] |
| both | +17.2 [12.8, 21.9] |

At midday, rested, the same change moved +1.3 points [0.0, 3.8].

By the plan's own rule a main cause needs 10 points. So the missing fact is the larger fault. The line is a small one, and it goes because it instructs (§23), not because of its effect. On top of the fact it adds +5.6 [0.9, 10.2].

The 22 people who did sleep later that night are not in the table. For them the stored prompt, asked again, gives 7.8 points less than the stored run [0.8, 16.4], more than the 5 the plan allows, so their figures compare arms only: both changes give +11.4 [−3.0, 23.2].

**Outcome.** A person reads what the world lets them do at the places that are theirs, in words that the owning pack wrote. The rules of the prompt say what exists and leave the choice to the person: whether to act when nobody is near, whether to answer somebody, and whether to bring up what one remembers of them.

**Not promised.** That people go to bed. With both changes four answers in five still do not go home (§2).

## 2. Why four in five stay

Read from the same stored answers, without a new call ([why_not.txt](evidence/places-of-mine/why_not.txt), [why_not2.txt](evidence/places-of-mine/why_not2.txt)). Differences in points under both changes, 95 % intervals by person. The groups were not drawn at random and five questions were asked of the same answers, so these are associations.

| Asked | Going home | Reading |
| --- | --- | --- |
| Somebody within reach, or nobody | −4.5 [−26.6, 14.7] | not shown; only 11 people had nobody |
| Content in company, or lonely or wanting it | −14.2 [−25.0, −1.6] | loneliness does not keep people; contentment may, from 19 people |
| Food to eat or buy here, or none | −14.2 [−24.0, −4.8] | the clearest, and uneven: Market Town −18.0 [−30.3, −5.3], Larkfield −9.4 [−24.6, 5.8]; the famished 11 against 31 %, the merely hungry 21 against 18 %. Food is also a matter of place and hour. They do not eat instead: 5 % act on an offer |
| The day's part now is home, or another | +12.0 [1.2, 21.1] | the day plan carries weight |
| Had said they would go home, or not | +11.5 [−9.0, 34.5] | cannot be told from this: 19 prompts of 14 people, and whoever said it probably also wanted to go more |

What they answered instead: `nothing` 46 %, words 23 %. Of 166 spoken answers 60 were about their own going home or to bed. One answer holds words or an act, so whoever says "good night, I'm off" does not leave. `ARC-402` lets both happen, and is off by default. 24 of the 63 never went in any of their answers.

So this design repairs what we left out and what we ordered. The largest rest is the model choosing nothing, and nothing here names a cause for that.

## 3. Who knows what today

| Question | Answer | Where |
| --- | --- | --- |
| Who decides where one may sleep? | `sleep`: the world's Interaction List, otherwise the tag `residential` | `sleep/src/place.rs`, `allowed` |
| Does an offer say it? | Only for the place one stands in | `sleep/src/offer.rs` |
| Do FR-1's wordings? | They word facts, offers and refusals. A place one is not in has none of the three | `ARC-396` |
| Do #871's kinds? | `ways` will say `residential`, not that one sleeps there. A town's list may differ from the tag | `ARC-281` note |
| Does `naming`? | A name says nothing about use | `ARC-363` |
| Who knows a person's places? | `home` their home, `schedule` the places of their day, `employment` their workplace. Each discloses it to that person alone | their `discloses` |
| Does any Controller know it? | `motivated` holds a copy: its role `home` is the tag `residential` | `cognition/motivated/src/settings.rs` |

The knowledge has two owners: one pack knows that a place is mine, another what may be done there. Neither may learn of the other, and the Controller may know neither. Presence already asks all packs and understands none.

## 4. Slice a: the rules leave the choice open (Python, one switch)

`[controller] open_choice`, off by default. Off, the request is byte for byte today's. After the operator's decision the switch and the old wording go.

- **a-1.** `when it says nobody, choose "nothing"` becomes `when it says nobody, there is nobody you can speak to`. With the second list of #874: `when neither names anybody, there is nobody you can speak to`.
- **a-2 (#945).** `Places I can walk to` leaves out the place one stands in. Home and the parts of the day bring it back today: 6,167 of 11,872 prompts, and 108 of 663 walks went to where the person already was. The lines about home and the day keep its name.
- **a-3.** `go` joins the acts that the rules name (`say, attempt, go or nothing`), when there is a place to walk to, as the schema has it. It was left out by mistake.
- **a-4. Three lines go, as decided on 2026-12-13 and never carried out** (`mt-conversation.md` §7, Q-MC-5; `audit-emergence.md` L-12, L-17, Q-EM-5; the PR meant for it, MC-3, was not built):
  - `When you answer someone, answer as yourself, using what you remember of them, and quote the memories you used.` Removed.
  - `If WHAT I REMEMBER begins with what you and that person said …, your answer must take it up: …` Removed.
  - `you may answer them or do nothing. Conversations end; you need not reply to every line.` becomes `the acts listed are open to you.`
  - The form of a recall stays, and so do the two lines on whose words may be quoted.
- **a-5.** The two-part form (`ARC-402`) shares the list and these rules, so a-2 and a-4 hold there. Its own `when it says nobody, "talk" is "none"` stays: it closes only the half that needs a listener.
- **The dialogue-memory rubric** (`../mvp0/pr-playable-dialogue-memory.md` §6) is amended in the same PR, as both rulings ask. One half of one condition changes: in (e), "cited by valid recalls" becomes a reported number, and "are in the shown context" stays. (a) to (d) and (f) stay, since the player asks for the place and the code and a right answer is no order of ours. A gate run with `open_choice` is not comparable with one without it. The rubric was frozen; the operator approved the amendment on 2026-12-26 (Q6).

Of MC-3 there remain, and are not done here: the recall rule and `Choose only among …` worded as form, the `about` key, and its lint over the prompt.

## 5. Slice b: what I can do at places that are mine

**b-1. The contract.** Two methods on `PerceptionProvider`, both empty by default:

```rust
/// The places this pack knows to be `person`'s own, each with the component that says so.
fn own_places(&self, world: &WorldRead<'_>, person: EntityId) -> Vec<OwnPlace>;
/// What `person` can do at `place`, wherever they are now, in this pack's own words.
fn uses(&self, world: &WorldRead<'_>, person: EntityId, place: PlaceId) -> Vec<Use>;
```

- `OwnPlace::by::<Home>(place)`: a place and the component type it was read from.
- `Use`: a sentence in the first person (`I can sleep there`), and what vouches for it. `Use::act::<Sleep>(…)` names an action the pack provides. `Use::state::<Employment>(…)` names a component the pack owns, for what is no act: one works by being there.
- The words are the pack's, as `needs` words a feeling.

**b-2. Presence joins them.** `observe` asks every pack for the observer's own places, leaves out the place they stand in (its offers already speak), and asks every pack for its uses there. It discloses the answer to the observer alone, as one derived record that is never stored:

```json
{ "component_type": "place-uses", "payload": [ { "place": …, "uses": [ { "action": "sleep", "words": "I can sleep there" } ] } ] }
```

- `action` is null for a use that is no act.
- Presence declares `place-uses` (`owning::<PlaceUses>()`), as `movement` declares `ways`. That says who owns the record. (Corrected on 2026-12-26: the filter below never looks at it, so nothing would drop an undeclared one. Corrected on 2026-12-28: it is no longer declared, because a declaration is part of a save's composition and refused every save written before; see the correction in `ARC-417`.)
- **A disabled pack disappears.** An own place, and a use without an action, pass the filter that `disclosed` uses today: the component's owner is enabled. A use with an action passes the filter of the offers: an enabled system provides it.
- By `PlaceId`, then in the order of composition. At most 8 places and 4 uses each; what is over is left out; today's packs name at most four places. A place without a use is not listed.

**b-3. Four packs answer.**

| Pack | `own_places` | `uses` |
| --- | --- | --- |
| `home` | the home | |
| `schedule` | the places of the disclosed agenda, now and next | |
| `employment` | the workplace | `I work there`, at the workplace |
| `sleep` | | `I can sleep there`, where `allowed` says yes |

`allowed` also judges the request, so the two cannot disagree; a test holds them together. **`employment` is in this PR on purpose.** A list whose only possible entry is sleep would lean towards sleep by what it leaves out.

**b-4. The prompt.** The Python SDK gets a reader, like `ways`. The seat puts the words beside the place, without knowing any of them:

```text
Places I can walk to: High Street (public/street), The Daily Bean (public/shop/food; I work there), The Flats (my home; I can sleep there)
```

In the brackets stands first what #939 puts there: the kind, or `my home`, never both. Then the uses, in the record's order. A place with neither has its uses alone. Answers are accepted with and without the brackets, as #939 does.

**b-5. Later, and not in this PR.** `consumption` or `inventory` can say `I can eat what is kept there` once a home holds food (#935, slice a). That is one method in that pack. If it needs an edit in presence, `sleep` or cognition, this design is wrong.

### 5.1 Somebody without a home

Wes has no home, and his day says `stay at The Flats` from 21:00. Three possible answers:

| He reads | From | |
| --- | --- | --- |
| nothing | `home` alone | He then has no way to learn that he may sleep there except by going |
| **The Flats: I can sleep there** | `schedule` as well | **Recommended.** It is true by the town's rule, and his own day names the place |
| every place where sleep is allowed | `sleep` alone | True as well, and it hands him 16 homes of strangers in the generated town |

**It is not shown to help him.** In the replay he never went: 0 of 36 with the fact, 0 of 36 with both changes. He reads it because it is true. By the ruling of 2026-12-22 somebody without a home sleeps where they are when exhausted, and that stays.

In Market Town and in the generated town of 30, `schedule` adds this to nobody but Wes: no other routine names a sleeping place that is not that person's home. A person with neither home nor day reads nothing. They learn it from the offer when they stand in such a place.

### 5.2 Other ways

| Way | Why not |
| --- | --- |
| one method, and the own places read from the disclosed `home` and `agenda` | presence would read other packs' records |
| `sleep` discloses all places where one may sleep | tells everybody every home, and each pack would need its own record and reader |
| `sleep` reads `home` | every use times every reason a place is mine; Wes is left out |
| an affordance that names another place | changes `contracts/` and the wire, and every client would list as possible what is not possible now |
| cognition writes "my home; I can sleep there" | domain knowledge in a Controller, and wrong in a town with another rule |
| the tag alone | needs the reader to guess the rule |

## 6. Who else is touched

- **2D and 3D clients, human players:** the record reaches them and nothing is drawn. A list of my places could show it later without a rule in the client.
- **Outside agents:** `inspect` on oneself shows disclosed records, so they can read it. The adapter's list of places can show it later.
- **`rule`, `drive`, `motivated`:** no change in behaviour. `motivated` could later read this record instead of its copy of the tag.
- **§23:** the line is perceivable information, said by the owner, in every arm and all day. It does not depend on the hour or on tiredness. The evidence that it does not push is one figure: at midday, rested, both changes moved going home by +1.3 points [0.0, 3.8]. AC-5 measures it again on the final text and AC-6 watches it in a run. **AC-5's result (§9.2): +2.00 points [0.11, 4.75]. The effect is small and probably real, so "does not push" holds within the 5-point mark only.**
- **Earlier decisions.** D-LDL-1: home is named and "the world still decides whether one may sleep there"; still true, and now said in advance. 2026-12-22: everybody knows the kind of a place, not who or what is in it; kept, since uses are told of one's own places only. `ARC-402`: unchanged.

## 7. Together with other work

| Work | Meeting point |
| --- | --- |
| #939 name and kind | Same list and same line. Slice b lands after it. Slice a touches `Situation.of` and may land before or after; a small conflict there |
| #871 `drive` | None for the record. `ways` stays the source of which places can be reached |
| `ARC-402`, words and an act | a-5; b-4 holds there as well |
| #912 recollection | The record is computed anew each time, so there is nothing to remember and no second line under "What I did and know" |
| #935 day one | Gives names and food. Food kept at home is the next pack to answer `uses` |
| #937 rested sleep | Then sleep can also be refused because one is rested. `I can sleep there` speaks of the place; the offer there says whether now. Its refusal has to say `I am rested`, never `not here` |
| #906 own alarm | Owns `(480 for a night)` and `I mean to be there` (Q-EM-3) |

**What moves.** Slice a, off: nothing. Slice a, on, and slice b: the requests of model seats, so recorded cassettes and the request fixtures are made anew once, after #939, together. Slice b also adds a record to observations of people with a home in worlds with `sleep`: tests that compare whole observations, and an observation's size by 172 to 275 bytes (estimated here as 150 until 2026-12-26). No digest, save or fact moves. Results before and after are not pooled.

**When.** Every commit of slices a and b that changes the starting prompt lands before the first or after the last run of a paid comparison, never in between.

## 8. Other sentences that tell people how to choose

The first five change in slice a, the others do not. Counted over the 11,915 requests of seven three-day sessions, 115 person-sessions ([counts](evidence/places-of-mine/)).

| Sentence | In the prompt | Where it takes effect | Judgement |
| --- | --- | --- | --- |
| `choose "nothing"` | all | nobody to talk to: 1,602 prompts, 114 people; 990 of them with something on offer, 632 with sleep on offer | **instructs**; a-1 |
| `your answer must take it up: … mention what they told you there` | all | just spoken to, with an earlier talk in memory: 5,599, 102 people | **instructs what to say**; its removal was decided on 2026-12-13, a-4 |
| `When you answer someone, answer as yourself, using what you remember of them, …` | all | just spoken to: 5,852, 102 people | the same ruling, a-4 |
| `you may answer them or do nothing. Conversations end; you need not reply to every line` | all | the same | leans towards silence and leaves out the acts; the same ruling, a-4 |
| `"act" (say, attempt or nothing)` | all | everywhere | **an error, not advice:** `go` is explained above it and missing here; a-3 |
| `(480 for a night)` | 1,437 | sleep on offer, 100 people | suggests a length; stays until #906 (Q-EM-3, Q-EM-5) |
| `I mean to be there when it begins` | 7,849, 66 people | before every punctual part of the day | states an intention that the person never formed; stays until #906 (Q-EM-3) |
| the example answer shows `say` | all | everywhere | may lean towards speech |
| `Nobody walks you anywhere unless you choose to go` | all | everywhere | a fact |
| `Choose only among the people and offers listed` | all | everywhere | form; it leaves out the places |

## 9. Tests and acceptance

| | Checked by | Status |
| --- | --- | --- |
| AC-1 | Off: request fixtures and cassettes unchanged. Off is the default, and one seat can have it alone. On: only the sentences of §4 and the list differ, in both forms of the answer; hosted, lockstep, asked again after a refusal, replayed from the log, read by the `claims` report. 21 planted defects | slice a: see the PR |
| AC-2 | `sleep`'s `uses` equals its verdict on a request, for every person and place of Market Town, the generated town, and a town whose list forbids sleep in `residential` and permits it on a bench | slice b |
| AC-3 | Alice at the park reads two entries: the café, `I work there`, and her home, `I can sleep there`. At home, the café alone; at the café, her home alone. A housemate and a bystander read nothing of hers. Wes reads The Flats. With `sleep`, `home` or `employment` left out of the world, their entries are gone; **with each of them disabled in a running world, too.** Planted defects: the filter of own places gone, the filter of uses gone. (`place-uses` undeclared was named here too; it changes nothing that is told, so no test can catch it. Corrected on 2026-12-26.) | slice b |
| AC-4 | A test pack that answers `uses` with an invented action appears in the prompt with no edit in presence, `sleep` or cognition. No source of cognition holds `sleep there` or `work there` | slice b |
| AC-5 | **Replay on the final text** (a-1 to a-5, b-4, the brackets of #939) of the same 239 night and 148 midday prompts, and Wes's: about 1,060 calls to the same model, about US$0.26, hard stop US$0.50. Pass at night: at least 10 points above "as stored", interval above 0. Pass at midday: **the upper end of the interval below 5 points.** **"I work there":** setting out for the workplace at night rises by less than 5 points, upper end; at midday it is reported. **If any mark fails,** slice b's text goes back to review and is not put into the starting prompt | needs a paid grant; after slice b's text is fixed |
| AC-6 | **Midday, free.** From the next smoke run's log: the share of thoughts between 11:00 and 14:00, rested, not spoken to, away from home, that set out for home, against the seven stored sessions. Before and after, not the effect of this change alone: the smoke run also has #871, #901, #910 and more | reading only |
| AC-7 | **Sleep in the first 24 hours** in the next smoke run, against 67 of 115 in the stored sessions. Before and after, as AC-6 | reported, no pass mark: 24 of 63 never went in the replay |
| AC-8 | **Answers and quotes, before and after, free.** Not the effect of a-4 alone, as AC-6. From the next smoke run's log: the share of lines spoken to a person that they answer, and the share of answers that quote a memory, against the seven stored sessions | reported, no pass mark; a fall is a result about the model (Q-EM-5) |

### 9.1 AC-5: the replay, 2026-12-26

**Result: FAIL, on one of three marks.** 1,303 of 1,303 answers, US$0.345 ([plan, fixed before the first call](evidence/places-of-mine/replay-final-plan.md), [table](evidence/places-of-mine/replay-final-table.txt), [the midday mark computed exactly](evidence/places-of-mine/replay-final-midday.txt)). Points are the final text minus the stored prompt, with a 95 % interval over people.

| Mark | Result | |
| --- | --- | --- |
| Night, sets out for home: at least +10, interval above 0 | 2.8 % → 28.2 %, +25.4 [19.7, 31.2] | PASS |
| Midday, sets out for home: upper end below 5 | +1.9 [0.0, **5.06**] | **FAIL** |
| Night, sets out for work: upper end below 5 | 0.0 [0.0, 0.0], 25 people | PASS |
| The stored prompt asked again, within 5 points | +1.6 [-0.4, 3.7] | valid |

- **Why the script first said PASS.** It drew 10,000 random samples of the 79 people and printed 4.7 for this mark and 5.1 for the same numbers in the table above it. Only 3 of the 79 people differ at midday, so the upper end can only be 4.75 or 5.06, and the draw decides which: 5.06 in 47 of 60 seeds. Computed exactly it is 5.06.
- **What the midday result rests on:** three people, one of them with a single prompt. It neither shows a push towards home at midday nor excludes one of 5 points.
- **The replayed text is not letter for letter what the code writes** ([check](evidence/places-of-mine/replay-final-list.txt)). Slice b's code was run on all 404 prompts. Of 6,372 entries in the lists of places, 3,779 are the same and all uses stand at the same places. The other 2,593 are places whose name the person has not learned: the replay showed `somewhere (2)` or `my home`, and the code shows the kind (`apartments/residential (my home; I can sleep there)`, in 146 prompts). This comes from the tags on `ways` that #871 teaches to the name book, not from slice b. The replay plan asks for a new replay in such a case; that is part of the question to the operator.
- **For later marks:** the bound is computed exactly, or the number of draws and the seed are fixed beforehand.
- Reported without a mark: at night "nothing" falls by 43.8 points and speaking rises by 16.2. Setting out for work at midday: +0.6 [-1.6, 3.2]. Wes sets out for The Flats in 6.7 % of answers [0.0, 16.7], before in none.

### 9.2 The second replay: the text the code writes, 2026-12-28

**Result: PASS, on all three marks.** 3,312 of 3,312 answers, US$0.8625, one run ([plan, fixed before the first call](evidence/places-of-mine/replay-code-plan.md), [table](evidence/places-of-mine/replay-code-table.txt)). Both arms are written by the real code from the same 404 stored thoughts. Points are the text with the change minus the text without it, with an exact 95 % interval over people.

| Mark | Result | |
| --- | --- | --- |
| Night, sets out for home: at least +10, interval above 0 | 2.5 % → 24.8 %, +22.27 [16.80, 27.87] | PASS |
| Midday, sets out for home: upper end below 5 | 0.4 % → 2.4 %, +2.00 [0.11, 4.75] | PASS |
| Night, sets out for work, those who read `I work there`: upper end below 5 | +0.67 [0.00, 1.67] | PASS |

- **Midday is a narrow pass, and probably not zero.** The interval lies above 0. With the change 4 of 79 people set out for home in at least one answer, without it 1; one person did so in 5 of 6 answers. The mark says that the mean effect is below 5 points, not that there is none.
- Reported without a mark: "nothing" falls by 34.35 points at night and by 11.92 at midday; speaking rises by 10.76 and 7.59. Setting out for work at midday: +0.63 [-1.69, 3.16]. Wes sets out for The Flats in 11.7 % of answers, before in none (5 people, [0.00, 25.00]).
- The code merged with `main` at `193a12e74` writes both arms' prompts byte for byte as they were asked. That `main` holds #979 and #1014; #1019, merged after it, changes only the 3D client. None of them changes what a model reads here. The stored prompts carry their memory with them, so for #979's change to how memory is read this rests on reading the code: it acts only for ties written before the world began.
- Not shown: whether people sleep more in a running world (AC-6 to AC-8).

## 10. Commits

| | Implementation | Validation | Review |
| --- | --- | --- | --- |
| C1 | [x] slice a behind `open_choice`; the rubric's amendment | [ ] what ran and what did not is in the PR | [ ] |
| C2 | [ ] `own_places`, `uses`, `place-uses` in presence; ARC record, `MODULE_SPEC.md` §3.1, `CORE_CONCEPTS.md` §15 | [ ] AC-3, AC-4, bounds | [ ] |
| C3 | [ ] `home`, `schedule`, `employment`, `sleep` answer | [ ] AC-2, AC-3 | [ ] |
| C4 | [ ] SDK reader, the list, after #939 | [ ] AC-4, cassettes | [ ] |
| C5 | [ ] the switch and the old sentence leave | [ ] fixtures made anew | [ ] |

## 11. Questions

**All answered yes on 2026-12-26, as recommended;** the rulings stand at the top.

**Notice.** On 2026-12-13 you decided that the order "your answer must take up what they told you before" goes. It was never done; it is done with this change. People may then quote their memories less often; we report how much.

- **Q1. Two faults of ours keep model-controlled residents from going home at night: they do not know that they can sleep at home, and our rules tell them to choose "nothing" when nobody is there to talk to. Repair both in every run from now on?** Recommended: yes. In a replay of stored night prompts of people who had not slept, going home rose from 3 % to 20 % of the answers. Four in five still stay. Cost: results before and after cannot be compared, so it lands before or after a paid comparison, never in between.
- **Q2. May each part of the world say what a person can do at the places that are their own, even when they are elsewhere? For example "The Flats (my home; I can sleep there)" and "The Daily Bean (I work there)".** Recommended: yes. It says what is possible and gives no advice. Food kept at home follows once homes hold food. Cost: the public interface for packs grows by two optional functions.
- **Q3. Somebody without a home, like Wes, has The Flats in his plan for the night. May he read that he can sleep there?** Recommended: yes; it is true by the town's rule, and his own plan names the place. In the replay it did not make him go. Places that are neither his home nor in his plan are not told to him.
- **Q4. Our prompt lists what a person can do and forgets walking to a place. Repair it in the same change?** Recommended: yes. It is a mistake, and the prompt then changes only once.
- **Q5. May we test the final wording on stored prompts for at most US$0.50 (about US$0.26 expected)?** Recommended: yes. It passes if at night going home rises by at least 10 points, and at midday clearly by less than 5.
- **Q6. Our dialogue test today passes only if the resident also quotes the memories it used. We now stop ordering that. May the test report how often memories are quoted, and no longer fail because of it?** Recommended: yes. The resident must still give the right place and the right code, must not give the old place as the current one, and must have been shown both memories. Cost: results of this test before and after cannot be compared.

**Gaps.** G-PM-1: `I mean to be there` and `(480 for a night)` stay until #906. G-PM-2: nobody knows why the model chooses nothing. G-PM-3: a town with more than 32 places in reach may leave a place of one's day off the list; home is always added. G-PM-4: the replay of r1 had neither a-3 nor a-4 nor `I work there`; AC-5 is the first measurement of the text that would be merged.

## 12. What the review of r1 changed

| Finding | Now |
| --- | --- |
| The order to take up what was said was to go by two decisions and never went | a-4, the rubric's amendment, AC-8, the notice |
| A list that can only say sleep leans; `Use` could not say work | the action is optional; `employment` answers in this PR |
| A disabled `home` would still mark the home | own places carry their component type; one filter; a test for "disabled"; presence declares the record |
| AC-5 measured another prompt than the one to be merged, and its midday rule rewarded noise | the final text; upper end below 5 points |
| Figures said too much: the line's effect, promises, food, contentment; the 22 who slept and Wes's zero were missing | §1, §2, §5.1 |
| Timing and earlier decisions were not named | §6, §7 |
| r2: the rubric's re-freeze was not asked for, nor said which condition changes | §4, Q6 |
| r2: AC-5 did not say what a failure means, nor judge "I work there"; AC-6 to AC-8 read like effects | §9 |
