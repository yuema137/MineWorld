# The MineWorld client protocol, revision 2

**Audience:** coding agents writing a client, a controller, or another server. This is a
specification, not an introduction; `server/README.md` is the short human orientation.
**Authority:** [`docs/NETWORKING.md`](../docs/NETWORKING.md) decides the model; this document
specifies the frames that implement it. Where the two disagree, `NETWORKING.md` governs and this
document is the defect.
**Implemented by:** `server/src/protocol.rs` and `server/src/protocol/` (the frames),
`server/src/admission.rs` (the invite, the nickname and the resume secret), `server/src/seats.rs` (who
drives each seat, §4.2), `server/src/hosted.rs` (in-server controllers), `server/src/session.rs` (the
sequence), `server/src/app.rs` (the routes). The Rust types are authoritative over the JSON examples here, in the
sense `docs/ARCHITECTURE.md` §13 states. One example of every frame, as the Rust types write it, is
kept in `server/tests/frames/` and checked by `server/tests/frames.rs`; a client in another language
tests its codec against those files.
**Design:** `.structured-coding/plans/mvp0/step-12-server.md` §5 (the revision as specified whole) and
`docs/DECISIONS.md` `ARC-41` (how it is implemented incrementally, and why the wire stays JSON).

---

**Revision 2 arrives in steps.** It is specified whole here and lands over the pull requests of step
S11; a frame or field marked "from S11-x" may be absent before that pull request, and never means
something else (§10, the landing table).

## 1. Transports and routes

```text
GET /health   HTTP    liveness of the process. Answered by the transport, never by the world.
GET /status   HTTP    what the world is (§5.7). Answered by the world itself. Public.
GET /ws       HTTP    upgrade to the live connection.
/admin/…      HTTP    the admin surface (§11): sessions, seats, kick, release, the host clock. Exists
                      only when the server was started with an admin token; otherwise every /admin
                      path answers 404. Bearer token, never the invite.
```

Frames on the WebSocket are **JSON text** (`ARC-41`). A binary frame is refused. Ping and pong are the
transport's own business and carry no protocol meaning.

One server binary serves localhost, a LAN and a cloud container with no semantic difference
(`NETWORKING.md` §§1, 8). The address is configuration. Every connection authenticates the same way on
every one of them, loopback included: there is no unauthenticated mode (§4.1).

On a LAN the connection is plain `ws://`, so the invite crosses the network in clear. TLS is provided by
a gateway or a tunnel in front of the server (`NETWORKING.md` §7), never inside it.

## 2. What a client may say, and what it may never say

A client may send exactly three kinds of frame:

```json
{ "t": "join", "protocol": 2, "invite": "3f9c0a…", "nickname": "Yue", "seat": "visitor",
  "resume": null, "take_over": false, "perceived": { "since": "1873" } }
{ "t": "submit", "token": "c1", "request": { … an ActionRequest (§6) … } }
{ "t": "leave" }
```

| Frame | Fields | Rules |
| --- | --- | --- |
| `join` | `protocol` (integer), `invite` (string), `nickname` (string), `seat` (entity key, required), `resume` (string or `null`, optional, default `null`), `take_over` (boolean, optional, default `false`), `perceived` (object, optional; from S11-C, §5.8) | Valid only before a seat is granted; a second `join` on a seated connection is `already_joined`. An absent `protocol` is read as `1`, so a revision-1 join is answered `protocol_mismatch` rather than `malformed_frame`. An absent `invite` or `nickname` is read as the empty string and answered by §4.1's checks. `resume` re-takes a seat this player's dropped connection held (§4.2); `take_over: true` takes a seat another connection holds (§4.2). `perceived`, when present, is `{ "since": <EventId string> \| null }`: `since` is required inside it and any other field inside it is `malformed_frame`. Without `perceived` the connection is never sent a `perceived` frame. |
| `submit` | `token`, `request` | Unchanged from revision 1. Before a seat is granted: `not_joined`. |
| `leave` | — | Releases the seat at once — no hold (§4.2) — and ends the connection: the server answers `closing { reason: "left" }` and closes. Before a seat is granted it is answered the same way — nothing is released, and a client that asks to go is let go. |

There is no fourth. In particular there is no frame that sets a value, names an observer, widens a
scope, or states a fact about the world. `"my money is now 5000"` is not a frame this protocol has, and
a server answers it:

```json
{ "t": "refused", "code": "unknown_frame",
  "detail": "this protocol has no frame of kind \"set_state\"; a client may only join, submit or leave" }
```

That is `NETWORKING.md` §2 as mechanism: the authority model is not a check applied to a rich message
vocabulary, it is the absence of the vocabulary.

**Unknown fields are refused.** Field order is free, but a known frame carrying a field this revision
does not define is `malformed_frame`. A typo is loud, and a `join` that tries to name an `observer` is
not silently ignored but refused.

## 3. Identity: seats, observers, and why a client names neither

```text
seat       a name a world offers. The authoring key of the entity the seat belongs to.
observer   the EntityId the server resolved that seat to, and the only perspective this
           connection ever receives.
session    which connection this is, for the admin surface. Not a credential.
```

A client names a **seat**; the server answers with the **observer**. No frame carries an observer
id, and a connection holds one seat for its whole life — a second `join` is refused
`already_joined`. This is `INV-13` as construction rather than as a check: perception cannot be
widened by asking, because nothing in the protocol asks for perception.

A seat is driven by **at most one controller at any instant**: one connection, or one in-server
controller, or nobody (§4.2). Who drives a seat is host state, never world state: no binding change is
journaled, states a fact, or moves the world's revision (`docs/DECISIONS.md` `ARC-40`).

`GET /status` lists the seats a world offers. A seat the roster does not contain is refused
`unknown_seat`.

A submitted request whose `actor` is not this connection's observer is refused
`actor_not_observer`. `ActionRequest.actor` is a field a client writes, so without this a client
could ask the world to act as somebody else.

## 4. The sequence

```text
client                                          server
  │  GET /ws  (upgrade)                            │
  │ ─────────────────────────────────────────────► │
  │  { "t": "join", "protocol": 2, "invite": …,    │
  │    "nickname": …, "seat": "visitor" }          │
  │ ─────────────────────────────────────────────► │   §4.1's checks
  │            { "t": "welcome", … }               │   observer assigned; the stream starts
  │ ◄───────────────────────────────────────────── │
  │            { "t": "observation", … }           │   repeatedly, at the server's cadence
  │ ◄───────────────────────────────────────────── │
  │  { "t": "submit", "token": "c1", … }           │
  │ ─────────────────────────────────────────────► │
  │            { "t": "result", … }                │   one answer per submitted request
  │ ◄───────────────────────────────────────────── │
  │  { "t": "leave" }                              │
  │ ─────────────────────────────────────────────► │
  │            { "t": "closing", "reason": "left" } │   then the server closes the socket
  │ ◄───────────────────────────────────────────── │
```

Before a successful `join`, a `submit` is refused `not_joined` and no observation is sent.

### 4.1 Joining: the checks, in order

A `join` is answered by these checks, in this order. The first that fails decides the answer.

```text
1  protocol   not 2            refused protocol_mismatch, closing {protocol_mismatch}, closed
2  invite     wrong or absent  after a fixed delay of 500 ms from the frame's arrival:
              (the invite or   refused unauthorized, closing {unauthorized}, closed
              a seat grant)
3  nickname   not a nickname   refused invalid_nickname; the connection stays, and may join again
4  seat       the roster's     refused unknown_seat / seat_not_in_world, as in revision 1; the
                               connection stays
4a grant      a seat the       from S27-a, only when check 2 admitted a seat grant: refused
              credential       not_granted; nothing is granted, the connection stays, and may
              names            join again (with a seat the grant names)
5  perceived  a cursor this    from S11-C, only when the join carries perceived (§5.8): refused
              world can serve, cursor_unavailable; nothing is granted, the connection stays, and
              from a history   may join again. Before control, so that a refused cursor never
              that opens       displaces or resumes anybody. A history that opens but fails part-way
                               is found only after the welcome (§5.8)
6  control    §4.2's rules     refused invalid_resume / seat_occupied / not_granted; the
                               connection stays, and may join again
   all pass                    welcome, then (§5.8) the perceived backfill, sent as it is read, then the
                               observation stream; a backfill that cannot be read to the end, or that the
                               client stops reading, ends lagged (§5.5)
```

The protocol is checked first, so a client of another revision is told that rather than that its
credential is wrong; the invite is checked before anything that consults the world, so a connection
without it learns nothing about seats.

**The invite.** One per server process, given by its operator (`mineworld server --invite TOKEN`, or
the environment variable `MINEWORLD_INVITE`) or, when neither is given, generated from the operating
system's random source and printed once when the server starts, as a ready join line:

```text
[mineworld] invite <token> — join with: <address> seat=<seat> invite=<token>
```

