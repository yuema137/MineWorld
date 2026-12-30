# A walker knows who stands in the way (#1043)

## DESIGN FROZEN (operator approved 2026-12-29, item 33)

The operator's words, about every item of the progress page: "全部同意", and "方向基本都同意，但是要注意generic 不要hardcode".
Approved as recommended: somebody who cannot get past knows who is in the way until that person moves (33a, saves are refused once); language models and players read it in plain words, merged after all paid comparisons (33b); "may I get past?" comes later, as a design of its own (33c).
**Earlier rulings this changes:** none is reversed. `ARC-75` and `ARC-398` are added to: a walk that fails now leaves something its walker perceives (premise P5).
Scope, invariants and acceptance are frozen. How the condition "generic, nothing hardcoded" is met stands in the section *Generic*.

**Audit base:** `origin/main @ 2e4d29800`. **Evidence date:** 2026-12-29. All figures are EXPLORATORY.
**Owner:** `movement`. **Closes when built:** #1043. **Not closed by it:** #943 (why people get shut in), #972 (cartons).
**Revision:** r5, 2026-12-29: frozen; four numbers are parameters of `movement` (§2.1), §9 added.
**Binding:** `ENGINEERING_RULES.md` §23; `ARC-75` (walks), `ARC-398` (premise P5), `ARC-396` (the owner words its facts), `ARC-405`.
**Implemented (33a):** on `feat/1043-way-barred`, stacked on #1130's build (2026-12-30); not landed. §10 lists what was found while building. 33b is not built.
**Decision record:** `ARC-432`; `ARC-398` gets a dated note.

---

## 1. The problem

Somebody sets out, a person stands in the way, and after a few seconds the walk ends `stalled`. Nothing the walker perceives has changed: movement has removed their `walking` record, and `mineworld run` hands past facts to no in-process model. So `drive` chooses the same walk again. This breaks premise P5: an accepted act must change what the actor perceives.

**The case.** Market Town with `motivation`, everybody on `drive`, one cent in every purse, seed 1. On the second day at 16:59 Felix wants to leave the café. Wes stands in front of him and does not move. In the 41 minutes until the run ends, Felix sets out 614 times, once every 4 seconds. Every one of these walks was stopped by Wes. With seeds 7 and 42 nobody was stopped.

