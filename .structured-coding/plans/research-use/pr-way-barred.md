# A walker knows who stands in the way (#1043)

## DRAFT. Not frozen; nothing here is implemented

**Audit base:** `origin/main @ 2e4d29800`. **Evidence date:** 2026-12-29. All figures are EXPLORATORY.
**Owner:** `movement`. **Closes when built:** #1043. **Not closed by it:** #943 (why people get shut in), #972 (cartons).
**Binding:** `ENGINEERING_RULES.md` §23; `ARC-75` (walks), `ARC-398` (premise P5), `ARC-396` (the owner words its facts), `ARC-405`.
**Decision record:** one new record, numbered when the design is frozen; `ARC-398` gets a dated note.

---

## 1. The problem

Somebody sets out, a person stands in the way, and after a few seconds the walk ends `stalled`. Nothing the walker perceives has changed: movement has removed their `walking` record, and `mineworld run` hands past facts to no in-process model. So `drive` chooses the same walk again. This breaks premise P5: an accepted act must change what the actor perceives.

**The case.** Market Town with `motivation`, everybody on `drive`, one cent in every purse, seed 1. On the second day at 16:59 Felix wants to leave the café. Wes stands in front of him and does not move. In the 41 minutes until the run ends, Felix sets out 614 times, once every 4 seconds. Every one of these walks was stopped by Wes. With seeds 7 and 42 nobody was stopped.

No model has a memory of failed walks to fall back on. `rule` also sets out again, only at its slower pace (#943). A language-model person remembers "got stuck on a walk", but not who was in the way.

## 2. What the walker perceives

When a walk ends `stalled` or `no-route` on the way, movement keeps one entry for the walker in a new component, `barred`:

```text
barred   on a Person, disclosed to that Person only
  { destination, stood, by, by_stood }   where I wanted to go; where I stood; who or what stopped me; where a person stood
```

- `by` is what presence's `stopped-short` already names: a person, a loose thing such as a carton, or nothing (a wall, or a walk that gave up after too many new routes).
- There is one entry for each destination. A new failure on the same way replaces the old entry.
- It is a record of what has just happened to the walker's body. It is not a belief and not a long memory.

**In plain words**, worded by movement: "I could not get to The Flats: Wes is in the way." A name is used only if the walker knows it; otherwise "somebody is in the way".

## 3. When it ends

| What stopped me | It ends when |
| --- | --- |
| a person | that person is no longer where they stood |
| a thing, or nothing that can be named | a person within one stride of me changes place |
| in both cases | I stand somewhere else myself |

A thing goes by the second row because `movement` does not know where things lie: `bodies` does, and it builds on `movement`, not the other way round. A carton beside me moves only when somebody beside me pushes it or picks it up.

Each of these is a fact the walker perceives, so it also makes a `drive` person think again. **There is no waiting time, no count and no limit.** "One stride" is the walker's own stride, which movement uses already.

**Why not "when anything in the room moves"**, as I first proposed: in a busy room something always moves, and the loop would come back.

**What the 614-try case shows.** A throwaway prototype of the entry, read by `drive`, ran on the same town. It covered the first row and the last row of the table. For the middle row it used the weaker first idea, which never came into play.

| Two days until 17:40 | Today: walks started by Felix | stalled | Prototype: walks started by Felix | stalled |
| --- | --- | --- | --- | --- |
| seed 1 | 619 | 614 | 5 | 1 |
| seed 7 | 5 | 0 | 5 | 0 |
| seed 42 | 4 | 0 | 4 | 0 |

**What it does not show:**
- That Felix sets out again once Wes moves. Wes never moved.
- The middle row. In these runs every walk was stopped by a person. T-3 below has to show it.
- If the person in the way keeps shifting a little, the walk is tried again each time. That is a real change each time, and it still costs a try.

## 4. Who does what with it

| Who | What they do |
| --- | --- |
| `drive` | A barred way is not among the places it can walk to. It does the next thing it wants, or stays. It is still tired or hungry, and every record says so. |
| `rule`, `motivated` | Unchanged. They have the entry like everybody and do not read it. Their retries stay slow. |
| language-model people | They read the sentence on their page as long as it is true, and their memory line names who was in the way. It says what is; it gives no advice. Every walk stays on offer. |
| a player, 2D and 3D | The client shows the same sentence when the walk ends. It decides nothing. Today it only sees the walk stop. |
| an outside agent | The same sentence in its view. |

**Why this is not a patch (§23.2).** The world removes no option from anybody and drops no request: a `walk-to` along a barred way is still accepted. The world states one more thing that the person could see for themselves, and each model weighs it.

## 5. Cost

- **Saves.** `movement` gets a new component, so its version rises from 5 to 6 and every older save is refused once, by name. Merge it together with the next change that does this (#1010 is one), and never between the arms of a study.
- **Paid runs.** The sentence changes text that a language model reads. It lands after the last paid run that is planned now.
- **Size.** About 100 lines in `movement`, ten in `drive`, one sentence with its translation, and one line of text in each client.

## 6. What it does not do

- **Nobody gets out sooner.** In the prototype Felix stands behind Wes until the run ends. Why Wes does not step aside belongs to #943.
- **Asking "may I get past?"** or walking up to somebody to move them is an act of its own and needs its own design. `shove` exists, but not against somebody who sits, and no model uses it.
- A walk that ends `turned-away` at a full place may have the same gap. I have not looked at it.

**Options not taken.** `recollection`: its rows are kept for weeks, and this is true for minutes; also no world may list it yet. A pause before the next try, or a largest number of tries: a number we would choose, which §23 calls a patch. A memory inside `drive`: it would be lost when a run is resumed, and no other model would have it.

## 7. Acceptance

| Id | Test | Must catch |
| --- | --- | --- |
| T-1 | **Written first, fails on main:** one person on `drive`, shut in by another who stays, sets out once for each place they want to go to | the entry is not kept, or not read |
| T-2 | The other person steps away: the walker sets out again at once, and arrives | the entry never ends |
| T-3 | No person is in the way, and people walk about farther away than one stride: no new try. One of them passes within a stride: one new try | "anything in the room" |
| T-4 | A carton in the way: one try. Somebody beside the walker pushes it aside: the walker sets out again | things are left out, or their entry never ends |
| T-5 | Stopped and resumed at any second in between, the run is the same | the entry is not saved |
| T-6 | Only the walker is told; a stranger in the way is not named | disclosure to others; a name nobody gave |
| T-7 | A person driven by `rule` or `motivated` has the same history as before | their choice changed |
| T-8 | The language-model page shows the sentence while it is true and not after | a sentence that stays |
| T-9 | The two days of §3, seeds 1, 7 and 42: seeds 7 and 42 as before, seed 1 without the loop | |

## 8. For the operator

Three questions, each open:

1. **Q-WB-1.** When somebody cannot get past another person, should they know who is in the way until that person moves? *Effect:* 614 useless tries become one. *Cost:* older saves are refused once.
2. **Q-WB-2.** Should language-model people and players read this in plain words too? *Effect:* everybody learns why they are stuck. *Cost:* it changes what the models read, so it waits until the last paid run is done.
3. **Q-WB-3.** Is it enough for now that somebody shut in does something else or stays, while "may I get past?" becomes a design of its own? *Effect:* this one stays small. *Cost:* until then somebody can stand shut in for a long time, as Felix does.