A launcher may read the token after `invite ` on the line that begins `[mineworld] invite`. A supplied
invite is never printed; the server prints `[mineworld] join with: <address> seat=<seat> invite=<the
invite you gave>` instead. The invite is compared in constant time, appears in no save, World Pack,
observation, fact, `/status` answer or log line other than that one startup line, and a connection gets
one guess: a wrong invite ends it. A generated invite is 32 lowercase hexadecimal characters; one an
operator gives is 8 to 128 printable ASCII characters without whitespace.

**Seat grants** (from S27-a, `docs/DECISIONS.md` `ARC-97`). A host may also issue narrower
credentials: `mineworld server WORLD --grant visitor --grant wanderer+carol --grant alice:take-over`.
Each `--grant SEATS[:take-over]` names one seat, or several joined by `+`, and optionally the right to
take over a seat another player holds. For each, the server generates a token from the operating
system's random source (32 lowercase hexadecimal characters) and prints it once, when it starts, as a
ready join line:

```text
[mineworld] grant <seats joined by +>[ take-over] <token> — join with: <address> seat=<first seat> invite=<token>
```

A launcher may read the token after the seats (and `take-over`, when present) on the line that begins
`[mineworld] grant`. A grant token is never given by an operator — not on the command line, where
process lists show it, and not in the environment — never printed again, never persisted, and appears
in no save, observation, fact, `/status` answer, admin answer or other log line; a restart makes new
ones. A `join` presents a grant token in the existing `invite` field: there is no new field and no new
frame. Check 2 admits the invite or any grant; a wrong token is one answer, `unauthorized`, whichever
kinds of credential exist. Check 4a then refuses, with `not_granted`, a seat the grant does not name,
and check 6 (§4.2 rule 4) refuses a takeover the grant does not carry. The invite admits every seat and
every takeover, as before. The invite, the admin token (§11.1) and every grant token are distinct; a
server whose credentials would collide refuses to start. Grants are host state (`ARC-40`): no grant,
join or refusal is journaled, states a fact or moves the world's revision. A grant is not an account and
not durable identity, and nothing in it says what kind of Controller presents it: a grant binds a person
with a 2D client exactly as it binds an agent.

**The nickname** labels the *player*, never the Person: the Person's name is world data
(`naming`'s `display-name`). It is 1 to 32 Unicode scalar values after trimming leading and trailing
whitespace, with no control character, and is kept trimmed. It is shown to the player's own connection
(`welcome.nickname`) and to the admin surface (`GET /admin/sessions`, §11) — and to nobody else: it is in
no observation, no `/status` answer, no fact, no log line and no save. Two players may share a nickname.

### 4.2 Seats: who drives a Person, holding a dropped seat, and taking one over

Every seat is in exactly one of four states, and the server is the only writer of them:

```text
free        nobody drives the Person; it stands
hosted      an in-server controller drives it (mineworld server --agent SEAT, --town)
connected   one connection drives it
held        its connection was welcomed and then dropped without `leave`; nobody drives it — not
            even its in-server controller — until the hold ends or the connection's `resume` comes back
```

A seat's **default** is `hosted` when the server runs an in-server controller for it, and `free`
otherwise. A seat returns to its default with a controller **built afresh** at that instant — never one
resumed from memory — so a controller handed a Person back does not answer what was said to whoever
drove it in between.

**Joining (check 6 of §4.1).** After the seat is found in the roster, a `join` is decided by the first of
these rules that applies:

```text
1  resume given      it must equal the seat's held secret, or the secret of the connection that
                     holds the seat now (a half-open socket the server has not yet seen drop):
                     granted, took_over "held"; that older connection, if still open, is sent
                     closing {superseded} and closed. Any other resume: refused invalid_resume.
2  free              granted, took_over "none"
3  hosted            granted, took_over "hosted": the in-server controller yields to a person, with
                     no flag — it is not a connection
4  connected / held  refused seat_occupied — unless take_over is true and the credential may take
                     over (the invite, or a grant that carries take-over): then granted, took_over
                     "connection"; the connection holding it, if live, is sent closing {taken_over}
                     and closed, and a held seat's secret stops working. take_over true with a
                     grant that does not carry take-over: refused not_granted, and nobody is
                     displaced
```

Rule 1 comes first whatever the credential, so a player resumes its own held seat with its `resume`
whether it joined with the invite or a grant; a hosted seat (rule 3) is joined without a flag, so a grant
that names a resident's seat may take that resident over from its in-server controller exactly as the
invite may. Any holder of the server's invite may take any seat with `take_over: true`, a held seat
included; a seat grant narrows that (§4.1, "Seat grants"; `NETWORKING.md` §9; `ARC-40`'s limitation,
amended by `ARC-97`). A seat is never driven by two controllers at once: the displaced connection is
unbound before the new one is welcomed.

**Leaving and dropping.** A connection that sends `leave` gives its seat back at once: the seat returns
to its default. A **welcomed** connection whose socket ends without `leave` leaves its seat **held** for the
server's hold (`welcome.hold_seconds`, wall seconds; `mineworld server --hold`, default 30; `0` means no
hold, and a dropped seat returns to its default at once). When the hold ends the seat returns to its
default. During a hold the world goes on — every other Person acts — and the held Person stands.
A held Person, like the Person of a connected player who stands still, can be moved aside by somebody passing
(`ARC-330`).

A connection granted a seat but **never welcomed** gives the seat back as `leave` does: it returns to its
default at once, and nothing is held, because no `resume` reached anybody. Never welcomed means the server
found the client gone before its `welcome` was written — its close, or the end of its socket, had already
arrived — or the `welcome` could not be written. No `closing` is sent to it. The server cannot know whether a
written `welcome` was read, so a client whose close crosses its `welcome` in flight is a dropped, welcomed
connection, and its seat is held. (Amended 2026-12-07 by operator ruling on #760: §4.2 was frozen in S11-B;
`.structured-coding/plans/mvp0/pr-760-prewelcome-release.md`.) The frozen text before the amendment, kept for
the record:

> held — its connection dropped without `leave`; nobody drives it — not even its in-server controller — until
> the hold ends or the connection's `resume` comes back
>
> A connection whose socket ends without `leave` leaves its seat **held** for the server's hold
> (`welcome.hold_seconds`, wall seconds; `mineworld server --hold`, default 30; `0` means no hold, and a dropped
> seat returns to its default at once).

**Resuming.** `welcome.resume` is a secret for this connection's binding. A client whose socket drops
may join the same seat presenting it, within the hold, and is welcomed `took_over: "held"`, as the same
observer, with a new `session` and a new `resume` (every welcome carries a fresh one; the old one is
dead). The stream restarts with a whole observation. After a server restart every hold and every secret
is gone (none is persisted): a client joins again with its invite, and finds the seat free or hosted.
The secret is sent only in its holder's own `welcome`; it is in no observation, no `/status` answer, no
fact, no save and no log line.

**In-server controllers.** A controller the server runs (`--agent SEAT`: the reactive rule controller;
`--town`: the paced one on every other seat) acts exactly as a connection does: it reads the observation
perception computed for its own Person, and every request it makes takes the session's path — the actor
check, a server-allocated `ActionId` and instant, the journal before the answer. It is not a client:
`/status`'s `clients` does not count it.

## 5. Frames the server sends

| Frame | When |
| --- | --- |
| `welcome` | once, after a granted `join` |
| `clock` | once right after `welcome`, before the first observation; then on every pause, resume and rescale (§5.9) |
| `observation` | the first frame of the stream; every `keyframe_every`-th frame and the first after a resume (from S11-C); any frame the server chooses |
| `delta` | from S11-C, if `DEP-15` ships deltas: any other frame of the stream (§5.3) |
| `perceived` | from S11-C, only to a connection whose `join` carried `perceived`: the reliable stream of the facts its observer learned (§5.8) |
| `result` | one per `submit` |
| `refused` | a frame was not accepted (§5.5) |
| `closing` | immediately before the server closes the socket (§5.6) |

### 5.1 `welcome`

```json
{ "t": "welcome", "protocol": 2, "seat": "visitor", "observer": "101", "nickname": "Yue",
  "session": "7", "resume": "5f0c2a9e8d7b6c5a4f3e2d1c0b9a8f7e", "hold_seconds": 30,
  "took_over": "hosted", "world": { … a WorldSummary, §5.7 … } }
```

- `observer` is the identity this connection sees the world as, a decimal string (§7).
- `nickname` is the nickname as accepted: trimmed.
- `session` is a `SessionId` as a decimal string: which connection this is, distinct from every other
  connection the process has had. It names this connection on the admin surface (S11-D) and nowhere
  else; it is not a credential.
- `resume` is a 128-bit secret as 32 lowercase hexadecimal characters, with which a client whose socket
  dropped may re-take its seat within `hold_seconds` (§4.2). A fresh one on every welcome. A client keeps
  it to itself: it is the only proof that a later connection is this player's.
- `hold_seconds` is how long this server holds a dropped connection's seat, in wall seconds (an integer;
  `0` means it holds none).
