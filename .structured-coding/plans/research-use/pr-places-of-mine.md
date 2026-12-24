# PR PM: what I can do at places that are mine, and a prompt that leaves the choice open

**Lifecycle:** `DRAFT` (r1, 2026-12-24). Not frozen. Slice a has code behind a switch that is off (branch `feat/open-choice`, not merged). Slice b has none.
**Audit base:** `origin/main @ 77d9ea4c7`. Open work read at: #871, #939, #912, #935, #937, #906.
**A public contract changes (slice b):** `mineworld_presence::PerceptionProvider`, which every System Pack implements, gains two methods with empty defaults, and presence discloses one new record. No pack must change. The kernel, `contracts/`, the wire frames, the protocol version and saves do not change.
**Relates to:** `ARC-34`, `ARC-281`, `ARC-363`, `ARC-396`, `ARC-402`; #945. Slice b needs an ARC record; its number is taken when the code starts.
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

**Outcome.** A person reads what the world lets them do at the places that are theirs, in words that the owning pack wrote. The rules of the prompt say what exists and leave the choice to the person.

**Not promised.** That people go to bed. With both changes four answers in five still do not go home (§2).

## 2. Why four in five stay

Read from the same stored answers, without a new call ([why_not.txt](evidence/places-of-mine/why_not.txt), [why_not2.txt](evidence/places-of-mine/why_not2.txt)). Differences in points under both changes, 95 % intervals by person. The groups were not drawn at random, so these are associations.

| Asked | Going home | Reading |
| --- | --- | --- |
| Somebody within reach, or nobody | −4.5 [−26.6, 14.7] | not shown; only 11 people had nobody |
| Content in company, or lonely or wanting it | −14.2 [−25.0, −1.6] | loneliness does not keep people; contentment may |
| Food to eat or buy here, or none | −14.2 [−24.0, −4.8] | clearest. The same 34 people with and without: −19.1 [−30.6, −7.7]. They do not eat instead: 5 % act on an offer |
| The day's part now is home, or another | +12.0 [1.2, 21.1] | the day plan carries weight |
| Had said they would go home, or not | +11.5 [−9.0, 34.5] | no sign that a promise holds anybody back; 14 people |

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
- **a-3.** The rules of an answer with words and an act (`parts_prompt`) stay. `when it says nobody, "talk" is "none"` closes only the half that needs a listener, and any act stays open.

## 5. Slice b: what I can do at places that are mine

**b-1. The contract.** Two methods on `PerceptionProvider`, both empty by default:

```rust
/// The places this pack knows to be `person`'s own: their home, a place of their day.
fn own_places(&self, world: &WorldRead<'_>, person: EntityId) -> Vec<PlaceId>;
/// What this pack lets `person` do at `place`, wherever they are now, in its own words.
fn uses(&self, world: &WorldRead<'_>, person: EntityId, place: PlaceId) -> Vec<Use>;
```

`Use` holds the action type and a phrase that completes "I can …": `sleep there`. The words are the pack's, as `needs` words a feeling.

**b-2. Presence joins them.** `observe` asks every pack for the observer's own places, leaves out the place they stand in (its offers already speak), and asks every pack for its uses there. It discloses the answer to the observer alone, as one derived record that is never stored:

```json
{ "component_type": "place-uses", "payload": [ { "place": …, "uses": [ { "action": "sleep", "words": "sleep there" } ] } ] }
```

By `PlaceId`, then in the order of composition. At most 8 places and 4 uses each; what is over is left out; today's packs name at most four. A place without a use is not listed. A disabled pack disappears from it, as its offers do.

**b-3. Three packs answer.** `home` gives the home. `schedule` gives the places of the disclosed agenda, now and next. `sleep` gives `sleep there` where `allowed` says yes: the function that also judges the request, so the two cannot disagree. A test holds them together. Nobody else changes.

**b-4. The prompt.** The Python SDK gets a reader, like `ways`. The seat puts the words beside the place, without knowing any of them:

```text
Places I can walk to: High Street (public/street), The Flats (my home; I can sleep there)
```

