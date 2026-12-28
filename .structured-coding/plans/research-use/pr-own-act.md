# PR design: a person is told which facts came of their own request (OA)

**Lifecycle:** `DRAFT`, **PARKED** (2026-12-27). Not frozen; nothing here may be implemented, and it is not put to the
operator now.

> **Something smaller comes first.** The gain most looked for, the reason beside "I handed Bread to Bob.", needs no contract:
> with `keep_reasons` the Controller already keeps a row for each fact the world accepted for its own request. That repair
> (`[#1004]`, a note in `ARC-402`) changes two functions of the Controller. What this design adds on top is small (§6): the
> count "N mine" of a day, the rule that one's own line is no proof, and both also for acts by a rule or a player and for a
> memory rebuilt from the stream. **Take it up when a second reader needs to know whose request a fact came of**, for example
> a person's memory kept by the world (`ARC-405`).

**Requested by:** the coordinator, 2026-12-27, on issue #940.
**Audit base:** `origin/main @ eaeb8ba07`; #941's change (one act is one memory line) is open and is cited as `[#992]`.
**Changed after a review, 2026-12-27:** the field's name and its text (§3), asked for in `join` (§5), one more kind (§2).
**Binding:** `CORE_CONCEPTS.md` INV-13; `ARC-43` (one audience rule), `ARC-89` (sealed blocks), `ARC-396` (wordings);
`server/PROTOCOL.md` §§5.2, 5.8.
**Proposed record:** `ARC-418`.

## 1. Outcome

A person who hands bread to Bob remembers "I handed Bread to Bob.", but the memory marks the line as somebody else's act.
The same holds for picking something up, putting it down and paying. A perceived fact names the action that caused it, never
who asked for that action, so no reader can know.

With this design the world tells each person, and nobody else, which facts came of their own request. That is not the same as
"I did this", nor as "the model chose this" (§3). The fact, its words, the
save and what other people are told stay as they are.

**Not in scope:** telling anybody who acted when it was not themselves; wordings of history; a mark for effects further down
the chain (§3, rule 2).

## 2. Audit

| Fact | Source |
| --- | --- |
| `mine` of a fact without a renderer of its own is "I am its only subject". `items-transferred` and `money-transferred` are about both sides, so they are never mine | `memory/render/__init__.py` `only_me`; `systems/inventory/src/admit.rs`, `systems/economy/src/money.rs` |
| The actor cannot be inferred from who pays or gives. When a seller accepts an offer, the seller acts and the buyer pays | `systems/economy/src/haggle.rs`, `AcceptProposal` |
| An `EventEnvelope` has no actor: `caused_by` and `Provenance` hold an `ActionId` only | `contracts/src/event.rs` |
| The server knows the actor when it dispatches, and already refuses a request for anybody but the connection's own person | `server/src/runtime.rs` `submit_at` |
| **The save's journal keeps the actor.** Each request is a `Dispatch` entry with the whole `ActionIntent`, in the same revision as the facts it recorded. Sealed blocks keep the journal beside the facts | `persistence/src/input.rs`, `block.rs` |
| A backfill reads the facts alone (`facts_after`). `revisions_after` already streams each revision's journal row together with its facts, one block in memory at a time | `tools/cli/src/history.rs`, `persistence/src/backend.rs` |
| A fact a System deferred keeps `caused_by: action` and is recorded later, in another revision | `kernel/src/system.rs` `Deferral` |
| The fact digest of the memory home leaves out `wording` only | `memory/ingest.py` `digest` |
| The Python wire models refuse a field they do not know | `sdk/python/src/mineworld_sdk/wire/contract.py` `WireModel` |

**Measured** on the 16 stored v23 saves (45,214 requests, 65,421 facts, two sealed blocks among them):