- `took_over` says whether control of the Person changed hands: `"none"` when the seat was free,
  `"hosted"` when an in-server controller was driving it, `"held"` when this join resumed a held seat,
  `"connection"` when this join took the seat from another connection with `take_over: true` (§4.2).
  It never says which controller kind or which player: a client may tell its player "you are now playing
  Alice, who was living on her own", and learns nothing about any other player.
- `world` is the same value `GET /status` returns (§5.7).

A client written before S11-B received `resume: null`, `hold_seconds: 0` and `took_over: "none"` on every
welcome, and seats were not exclusive then (§10).

### 5.2 `observation`

```json
{ "t": "observation", "seq": 12, "revision": 7, "acted_through": "41", "observation": { … } }
```

`revision` is the persisted revision of the world state this observation was computed from: the number
of the last input the world has committed to its save (`docs/DECISIONS.md` `ARC-25`). Monotonic, never
reused, durable before any frame names it. `null` for a world that is not persisted. Two clients whose
observations carry the same revision are looking at one committed state of one world — the fourth line
of `AC-15`'s evidence.

`observation` is `mineworld-contracts`' own `Observation`, serialized by the contract, with
`serde_json::Value` as its payload type. Every field of it is the perception system's answer for
**this** observer: two connected clients receive two different observations, computed separately, and
neither is a filtered copy of a world frame.

Each entry of `observation.affordances` is the contract's `Affordance`: `action_type`, `target`,
`available`, `unavailable_reason` and `requirement`, and — only on a **complete affordance** — a
`payload`: the complete request payload the offering system would accept, in the same JSON shape a
client would send inside `request.payload.payload` (§6). The field is **absent**, not `null`, on an
affordance without one. Several complete affordances may share an `action_type` and a `target` — one
per choice the system offers — and differ only in `payload`; a client keeps them apart by their
position in the list, never by looking one up by type and target (`docs/DECISIONS.md` `ARC-34`).

```json
{ "action_type": "ring", "target": null, "available": true, "unavailable_reason": null,
  "requirement": { "place": "any", "within_range": null, "requires_line_of_access": false,
                   "requires_target_available": false },
  "payload": { "bell": "low" } }
```

A component record's payload is its owning pack's, specified with that pack
(`docs/MODULE_SPEC.md`). Two records name places: `naming`'s `display-name` about the place the observer
stands in, `{ "name": …, "forms": { "zh_Hans": … } }`, and `naming`'s `door-names` about the same place,
the name over each doorway, `{ "leads_to": [ { "to": <PlaceId>, "name": …, "forms": { … } } ] }`; `forms`
is absent when the world's author wrote none, and a client only selects among the forms written, never
translating (`docs/DECISIONS.md` `ARC-363`, `ARC-70`). Both reach exactly the observers who see the place's
tags: its own record, and `passages`' `to_tags`.

`seq` counts frames on this connection, from 1. It exists because `Observation.at` is a `WorldTime`
in whole seconds, so several frames of a 10 Hz stream carry the same instant and could not otherwise
be ordered (`spike/FINDINGS.md` F7). A client should treat a lower `seq` as stale. A gap in `seq`
does not occur; frames dropped for a client that is not reading are dropped **before** they are
numbered.

**From S11-C** (absent before it):

- `observation.entities` is in ascending `EntityId` order.
- `observation.events` is the facts this observer learned since the previous frame on this connection,
  oldest first, each a `PerceivedEvent` (below). Which facts an observer learns is perception's
  judgement, made when each fact is recorded, against where people were at that moment
  (`docs/DECISIONS.md` `ARC-43`). **Best effort:** the facts waiting for a connection's next frame are
  bounded (256 by default); when more arrive the oldest are dropped and counted in
  `WorldSummary.events_dropped` (§5.7). Facts waiting for a frame that was dropped because the client was
  not reading are not lost with it: they ride on the next frame that is sent. No fact appears in two
  frames' `events` on one connection. The reliable form of the same facts is the `perceived` stream
  (§5.8). Before S11-C `events` is always empty.
- `acted_through` is the newest `ActionId` the server allocated to a request **submitted on this
  connection** whose dispatch had completed (with any result) before this observation was computed, or
  `null` before the first. It never decreases on a connection. A request refused before an identity
  was allocated (`actor_not_observer`, for example) never sets it. A new connection on a seat — a
  resume or a takeover — starts at `null`: it made none of its predecessor's requests. A client that
  predicts the effect of its own requests (a 3D body that walks before the server answers) reconciles
  with an observation only once `acted_through` reaches the request it predicted.

**A fact on the wire.** A `PerceivedEvent` is the contract's `EventEnvelope`, serialized by the
contract, with the payload record's inner `payload` replaced by the owning pack's payload read as JSON:

```json
{ "id": "1890", "at": 4100, "event_type": "spoke", "subjects": ["5"], "participants": ["5", "7"],
  "place": "3", "caused_by": { … }, "visibility": { "place": "3" }, "provenance": { … },
  "payload": { "event_type": "spoke", "schema_version": 1, "payload": { "utterance": "hello" } } }
```

The example abbreviates; the exact form of every field, including how a `PlaceId` and a `Causation`
are written, is the contract's, and `server/tests/frames/perceived.json` holds one as the Rust types
write it.

**A fact's, an offer's and a refusal's wording (FR-1, `docs/DECISIONS.md` `ARC-396`).** A `PerceivedEvent`, an
entry of `observation.affordances` and a `result` (§5.4) may carry a `wording`: the owning pack's one-line
sentence about that fact, offer or refusal **for this connection's observer**, with the entities and quantities it
mentions as typed references:

```json
"wording": { "text": "{0} deducted {1} from my pay for being {2} late for my shift on {3}.",
             "refs": [ { "entity": { "id": "48", "as": "organization" } },
                       { "amount": { "value": 165, "unit": "money" } },
                       { "duration": 1921 }, { "instant": 39600 } ],
             "rule": { "provision": "lateness-fines", "title": "Fines for lateness" } }
```

`text` is at most 280 bytes, one line; each `{n}` is replaced by the reader with `refs[n]`: an `entity` by the name
the observer has learned (or "someone", "somewhere", "an item" by `as`), a `kind` by the item catalogue's name, an
`amount` by its unit's disclosed format, an `instant` as a world time, a `duration` as a length of time. `rule` is
present when a rule produced the fact or refusal. The field is **absent**, not `null`, when the pack words nothing,
so an unworded fact is byte-identical to one sent before the field existed. A wording is presentation, never a fact:
it is computed when the fact is learned, for each observer separately, and a fact read back from history (the
`perceived` backfill of §5.8 and `mineworld perceived`) carries none, because the world as it was at that fact is not
at hand.

Every pack in this repository encodes its payloads as JSON, but that is each pack's convention, not a
contract (`DEP-5`). A payload whose bytes are not JSON is delivered with `payload.payload: null`, and the
server says so once per event type on its own output. A client names an `event_type` from `/status`'s
`states` (§5.7) and treats a type it does not know as "something happened", never as an error.

### 5.3 `delta` (from S11-C)

```json
{ "t": "delta", "seq": 13, "base": 12, "revision": 7, "acted_through": "41",
  "delta": { … an ObservationDelta … } }
```

`acted_through` means what it means on `observation` (§5.2), and is stated whole on every frame.

```json
{ "at": 4112,
  "self_location": { … a Location … },
  "entities": { "upsert": [ PerceivedEntity, … ], "remove": [ "9007199254740995" ] },
  "relations": [ Relation, … ],
  "affordances": [ Affordance, … ],
  "events": [ PerceivedEvent, … ] }
```

Applying a delta whose `base` is the `seq` of the observation the client holds yields the observation
of `seq`, field by field:

| Field | Present | Meaning |
| --- | --- | --- |
| `at` | always | replaces |
| `self_location` | only if changed | replaces; `null` means the observer now has no location |
| `entities.upsert` | only if non-empty | each replaces the entity with the same id, or is added; the result is re-sorted by id |
| `entities.remove` | only if non-empty | ids no longer perceived; removing an id not held is a client-side protocol error |
| `relations` | only if changed | replaces the whole list |
| `affordances` | only if changed | replaces the whole list, order preserved |
| `events` | always | replaces (events are a since-last-frame stream, never accumulated) |

`observer` never changes on a connection and is not in a delta. A delta whose `base` is not the `seq`
the client holds cannot occur on one WebSocket; a client that sees one drops the connection and resumes,
which yields a whole observation. A client must accept a whole `observation` at any time.

**Keyframes.** When deltas ship, the first frame of a connection is a whole `observation`; so is every
`keyframe_every`-th frame (`mineworld server --keyframe-every N`, default 50), the first frame after a
resume, and the first frame after a `perceived` backfill (§5.8). A delta is computed against the last
frame **this connection was sent**, so it is always against a frame the client received.

**Per `DEP-15`.** Whether deltas ship, and in which encoding, is decided by S11-C's measurement
(step-12 §9.3 CP-C1) under a rule frozen before measuring. The three outcomes are specified here so that
the decision changes no other part of this document:

