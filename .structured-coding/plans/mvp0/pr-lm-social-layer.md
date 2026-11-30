# LM social layer — the LM Controller speaks; the seat's rule controller keeps walking the routine

## DESIGN FROZEN 2026-11-29 (operator approved in the primary session: every question answered as recommended)

**Ruled 2026-11-29 (operator, primary session):** every question below is answered as recommended.

```text
Design revision:        SL-20261129-2 (red-team FREEZE-AFTER-FIXES applied: _reviews/615-20261129.md F1–F8; §8.2)
Effort:                 mvp0
Author:                 design lane (delegated Claude subagent), 2026-11-29, for the primary coordinator
Audit base:             origin/main @ ef370b48 (2026-11-29); PR-B branch origin/mvp0/pr-dialogue-b @ 200131d5 (#565, open);
                        trial worktree /Users/yuema137/mineworld-worktrees/trial-luna @ 68afbb58 + untracked trial/
Parents:                step-17-cognition.md §3.4.5, §3.4.6, QS10-8; pr-s10-p6-lm-controller.md QP6-3 (ruled (a) in P6,
                        "(c) idle handback as a follow-up after Milestone D"); step-12-server.md I-3;
                        operator trial 2026-11-29 (trial-luna)
Depends on:             #565 (dialogue PR-B) merged — it owns the supervised cognition child and the shipped
                        decisions file this design edits. Merge order with #616 (hosted backends): §3.6 — SL-b
                        merges only after #616's implementation PR
Start condition:        this design FROZEN by the operator (questions Q-SL1 … Q-SL6 answered) AND #565 merged
Execution contract:     §9 (filled at freeze)
Lifecycle:              DESIGN FROZEN 2026-11-29 (Q-SL1 … Q-SL6 as recommended; operator: "几个问题都按照你的推荐来就行了，不用问我")
```

**Freeze notes (2026-11-29, primary).** Red-team re-check FREEZE-READY (`_reviews/615-20261129.md` addendum). Bounded
additions carried into implementation: (1) AT-SL12 gains a per-resident clause — every resident with ≥ 3 lines in
the rule-only baseline has ≥ 1 line in layered mode — beside the 0.5× floor; (2) the live trial reports the
layered/baseline ratio without pass/fail, since the scripted backend over-talks and proves plumbing, not live quietness.

**What this design does, in one paragraph.** In the 2026-11-29 trial, all ten Market Town residents were assigned to
the LM Controller and the town stood still: an LM seat walks only when the model answers `go`, and while the LM
process holds a seat the in-server rule controller is unbound, so nobody followed an agenda, went to work, went home,
ate or slept. This design keeps the seat's in-process decision model (`rule` or `motivated`) bound **all the time**
and adds the LM Controller **on top of it** as a *delegate* that may drive only a declared set of action types —
by default `talk`. The server, which is already the only writer of seat bindings, arbitrates: while a delegate is
attached, the in-process model's requests of a delegated action type are withheld, and the delegate's requests of any
other action type are refused. Routine movement, schedule, needs, commerce and invitations stay with the rule
controller and never pass through a model. If the model times out, runs out of budget or cannot be reached, the
delegate detaches and the rule controller's own speech returns; its walking never stopped. The exclusive LM seat of
today remains available per seat, unchanged.

---

## 0. Questions for the operator (freeze gate)