No model has a memory of failed walks to fall back on. `rule` also sets out again, only at its slower pace (#943). A language-model person remembers "got stuck on a walk", but not who was in the way.

## 2. What the walker perceives

When a walk ends `stalled`, `no-route` on the way, or `turned-away`, movement keeps one entry for the walker in a new component, `barred`:

```text
barred   on a Person, disclosed to that Person only; at most `entries` of them, the oldest goes first
  { destination, stood, by }
    destination   a place, or a person I was walking up to
    stood         where I stood when a walk of mine last failed, and my own part of what I moved since
    by            at most `causes` of: a person, where they stood, and their own part of what they moved since · a thing and where it lay · the place that was full
                  empty when nobody and nothing can be named: a wall
```

- There is one entry for each destination. A new failure on the same way replaces the old entry.
- It is a record of what has just happened to the walker's body. It is not a belief and not a long memory.
- **Which stop is kept.** A walk can be stopped many times before it gives up, and the last stop may be a wall or a passer-by. So the walk keeps everybody and everything that stopped it since its last stride that went as asked. When it fails, those that are still within a stride of the walker are named. If all of them have gone on, there is no entry: the way is open again.
- That list is a field of its own in `walking`. The field `stopped_by` steers the next route and stays as it is.
- A dropped entry costs one more try.
- A walk that the walker gave up for another walk or a `move` leaves no entry: nothing stopped it.

**In plain words**, worded by movement, all barred ways of one person in one sentence that says what was felt and claims no more: "I could not get to The Flats, the park or the store: I came up against Wes, who still stands there." Two causes make two halves of one sentence. More places than `named_places` read "The Flats, the park, the store and 4 more places". A name is used only if the walker knows it, otherwise "somebody". A full place: "I could not get into the café: it was full."

### 2.1 The parameters

`configure/movement.yaml` gains one optional part. Without it, or without the file, these defaults hold:

```yaml
barred: { entries: 32, causes: 8, named_places: 3, shift_mm: 50 }
```

| Parameter | Unit, range | Default and its source |
| --- | --- | --- |
| `entries` | ways kept for one person, 1 to 128 | 32, as many as `ways` lists |
| `causes` | people and things kept for one way, 1 to 32 | 8, authored: about as many bodies as fit round one person |
| `named_places` | places named in the sentence, 1 to 16 | 3, authored: a sentence one can read |
| `shift_mm` | millimetres of one's own, 1 to 2 000 | 50, the same as `STALL_PROGRESS`: less than that is "got nowhere" |

A stride is no parameter here: it is the walker's own (`gait:` and `walking_speed_mm_s`). Where this text says 50 mm, it means `shift_mm`. A `shift_mm` above the person's stride has no effect of its own: the carried distance ends the entry first.

`walking_speed_mm_s` is a required line of that file until #1203 makes it optional. A file with nothing but `barred:` would be refused before that, so this is built after #1203.

## 3. When it ends

| The entry ends when | Counted from |
| --- | --- |
| **I leave the place.** Always: I no longer see who stands there | |
| a person in `by` has moved by their own act | **own** distance: 50 mm |
| a person in `by` is somewhere else, whatever moved them | **carried** distance: one stride |
| a person in `by` leaves the place | |
| a thing in `by` lies elsewhere, or is gone: pushed, picked up, used up | 50 mm |
| the person I was walking up to has moved | as for a person in `by` |
| somebody comes out of the full place into mine | |
| I have moved by my own act | **own** distance from `stood`: 50 mm |
| I am somewhere else, whatever moved me | **carried** distance from `stood`: one stride |

**Two distances are kept from the spot where somebody stood.** The spot itself does not move along.

A push or a failed walk opens nothing as long as it brings them less than a stride from the spot. From one stride on they have gone, whatever moved them.

- **Own:** how far their own acts have brought them, all put together: 30 mm out and 30 mm back is nothing. 50 mm ends the entry.
- **Carried:** how far they are now from the spot, in a straight line, whatever moved them. One stride ends the entry.

| What moves them | Own | Carried |
| --- | --- | --- |
| a `move` of their own | counts | counts |
| a push | does not | counts |
| a walk that is still going on | not yet | counts |
| a walk that arrived, was given up for another walk (`replaced`), or was ended by their own `move` (`stopped`) | its own strides count, when it ends; a push during it does not | counts |
| a walk that failed: `stalled`, `no-route`, `turned-away` | does not | counts |

- Pushed 200 mm and then 1 mm by a `move`: own 1 mm, carried 201 mm. The entry stays. If the push counted as an act, it would open the entry after all, one small act later.
- Pushed 200 mm to and fro seven times: carried nothing or 200 mm. The entry stays, because they still stand there. A sum of the pushes would be 1.4 m and would free two people who push each other in turn.
- Carried five metres by a walk that then fails: the entry ends on the way, after the first stride. They have gone.

**My own failed walk ends none of my entries that name somebody or something.** When it ends, `stood` is taken again for them, and both my distances start again from nothing. While that walk goes on, my carried distance ends none of them either. Otherwise the walker who tries a second place moves a little, forgets the first, and goes round for ever.

**An entry that names nobody is different.** Nobody else can end it, so there `stood` is not taken again, and my carried distance counts during a failed walk too: after one stride it ends. Otherwise somebody whom a failed walk carried five metres would keep "I could not get there" from the old spot, and with every way barred like this they might stand there for good.

**Why these two distances.** 50 mm is `STALL_PROGRESS`: movement already calls less than that "got nowhere". Many small steps of one's own in one direction add up. A push or a failed walk moves people without opening anything: a push is at most 260 mm. If it counted as an act, two people who want past each other would free each other's entries in turn, and three could do so in a ring. One stride is the walker's own (`gait`), about 1.3 m: whoever is that far away has gone.

**Things.** Movement does not know where things lie: `bodies` does, and it builds on movement. So movement asks, as it asks for a route: the `Wayfinder` catalog gets one more pure question, "where does this thing lie?", answered by the pack that owns it, or "nowhere". An entry that names a thing holds while the answer is the old spot. It is asked when the walker looks, so nothing has to be reported. That covers "picked up" by anybody, the walker included.

**What makes the walker think again.** Most of these are facts they hear. Two are not: people left behind do not hear somebody go through a door by a direct `move`, and an entry can end by a fact that names only the other person. So movement tells the walker, and nobody else, `way-cleared { person, destinations }` when entries end because of somebody else. It is a perceived change (E-4). One fact names all the ways that open in the same second.

**There is no waiting time, no count of tries and no limit.**

### 3.1 What the prototype shows

**The loop is gone where we have it.** The first prototype ran the two days of §1. It ended an entry at any movement and named only the last person.

| Two days until 17:40 | Today: walks started by Felix | stalled | Prototype: walks started by Felix | stalled |
| --- | --- | --- | --- | --- |
| seed 1 | 619 | 614 | 5 | 1 |
| seed 7 | 5 | 0 | 5 | 0 |
| seed 42 | 4 | 0 | 4 | 0 |

**Felix goes on once Wes leaves.** The second prototype has the rules of r2 for people. The two distances as they are defined now, that an entry without a name ends after a stride by a failed walk, and one `way-cleared` for several ways are newer and were not run. It was run from the moment Felix is stuck (seed 1, second day, 17:00). `drive` decides for Felix; Wes stands still for six minutes and then does one thing:

| Wes | Felix |
| --- | --- |
| stands still | does not try again in 41 minutes |
| shifts by 30 mm | does not try again |
| steps aside by one `move` (three runs, 90 to 200 mm, more was not free) | sets out one second later, and is home 28 seconds after Wes moved |
| walks out through the door | sets out in the second Wes is through it, and is home 23 seconds later |
| goes through the door by one `move`, which nobody inside hears | hears `way-cleared`, sets out one second later, is home 27 seconds after |

- **Several places behind one person.** With a model that wants all eight places it knows of, Felix tries each once and then stays.
- **Two people face to face.** Wes wants to the back of the room and Felix out of it. Felix is stopped once, Wes gets past, and Felix leaves.

**What it does not show.**
- **That the loop comes back without the rule about my own failed walk.** The eight places and the two people were also run with the first prototype's rule, and nothing looped there either: Felix stood wedged in a crowd and did not move at all. The rule follows from reading the code. T-1b has to build a room where the old rule loops, and show it.
- Things, full places and walks up to a person. The prototype leaves them out. T-4, T-10 and T-11 have to show them.

### 3.2 What this rule costs

- A push of less than a stride that does open the way is not noticed until somebody moves.
- A full place whose guest leaves by another door stays "full" to somebody who waits at this one. They see nobody come out, so they cannot know. Leaving the place ends the entry.
- **Two rooms.** Somebody barred at a door here, who then goes to a second place through another room and is barred there, has forgotten the first when they changed rooms. They may walk back and find out again. Each round is a real walk with new things to see, not a try every four seconds, but it can repeat while both stand still.
- An entry that names nobody can end by the walker's own failed walk. Somebody who is carried a stride or more each time between two walls tries both in turn. Each try is a real walk of more than a stride.
- If the person in the way keeps shifting by more than 50 mm of their own will, each shift costs a try.

## 4. Who does what with it

| Who | What they do |
| --- | --- |
| `drive` | A barred place is not among the places it can walk to, and a barred person is not one to walk up to. It does the next thing it wants, or stays. It is still tired or hungry, and every record says so. |
| `rule`, `motivated` | Unchanged. They have the entry like everybody and do not read it. Their retries stay slow. |
| language-model people | They read the sentence on their page as long as it is true. It gives no advice, and every walk stays on offer. Their memory of the walk names who was in the way, taken from the entry and not from `walk-ended`: that fact is heard by everybody and stays as it is. |
| a player, 2D and 3D | The client shows the same sentence when the walk ends. It decides nothing. Today it only sees the walk stop. |
| an outside agent | The same sentence in its view. |

**`drive` skipping a barred way is its own policy**, not a rule of the world. It is declared with the others in `MODULE_SPEC` §5.1:

> **A barred way** (#1043). A `walk-to` leaves out a place, and an `approach` a person, that the Person's own `barred` lists. The next entry, or the next want, has its turn. When the entry ends, the way is tried again like any other.

**Walking up to a person is in**, because it is the same walk, stalls in the same way and loops in the same way. It needs the second arm of `destination` and one line in `drive`.

**Why this is not a patch (§23.2).** The world removes no option from anybody and drops no request: a `walk-to` along a barred way is still accepted. The world states one more thing that the person could see for themselves, and each model weighs it.

## 5. Cost

- **Saves.** Every older save of a world with `movement` is refused once. A save holds the whole declaration of each system, so naming the new component is already enough. The version goes to the next one as well, so that the message names the cause (#1203 and #1130 raise it too; whoever leads the window sets the order). `turned-away` and walks to people are in from the start, so that this happens once.
- **Committed saves.** `visitor-in-flats` (both worlds) holds `movement` and is recorded again by the steps in its `SOURCE.md`. `before-own-will` holds only `presence` and `governance`: it is not touched and its test stays as it is.
- **Together with others.** This lands in the one save window, with #1066 and the other changes that refuse older saves, so that there is one break. Never between the arms of a study.
- **Paid runs.** The sentence changes text that a language model reads. It lands after the paid comparisons (33b). Those in progress use a pinned copy of the program.
- **Size.** About 200 lines in `movement`, ten in `drive`, one answer in `bodies`, one sentence with its translation, and one line of text in each client.

## 6. What it does not do

- **Nobody gets out sooner.** Felix stands behind Wes until Wes moves. Why Wes does not step aside belongs to #943.
- **Asking "may I get past?"** or walking up to somebody to move them is an act of its own and needs its own design. `shove` exists, but not against somebody who sits, and no model uses it.

**Options not taken.** `recollection`: its rows are kept for weeks, and this is true for minutes; also no world may list it yet. A pause before the next try, or a largest number of tries: a number we would choose, which §23 calls a patch. A memory inside `drive`: it would be lost when a run is resumed, and no other model would have it.

## 7. Acceptance

| Id | Test | Must catch |
| --- | --- | --- |
| T-1 | **Written first, fails on main:** one person on `drive`, shut in by another who stays, sets out once for each place they want to go to, and then does their next act, which the test names | the entry is not kept, or not read |
| T-1b | The same with two places behind one person, for an hour: two tries. Two doors with a person at each: two tries. Two people who want past each other: a fixed number of tries. Also: the other person is pushed 200 mm and then shifts 1 mm by a `move` of their own: no new try. The other person is pushed 200 mm to and fro seven times: no new try | Two rules, each taken out on its own: "my own failed walk ends no entry" and "a push does not count as an act". Each time at least one of the rooms must loop. If no room can be made to loop without one of them, that rule has no evidence: this is reported and decided before the merge, and the rule is not kept silently. Also caught: the straight distance replaced by the sum of the pushes |
| T-2 | The other person leaves, in five ways: steps aside by `move`, walks out through the door, goes through the door by one `move`, walks to the other end of the room, sets out for the far end and is stopped for good after three metres. Each time the walker sets out again within two seconds and arrives | the entry never ends; nothing makes the walker think |
| T-3 | A wall and nobody in the way, and people walk about: no new try. The walker is moved a stride away: one new try. A walk towards a second place fails at a wall after carrying the walker five metres: the first place is tried once more, from there | "anything in the room"; an entry without a name that never ends |
| T-4 | A carton in the way: one try. Then, each on its own: somebody pushes it aside, somebody picks it up, the walker picks it up, somebody uses it up. The walker sets out again | things are left out, or their entry never ends |
| T-4b | A walk stopped by a person, then by a wall, then given up: the person is named. A passer-by who has gone on is not. All have gone on: no entry | the last stop is taken for the cause |
| T-5 | Stopped and resumed at any second in between, the run is the same | the entry, or the list in `walking`, is not saved |
| T-6 | Only the walker is told; a stranger in the way is not named; `way-cleared` is heard by the walker alone, and once when eight ways open in one second | disclosure to others; a name nobody gave |
| T-7 | A person driven by `rule` or `motivated` does the same acts at the same instants as before. The only new facts are `way-cleared` | their choice changed |
| T-8 | The language-model page shows one sentence while it is true and none after, with five barred ways too | a sentence that stays; one sentence each |
| T-9 | The two days of §1, seeds 1, 7 and 42: seeds 7 and 42 as before, seed 1 without the loop | |
| T-10 | Walking up to a person who is shut in: one try. They move: a new one | walks to people left out |
| T-11 | A full place: one try at its door. Somebody comes out: a new one | `turned-away` left out |
| T-12 | One way more than `entries` drops the oldest; a walk stopped by one person more than `causes` names `causes` | no bound |
| T-GEN | §9, point 5 | a number or a name written into the code |

## 8. The operator's answers, 2026-12-29 (item 33)

1. **Q-WB-1 (33a):** yes. The walker knows who is in the way until that person moves. Older saves are refused once, in the one save window.
2. **Q-WB-2 (33b):** yes. Language models and players read it in plain words, merged after all paid comparisons.
3. **Q-WB-3 (33c):** yes. Doing something else or staying is enough for now; "may I get past?" becomes a design of its own.

## 9. Generic: the condition of the approval, point by point

| | |
| --- | --- |
| 1. Names | none. Whoever is in the way is named from what the walker knows; people and places in this text are examples from one run |
| 2. Numbers | the four of §2.1. The stride is the walker's gait |
| 3. Kinds | a cause is a person, a thing or a full place. Where a thing lies is asked of the pack that owns it, so a new pack with things answers without an edit in `movement` |
| 4. Data | no world file changes |
| 5. Proof | T-GEN: a made-up world with other names, one room with two doors, a person who walks 700 mm a second and `barred: { entries: 2, causes: 1, named_places: 1, shift_mm: 120 }`. A shift of 100 mm opens nothing and one of 130 mm does; the third way drops the first; the sentence names one place and counts the rest |
| 6. No abstraction | no general record of failed acts: only a walk has this fault today |
| 7. Changed by the condition | 32, 8, 3 and 50 mm were fixed in the draft and are parameters now. `movement-configured` therefore carries them, in the same save break |

## 10. Found while building

- **A shove counts as an act of the person shoved.** `arrived` names a second participant when somebody is moved aside, not when they are shoved; adding it
  there makes `bodies` say that they gave way, and `sleep` reads it too. A shove is deliberate and half a metre long, and no model uses it, so the way counts as open after it: one try more.
- **An entry is for one destination as it was asked for.** Somebody may walk to a spot in a place, and that spot may be shut while the place is not. So `drive`, which walks to whole
  places, leaves out a place only when the walk to the place as a whole failed.
- **Two people who meet in a corridor get past each other.** T-1b's third room has a third person between them who sits.
- **`named_places` is read by nobody yet.** It is part of the file now because the settings are part of the save, and there is to be one break. 33b reads it.
- **Who hears `way-cleared` when the walker is moved.** Nobody: whoever is pushed a stride away hears of that themself.
- **Own or not own** is told by `arrived`: another participant means somebody else did it, a process as its cause means a stride of their walk, and anything else is their own act.
- **A full room can shut somebody in (#1276).** In a rule-driven town one person set out for the store 668 times in an hour from one
  spot in a closed café; 667 walks ended `stalled`. The room is rebuilt in `systems/bodies/tests/way_barred.rs`: with this PR
  he tries once in 600 seconds. The seven round him cannot step aside within the bounds of `ARC-330`; that stays as it is here.
