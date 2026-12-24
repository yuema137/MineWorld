# PR OW: an act that expresses the person's own will is never made by a fallback

**Lifecycle:** `DRAFT`. No code before the operator approves the contract change in §3.
**Base:** `origin/main` at `4824a74ab`. **Branch:** `docs/plan-own-will-acts`.

## 1. The ruling and what happens today

Operator, 2026-12-23: when a model's answer fails, its call budget is spent or the model is unavailable, the fallback no
longer votes for the person. Without a decision of their own they do not vote. A person whose controller is always
`rule` or `motivated` votes as before.

In report v2.3, 28 of 34 votes were cast by the fallback (five seeds; the model cast 6). Bob later told Ivan the vote was
his own opinion.

Two hosts run a fallback, and neither can tell a vote from a meal:

| Host | Where the fallback decides |
| --- | --- |
| `run` | `tools/cli/src/run/consult.rs`, at the instant of a handback (`--cognition`), or at every consult when no cognition process is given |
| `server --town` | `tools/cli/src/hosted.rs`, `PacedSeat::decide`, whenever the model's process does not hold the seat |

`rule` and `motivated` vote only from an offered `vote` (`rule-controller/src/governance.rs`). A fallback that is not
shown the offer does not vote, and makes its next choice instead.

## 2. Where the line runs

**An act is the person's own will when all it does is put on record what that person wants or holds, and not doing it is
an ordinary outcome.** Such an act has no use except as that person's statement, so one made by somebody else is false.

| Act | Declared | Why |
| --- | --- | --- |
| `vote`, `propose` | yes | The record is the whole effect. No fallback proposes today; declaring it keeps that true of later models |
| signing or endorsing (none exists yet) | yes, by the System that adds it | The same test |
| `eat`, `sleep`, `walk-to`, `buy`, `sit` | no | They keep the person living, which is what a fallback is for |
| `accept-invitation`, `decline-invitation`, `give`, `penalize` | no | They change what people do or own, and another person waits for the answer or bears it |
| `talk`, `send-message`, `publish-notice` | no | Not covered by the ruling. A line spoken by the fallback can also be remembered as the person's own: see question 3 |

## 3. The declaration (public contract change)

Both alternatives add one constant beside `Action::CATEGORY`. `vote` and `propose` set it to `true`:

```rust
/// Whether this act expresses the actor's own will, so that nobody may make it for them.
const OWN_WILL: bool = false;
```

They differ in how a host learns it.

**A. Through the composed world (recommended).** `SystemDeclaration::providing::<A>()` keeps the constant beside the
action type, as it keeps the type today. At start, a host collects the declared types from the installed Systems. It
wraps the model of each seat whose *assigned* model is out of process (`ResolvedSeat::assigned`). The wrapper is a
`SeatModel` in `cognition/decision` that removes the declared offers from the observation, then asks the real model.

- One wrapper serves both hosts. No controller names `vote`, and the kernel stores the flag without reading it.
- Nothing changes on the wire, in saves or in facts. Worlds without an out-of-process seat keep their histories.
- Limit: a client or an outside agent is not told which offers are declared.

**B. On each offer.** `Offer` stamps the flag on the `Affordance`, as an optional field, and the wrapper reads it there.

- Any controller or client can see it. For example, a client could ask a player to confirm.
- It changes the wire. The Python SDK refuses unknown fields (`extra="forbid"`), so an older SDK would refuse every
  observation that offers a vote. That needs protocol 3, the SDK, the Godot client and the golden frames, and nothing
  needs the flag there yet. B can be added on top of A later.

Rejected: a list of action names in a controller (each new System would edit it); removing the request after the fallback
chose it (the consult is wasted, and the next one chooses the vote again); a refusal by the System (the world does not
know who drives a person, E-8).

## 4. Behaviour under A

- **A failed or refused consult:** the fallback acts at that instant without the declared offers. The ballot stays open,
  so the model may still vote at a later consult. If it never does, the person has not voted, and `ballots` says so.
- **An `lm` seat with no model process:** no declared act for the whole run. The person is assigned a model that is
  unavailable, which is the ruling's own case. `run`'s header says so for these seats.
- **Scheduled acts** still run. The author wrote them for that person, and they do not pass through the fallback.
- **Reports** gain one row: eligible people who did not vote. Turnout will fall, and v2.3's vote counts cannot be
  compared with later ones.

## 5. Acceptance

1. Headless: an `lm` seat with a stance, a stub that always hands back, and an open ballot: no vote, and the fallback's
   other acts continue. The same seat on `rule` votes.
2. The stub fails once and then votes: exactly one vote, the model's.
3. The same seat without `--cognition`, and on `server --town` with no process joined: no vote.
4. A test System declares its own act: the fallback leaves it alone, with no edit to a controller or a host.
5. A world with only `rule` and `motivated` seats has the same history as before.

Mutants that must be caught: the wrapper is not applied in `run`; not applied in `server`; `Vote` is not declared; the
wrapper is applied to a `rule` seat.

## 6. Questions for the operator

1. A or B? Recommended: A.
2. An `lm` seat in a run without any model process: never votes? Recommended: yes, one rule for every case.
3. Speech by the fallback has the same effect on memory as Bob's vote had. Recommended: leave it out of this PR and
   settle it in the memory design (#885).