```text
typed        the ObservationDelta above, in "delta"
json-patch   instead of "delta", "patch": an RFC 6902 JSON Patch array that turns the JSON of the
             observation of `base` into the JSON of the observation of `seq`:
             { "t": "delta", "seq": 13, "base": 12, "revision": 7, "acted_through": "41",
               "patch": [ { "op": "replace", "path": "/at", "value": 4113 }, … ] }
keyframes    no delta frame is sent; every frame is a whole observation
             only
```

`DEP-15` records which outcome this revision ships; "whole observations only" is a conforming outcome.
**Revision 2 ships the typed `ObservationDelta`** (CP-C1 measured it at 1.3 % of the whole frames'
bytes on a hosted market town). One example of the frame is `server/tests/frames/delta.json`, and
`server/tests/frames/deltas/*.json` hold reviewed `{ base, delta, next }` cases a client checks its
applier against.

### 5.4 `result`

```json
{ "t": "result", "token": "c1", "action_id": "1",
  "result": { "accepted": { "events": [ "1" ] } } }
```

`token` is the client's own string, echoed. `action_id` is the identity the **server** allocated.
`result` is the contract's `ActionResult`: `accepted` with the events the request caused,
`rejected` with a `Rejection`, or `unavailable` when no enabled system provides the action type at
all (`INV-10` — a different statement from a rejection, and a client should say so differently).
A `rejected` result may carry a `wording` (§5.2): the resolving pack's sentence about the refusal, for the actor,
naming the rule that caused it where one did; absent otherwise.

The `ActionId` is here and not inside `ActionResult` deliberately: `contracts/src/action.rs` records
that correlation belongs to the protocol frame, and that a client which needs to recognize *later*
facts caused by its request — a process that produces events after the answer — finds them by
matching their `Causation` against this `action_id`.

### 5.5 `refused`

```json
{ "t": "refused", "token": "c1", "code": "actor_not_observer", "detail": "…" }
```

```json
{ "t": "refused", "token": "c9", "code": "rate_limited", "retry_after_ms": 100, "detail": "…" }
```

`token` appears when one could be recovered from the offending frame. `detail` is for a developer;
a client branches on `code` and never on `detail`. `retry_after_ms` (from S27-a) appears on a
`rate_limited` refusal and on no other: a whole number of wall milliseconds, at least 1, after which
the seat's budget will admit one request.

| `code` | Meaning |
| --- | --- |
| `malformed_frame` | Not JSON, no `t`, a `t` that is not a string, or a known frame whose fields do not fit — including an unknown field. |
| `unknown_frame` | A frame kind this protocol does not have — including any message that asserts state. |
| `not_joined` | A request arrived before the connection had a seat. |
| `already_joined` | A second `join` on one connection. |
| `unknown_seat` | The world offers no such seat. |
| `seat_not_in_world` | The roster names an entity this world does not have: a fault in the world's composition, not in the frame. |
| `actor_not_observer` | The request asked the world to act as somebody else. |
| `dispatch_failed` | A system broke its own contract while resolving. The request has no answer; nothing about the frame was wrong. |
| `world_stopped` | The world is no longer running. |
| `protocol_mismatch` | `join.protocol` is not a revision this server speaks. Followed by `closing`. |
| `unauthorized` | A wrong or missing invite, answered after a fixed delay of 500 ms. Followed by `closing`. |
| `invalid_nickname` | Empty after trimming, longer than 32 scalar values, or containing a control character. |
| `seat_occupied` | Another connection holds the seat, or it is held for a dropped connection, and the `join` gave neither a valid `resume` nor `take_over: true` (§4.2). |
| `invalid_resume` | A `resume` that matches neither the seat's hold nor its live connection (expired, superseded, or for another seat); the client may retry without it (§4.2). |
| `cursor_unavailable` | From S11-C: a `join`'s `perceived.since` is a cursor this world cannot serve — older than what it can replay (a world with no save serves only from the join on), newer than the newest fact it has recorded, or one whose history could not be opened just now, or failed to be read for an earlier connection and still fails at the same place (`detail` says which; a history that fails after the welcome is `lagged`). Nothing is granted; the connection stays and may join again, for example with `since` set to `null` on a persisted world. |
| `lagged` | From S11-C: this connection's `perceived` stream fell further behind than the server holds for it — its live facts overflowed (§5.8 Flow), one frame of its backfill could not be sent within 10 seconds, or its backfill could not be read to the end (`detail` says which). Followed by `closing { reason: "lagged" }`; the client rejoins with its `resume` and its last `perceived` cursor, and loses nothing. A history that keeps failing is refused `cursor_unavailable` on that rejoin, before anything is granted. |
| `paused` | The host has paused the world's clock (§5.9, §11.3): a `submit` is refused before the server allocates an `ActionId` for it, so nothing is half-done and nothing is journaled. The client may submit again after a `clock` frame says `paused: false`. From S11-D. |
| `not_granted` | From S27-a: the `join` presented a seat grant (§4.1) that does not name this seat (check 4a), or asked `take_over: true` of a connected or held seat with a grant that does not carry take-over (§4.2 rule 4). Nothing is granted and nobody is displaced; the connection stays and may join again. Retrying the same join with the same grant gets the same answer. |
| `advance_in_progress` | From N2 (`ARC-374`): the host is running a single-player advance (§11.4) for another seat. A `join` (any seat), and a `submit` from any connection but the sleeper's, is refused before anything is granted, allocated or dispatched. Not final: join or submit again once the advance has ended. On a world not started `--solo` it is never sent. |
| `rate_limited` | From S27-a: this seat's request budget (§8) is spent. The `submit` is refused before the server allocates an `ActionId` for it, so nothing is half-done and nothing is journaled; `retry_after_ms` says when the budget will admit one request, and the client may submit again after it. Not final: the next request after the wait is answered as usual. |

A refusal is **not** a `Rejection`. A rejection means the world considered a well-formed request and
said no, and it arrives inside a `result`. A refusal means the frame was not a request at all. Being
closed is `closing`, never a refusal.

### 5.6 `closing`

```json
{ "t": "closing", "reason": "left", "detail": "…" }
```

Sent immediately before the server closes the connection. A client branches on `reason`; `detail`,
when present, is for a developer. Nothing the client sends after it is acted on. **The client closes
the socket on receiving it**; the server waits up to 2 seconds for that, then sends its own close
frame (status 1000) and drops the connection. The client closes first because some WebSocket
implementations — Godot's `WebSocketPeer` among them — discard frames not yet read when a close frame
arrives with them, which would lose this frame and the refusal before it.

| `reason` | Meaning | Sent from |
| --- | --- | --- |
| `left` | the client sent `leave` | S11-A |
| `unauthorized` | the invite was wrong or missing | S11-A |
| `protocol_mismatch` | the client speaks another revision | S11-A |
| `world_stopped` | the world stopped; there is nothing left to observe | S11-A |
| `kicked` | the operator removed this connection, or released the seat it held (`POST /admin/sessions/{session}/kick`, `POST /admin/seats/{seat}/release`, §11). The seat returns to its default at once, with no hold, and this connection's `resume` is dead | S11-D — **landed** |
| `superseded` | the seat was re-taken with this connection's `resume` by a newer connection | S11-B |
| `taken_over` | another connection took the seat with `take_over: true` (§4.2) | S11-B |
| `lagged` | the connection's `perceived` stream overflowed, its backfill stalled, or its backfill could not be read to the end (§5.8); preceded by `refused { code: "lagged" }` | S11-C |
| `server_stopping` | the server process is shutting down | the S11 pull request that wires shutdown into sessions |

### 5.7 `GET /status` and `welcome.world`: what the world is

```json
{ "protocol": 2, "instance": "1a2b3c4d5e6f70819293a4b5c6d7e8f9", "at": 4112, "time_scale": 1,
  "paused": false, "entities": 41,
  "systems": [ { "system": "conversation", "enabled": true,
                 "provides": [ "talk" ], "states": [ "spoke", "conversation-started" ] } ],
  "seats": [ "visitor", "wanderer", "alice" ], "clients": 2,
  "observations_dropped": 0, "events_dropped": 0, "faults": 0, "revision": 7 }
```

`GET /status` and `welcome.world` carry this one value. It describes a world's **composition** — which
systems it installed, what they do, how many entities it has — and never its state: no entity, no
component and no position appears in it, because a client's knowledge of state arrives only in an
`Observation`. It is public, and it names no player and no nickname.

- `instance` is **which world this is**: allocated when the world is created, reported unchanged for as
  long as that world lives, and identical for every client connected to it. It is not a name, not a
  secret and not derived from the world's content — two worlds created from one World Pack are two
  instances. A **persisted** world stores its instance in its save, and a server that resumes the save
  reports the same instance, because a restarted world is the same world (`docs/MVP.md` `AC-6`). 128
  bits as a lowercase hexadecimal string, for the reason in §7.