The kind before the semicolon is #939's. Answers are accepted with and without the brackets, as #939 does.

**b-5. Later, and not in this PR.** `consumption` or `inventory` can say `eat what is kept there` once a home holds food (#935, slice a), and `employment` can give the workplace and `work there`. Each is one method in that pack. If one of them needs an edit in presence, `sleep` or cognition, this design is wrong.

### 5.1 Somebody without a home

Wes has no home, and his day says `stay at The Flats` from 21:00. Three possible answers:

| He reads | From | |
| --- | --- | --- |
| nothing | `home` alone | He then has no way to learn that he may sleep there except by going |
| **The Flats: I can sleep there** | `schedule` as well | **Recommended.** It is true by the town's rule, and his own day names the place |
| every place where sleep is allowed | `sleep` alone | True as well, and it hands him 16 homes of strangers in the generated town |

In Market Town and in the generated town of 30, `schedule` adds this to nobody but Wes: no other routine names a sleeping place that is not that person's home. A person with neither home nor day reads nothing. They learn it from the offer when they stand in such a place.

### 5.2 Other ways

| Way | Why not |
| --- | --- |
| `sleep` discloses all places where one may sleep | tells everybody every home, and each pack would need its own record and reader |
| `sleep` reads `home` | every use times every reason a place is mine; Wes is left out |
| an affordance that names another place | changes `contracts/` and the wire, and every client would list as possible what is not possible now |
| cognition writes "my home; I can sleep there" | domain knowledge in a Controller, and wrong in a town with another rule |
| the tag alone | needs the reader to guess the rule |

## 6. Who else is touched

- **2D and 3D clients, human players:** the record reaches them and nothing is drawn. A list of my places could show it later without a rule in the client.
- **Outside agents:** `inspect` on oneself shows disclosed records, so they can read it. The adapter's list of places can show it later.
- **`rule`, `drive`, `motivated`:** no change in behaviour. `motivated` could later read this record instead of its copy of the tag.
- **§23:** the line is perceivable information, said by the owner, in every arm and all day. It does not depend on the hour or on tiredness.

## 7. Together with other work

| Work | Meeting point |
| --- | --- |
| #939 name and kind | Same list and same line. Slice b lands after it. Slice a touches `Situation.of` and may land before or after; a small conflict there |
| #871 `drive` | None for the record. `ways` stays the source of which places can be reached |
| `ARC-402`, words and an act | Its wording stays; the list of places is shared, so a-2 and b-4 hold there as well |
| #912 recollection | The record is computed anew each time, so there is nothing to remember and no second line under "What I did and know" |
| #935 day one | Gives names and food. Food kept at home is the next pack to answer `uses` |
| #937 rested sleep | Then sleep can also be refused because one is rested. `I can sleep there` speaks of the place; the offer there says whether now |
| #906 own alarm | Removes `(480 for a night)`, the third sentence of §8 |

**What moves.** Slice a, off: nothing. Slice a, on, and slice b: the requests of model seats, so recorded cassettes and the request fixtures are made anew once, after #939, together. Slice b also adds a record to observations of people with a home in worlds with `sleep`: tests that compare whole observations, and an observation's size by about 150 bytes. No digest, save or fact moves. Results before and after are not pooled.

## 8. Other sentences that tell people how to choose

Not changed here. Counted over the 11,915 requests of seven three-day sessions, 115 person-sessions ([counts](evidence/places-of-mine/)).

| Sentence | In the prompt | Where it takes effect | Judgement |
| --- | --- | --- | --- |
| `choose "nothing"` | all | nobody to talk to: 1,602 prompts, 114 people; 990 of them with something on offer, 632 with sleep on offer | **instructs**; slice a |
| `your answer must take it up: … mention what they told you there` | all | just spoken to, with an earlier talk in memory: 5,599, 102 people | **instructs what to say**; the strongest one left |
| `(480 for a night)` | 1,437 | sleep on offer, 100 people | suggests a length; #906 removes it |
| `I mean to be there when it begins` | 7,849, 66 people | before every punctual part of the day | states an intention that the person never formed |
| `Conversations end; you need not reply to every line` | all | just spoken to: 5,852, 102 people | leans towards silence |
| `you may answer them or do nothing` | all | the same | names what is possible, but leaves out the acts |
| the example answer shows `say` | all | everywhere | may lean towards speech |
| `Nobody walks you anywhere unless you choose to go` | all | everywhere | a fact |
| `Choose only among the people and offers listed` | all | everywhere | form; it leaves out the places |
| `"act" (say, attempt or nothing)` | all | everywhere | **an error, not advice:** `go` is explained above it and missing here. `ARC-402`'s form has it |

The replay cannot say what the last one costs. I recommend repairing it in slice a; that is a decision, since it moves the prompt once more.

## 9. Tests and acceptance

| | Checked by | Status |
| --- | --- | --- |
| AC-1 | Off: request fixtures and cassettes unchanged. On: only the sentence and the list differ; hosted, lockstep, asked again after a refusal, replayed from the log, read by the `claims` report. Ten planted defects | slice a: see the PR |
| AC-2 | `sleep`'s `uses` equals its verdict on a request, for every person and place of Market Town, the generated town, and a town whose list forbids sleep in `residential` and permits it on a bench | slice b |
| AC-3 | Alice at the café reads one entry, her home. At home, none. A housemate and a bystander read nothing of hers. Wes reads The Flats. With `sleep` or `home` left out, the record or the entry is gone | slice b |
| AC-4 | A test pack that answers `uses` with an invented action appears in the prompt with no edit in presence, `sleep` or cognition. No source of cognition holds `sleep there` | slice b |
| AC-5 | **Replay** of the same 239 night and 148 midday prompts, and Wes's, in the new wording: about 1,060 calls to the same model, about US$0.26, hard stop US$0.50. Pass at night: at least 10 points above "as stored", interval above 0. Pass at midday: less than 5 points above, interval reaching 0 | needs a paid grant; after slice b's text is fixed |
| AC-6 | **Midday, free.** From the next smoke run's log: the share of thoughts between 11:00 and 14:00, rested, not spoken to, away from home, that set out for home, against the seven stored sessions | reading only |
| AC-7 | **Sleep in the first 24 hours** in the next smoke run, against 67 of 115 without | reported, no pass mark: 24 of 63 never went in the replay |

## 10. Commits

| | Implementation | Validation | Review |
| --- | --- | --- | --- |
| C1 | [x] slice a behind `open_choice` | [ ] `test_open_choice.py` and the files the change reaches pass; memory and `real_binary` files not run to the end | [ ] |
| C2 | [ ] `own_places`, `uses`, `place-uses` in presence; ARC record, `MODULE_SPEC.md` §3.1, `CORE_CONCEPTS.md` §15 | [ ] AC-3, AC-4, bounds | [ ] |
| C3 | [ ] `home`, `schedule`, `sleep` answer | [ ] AC-2, AC-3 | [ ] |
| C4 | [ ] SDK reader, the list, after #939 | [ ] AC-4, cassettes | [ ] |
| C5 | [ ] the switch and the old sentence leave | [ ] fixtures made anew | [ ] |

## 11. Questions

| | Question | Recommendation |
| --- | --- | --- |
| Q-1 | Do both changes go into the starting prompt of all arms? | Yes. Both repair faults of ours, and an arm without them would measure the fault |
| Q-2 | May the pack contract grow by the two methods and the record of §5? | Yes |
| Q-3 | Does somebody without a home read what they can do at the places of their own day? | Yes |
| Q-4 | Is `go` added to the list of acts in the same change? | Yes; it is an error |
| Q-5 | May the replay of AC-5 cost up to US$0.50? | Yes, before any run |

**Gaps.** G-PM-1: `your answer must take it up` and `I mean to be there` stay until decided. G-PM-2: nobody knows why the model chooses nothing. G-PM-3: a town with more than 32 places in reach may leave a place of one's day off the list; home is always added.