| ID | Question | Options | Recommendation |
| --- | --- | --- | --- |
| **Q-SL1 [architecture — amends frozen I-3]** | Where do routine and social control compose? | **(S)** in the server: the seat keeps its hosted rule controller, and the LM process attaches as a *delegate* limited to declared action types; the server arbitrates (§3). **(C)** in the cognition process: run the Rust rule controller next to the LM (a PyO3 module or a `mineworld` sidecar subprocess) and arbitrate in Python; the server is untouched. **(H)** "idle handback" (QP6-3 (c)): the LM holds the seat only during a conversation and hands it back otherwise. **(P)** port a minimal routine policy to Python (QS10-8). | **(S).** It is the only option in which the routine controller is literally never replaced: it stays bound on the world thread, deterministic and journaled. It needs a dated amendment of step-12 `I-3` ("at most one controller drives a seat") to "at most one controller drives each action type of a seat; the partition is declared and disjoint" — a frozen invariant, hence this question. (C) duplicates the rule's host (pace lattice, "one consult per pace" property of `ARC-27`) outside the server and adds a Rust↔Python bridge (`ARC-372` keeps Python out of the Rust build); (H) flickers, and a handed-back LM seat perceives nothing, so it cannot notice the next conversation; (P) was rejected by QS10-8 and duplicates a policy DL-a made pluggable. |
| **Q-SL2 [behaviour]** | What may the LM delegate drive by default? | (a) `talk` only; (b) `talk` plus group-activity `invite`/`accept`/`decline`; (c) everything social including commerce `attempt`s | **(a) `talk` only**, configurable per model in `decisions.yaml` (`delegate: [talk, …]`). This is exactly "what to say, whom to talk to". Invitations stay routine, as step-17 T2 already ruled. A world that wants more lists more action types; the server needs no change for it. |
| **Q-SL3 [behaviour]** | While the delegate is attached, does the rule controller's own speech stay silent? | (a) silent while attached, back when detached; (b) the rule keeps speaking and the LM adds lines | **(a).** Otherwise a resident answers twice (template now, model seconds later). With (a), when the rule's turn would have been a reply, that consult does nothing, so the resident lingers one pace in the conversation instead of walking off — the rule's own precedence ("being spoken to comes first") is preserved, and a due commute still wins because it ranks above replies in `paced.rs`. The linger bound is in §3.3. The cost is that residents are quieter; AT-SL12 measures it against the rule-only baseline. **Also confirm the proposed floor: layered ≥ 0.5 × rule-only lines per resident-hour.** |
| **Q-SL4 [scope]** | Should the server forward a withheld rule `talk` to the delegate as a cue ("your routine would greet Bob now")? | (a) no, the LM's own triggers (`spoken_to`, `arrived`, `feeling`, `due`) start its speech; (b) yes, a new `cue` frame | **(a) in this design;** (b) as a later design if residents prove too quiet. The trial showed luna residents talking from their own triggers. (b) is a protocol addition with no evidence yet that it is needed. |
| **Q-SL5 [packaging]** | Does the shipped packaged decision list (`packaging/decisions/market-town-alice-lm.yaml`, #565) switch Alice to the layered mode? | (a) yes; (b) keep exclusive, layered only by opt-in | **(a).** In exclusive mode packaged Alice does not keep her day either (QP6-3 (a)); layered is what the operator asked for. Exclusive stays available in any operator-written list. |
| **Q-SL6 [scope]** | Is the mode chosen per model (`models: lm: { delegate: … }`) or per seat? | (a) per model, like parameters (MODULE_SPEC §4.1 rule 3); (b) per seat | **(a).** One block per model per file is the existing rule; a world that wants both modes uses two model entries once a second external id exists. No evidence asks for per-seat today. |

---

## 1. Evidence and requirement

### 1.1 What happened (2026-11-29 trial-luna)

- Configuration: `trial/luna.toml` (tier `social` → OpenAI `gpt-5.6-luna`, other tiers `none`); `trial/trial.decisions.yaml`
  (`models: lm: { fallback: rule }`); server `mineworld server worlds/market-town --solo --town --decisions …`
  (`trial/start-server.sh`); cognition `python -m mineworld_cognition --config trial/luna.toml` (`trial/start-npcs.sh`).
- With every resident on `lm`, the town stood still: revision 2 after three minutes (comment in
  `trial/trial.decisions.yaml`, written by the trial agent). Workaround: seven residents on `lm`, Dev, Grace and the
  wanderer on `rule`, "so people keep arriving and talking, which is what triggers the LM residents".
- The trial also hit `calls_per_wall_hour = 120` per seat; fallbacks then handed seats back, as designed
  (session log, 2026-11-29). Spend so far ≈ US$0.52 for the trial.

### 1.2 Why (code audit)

| Fact | Where |
| --- | --- |
| "Nothing walks the seat unless the model chose `go`." | `cognition/lm-controller/src/mineworld_cognition/controller/seat.py` module docstring (LE-c) |
| While a connection holds a seat, the hosted controller is unbound: bindings are `free`, `hosted`, `connected`, `held`, one at a time; joining a `hosted` seat is granted `took_over: "hosted"`. | `server/src/seats.rs` (`enum Binding`, `fn decide`); `server/PROTOCOL.md` §4.2 |
| QP6-3 ruled: while the LM holds a seat it acts socially only; routine is the fallback model's whenever handed back; "idle handback" deferred. | `pr-s10-p6-lm-controller.md` QP6-3, l. 163, 1610, 1627 |
| The LM's schema offers `say`, `attempt`, `go`, `sleep`, `fill`, `nothing`; `go`/`sleep` appear only when the observation offers them. | `controller/choice.py` (`SocialChoice`, `choice_schema`) |
| The rule controller is stateless (`decide(&self)`), seeded by `(seed, observer, instant)`; a controller rebuilt at any instant decides as the one before. Hard-rung order: asleep → due commute → eat → invitation, reply → boss → bed → fetch → agenda → initiative (greet, approach, door, wander). | `cognition/rule-controller/src/paced.rs` header; README "The paced rule" |
| A hosted controller is consulted on the world thread at `next_consult`, its request takes the session path (actor check, server `ActionId`, journal before answer). | `server/src/hosted.rs`; `server/src/runtime.rs` l. 483–495 |
| Step-17 had foreseen this and named the alternative: "a Rust routine controller sharing the seat, which would put two controllers on one Person". | `step-17-cognition.md` §3.4.6 |

### 1.3 Requirement (coordinator, 2026-11-29, relaying the operator's trial)

> The LM decides only social behaviour (what to say, whom to talk to), layered on top of the rule controller's routine
> movement and schedule. It must never replace them.

Binding constraints: controllers stay replaceable per Person (`CLAUDE.md` §1.1 clarification of 2026-11-23); no
LM-provider concept enters any contract (`CLAUDE.md` §4 rule 3); a world with every model removed is unchanged
(`CLAUDE.md` §1); determinism for tests through seeded in-process models and recorded cognition (`ARC-58`).

---

## 2. Scope and non-goals

### 2.1 In scope

- A **delegate** binding of a seat: a connection that drives only a declared set of action types of a seat whose
  hosted controller stays bound (server, protocol, admin surface).
- A `delegate:` key on an external model's entry in `decisions.yaml` and the resolved assignment JSON (decision
  crate, CLI).