- `systems[]`, in registration order: `system`, `enabled` (a disabled system's actions are
  `unavailable`), `provides` (the action types the system provides) and `states` (the event types it
  declares it may state, including another system's vocabulary it is declared to state). A client uses
  `provides` to know whether to offer a verb at all, and `states` to name an `event_type` it receives.
- `at` is the world's clock as of the answer, and `time_scale` how many world seconds pass per wall
  second while the world is hosted (an integer ≥ 1; `mineworld server --time-scale`, default 1). It is a
  deployment setting, not world state: the same save hosted at another scale is the same world.
- `paused` (from S11-D): whether the host has paused the world's clock (§5.9, §11.3). Pacing, like
  `time_scale`, and public for the same reason: it says how the host is running the world, nothing about
  what is in it. While it is `true`, `at` does not move.
- `seats`: the seats a client may ask for.
- `clients`: connections that hold a seat. In-server controllers are not clients and are not counted
  (§4.2).
- `observations_dropped`: frames the server did not send because a client was not reading them — the
  world never waits for a client.
- `events_dropped`: from S11-C, facts lost from `observation.events` to a full per-connection queue
  (§5.2) — never from the `perceived` stream, which does not drop (§5.8). `0` before S11-C, when no fact
  is delivered and none can be dropped.
- `faults`: dispatches, and advances of the world's clock, in which a system broke its own contract.
- `revision`: the persisted head, or `null` for a world that is not persisted (§5.2).

Removed from revision 1: `deferrals_unscheduled`, always `0` since S4.

`GET /health` answers `{ "status": "ok", "protocol": 2 }` without consulting the world.

### 5.8 `perceived`: the reliable stream of what an observer learned (from S11-C)

```json
{ "t": "perceived", "through": "1907", "events": [ PerceivedEvent, … ] }
```

A client that must not miss a fact — a memory, a transcript, a cognition process — asks for this
stream in its `join` with `perceived: { "since": <cursor> }`, where the cursor is the `through` of the
last `perceived` frame it processed, or `null` for "from the beginning of this world". It carries the
same facts, judged by the same rule, as `observation.events` (§5.2), but none is ever dropped.

- **`events`** are facts this observer learned, each a `PerceivedEvent` (§5.2), in ascending `EventId`:
  never reordered, never dropped, never duplicated within a connection.
- **`through`** is the newest `EventId` the server has considered for this connection, whether this
  observer learned of it or not. A client stores it as its cursor. A frame is sent when it has at least
  one event, and once at the end of a backfill even when it has none.
- **The head.** When the join is granted the server notes the newest `EventId` its world has recorded,
  the connection's head. Facts recorded after it reach the connection live. If `since` is `null` or
  older than the head, the server first sends the **backfill** — the facts in `(since, head]` this
  observer learned, in frames of at most 256 events, the last with `through` equal to the head — and only
  then the live stream and the observation stream. The backfill follows the `welcome` and the `clock` and
  is sent as it is read: a client is welcomed without waiting for its history. Its first backfill frame
  may still wait while the server reads up to its cursor — the history is judged from the world's first
  fact, so a cursor near the head waits for nearly the whole read. A history that cannot be opened is
  answered `cursor_unavailable` before anything is granted; one that fails part-way, or a backfill the
  client stops reading, ends with `refused { code: "lagged" }` and `closing { reason: "lagged" }`, after
  frames whose `through` is a valid cursor (§5.5).
- **Where a backfill comes from.** A persisted world replays it from its save, judged by the same rule
  as the live stream; that is the function `mineworld perceived` runs, so a client's stream and the
  export of the same save agree fact for fact. A world with no save keeps no history beyond its
  observers' queues, and serves a `perceived` stream only from the join on: it answers any `since`
  older than its head `cursor_unavailable` (§5.5), and `since` equal to the head is the way to ask it
  for the live stream alone. Any `since` newer than the head is not a cursor of this world and is
  answered `cursor_unavailable` everywhere.
- **Order.** Every `perceived` frame carrying a fact recorded at revision R is sent before any
  `observation` or `delta` frame whose `revision` is R or later. A client that reads frames in order
  therefore never sees the world change before it has been told the facts that changed it.
- **Flow.** The world does not wait for a client. The server holds up to 4 096 facts not yet sent to a
  connection's `perceived` stream; while some are waiting, that connection's observation frames are
  skipped (and counted in `observations_dropped`) rather than sent ahead of them. A connection that
  falls further behind than that is sent `refused { code: "lagged" }` and `closing { reason: "lagged" }`,
  and rejoins with its `resume` and its cursor. Nothing is lost; the price of not reading is a
  reconnect, never a gap.
- **Resuming.** A client whose socket dropped rejoins with `resume` (§5.1) and `perceived: { since:
  <its cursor> }`, and receives exactly the facts after the cursor: those recorded while it was gone come
  in the backfill.

### 5.9 `clock` (from S11-D)

```json
{ "t": "clock", "at": 4112, "time_scale": 1, "paused": true }
```

How the host is pacing the world's clock: `at` is the world's instant when the frame was made (whole
seconds, as `WorldSummary.at`), `time_scale` world seconds per wall second, `paused` whether the host
has stopped the clock (§11.3). Sent once right after `welcome`, before the first observation, and again
on every pause, every resume and every rescale (a change of `time_scale`, §11.2) — so a client re-anchors
its estimate of the world's time at once rather than at the next observation. A rescale never moves `at`:
it changes the rate at which `at` advances from the instant of the change, never its value. Only the newest value is ever delivered: a client that was not reading
receives the latest state, never a backlog, and the server never waits for it.

While `paused` is `true`: `at` does not move, no Process wakes, in-server controllers are not consulted,
and every `submit` is refused `paused` (§5.5). Observations keep flowing and a connection stays
connected; joins, leaves, resumes, takeovers, kicks and releases still work, because they are host state
(§4.2). A seat's hold is wall time and still ends during a pause. On resume the clock continues from the
instant it stopped at: it never jumps by the paused duration and never goes backwards.

A `clock` frame carries no player, no nickname and no secret. A client may not send one: a client frame
of kind `clock` (or `pause`, `kick`, `release`) is `unknown_frame` (§2). Only the holder of the admin
token changes time (§11).

## 6. Submitting a request

```json
{ "t": "submit", "token": "c1", "request": {
    "actor": "101",
    "action_type": "talk",
    "target": "9007199254740995",
    "payload": { "action_type": "talk", "payload": { "topic": "greeting" } },
    "actor_location": null } }
```

The `request` object is the contract's `ActionRequest`, and the contract is the only thing that
decides whether it is well formed. Four consequences a client must know:

1. **No identity and no instant.** There is no `action_id` and no `issued_at` to send: the server
   allocates both (`INV-6`). A client that invents an `ActionId` is the defect
   `spike/FINDINGS.md` F4 measured — two clients collide on their first action.
2. **`action_type` appears twice** and the two must agree, in the envelope and inside `payload`.
   The contract refuses a frame whose halves disagree (`FINDINGS.md` F8.1).
3. **`actor_location` is a report, not an assertion.** A 3D client sends the position it walked to;
   a 2D client that models no position sends `null`. The server evaluates spatial requirements
   against its own authoritative state and is free to ignore the report
   (`ENGINEERING_RULES.md` §8).
4. **`payload` is the owning system's own shape.** The server carries it without interpreting it;
   the system that provides the action decodes it. It reaches that system as the JSON bytes of what
   was sent.

**Submitting a complete affordance.** A client may submit a complete affordance (§5.2) unchanged,
without knowing the action: `request.action_type` and `request.payload.action_type` are the
affordance's `action_type`, `request.payload.payload` is the affordance's `payload`, and
`request.target` is the affordance's `target`. The offer decides nothing: the server validates the
request exactly as any other, and the world may have changed since the observation. A client still
decides nothing new — whether to offer the player the choice is presentation, and whether it is
valid is the server's.

```json
{ "t": "submit", "token": "c9", "request": {
    "actor": "101",
    "action_type": "ring",
    "target": null,
    "payload": { "action_type": "ring", "payload": { "bell": "low" } },
    "actor_location": null } }
```

### 6.1 What two clients of different dimensions must agree about

`docs/MVP.md` §9 `AC-13` requires a `talk` from a 2D click and a `talk` from a 3D
walk-up-look-at-press to have an **identical semantic core**, and names the fields:

```text
identical        actor · action_type · target · payload
may differ       actor_location — a 3D client reports the position it walked to, a 2D client
                 that models no position sends null
```

The comparison is implemented **once**, in `server/src/parity.rs` (`semantic_core` and
`differing_fields`), so that an acceptance test states which difference it permits rather than
writing its own comparison and forgetting a field. `spike/FINDINGS.md` F6 measured three differing
fields; PR 04 removed `action_id` and `issued_at` from what a client submits, so one is left.

A client author's obligation is the short version of the same thing: everything after acquisition is
identical. How the player expressed the wish — a click, a raycast, a menu — changes nothing in the
frame except the position the client is able to report.

### 6.2 Moving, and the reporting rule

A person moves only by a `move` request, provided by the `movement` system when a world enables it
(`DECISIONS.md` `ARC-26`). There is no other way for a client to change where anybody is.

```json
{ "t": "submit", "token": "c7", "request": {
    "actor": "5",
    "action_type": "move",
    "target": null,
    "payload": { "action_type": "move", "payload": { "to": {
        "place": { "entity": "1", "entity_type": "place" },
        "local": { "x": 3200, "y": 600, "z": 0 },
        "facing": { "yaw": 270000, "pitch": null } } } },
    "actor_location": null } }
```

The server, not the client, decides whether the move is possible, against the person's
authoritative position:

```text
same place       accepted if `to` is at most MAX_STRIDE = 2 000 mm from the authoritative position
another place    accepted only through a passage the world declares, within MAX_STRIDE of the
                 doorway on this side, landing within MAX_STRIDE of it on the other
no point named   rejected `no-point` where the person stands at a known point of the same place, or the
                 doorway into the other place has one: name the point (`ARC-431`)
otherwise        rejected too_far_away — reaching a place that does not open onto this one is travel
too much way     rejected `too-fast`: longer than the person's own steps can go now (below)
```

**How fast own steps go** (`ARC-431`). A person's `move`s may carry them at their **fastest pace** for long: their
walking speed × `fastest_to_walking_permille` (default 2.25; 3.0 m a world second at the default speed), which a
person reads about themself as `gait.fastest_mm_s`. The world keeps a reach for each person: at most one `MAX_STRIDE` and `reach_seconds`
(default 4) of that pace, 14 m by default; it grows by the pace every world second, and each step takes off how far the person really
went. A step longer than what is left is refused with the system code `too-fast`, and nobody moves. A client that keeps to
`fastest_mm_s` meets it only when its reports were held up for long and arrive at once. It then does what it does after
every refusal: it draws the body where the next observation shows it. Strides of a `walk-to` take off the same and are never
refused. A world may state both numbers in `configure/movement.yaml`.

**The reporting rule.** Because the bound is per request, a client must **report a `move` before its
body has travelled `MAX_STRIDE` since the last position the server accepted**. A client that reports too rarely is refused for moving legally: a body jogging at
about 2.6 m/s that reports once a second asks to move 2.6 m and is answered `too_far_away`, after
which every later report is further still. A client that is refused reconciles: it moves its body
back to the position the next observation shows, and continues from there.

**The correction obligation of a predicting client** (from S15 PR 12e, `docs/DECISIONS.md` `ARC-50`).
Refusal is only one way the server's body and a predicted body part: an accepted stride may be stopped
short, the body may be nudged, pushed or shoved by somebody else, or jammed against an object. A client
that moves its body ahead of the server therefore compares, on every observation of the place its body
is in, `self_location` with the position it reported in the request that observation reflects — the
frame's `acted_through` (§5.2) names it — and, when they differ by more than **150 mm**, draws its body
at `self_location`. After such a correction it reports no `move` until every request it sent before the
correction has been answered and one further observation has arrived, then applies the rule once more:
a stride sent from the old position may still be accepted, and must not drag the body back. This adds no
frame and no field; it is what a predicting client does with the frames that exist. How the correction
is drawn (a short glide, a snap) is the client's.

Turning on the spot is a `move` to the same position with a new `facing`. A world that models no
continuous position moves within a place and through passages with `local: null`.

**Walking somewhere** (`DECISIONS.md` `ARC-75`, `ARC-391`). A client asks `walk-to { to }` once; the
server plans the route and walks it as world time passes — one stride per world second at the walker's
speed, 1 340 mm/s unless the world or the person says otherwise. There is no request for a stride
(`walk-step` was removed by `ARC-391`; a client that sends it is answered `unavailable`). A walking
person is disclosed to whoever perceives them as
`walking { destination, next, speed_mm_s }`, a person who could not get past is told who or what is in
the way as `barred` (`ARC-432`), and a person is told their own speed as
`gait { speed_mm_s, fastest_mm_s }`. A client draws a walk — anybody's, its own player's included — by interpolating
the disclosed positions at `speed_mm_s × time_scale` millimetres per wall second (`time_scale` from the
welcome and the `clock` frame, §5, `ARC-69`); at time scale 12 that is 16 m/s on screen, which is the
honest picture of a fast-forwarded world. A `move` ends the walk (`walk-ended { stopped }`).

**A player's keys** remain client physics reported by `move`. A client that moves its player at
`own speed_mm_s × time_scale` (`pr-research-parity.md` Q-RP-2 A) reports a `move` every
`max(500 mm, drawn speed ÷ 8 per second)`, never more than 1 900 mm ahead of the last accepted position, and never two
within a tenth of a second, so that every request stays within `MAX_STRIDE` and below a budget of 10 requests per second. With
`MAX_STRIDE` 2 m and that budget no budgeted client walks faster than 20 m/s of wall time. The reference clients
(`MineWorldKeyReports`) go at most 1 900 mm in a tenth of a second and one frame, about 16 m/s at 60 frames a second (2D at 30
frames: 13.5): above 12× (2D at 30 frames: above 10×), and with the run key from 6× on, the
keys are capped below everybody else's speed: one step is at most `MAX_STRIDE` at every scale.

## 7. Numbers, and the one rule a client with a single number type must follow

**Identities are decimal strings.** `EntityId`, `EventId`, `ActionId`, `ProcessId` and `SessionId` are
written as `"9007199254740995"`, in every position they appear, including inside a component or event
payload. `mineworld-contracts` does this itself for its identities, keyed on whether the format is
human-readable; the transport adds nothing. The reason is measured rather than theoretical: a JSON
parser whose only number type is a double turns `9007199254740995` and `9007199254740997` into the
same value, so two entities become one (`spike/FINDINGS.md` F1, F2).

A client must parse an id as a **string** and keep it as one, or as a 64-bit integer. Parsing it as
a number is the silent corruption above. Deserialization also accepts a JSON number, so a
hand-written fixture keeps working; a client should still send strings.

**Every other numeric field is an integer**, and the contract refuses a float where one is declared:
positions are millimetres, angles are millidegrees, times are whole seconds, `protocol` and
`hold_seconds` are integers. A client whose language has one number type must round and cast before
encoding — GDScript's `1500.0` is refused with `invalid type: floating point 1500.0, expected i32`
(`FINDINGS.md` F9). That is the contract working: a loud refusal rather than a silent truncation.

## 8. Rates, and what a client must not conclude from them

```text
observation cadence   the server's, configurable, 10 Hz by default
world clock           whole simulated seconds; several frames share one instant; time_scale (§5.7)
                      world seconds pass per wall second
rendering             the client's own business entirely
request budget        from S27-a: per seat, R requests per wall second sustained and B burst
                      (mineworld server --request-budget R/B; default 10/20; 0 = none); a submit
                      beyond it is refused rate_limited with retry_after_ms (§5.5)
```

**The request budget** (`ARC-97`) is a token bucket kept by the server's seat table for each seat, keyed
by the seat and not by the connection: a reconnect, a resume, a takeover, a kick or a release does not
refill it. It is spent by every `submit` a connection sends for its seat, after the `paused` check and
before the request is given an `ActionId`, and it is the same for every connection, whatever drives it;
in-server controllers, which the host already paces, do not spend it. It bounds how many requests a seat
may send, not what they mean: how fast a Person may walk is the movement rule's and the sender's
(`ADOPTION.md` §4.2). The default is fixed from the measured cadence of the reference 2D client
(`ARC-97`): a client that walks, turns and talks as a person does is never refused.

`NETWORKING.md` §4 forbids conflating these. An observation is not a tick, a tick is not a frame,
and nothing in this protocol replicates at a rendering rate. A client that stops reading loses
observations and the world does not wait for it: the server drops frames for a slow client rather
than blocking the world, which is why `seq` may jump for a client that was not keeping up and why
a client must render the newest observation it has rather than accumulating them.

## 9. What revision 2 deliberately does not have

```text
a subscribe / scope frame      a connection perceives its observer (INV-13); nothing to widen
admin frames on the socket     admin is HTTP behind a bearer token (§11); a frame would widen the
                               client vocabulary, and an invite holder is not the host
a client frame that sets time  pause and resume are POST /admin/clock (§11.3); no frame and no
                               route moves the clock to an instant
binary or compressed frames    JSON only (ARC-41); Godot's WebSocketPeer cannot negotiate
                               permessage-deflate
an observer-naming field       there is none, and a join that tries to carry one is malformed
other players' nicknames       a nickname is not world data (§4.1)
accounts, matchmaking          NETWORKING.md §9: an invite (or, from S27-a, a seat grant) and a
                               nickname are the whole of MVP authentication
```

## 10. Revisions, and the landing table

`protocol` is `2`. A client states the revision it speaks in its `join`; a server that does not speak
it answers `refused { code: "protocol_mismatch" }`, then `closing`, and closes. A client that receives
a `welcome.protocol` it does not know refuses to continue rather than guess. A future revision raises
`protocol`.

Revision 2 is **specified whole and implemented incrementally** (`docs/DECISIONS.md` `ARC-41`). It
lands over the pull requests of step S11 (S11-A … S11-E). While the step is in flight, a server may
**omit** a frame or a field this document marks as arriving later, and it never gives a frame or a
field it does send a different meaning. A client written against this document is therefore correct
against every intermediate `main`.

The table says what each pull request lands and what a server sends before it. Fields named by the
coordination rulings of `.structured-coding/plans/mvp0/overall.md` "Parallel build-out, 2026-10-08" are
specified in this document by their owning pull request when it lands them; until then a `join`
carrying one of them is `malformed_frame` (§2, unknown fields), so a client sends such a field only to a
server whose `PROTOCOL.md` lists it as landed.

| Frame / field | Lands in | Before it lands |
| --- | --- | --- |
| `join` with `protocol`, `invite`, `nickname`, `seat`, `resume`; `leave`; `closing` (`left`, `unauthorized`, `protocol_mismatch`, `world_stopped`); `welcome.nickname`, `welcome.session`; refusal codes `protocol_mismatch`, `unauthorized`, `invalid_nickname`, `invalid_resume`; `WorldSummary` revision 2 | S11-A | — |
| `welcome.resume` (a secret), `welcome.hold_seconds` (non-zero), `welcome.took_over` (`hosted`, `held`, `connection`); seat exclusivity, holds, `seat_occupied`; `closing.superseded`, `closing.taken_over`; in-server controllers not counted in `clients` (§4.2) | S11-B — **landed** | `resume: null`, `hold_seconds: 0`, `took_over: "none"`; seats are not exclusive |
| `join.take_over` (an explicit takeover flag, §2, §4.2) | S11-B, coordination ruling 1 — **landed** | a `join` carrying it is `malformed_frame` |
| `WorldSummary.time_scale` (world seconds per wall second, in `welcome.world` and `/status`, §5.7) | S11-B, coordination ruling 1 — **landed** | absent; the hosted clock runs one simulated second per wall second |
| `observation.events` (facts this observer learned, §5.2); `observation.entities` in id order; `events_dropped` non-zero | S11-C — **landed** | `events` empty; entity order unspecified; `events_dropped: 0` |
| `delta` frames (the typed `ObservationDelta`, `DEP-15`) and periodic keyframes, `--keyframe-every` (§5.3) | S11-C — **landed** | whole `observation` frames only |
| `acted_through` on the `observation` (and `delta`) frame (§5.2) | S11-C, coordination ruling 1 — **landed** | absent |
| the `perceived` stream (§5.8): `join.perceived`, the `perceived` frame, refusals `cursor_unavailable` and `lagged`, `closing.lagged` | S11-C, coordination ruling 2 — **landed** | no `perceived` frame; a `join` carrying `perceived` is `malformed_frame` |
| `/admin` routes (§11) with `--admin-token`; `closing.kicked`; the `clock` frame (§5.9); `WorldSummary.paused`; refusal `paused`; pause and resume through `POST /admin/clock` | S11-D — **landed** | no admin route; no `clock` frame; `paused` absent (the clock never pauses) |
| `time_scale` in `POST /admin/clock` (a live scale change), the `clock` frame on every rescale, and the 409 `fast_forward_solo_only` (§11.2) | TW-c (`step-19-time-weather.md` §§4.3, 7.3; `pr-tw-c-host-clock.md`; `ARC-69`) — **landed** (#199) | answered `409 time_scale_fixed`; the scale is `--time-scale`, fixed for the process; no rescale frame |
| `POST /admin/stop` (a graceful stop as a host command, §11.2) | TW-e (`pr-tw-e-set-c-world-clock-clients.md` §5.6; `ARC-268`) — **landed** | `404`, as any unknown path; the server stops only on Ctrl-C (and on Windows Ctrl-Break, console close, logoff, shutdown) |
| seat grants (`mineworld server --grant`, presented in `join.invite`, §4.1); refusal `not_granted` (checks 4a and 6); `credential` in `GET /admin/sessions` (§11.2) | S27-a (`ARC-97`) — **landed** | no grant exists, so `not_granted` is never sent; no `credential` field |
| the per-seat request budget (§8, `--request-budget`); refusal `rate_limited`; `refused.retry_after_ms`, on `rate_limited` only | S27-a (`ARC-97`) — **landed** | no budget: `rate_limited` is never sent and no `refused` frame carries `retry_after_ms` |
| `wording` on a `PerceivedEvent`, an `Affordance` and a `result` (§§5.2, 5.4) | FR-1 (`pr-fr-worded-facts.md`, `ARC-396`) — **landed** | absent: no pack words anything |

**Within revision 2, an additive refusal code reaches only a client that causes it.** S27-a's two codes
are added to revision 2 rather than raising `protocol`, because neither can reach a client that keeps
doing what it did before: `not_granted` answers only a `join` that presented a seat grant, a credential
that did not exist before it, and `rate_limited` only a seat that spent the budget, which the reference
clients' measured cadence never does (§8). Every client in this repository decodes and words both codes
in the pull request that lands them. A client built against an earlier `main` that met one anyway would
fail closed — the Python SDK treats an unknown code as a malformed frame and ends the session — never
silently. **Required of the next revision (3):** a client treats a refusal code it does not know as a
generic refusal of that frame, so that a later additive code need not be landed in every client at
once.

## 11. The admin surface (from S11-D)

**Implemented by** `server/src/admin.rs` (routes, bearer check, bodies), `server/src/admin/registry.rs`
(the sessions the transport knows), `server/src/runtime/control.rs` (the world thread's half),
`server/src/seats.rs` (kick, release, report). **Decision** `docs/DECISIONS.md` `ARC-44`.

### 11.1 Mounting and permission

The admin surface is HTTP on the same listener as `/status`, under `/admin`. It exists only when the
server was started with an admin token (`mineworld server --admin-token TOKEN`, or the environment
variable `MINEWORLD_ADMIN_TOKEN`); without one, every `/admin` path answers `404` exactly as an unknown
path does. The token follows the invite's rules (8 to 128 printable ASCII characters, no whitespace), is
never printed, and must differ from the invite and from every seat grant (§4.1): a server given an
admin token equal to its invite or to a grant refuses to start, because every player — or every holder
of that grant — would then be the host.

Every request carries `Authorization: Bearer <token>`. The token is compared in constant time. Any
failure — no header, another scheme, a wrong token, a token with trailing whitespace, a token in the
query string (never read) — is answered, no sooner than 500 ms after the request arrived:

```json
401 { "error": "unauthorized" }
```

The delay holds up that request and nothing else; it is never spent on the world's thread. There is one
admin token per process and one level of host trust; an invite holder is not the host.

### 11.2 Routes

```json
GET  /admin/sessions   → 200 { "sessions": [ { "session": "7", "nickname": "Yue", "seat": "visitor",
                                  "observer": "101", "connected_at": 1791441600, "seq": 312,
                                  "observations_dropped": 0,
                                  "credential": { "kind": "grant", "seats": ["visitor"],
                                                  "take_over": false } } ] }
GET  /admin/seats      → 200 { "seats": [ { "seat": "alice", "state": "hosted" },
                                  { "seat": "visitor", "state": "connected", "session": "7" },
                                  { "seat": "wanderer", "state": "held", "seconds_left": 21 },
                                  { "seat": "bob", "state": "free" } ] }
POST /admin/sessions/7/kick        → 200 { "session": "7", "seat": "visitor", "state": "hosted" }
POST /admin/seats/wanderer/release → 200 { "seat": "wanderer", "released": true, "state": "hosted" }
GET  /admin/clock      → 200 { "at": 4112, "time_scale": 1, "paused": false }
POST /admin/clock { "paused": true } → 200 { "at": 4112, "time_scale": 1, "paused": true }
POST /admin/stop  {}                 → 202 { "stopping": true }
POST /admin/advance { "operation": "0123456789abcdef0123456789abcdef", "seat": "visitor",
                      "until": "sleep" }
                                     → 200 { "operation": "0123…cdef", "seat": "visitor", "until": "sleep",
                                             "state": "running" }
GET  /admin/advance/0123456789abcdef0123456789abcdef         → 200 (the same status)
POST /admin/advance/0123456789abcdef0123456789abcdef/cancel  → 200 (the status after cancelling)
```

| Route | Answer |
| --- | --- |
| `GET /admin/sessions` | Every seated connection: its `session`, the `nickname` it joined with, its `seat`, its `observer`, `connected_at` (wall-clock Unix seconds at its welcome — host state, never a `WorldTime`), `seq` (the last stream frame it was sent) and `observations_dropped` (frames the world dropped because it was not reading), and, from S27-a, `credential`: which credential admitted it — `{ "kind": "invite" }`, or `{ "kind": "grant", "seats": [...], "take_over": bool }` with the grant's seats in key order and its take-over right — never a token, and nothing about what kind of Controller drives the connection. A connection still in its handshake, or an in-server controller, is not listed. |
| `GET /admin/seats` | Every seat, in key order, with its state (§4.2): `free`, `hosted`, `connected` with its `session`, or `held` with `seconds_left` (wall seconds, rounded up). |
| `POST /admin/sessions/{session}/kick` | The connection is sent `closing { reason: "kicked" }` and closed; its seat returns to its default at once, **with no hold**, and its `resume` is dead. Answers the seat and its new state. A session that holds no seat: `404 unknown_session`. |
| `POST /admin/seats/{seat}/release` | Returns the seat to its default. A connected seat's connection is sent `closing { reason: "kicked" }` and closed; a held seat's `resume` dies. A seat already `free` or `hosted` is unchanged: `200` with `"released": false` (no controller is rebuilt). A seat the roster does not offer: `404 unknown_seat`. |
| `GET /admin/clock` | `{ at, time_scale, paused }`, as the `clock` frame (§5.9). |
| `POST /admin/clock` | Body `{ "paused": bool }`, `{ "time_scale": n }`, or both (`{ "time_scale": n, "paused": bool }`; the scale is applied first, then the pause state, as one world command). `n` is an integer world seconds per wall second: `1` … `24` always; above `24` only on a world started `--solo` (`ARC-69`), and then at most `3600` on this route. Answers the clock after the change, `{ at, time_scale, paused }`. A change that is already in force is `200` and changes and records nothing. An effective change sends one `clock` frame (§5.9) and is recorded in the host journal (§11.3); both fields in one body are at most two records. The scale change takes effect at the instant of the request: `at` does not move, and the clock advances at `n` from there (`ARC-69` item 1). A pending in-server consult is rescheduled by the same rule as its wall wait, so a hosted Person's wall-clock cadence does not change (`ARC-69` item 2). |
| `POST /admin/stop` | Body `{}` or none (any field is `malformed`). Answers `202 { "stopping": true }`, then the server takes the same graceful path as an operator's Ctrl-C: it stops accepting connections, the world thread checkpoints a persisted world, writes the host journal's `Stopped` record (§11.3) and prints its statistics, the sessions end as the world stops, and the process exits 0. A second request before the process is gone is `202` again and changes nothing. It is a host command (`ARC-268`): it states no fact and moves no revision. It is the graceful stop a client can reach on every platform, including a server a launcher started in the background on Windows, which receives no console control event. |

Identities are decimal strings (§7). Errors are `{ "error": <code>, "detail": <text, optional> }`:

| Status | `error` | When |
| --- | --- | --- |
| 400 | `malformed` | A body that is not JSON, lacks a required field, or carries a field the route does not define — `{}`, `{ "at": 999999 }`, `{ "paused": true, "at": 5 }` — or a session or seat that is not one syntactically; or a `time_scale` that is not an integer from 1 to 3600 (`0`, `3601`, `-1`, `12.5`, `"12"`). Nothing changes. |
| 401 | `unauthorized` | §11.1. |
| 404 | `unknown_session`, `unknown_seat`, `unknown_operation` | As above; `unknown_operation` for an advance route naming an operation the world has no record of (§11.4). |
| 409 | `fast_forward_solo_only` | A `POST /admin/clock` body whose `time_scale` is above 24 on a world not started `--solo`. Nothing changes, including `paused` if the body also named it. (`time_scale_fixed`, the S11-D transitional answer, is retired by TW-c, `ARC-69`.) |
| 409 | `advance_in_progress` | From N2: a `POST /admin/clock`, or a kick or release of anyone but the sleeper, while a single-player advance runs (§11.4). Nothing changes. |
| 409 | `not_solo`, `seat_mismatch`, `other_controller_connected`, `paused`, `not_asleep`, `busy`, `unknown_adapter`, `operation_conflict` | `POST /admin/advance` refused (§11.4). Nothing is recorded and nothing moves. |
| 503 | `world_stopped` | The world is no longer running. |

### 11.3 What the admin surface may and may not change

No admin route changes world state (`docs/DECISIONS.md` `ARC-44`, `ARC-40`): a kick, a release, a pause,
a resume, a rescale and a stop are host state. None states a fact or moves the world's revision; of these, only
the pacing changes (pause, resume, rescale) are written to the save, and only as host records (below). In particular **no route and no field names an instant**: pause and resume change the
host's *pacing* of the clock, never the clock's value. Pausing stops the host clock where it stands;
resuming continues it from that instant (§5.9).

Pacing changes — pause, resume, rescale — are **host records**, not facts: each is written to the save's
host journal (`ARC-69` item 6), a table of its own that the input journal, the facts and the snapshots never
reference. A save that is never hosted has no such table, and `verify` never re-executes it (`ARC-25`).
Because the record carries the world's instant, a restarted world resumes its clock no earlier than its latest
host record — the last stop, or a pause or rescale made after it — rather than from its last revision (`ARC-69`
item 8, as amended for #602), so the journal's instants never decrease.

A pause is not persisted: a server restarted while paused starts running (the world did not age while
no process hosted it). A kicked player may rejoin at once with the invite: there is no ban without
per-player identity; to remove someone for good, restart the server with a new `--invite`.

### 11.4 The single-player advance (from N2)

**Implemented by** `server/src/admin.rs` (routes), `server/src/runtime/advance.rs` (admission, lifecycle),
`mineworld-persistence`'s `operation` module (the `host_operations` table), `mineworld-sdk`'s `advance`
module (the stop adapter's trait and catalog). **Decision** `docs/DECISIONS.md` `ARC-374`.

A player asleep in a world started `--solo` may have the host run the night faster than wall time. The
advance is a **host operation**: never a fact, an input or a revision, and never a rescale. No field names
an instant; a stop adapter, named by `until`, says from authoritative state when the advance must end
(`"sleep"`: when the sleeper's sleep ends — the alarm or any other wake). A world in which the adapter's
System Pack is not enabled has no such adapter.

| Route | Answer |
| --- | --- |
| `POST /admin/advance` | Body `{ "operation", "seat", "until" }`, every field required, any other `malformed`. `operation` is 32 hexadecimal digits the **client** generates (`malformed` otherwise). A known operation with the same `seat` and `until` answers its recorded status and runs nothing; with another payload it is `409 operation_conflict`. Otherwise the request is admitted only when, in this order: the world was started `--solo` (`not_solo`); no other advance runs (`busy`); the world has the adapter (`unknown_adapter`); exactly one connection drives `seat` (`seat_mismatch`); no other seat is connected or held for a dropped connection — hosted and free seats may be anything (`other_controller_connected`); the clock runs (`paused`); the seat's Person is in the adapter's state (`not_asleep`). An admitted advance answers its status. |
| `GET /admin/advance/{operation}` | The operation's status; `404 unknown_operation` for none. |
| `POST /admin/advance/{operation}/cancel` | A running advance stops at the current instant, `cancelled`: the server submits nothing, so the sleeper is still asleep; a client whose player chose "get up" sends `wake` through its own session. An ended operation answers its status unchanged. |

A status is `{ operation, seat, until, state: "running" | "ended", outcome?, reason? }`. The outcomes:
`woke` (the adapter's state ended — the alarm, or any wake, including the sleeper's own `wake`),
`cancelled`, `disconnected` (the sleeper's connection left, dropped, was kicked or released, or lagged —
`reason: "lagged"`), `stopped` (a graceful stop, or nothing left that could ever end the state), `interrupted` (the process ended
during it; recorded at the next start, and nothing resumes) and `failed` (the save could not be written).

An admitted advance answers `running` at once and runs on the world thread in slices (at most 128 instants or
10 ms each), every other command served between two: it visits, in the ordinary order, every instant at which
the world's queue or an in-server controller is due, up to the adapter's horizon, with the scale, cadences and
speech windows unchanged, and stops at the first completed instant at which the state no longer holds — never
later. Each input is committed before anything is published; each slice ends with the ordinary sweep and one
`clock` frame, whose `at` is the last completed instant and whose `time_scale` is unchanged. When the sleeper's
stream is half full the next slice waits for a sweep to drain it, so a client that stops reading holds the night
back rather than being released; one released `lagged` anyway ends it `disconnected { lagged }`. A `submit`
from the sleeper's own connection is dispatched at the instant reached; a `wake` ends the advance `woke` there.
After any end the clock runs on from the instant reached at the scale it had; no wall time is folded in.

While an advance runs, a `join` and any other connection's `submit` are refused `advance_in_progress`
(§5.5); `POST /admin/clock`, and a kick or release of anyone but the sleeper, are `409 advance_in_progress`;
kicking or releasing the sleeper, or the sleeper's connection ending, ends the advance `disconnected`; a stop
ends it `stopped` before the ordinary graceful stop. The ticker's sweep still delivers observations and
releases ended holds, and never consults or advances the world itself.

Each advance's lifecycle is written to the save as **host records** in a table of their own,
`host_operations`, created by the first advance: `advance_started { operation, seat, adapter, prior_scale }`
before the first instant and `advance_ended { operation, outcome, reason }` after the last, each with the
save's head and its **durable** instant — the instant of that head, which a restart resumes at, never a later
instant the clock reached through instants that fired nothing (those are not revisions, `ARC-25`). A binary from before N2 reads past the table; `verify` checks that the
history is coherent (an operation starts once, ends once after its start, one at a time; revisions and
instants never decrease, except that an `interrupted` end states the durable instant the world resumed at)
and never re-executes it. A record the save cannot take stops the world.