- 49,270 facts were caused by an action. The journal names the actor of every one, always in the fact's own revision.
- 891 marks would change, in three kinds: 505 `items-transferred`, 385 `money-transferred` and 1 `ballot-opened` ("I
  proposed it." is said to somebody who is not its subject). 385 of each of the first two belong to purchases, whose copies
  `[#992]` no longer shows. **120 handings-over, pickings-up and puttings-down remain: these are what a person would see
  treated differently.**
- 422 times one person's step moved another, so that the other's `arrived` was caused by the first one's action. The action's
  actor is therefore not always whom a fact is about (§3, rules 5 and 6). Asking that the observer be a subject of the fact
  does not help: what I say (10,285 times) does not have me as a subject, and Bob's `arrived` has me as a participant.

## 3. Decision

1. **The field.** `PerceivedEvent` gains `from_my_request: true`, beside `wording`. **It says whose request caused the fact,
   not who did what the fact tells**, and it is named for that. This sentence stands in the contract's text, in
   `PROTOCOL.md` and in the SDK's field text. It is absent, never `false`, when it does not hold, so every other fact keeps
   its bytes.
2. **When it holds.** The observer is the actor of the request, `caused_by` is that request's action, and the fact was
   recorded while the request was being answered. A fact caused by another fact, a process or a schedule never has it, nor
   has one deferred to a later moment. The live path and history can both check exactly this, so they agree.
3. **Who is told.** Only the actor, and only about facts the audience rule already gives them. Nobody learns that somebody
   else acted, and an actor who does not perceive a fact learns nothing new. The act belongs to the Person: a model, a rule
   and a player who takes the person over later are told the same. **So the field never says that a model chose something**,
   and no experiment may count it as a decision; the decision log says that.
4. **It is presentation.** Like a wording, it is in no fact, payload, digest or save. The memory home's `digest` leaves it out
   too; otherwise two people of one home who perceive one fact would hold conflicting facts.
5. **Who reads it.** The language-model Controller's `generic` renderer for a kind nobody has a renderer for, and nothing else:
   `mine = from_my_request or I am the only subject`. Renderers that know whose act a kind is (`arrived`, `spoke`, `sold`,
   `conversation-ended` and others) are unchanged. Without this rule "Bob arrived" would become my act when I made him step
   aside.
6. **An unreadable payload is never my act by this field.** `fallback`, which stands in when a kind's own renderer cannot
   decode the payload, asks `only me` alone, as today: the kind may be one of those the rule above protects.
7. **In-server Controllers** (rule, `motivated`) are not given it: they get an `Observation` and none of them reads facts from
   it. A System's own code gets nothing new either. It is no privilege of the others: whoever submits a request holds its
   answer, which lists the facts.

**Where it is computed.** `wire_fact` is the one function that writes a fact for an observer. It is given the request's actor:

```text
live, server     submit_at keeps the actor while it hands the request's facts on
live, lockstep   the run's dispatch does the same (Hearing::record)
history          the save is read with revisions_after instead of facts_after, so each fact comes with its journal entry
```

History is shared by the server's backfill, the lockstep catch-up and `mineworld perceived`. The entry is decoded only for a
fact the person perceives and an action caused. No table, index or save format changes.

## 4. What each case reads

| Case | Told `from_my_request` | Mark of the memory line |
| --- | --- | --- |
| I hand bread to Bob | me | mine (today: another's). For Bob it stays another's |
| I put down or pick up something | me | mine (today: another's) |
| I buy bread | me, on sale, payment and handing-over | the sale is mine as today. "I was handed Bread." is mine too: I caused it |
| Somebody accepts my offer | the one who accepted | their payment and handing-over become theirs. My "I paid $2.00." stays not mine; my "I bought …" stays mine, as today |
| My pay is docked for lateness by the rule | nobody: the deduction follows from another fact | not mine, as today |
| My manager docks my pay (`penalize`) | nobody who hears it: the manager is the actor, but only the employee and the employer hear the fact | not mine, as today. The manager has no such line, as today |
| I propose a ballot | me | "Ballot 1 is open … I proposed it." becomes mine (today: another's) |
| My step moves Bob aside | me, on "Bob arrived" | not mine, as today, whether its payload can be read or not |
| Wages, needs, weather, genesis | nobody | as today |

## 5. Old saves, hosted people, old clients

- **Old saves work and are not refused.** Every save of format 4 has the journal. The change adds no byte to a save.
- **A hosted seat's backfill carries the field**, also for facts from before this change. It stays unworded (`ARC-396`), so the
  line may still be plain, but whose act it was is right.
- **A world without a save** has no history; the live path alone applies.
- **A memory home written before keeps its marks.** Marks are made when a fact is taken in. A home rebuilt from the stream gets
  the new ones.
- **A damaged journal frame now also ends a backfill,** with the error a damaged facts frame has today. The probe of an
  earlier failure must read the journal as well, or it would report a save healthy that a backfill cannot read.
- **It is asked for in `join`,** by `acts: true`. A server never sends the field to a connection that did not ask, neither in
  `perceived` nor in `observation.events`. Without this an older Python SDK, which refuses a field it does not know, would
  join well and stop at its person's first act. The protocol version stays at 2.

  | SDK | Server | What happens |
  | --- | --- | --- |
  | older | newer | nothing changes: it did not ask |
  | newer | older | the older server refuses the unknown field of the `join` (`malformed_frame`, before the person is seated). The SDK joins again without it, and memory marks as today |
  | newer | newer | the field is sent |

  In a lockstep run the Controller asks in its answer to `hello`, the `ready` frame. `PROTOCOL.md` gains a row.

## 6. What people run by a language model read differently

No sentence changes. For the acts in §4:

1. The day's summary counts them among "N mine", and no longer picks one as the last thing somebody else did.
2. A person can no longer quote the line as proof of what somebody told them. A quote of one's own line must be traced to
   what it rested on, as for buying today.

The reason beside such a line does not depend on this design (`[#1004]`). This changes prompts, so runs before and after are
not comparable. It lands between experiments, never between two arms.

## 7. Alternatives

| Alternative | Why not |
| --- | --- |
| Store the actor in `Provenance` | New save format, so older saves are refused; everybody in the audience would be told who acted |
| The owning pack says it in the wording | A pack does not know either: a payment's payload is payer, payee and amount |
| Use the rows the Controller keeps for reasons (`ARC-402`) | **Enough for the reason, and done first** (`[#1004]`). Not for the rest: rows exist only with `keep_reasons` on and only for acts this model chose, nothing by a rule or a player |
| The SDK works it out: every answer lists its facts, every fact names its action | Right for live requests of this process, though facts can arrive before the answer, so a mark is set afterwards. After a restart only if the ids were stored, and a process killed in between loses one. Never for a backfill, a memory rebuilt from the stream, or what a stand-in or a player did for the person |
| Small renderers for the two kinds, by payer and giver | Wrong for an accepted offer, and a list of kinds that other packs are not in |
| Leave it | 120 lines in 16 runs. **The choice for now**, with the reason beside a gift repaired without it |

## 8. Plan and acceptance: one PR

1. `contracts`: the field, absent when not set, with its text. Test: a fact without it has the bytes it had.
   `join` and `ready`: `acts`. Test: a connection that did not ask gets the bytes it gets today, also after its own act.
2. Server and lockstep, live. Test through the real protocol: a gives bread to b; a is told `from_my_request`, b and a
   bystander are not. The same for an accepted offer, a dock of pay, and a deferred fact.
3. History by `revisions_after`. Test: for each person, the live stream and the backfill agree on `from_my_request` for
   every fact, on a save with a sealed block and one with none, and on a stored save written before the change. A backfill
   of the largest stored save takes at most half as long again and still holds one block at a time.
4. Python SDK, `digest`, `generic`. Tests: two people of one home take in one fact with and without the field; a live fact
   delivered again by the backfill is a re-delivery; "Bob arrived", caused by my step, **carries the
   field at the wire** and is not mine in memory, with a payload that can be read and with one that cannot; my own ballot is
   mine. A newer SDK joins a server that does not know `acts`.
5. `PROTOCOL.md` §5.2 and its table; `ARC-418`.

Planted faults, each of which must be caught: the field sent to everybody; the check of `caused_by` left out; the digest
including the field; the payer taken for the actor; `fallback` reading the field; the field sent unasked.

## 9. What the operator would be asked, once a second reader needs it

Not asked now. The question then is: **should the world tell each person "this came of your own request", and tell nobody
else?** The answer needs these facts beside it:

1. The reason beside a gift does not depend on it.
2. It is a permanent field of the public contract. It says "my request caused this", not "I did this" and not "the model chose
   this".
3. Outside agents with an older SDK keep working, because it is sent only to those who ask.
4. What language-model people read changes: the counts of a day, which line ends its summary, and what may serve as proof. It
   lands between experiments.
5. The need today is about 120 lines in 16 runs.