- The LM seat runner's delegate mode (cognition): join as delegate, restricted choice schema, no walk pacer, no
  `upcoming` trigger, handback = detaching the delegate.
- Specifications: `server/PROTOCOL.md` §4.2, §10 table, §11.2; `docs/MODULE_SPEC.md` §4.1 (decision list) and §5
  (LM Controller); a dated amendment of `step-12-server.md` `I-3`; a new decision record; the cognition README.
- Integration tests including the trial regression (all residents on the LM, the town keeps its day).

### 2.2 Non-goals (unchanged behaviour)

- The exclusive LM seat (today's `models: lm: { fallback: rule }` without `delegate:`) behaves byte-for-byte as
  today, including handback, breaker and `took_over: "hosted"`.
- No change to `rule`, `motivated` or `price-reporter` code, draws or parameters. No System, kernel, World Pack or
  perception change. No new fact; delegate attach and detach are host state (`ARC-40`), never journaled.
- `mineworld run` (headless) hosts no out-of-process model (QS24-12): unchanged.
- No `cue` frame (Q-SL4). No per-seat mode (Q-SL6). No change to a human's join: a human joining a seat always
  takes the **whole** seat.
- No hosted-backend or spend-cap work; that is `pr-launcher-hosted-backends.md`, which this design only cross-references
  for its "spend cap reached ⇒ detach" behaviour.

---

## 3. Design

### 3.1 Terms

No defined term of `CORE_CONCEPTS.md` is redefined. New host-level words, defined here and in `PROTOCOL.md`:

- **primary controller** — the seat's in-server controller (`HostedController`), today's "hosted" one.
- **delegate** — a connection bound to a seat *beside* its primary controller, allowed to submit only the seat's
  **delegated action types**.
- **delegated action types** — a non-empty set of `ActionTypeId`s, declared by the decision list for the model that
  drives the seat as delegate. The server treats them as opaque ids; it knows nothing about speech.

### 3.2 Seat bindings (amends `PROTOCOL.md` §4.2 and step-12 `I-3`)

```text
free        nobody drives the Person
hosted      the primary controller drives every action type
delegated   the primary controller drives every action type except the delegated ones;
            one connection (the delegate) drives the delegated ones
connected   one connection drives every action type (the primary controller is unbound)
held        a dropped connection's hold; nobody drives the Person
```

Transitions (the world thread's `SeatTable` stays the only writer):

| From | Event | To | `welcome.took_over` / effect |
| --- | --- | --- | --- |
| `hosted` with a declared delegate set | `join { delegate: true }` | `delegated` | `"none"`; the primary controller is **not** rebuilt and keeps its pending consult |
| `hosted` without a declared set, `free`, `connected`, `held` | `join { delegate: true }` | unchanged | refused `not_delegable` (new code) |
| `delegated` | delegate sends `leave` | `hosted` | primary unchanged, not rebuilt |
| `delegated` | delegate's socket drops | `hosted` | no hold for a delegate (Q-SL3 rationale: holding would silence the rule's speech with nobody speaking); its resume secret dies |
| `delegated` | a second `join { delegate: true }` | `delegated` (new delegate) only with `take_over: true` and the right to take over; otherwise refused `seat_occupied` | old delegate gets `closing { taken_over }` |
| `delegated` | a plain `join` (a human, an MCP agent) | `connected` | `"hosted"` as today; the delegate gets `closing { taken_over }` first; the primary is unbound |
| `connected` | `leave` / hold end | `hosted` | primary built afresh (today's rule) |

Amended `I-3` (dated note, step-12): *"At most one controller drives each action type of a seat at any instant. A
seat's action types are partitioned between its primary controller and at most one delegate. (a) The delegated set is
fixed for the whole run by the decision list the server loaded; a connection can neither choose nor widen it — `join`
carries only `delegate: true`, never a set, and adding a set to `join` requires amending this invariant. (b) The
partition is disjoint and total. (c) A plain join (a human, an MCP agent, any connection that does not send
`delegate: true`) takes every action type of the seat: an attached delegate is closed first, then the primary is
unbound. (d) A seat with a declared set and no attached delegate is exactly `hosted`: nothing is withheld. `SeatTable`
is the only writer of bindings."* (Red-team F2, 2026-11-29.)

### 3.3 Arbitration — who wins (the server)

Applied on the world thread, in the order requests are handled; no wall-clock race is introduced because both sources
already enter through the world thread's one queue.

1. **Primary controller, delegated type, delegate attached** → the request is **withheld**: not submitted, not
   journaled, no `ActionId` allocated; the primary's `answered` is not called (it is stateless); a host counter
   `withheld` per seat increments (admin `GET /admin/seats` reports it). The primary's next consult is unchanged.
2. **Primary controller, any other type** → submitted exactly as today.
3. **Delegate, delegated type** → submitted through the session path (actor check, budget, `ActionId`, journal).
4. **Delegate, any other type** → refused before the world with `not_delegated` (new code; the request never reaches
   a System). The cognition runner treats it as a defect of its own (it should never build one) and counts it.
**The linger bound (red-team F5).** A withheld rule reply costs the resident at most one pace for each line it heard,
and only when the rule's `ANSWERS` draw chose to reply. `answer()` replies only to a line heard in the last pace
window. A failed draw falls through to the lower rungs. Asleep, a due commute and eating rank above replies in
`paced.rs`, so a conversation can never hold a resident past them. Two layered residents whose models keep answering
each other cannot pin each other away from bed or agenda for longer than the draws allow. AT-SL1 exercises exactly this
ping-pong: every resident is layered, and the scripted backend always answers when spoken to.

5. **Conflicts inside the world** (the rule walks Alice away while the LM is mid-sentence; the LM speaks to someone
   now out of range) are resolved by the owning Systems exactly as for any two requests: the conversation pack
   answers `TooFarAway` or `Unavailable`, the LM treats that as a semantic failure (`ARC-73`), and the routine is never
   paused for the model. **The routine always wins movement and schedule**; the model can only choose words and
   addressees among those the server offers at that instant.

Why this is not domain knowledge in the server: the server compares an `ActionTypeId` with a declared set and
counts; which ids are "social" is the world author's data in `decisions.yaml`.

### 3.4 Declaring it (decision list; amends `MODULE_SPEC.md` §4.1)

```yaml
models:
  lm:
    fallback: rule          # the end of this chain is the seat's primary controller in layered mode
    delegate: [talk]        # new, optional; present ⇒ layered mode; absent ⇒ exclusive mode (today)
assign:
  - { seat: alice, model: lm }
```

Rules added to §4.1:

- `delegate:` is accepted only on an external model, is a non-empty list of distinct action type ids spelled as
  `ActionTypeId`, and requires the chain to end at an in-process model (not `none`), which becomes the primary.
- The host (`tools/cli`) checks each id against the world's installed Systems' action types at load and refuses an
  unknown one with file, line and column, as every other decision-list refusal.
- The digest (rule 7) covers the delegate set; `server --town` prints `alice: lm over rule (talk)` in its `town:`
  statement.
- `mineworld decisions --json` bumps to **format 4**: each seat's `model` gains `"delegate": ["talk"] | null`.
  Format 3 readers refuse format 4 by name (no compatibility adapter, `CLAUDE.md` §4 rule 12); the cognition reader
  moves to format 4 in the same PR.

### 3.5 The cognition side (delegate mode of the LM seat runner)

When the assignment says `delegate` for a seat, `SeatRunner`:

- **first checks that it can drive every delegated action type (red-team F3).** The runner can drive a closed list:
  `talk` (its `say` branch) and the action type of each filler configured for the seat (`fill`). If the assignment
  delegates any other type (for example `delegate: [talk, walk-to]`), the runner does not join that seat. It logs
  `assignment_mismatch` with the undrivable type ids, and the seat stays `hosted`, so the primary keeps the whole seat
  and the resident keeps walking. Without this check, delegating a movement type would withhold every primary walk
  while nobody submits one: the frozen town of 2026-11-29, reachable through configuration. Driving another type
  takes a reviewed runner change that adds its schema branch to the list. The server stays ignorant: it still treats
  the ids as opaque;
- joins with `delegate: true` (SDK `join` gains the optional field; absent = today);
- builds the choice schema from the delegated set only: `say` iff `talk` is delegated; `attempt`/`fill` only for
  offers whose action type is delegated; **never `go` or `sleep`** (movement and sleep are not delegable by this
  runner even if listed — they need the pacer, which is the primary's job); `nothing` always;
- never starts the walk pacer and never offers the `upcoming` trigger (departure is the routine's); keeps
  `spoken_to`, `arrived`, `feeling` and filler `due` triggers;
- on a fallback outcome (`fell_back`, `budget`, `disconnected`, open breaker; and the hosted-backend design's spend-cap
  refusal) **detaches** with `leave` and rejoins as delegate after `handback_s` (or the breaker cooldown) — the
  existing handback state machine, with `took_over` no longer consulted in this mode because detaching never unbinds
  the primary;
- after a `not_delegable` refusal (the server's list says the seat is not layered) stops serving that seat and logs
  `assignment_mismatch`; it never falls back to an exclusive join on its own.

The delegate-mode policy lives in a new module `controller/delegate.py` (schema selection, trigger filter, join
flag). `seat.py` (780 lines, an existing size warning) must show no net growth; `choice.py` gains at most the
schema filter.

### 3.6 Fallback, timeout and budget

| Condition | What the resident does |
| --- | --- |
| Model answers in time | The rule walks the routine; the LM's line is spoken (if the conversation pack accepts it). |
| One consult times out / content failure exhausted | That line gets no model reply (invariant 12 of `pr-playable-dialogue-memory.md`); the delegate detaches for `handback_s` (10 s, QP6-7); the rule's own replies return meanwhile; walking never paused. |
| Breaker open | Detached for the breaker cooldown (3 600 world s, QP6-7); rule speech meanwhile. |
| `calls_per_wall_hour` / `tokens_per_wall_day` exhausted | Detached until the window frees (existing `budget` outcome). |
| Spend cap reached (hosted-backend design) | Detached for the rest of the run; the process reports `degraded`. |

**Spend and merge order (red-team F6).** Ten layered residents at `calls_per_wall_hour = 120` each can make up to
1 200 calls per wall hour. Only the per-seat call and token windows bound that, not money. The dollar cap is
`pr-launcher-hosted-backends.md` (#616). Order:
- Design documents: #615 and #616 may merge in either order.
- Implementation: #565 merges first. SL-a (Rust) may merge any time after #565. **SL-b (Python, which makes layered
  seats live) merges only after #616's implementation PR has merged**, so no layered seat ever runs on a hosted backend
  without the cap. If SL-b is ready first, it waits.
- Until then, layered seats are exercised only with scripted, replayed or local backends.
| Cognition process killed | The socket drops; the seat returns to `hosted` at once (no hold, §3.2); the rule speaks again at its next pace. |
| No cognition process at all | Exactly today's `server --town`: the rule drives the seat. |

The world clock never waits; no consult blocks a tick (`ARCHITECTURE.md` §9).

### 3.7 Determinism

- **Routine half.** The primary is a pure function of `(parameters, seed, pace, observation)` and is consulted on the
  world thread at world instants, as today; its draws are untouched. Withholding a request changes only what reaches
  the world, never the primary's next choice given the same observation.
- **Model half.** Cassette replay (`ARC-58`): the same `CompletionRequest` yields the same `SocialChoice`. Tests use
  `scripted` or `replay` only; no network, no key.
- **End to end.** A live server's journal depends on when a delegate's request arrives (wall time), so two real-process
  runs are compared by properties (§5), not bytes. Byte-identical journals are required where time is injected: the
  server's runtime tests drive a scripted delegate session at fixed world instants under the paused / stepped clock
  (`ARC-44`), twice, and compare.

### 3.8 Who reads seat state, and what changes for each (red-team F1)

The new frame fields are additive within revision 2, as S27-a's were (`PROTOCOL.md` §10). The new `join.delegate`
field and the codes `not_delegable` and `not_delegated` reach only a client that sends `delegate`. **The new seat
state is different.** `delegated` appears in the admin surface's closed state vocabulary, which every admin reader
sees, whether or not it uses delegates. Audit of origin/main @ ef370b48 (`grep -rn "SeatState\|admin/seats"` over
`*.rs`, `*.py`, `*.gd`, `*.ts`, `*.md`, excluding plans and build output):

| Reader / producer | What it does with seat state | Change in C3 |
| --- | --- | --- |
| `server/src/seats.rs` `SeatState`, `report`, `state_of` | producer (serde `tag = "state"`) | add `Delegated { session, withheld }` |
| `server/src/admin.rs` `merge_state`, `GET /admin/seats`, `POST /admin/seats/{seat}/release` answer | serialises the state | serialise `delegated`, `session`, `withheld`; release of a delegated seat → closes the delegate `kicked`, answer `released: true, state: "hosted"` |
| `server/src/admin.rs` `GET /admin/sessions` | lists sessions and their credential | a delegate session gains `"delegate": true` |
| `server/tests/admin.rs`, `server/src/seats/tests.rs` | assert the closed set | add delegated cases |
| `tools/cli/tests/admin.rs` | asserts states over a real binary | add a delegated case |
| `tools/cli/tests/inv9_closed_vocabulary.rs` | asserts the admin vocabulary is closed and exactly listed | extend the listed vocabulary with `delegated` (deliberate, reviewed change of a closed set) |
| `server/PROTOCOL.md` §11.2, `server/README.md` example, `docs/decisions/ARC-44.md` | documentation | state the new value; ARC-44 gets a dated note |
| `clients/agent/.../state.py` `SeatState` | **unrelated** (the MCP agent's local resume file, same class name) | none |
| 2D/3D clients, `clients/protocol`, `clients/shared` (`host_clock.gd`), the launcher, the Python and Rust SDKs | read `/admin/clock` and `/admin/stop` only; none reads `/admin/seats` (grep: no hit) | none, proved by the C0 re-grep on the frozen base |

The admin surface is not versioned by `protocol` (`ARC-44`). Adding a state value is a change to a closed vocabulary,
so every in-repository reader is updated in the same commit, with a test. §11.2 gains the sentence: "an admin tool
outside this repository must treat an unknown `state` as opaque". If the C0 re-grep finds a reader that rejects unknown
states and cannot be updated in C3, the design stops and asks for a `protocol` bump instead. That would be a material
deviation.

### 3.9 Replaceability per Person

Per seat, the decision list chooses `rule`, `motivated`, exclusive `lm`, or layered `lm` over `rule`/`motivated`. A
human, an MCP agent or another external controller may take any of them over through the existing join; release
returns the seat to its default (layered seats return to `hosted`, and the delegate may attach again). Person identity,
holdings and history never depend on which controller drove (dialogue invariant 2).

---

## 4. Audit table for implementation (re-checked at C0 on the frozen base)

| Seam | File | Change |
| --- | --- | --- |
| Seat binding table | `server/src/seats.rs` (492 lines) | `Binding::Delegated { slot: HostedSlot, delegate: Connected, set }`; `decide` rules of §3.2; `report` → `SeatState::Delegated { session, withheld }`; `due`/`hosted_mut` include delegated seats. If the file passes ~550 lines, move the delegate rules to `server/src/seats/delegate.rs`. |
| Hosted consult | `server/src/runtime.rs` l. 483–495 | withhold delegated types (§3.3 rule 1) |
| Session submit | `server/src/session*.rs`, `server/src/protocol*.rs` | rule 4 refusal `not_delegated`; `join.delegate`; refusal `not_delegable` |
| Host composition | `tools/cli/src/serve.rs` | pass each seat's delegate set to the seat roster |
| Decision list | `cognition/decision/src/read.rs`, `resolve.rs`, `format.rs`, `json.rs` | `delegate:` decode and refusals; format 4 |
| Action-type check | `tools/cli/src/decisions.rs` | ids exist in the world's installed Systems |
| SDK | `sdk/python/…/wire/frames.py` (join), refusal codes | optional `delegate`; decode the two codes |
| Assignment | `cognition/lm-controller/src/mineworld_cognition/controller/assignment.py` | format 4; `LmSeat.delegate: frozenset[str] \| None` |
| Runner | `controller/seat.py`, new `controller/delegate.py`, `controller/choice.py` | §3.5 |
| Packaged list | `packaging/decisions/market-town-alice-lm.yaml` (#565) | `delegate: [talk]` (Q-SL5) |

---

## 5. Acceptance (observable)

| ID | Criterion | How |
| --- | --- | --- |
| **AT-SL1 trial regression** | With **every** Market Town resident (all seats except `visitor`) on layered `lm`, a scripted backend that always answers `say` with a fixed line when spoken to and `nothing` otherwise, `server --town --decisions <all-layered>.yaml`, 2 simulated hours from the save's start at the test's time scale: every resident submits ≥ 1 accepted `walk-to`, and every resident whose agenda part begins inside the window reaches its agenda place. The **same criterion is first calibrated on a rule-only run** of the same world, seed and window in the same commit; the layered run must pass every check the baseline passes. | real binary test, journal read via `mineworld inspect`/history JSON |
| **AT-SL2 exclusive regression proves the test** | The same scenario with the exclusive mode (no `delegate:`) fails AT-SL1's walking check (planted contrast; proves the oracle sees the defect). | same harness |
| **AT-SL3 no double speech** | While a delegate is attached, the journal holds no `talk` whose actor is the seat and whose request came from the primary; `GET /admin/seats` shows `withheld ≥ 1` for a seat that was spoken to. | server runtime test + real binary |
| **AT-SL4 refusal** | A delegate submitting `walk-to` is refused `not_delegated`; nothing is journaled; the primary's walking continues. A `join { delegate: true }` on an exclusive-mode or human-held seat is refused `not_delegable` / `seat_occupied`. | server tests |
| **AT-SL5 fallback without a gap** | Kill the cognition process mid-walk: the resident's walk-step cadence shows no gap > one pace across the kill; the rule's next reply to a spoken line is journaled within one pace + 1 s wall. A scripted backend that always times out leads to detach, rule replies during `handback_s`, rejoin after. | real binary |
| **AT-SL6 determinism** | Two server runtime runs with a scripted delegate submitting at fixed world instants under the stepped clock produce byte-identical journals; the in-process template test (`tools/cli/tests`) is unchanged and green. | Rust tests |
| **AT-SL7 human takeover** | A plain `join` on a delegated seat yields `took_over: "hosted"` and `closing { taken_over }` to the delegate; `leave` returns the seat to `hosted`, and the delegate rejoins. Person id, wallet and holdings unchanged throughout. | server test + real binary |
| **AT-SL8 no model, no change** | With no cognition process, a layered decision list produces the same journal as the rule-only list for the same seed and stepped clock (the primary is the same model; nothing is withheld without a delegate). | Rust test, byte compare |
| **AT-SL9 schema** | In delegate mode with `delegate: [talk]`, the `CompletionRequest`'s schema enum is exactly `["say", "nothing"]`; no request ever carries `go`/`sleep`; golden fixture committed. | Python test |
| **AT-SL10 30 % garbage** | The P6 garbage scenario (`tests/garbage.py`) in delegate mode: world facts valid, every consult resolves, every resident keeps walking. | Python real-binary test |
| **AT-SL11 undrivable delegate set** | `delegate: [talk, walk-to]` for every resident: the runner joins no seat and logs `assignment_mismatch` naming `walk-to`; `GET /admin/seats` shows every resident `hosted`; AT-SL1's walking check passes. | Python real-binary test |
| **AT-SL12 quietness, measured (red-team F4)** | Lines per resident-hour, counted as accepted `talk` facts by actor, are recorded in AT-SL1 for the rule-only baseline and for the layered run. The scripted backend answers `say` on `spoken_to` and `arrived` triggers, as the live controller is prompted to. Floor: layered ≥ 0.5 × baseline over the window, for the town as a whole; the per-resident table goes in the ledger. The floor is a proposal for the operator to confirm at freeze (see Q-SL3). Below the floor, the design returns with Q-SL4 (b). | same harness |

AT-SL2 (the planted contrast) runs in CI with the rest of the real-binary suite, not once (red-team F8).

Mutation checks (planted, red, reverted; recorded): (M5) the runner accepts a delegated `walk-to` without the F3
check → AT-SL11 red; (M1) withhold disabled → AT-SL3 red; (M2) refusal rule 4 disabled
→ AT-SL4 red; (M3) runner offers `go` in delegate mode → AT-SL9 red; (M4) delegate drop leaves a hold → AT-SL5 red.

---

## 6. Ordered semantic commits

Two PRs: **SL-a** (Rust: specs, decision list, server) and **SL-b** (Python: SDK, runner, integration). SL-b starts on
the `main` SHA that contains SL-a.

### C1 — specifications and the decision record (SL-a)

1. **Goal.** Write the contract before the code (`CLAUDE.md` §2.2): bindings, arbitration, decision-list key.
2. **Scope.** `server/PROTOCOL.md` §4.2 (five states, §3.2 table), §6 (rule 4 refusal), §10 table rows (`join.delegate`,
   `not_delegable`, `not_delegated`. The frame fields are additive within revision 2, because each reaches only a
   client that sends `delegate`, as with S27-a. The admin state `delegated` is **not** covered by that argument; it is
   handled by §3.8's reader table), §11.2 (with the "unknown state is opaque" sentence); `ARC-44` dated note; `docs/MODULE_SPEC.md` §4.1 and §5 LM Controller;
   dated amendment of `I-3` in `step-12-server.md`; new `docs/decisions/ARC-<next>.md` "A seat's action types may be
   split between its in-server controller and one delegate" (options S/C/H/P of Q-SL1 with verdicts) and
   `INDEX.md`; dated note on `ARC-73` (handback in layered mode = detach). Non-goals: no code.
3. **Plan.** [ ] PROTOCOL.md edits [ ] MODULE_SPEC edits [ ] I-3 note [ ] ARC record + INDEX [ ] ARC-73 note.
4. **Validation.** Docs lint used by CI (markdown links, generated references unchanged); terminology review
   (`Controller`, `ActionIntent`, `Event` used exactly; "delegate" defined once).
5. **Acceptance.** Every rule of §3.2–§3.4 has exactly one home; no README carries a rule.
6. **Edge cases.** Contradiction with `PROTOCOL.md` "a seat is never driven by two controllers at once" — rewritten,
   not left.
7. **Evidence.** Lint output; diff summary.
8. **Boundary.** Docs only.

### C2 — decision list `delegate:` and format 4 (SL-a)

1. **Goal.** Declare layered mode as data, refused precisely when wrong.
2. **Scope.** `cognition/decision/src/{read,resolve,format,json}.rs` + tests; `tools/cli/src/decisions.rs` (action-type
   check, `town:` wording); `docs/reference/decisions.md` regenerated. Non-goal: server behaviour.
3. **Plan.** [ ] decode + refusals [ ] chain-end rule [ ] action-type check [ ] format 4 JSON [ ] digest [ ] header text.
4. **Validation.** Read tests: unknown id, empty list, duplicate, on an in-process model, chain ending at `none`, with
   line/column. JSON golden for format 4. Default parity: a file without `delegate:` resolves and digests exactly as
   before except the format number (golden diff reviewed).
5. **Acceptance.** Every refusal names file, line, column; `mineworld decisions market-town --decisions all-layered.yaml
   --json` prints `"delegate": ["talk"]` per resident.
6. **Edge cases.** Action type of an uninstalled System → refused at load; `--seat-model` override onto a layered model
   inherits its block.
7. **Evidence.** `cargo test -p mineworld-decision`, `cargo test -p mineworld-cli decisions` counts and wall time
   (through the heavy-job slot).
8. **Boundary.** No server change.

### C3 — the delegated binding in the server (SL-a)

1. **Goal.** §3.2 transitions and §3.3 arbitration, one writer.
2. **Scope.** `server/src/seats.rs` (+ `seats/delegate.rs` if needed), `runtime.rs`, session/protocol modules,
   `tools/cli/src/serve.rs`, `server/tests/seats.rs`, `server/src/runtime/tests.rs`. Non-goal: no change for seats
   without a delegate set.
3. **Plan.** [ ] binding variant [ ] join rules + codes [ ] withhold [ ] refuse [ ] drop → hosted, no hold
   [ ] admin report [ ] composition passes sets.
4. **Validation.** Race test (three joins + a delegate join on one seat: exactly one owner per partition);
   AT-SL3/4/6/7/8 at the runtime level; existing `seats.rs`/`grants.rs` suites unchanged and green.
5. **Acceptance.** AT-SL3, 4, 6, 7, 8 pass; mutations M1, M2, M4 red then reverted.
6. **Edge cases.** Rescale while delegated (`rescaled` still reaches the primary); `release` admin on a delegated seat
   (→ `hosted`, delegate closed `kicked`); world paused (delegate submits refused `paused` as any session).
7. **Evidence.** Targeted `cargo test -p mineworld-server` (slot), counts, wall time; CI on exact head.
8. **Boundary.** No cognition change.

### C4 — SDK and runner delegate mode (SL-b)

1. **Goal.** The LM joins as a delegate and can only propose delegated actions.
2. **Scope.** `sdk/python` join field and codes; `controller/assignment.py` (format 4), new `controller/delegate.py`,
   `controller/seat.py` (no net growth), `controller/choice.py`; tests and a schema golden. Non-goal: exclusive mode.
3. **Plan.** [ ] SDK [ ] assignment [ ] schema filter [ ] trigger filter [ ] no pacer [ ] detach-as-handback
   [ ] `not_delegable` handling [ ] drivable-type check before join (§3.5, F3).
4. **Validation.** AT-SL9; unit-of-behaviour tests through `tests/scripted_seat.py` (a fake server): detach on each
   fallback outcome, rejoin after `handback_s`, never `go`; exclusive-mode goldens byte-identical (default parity).
5. **Acceptance.** AT-SL9, M3, and M5 (unit level, fake server); exclusive-mode `prompt_request*.json` and `social_choice.schema.json` unchanged.
6. **Edge cases.** Assignment says delegate but server refuses (`not_delegable`) → stop, log, no exclusive retry.
7. **Evidence.** `uv run pytest cognition/lm-controller/tests -k "delegate or assignment or choice"` counts, wall time.
8. **Boundary.** No server change.

### C5 — integration, packaged list, docs (SL-b)

1. **Goal.** Prove the town keeps its day with every resident on the LM.
2. **Scope.** `tools/cli/tests/` (real-binary layered harness reusing `tools/cli/tests/support/cognition.rs` from
   #565), fixture `all-layered.yaml`, `packaging/decisions/market-town-alice-lm.yaml` (Q-SL5),
   `cognition/lm-controller/README.md`, `tools/launch/LAUNCHER.md` §10 wording.
3. **Plan.** [ ] AT-SL1 + calibration [ ] AT-SL2 contrast [ ] AT-SL5 [ ] AT-SL10 [ ] AT-SL11 [ ] AT-SL12 [ ] packaged list [ ] docs.
4. **Validation.** Real-binary tests with the scripted backend, ≤ 10 min each, one heavy slot.
5. **Acceptance.** AT-SL1, 2, 5, 10, 11, 12 pass; merged only after #616's implementation (§3.6); packaged smoke unchanged (smoke ignores the profile).
6. **Edge cases.** Slow CI runners: bounds are world-time based, wall bounds only for the kill gap.
7. **Evidence.** Test names, counts, wall times; the AT-SL1 per-resident table in the ledger.
8. **Boundary.** No live model. An optional live check with a real model is a separate, operator-approved gate.

---

## 7. Risks

| Risk | Mitigation |
| --- | --- |
| Residents become quieter. While a delegate is attached, the rule's replies, greetings and initiative `talk` are all withheld. With every resident layered, all speech depends on the model's triggers; the trial's rule residents, who started conversations, are gone. | AT-SL12 measures lines per resident-hour against the rule-only baseline, with a floor; the next live trial repeats the measurement; Q-SL4 (b) is the prepared follow-up. |
| A conversation is cut by a due commute | Intended: the routine wins (requirement). The rule already lingers on a reply turn (Q-SL3). |
| `I-3` amendment weakens a safety property | The partition is declared before start, disjoint and total; the race test proves one owner per partition; a human join still takes the whole seat. |
| Per-seat request budget (`ARC-97`) is shared by primary and delegate | The primary is not a session and is not budgeted; only the delegate's requests count. Recorded in C1. |

## 8. Live sections

### 8.1 Progress

- [x] Draft written (SL-20261129-1), audit on `origin/main @ ef370b48` and #565 @ `200131d5`.
- [x] Red-team review of the draft: FREEZE-AFTER-FIXES (`_reviews/615-20261129.md`); fixes applied in SL-20261129-2 (§8.2).

### 8.2 Red-team dispositions (SL-20261129-2)

| Finding | Disposition |
| --- | --- |
| F1 "additive" claim false for the admin state | Fixed: §3.8 lists every reader and producer of seat state, with its change; C1 wording corrected |
| F2 I-3 missing clauses | Fixed: clauses (a) the set is fixed by the decision list, `join` never carries a set; (c) a plain join takes the whole seat; (d) no delegate means exactly `hosted` |
| F3 delegating a movement type freezes the town | Fixed: §3.5 drivable-type check before join; AT-SL11; M5 |
| F4 quietness under-stated | Fixed: AT-SL12 measures against the rule-only baseline, floor proposed in Q-SL3 |
| F5 linger bound | Fixed: stated in §3.3, proved by AT-SL1 |
| F6 spend and merge order | Fixed: §3.6 merge order (SL-b after #616's implementation); header cross-reference |
| F7 `seats/delegate.rs` decision | Kept: decided at C3 by the ~550-line trigger |
| F8 AT-SL2 in CI | Fixed: stated under §5 |
- [ ] Operator answers Q-SL1 … Q-SL6.
- [ ] DESIGN FROZEN.

## 9. Execution contract

To be filled at freeze (base SHA, owners per PR, heavy-job slot policy, local versus CI evidence, stop conditions:
any change to §3.2's transition table or §3.3's arbitration after freeze is a material deviation).
