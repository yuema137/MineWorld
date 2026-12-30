# PR OW: an act that expresses the person's own will is never made by a fallback

**Lifecycle:** `DESIGN FROZEN (operator, 2026-12-23)`, relayed by the coordinator. The ruling of §1 and both switches of §5
(S1 and S2, "stop both", with the restart limit named) are the operator's. Option A of §3 is the coordinator's choice: it
changes nothing a player or a save can see. The red team confirmed r2 freezable (`_reviews/892-893-882r3-20261223.md`, W1
and W2 applied). Scope, invariants and acceptance are frozen; progress and evidence stay writable.
**Implemented:** #901, merged 2026-12-24 as `dc0273b48`.
**Base:** `origin/main` at `4824a74ab`. **Branches:** `docs/plan-own-will-acts` (this note),
`impl/own-will-acts` (the code, one PR from main).

## 1. The ruling and what happens today

Operator, 2026-12-23: when a model's answer fails, its call budget is spent or the model is unavailable, the fallback no
longer votes for the person. Without a decision of their own they do not vote, whatever the reason. A person whose
controller is always `rule` or `motivated` votes as before.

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

**An act is the person's own will when it counts only because it is that person's choice.** Made by somebody else, it is
false, whatever it goes on to change.

| Act | Declared | Why |
| --- | --- | --- |
| `vote`, `propose` | yes | It counts as this person's voice, and as nothing else. No fallback proposes today; declaring it keeps that true of later models |
| signing or endorsing (none exists yet) | yes, by the System that adds it | The same test |
| `penalize` | yes (S2) | A fine is the manager's own choice, and it is not needed to keep anybody living |
| `eat`, `sleep`, `walk-to`, `buy`, `sit` | no | They keep the person living, which is what a fallback is for |
| `accept-invitation`, `decline-invitation`, `give` | no | Everyday dealings; with an invitation, somebody is waiting for the answer |
| `talk`, `send-message`, `publish-notice` | no | Speech by the fallback, and how it is remembered, belongs to the memory design (#885) |

## 3. The declaration (public contract change)

**A. Through the composed world (chosen).** The kernel's `System` trait gains one method with a default, so no
existing System changes:

```rust
/// The acts I provide that count only because they are the actor's own choice. A host lets nobody make them for a person.
fn own_will(&self) -> OwnWillActs { OwnWillActs::none() }
```

Governance answers `OwnWillActs::none().with::<Vote>().with::<Propose>()`; the action type is read off the Rust type. A
declared act that the System does not provide is refused at installation.

- **Not in saves (O1).** `SystemDeclaration` is written into every save and compared on opening. The answer is therefore
  kept beside it, in the registry's entry, and never enters `SystemDeclaration`, `InstalledSystemRecord` or
  `check_composition`. That is also right in substance: it says who may choose, not what the state is. The save format
  number does not change.
- **Read once (W1).** The answer is read once, at installation. A world restored from a save takes it from the installed
  code, never from the save.
- **One wrapper.** At start a host collects the declared types from the registry. It wraps the model of each seat whose
  *assigned* model is out of process (`ResolvedSeat::assigned`). The wrapper is a `SeatModel` in `cognition/decision`. For
  `decide` and `step` it removes the declared offers from the observation, then asks the real model.
- **The same instants (O3).** The wrapper passes on `id`, `busiest_draw` and `addressed` unchanged, and the model keeps
  its parameters, seed, period and elapsed time. When a seat is consulted therefore does not move.
- The kernel stores the answer without acting on it, no controller names `vote`, and nothing changes on the wire or in
  facts. Limit: a client or an outside agent is not told which offers are declared.

**B. On each offer.** `Offer` stamps an optional flag on the `Affordance`, and the wrapper reads it there. Any controller
or client can see it, for example to ask a player to confirm. But the Python SDK refuses unknown fields
(`extra="forbid"`), so this needs protocol 3, the SDK, the Godot client and the golden frames, and nothing needs the flag
there yet. B can be added on top of A later.

Rejected: a list of action names in a controller (each new System would edit it); removing the request after the fallback
chose it (the consult is wasted, and the next one chooses the vote again); a refusal by the System (the world does not
know who drives a person, E-8).

## 4. Behaviour under A

- **A failed or refused consult:** the fallback acts at that instant without the declared offers. The ballot stays open,
  so the model may still vote at a later consult. If it never does, the person has not voted, and `ballots` says so.
- **An `lm` seat with no model process:** no declared act for the whole run (ruled). `run`'s header says so.
- **Scheduled acts** still run. The author wrote them for that person, and they do not pass through the fallback.
- **Reports** gain one row: eligible people who did not vote. Turnout will fall, and v2.3's vote counts cannot be
  compared with later ones.

## 5. Two switches of the same mechanism, both on

Neither needs a second mechanism. The operator switched both on.

- **S1. A seat that a player or an outside agent has left.** The server gives it back to its assigned model, usually
  `rule`, which then votes for the person. With S1, `HostedBinding` says whether the seat has been driven by a connection
  since the server started, and the wrapper is applied from then on. A seat nobody ever joined votes as before.
  **Limit (W2, accepted):** the server does not store who drove a seat. After a server restart, `rule` votes again for a
  seat that a player left, until somebody joins it.
- **S2. A fine in a model-controlled manager's name.** With S2, employment declares `penalize` in `own_will()`. A manager
  on `rule` or `motivated` still fines. An `lm` manager's lateness case stays with the manager's own later consults.

## 6. Rulings, 2026-12-23

| Question | Answer | By |
| --- | --- | --- |
| A or B for the declaration | A | coordinator |
| May the fallback fine an employee in the name of a model-controlled manager | no (S2 on) | operator |
| May `rule` vote for a person whose player or outside agent has left | no (S1 on), restart limit accepted | operator |
| Does an `lm` seat without a model process ever vote | never: no own decision means no vote, whatever the reason | operator |
| Speech by the fallback | belongs to the memory design (#885) | coordinator |

If #845 lands first it removes `SeatModel::step`; the wrapper then covers `decide` only.

## 7. Acceptance

1. Headless: an `lm` seat with a stance, a stub that always hands back, and an open ballot: no vote, and the fallback's
   other acts continue. The same seat on `rule` votes.
2. The stub fails once and then votes: exactly one vote, the model's.
3. The same seat without `--cognition`, and on `server --town` with no process joined: no vote.
4. A test System declares its own act: the fallback leaves it alone, with no edit to a controller or a host.
5. A world with only `rule` and `motivated` seats has the same history as before.
6. **O1:** a save with governance made before this PR, kept as a fixture, opens after it and runs on; and a new save's
   composition is byte-identical to the old one's.
7. **O3:** a wrapped and an unwrapped model get the same consult instants, reply consults included. In a world that offers
   no declared act the two histories are identical.
8. S1: a player joins and leaves, then a ballot opens: no vote. A seat nobody joined votes.
9. S2: an `lm` manager's fallback does not fine; a `rule` or `motivated` manager with the same settings does.

Mutants that must be caught: the wrapper is not applied in `run`; not applied in `server`; `Vote` is not declared; the
wrapper is applied to a `rule` seat; the declaration enters the composition; `addressed` answers `None` in the wrapper;
the returned seat is not marked.

## 8. Execution contract

One PR from main, branch `impl/own-will-acts`. Paths: `kernel`,
`cognition/decision`, `server` (seat binding), `systems/{governance,employment}` (the declaration only), `tools/cli`, and the
documents with their decision record. No model calls and no spending. Rust builds run in the shared slot, one package at
a time, when the coordinator gives it.

| Item | Implementation | Validation | Logic review |
| --- | --- | --- | --- |
| Declaration, wrapper, both hosts, S1, S2, tests, documents | [x] #901, squash-merged as `dc0273b48`; record `ARC-407` | [x] PASS on `687885555` (later commits change test comments, two report scripts and the changelog only): `mineworld-kernel`, `-decision`, `-governance`, `-employment` and `-server` in full; `mineworld-cli` `own_will`, `governance_vote`, `lateness`, `lockstep_run` with its 11 ignored tests; clippy; `test_drivers.py`; all 12 planted mutants caught. CI run `51584374612` on `567fabc42`: `a_handed_back_seat_votes_only_by_its_own_model` ran and passed in the Python layer; the whole run finished with success | [x] red team PASS at `687885555`; the coordinator's own mutant (the server ignores `bound.joined`) caught |

Notes to the ledger:

- **Acceptance 5 holds by construction and was not compared with an older build.** A seat with no assigned external
  model, and that no connection has driven, gets the unwrapped model (`decisions::seat_models`; `serve.rs`). The mutant
  that wraps a `rule` seat is caught. What was compared is 7: without a declared offer, the wrapped and the unwrapped
  history are identical.
- **§4, reports.** `evidence/experiments-2/scripts/voting.py` prints `absent` per ballot: eligible, voted, did not vote,
  and who. It needs `--electorate`; without it the row says `n/a`.
