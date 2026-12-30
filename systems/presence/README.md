# presence

**`mineworld-presence` knows where everyone is, and what each person may see and attempt.** Every
playable world installs it: it is how a client learns what is around its player and which actions
the server would accept right now.

## How it fits

Presence owns location. Other packs decide *movement* (`movement`, `bodies`) and offer their own
*actions* (`conversation` offers `talk`, `economy` offers `buy`). Presence asks each installed pack
what it offers and checks each offer against where people are. The answer is the observation every
client and controller receives. No client ever decides a rule.

**One example.** Vera stands at the café door. Her observation lists `talk` to Alice, marked
unavailable with the reason `too_far_away`. She walks to the counter, and the next observation lists
it as available. Presence did not know what `talk` is. `conversation` declared that talking needs
the same place and a short distance, and presence evaluated that against the two positions.

## What it owns and states

```text
owns        Presence               where a person is: a place, and optionally where in it
            present-in             the edge that says which place a person is in
provides    nothing                who may move a person is another system's decision
emits       arrived                somebody is now somewhere (genesis, or through `arrival`)
            person-entered-place   somebody is now in another place: an occupancy change
vocabulary  stopped-short          an arrival ended short of where it was asked to go; stated by
                                   a system that moves people, through `arrivals`, never here
                                   (`waits_until` when they were made to wait, `ARC-427`)
subscribes  arrived                so the state above is a projection of the event log
```

Two halves, and they are different kinds of thing:

- **`PresenceSystem`** is installed into a world, declares what it owns, and reduces `arrived`
  into that state.
- **`observe(...)`** is a query. Perception is a read, so it is a function over a composed world,
  and what it returns is an `Observation`: a value listing what one observer was shown, with no
  handle to the world inside it.

## Why this pack does not know what `talk` is

An observation carries **affordances** — what this observer may attempt, each with the server's
verdict — so that a 2D client and a 3D client can offer the same interactions without either
implementing a rule. The answers are not computed from a list of actions kept here. Each pack
implements `PerceptionProvider` and offers its own actions; this pack asks the kernel's route map
whether the action is still provided, and the contract layer's `SpatialRequirement::evaluate`
whether it is possible right now.

The same seam carries **state**: a pack says which of its own components an observer may know about
a given entity, and this pack puts back exactly what it is handed. It never walks the component
stores, because exposing a component on the grounds that it exists is how an observation becomes a
window onto everything.

The consequence is the point: disabling a pack removes its affordances *and* its state from every
observation in the world, and adding a pack requires no edit here. A test scans these sources for
another pack's vocabulary, because the claim is an absence and only a structural test can hold it.

## Presence owns where people are; who may move them is another system's decision

A world places its people by genesis. After that, a system that decides movement — `movement`, in
the worlds this repository ships — depends on this pack and states its `arrived` through the checked
`arrival` constructor; this pack reduces it and still refuses a value its state may not hold
([`DECISIONS.md` `ARC-26`](../../docs/DECISIONS.md)). When a person's place changes, this pack states
`person-entered-place`, because occupancy is its state. The `arrive` action this pack once provided
is retired: a distance rule beside an unrestricted relocation is not a rule.

Before it records an arrival, this pack asks every registered `ArrivalResolver` what the arrival
actually achieves — a pack that knows something this one does not may end it short or move other
people out of the way — checks each answer as the owner, and records only the result: the walker's
`arrived`, one for each person moved, and `stopped-short` when the walker ended short. Systems that
move people use `arrivals`; `arrival` is for placement and refuses what a resolver would change.
With no resolver registered, both build exactly the facts they always did
([`DECISIONS.md` `ARC-39`](../../docs/DECISIONS.md), [`src/resolve.rs`](src/resolve.rs)).

A resolver may also refuse an arrival that **enters** a place — never a move within one — through
`admits`. `admission` asks presence's own `admit` and then every resolver's `admits`; a deciding system's
`validate` and every arrival build ask that one function, so they cannot disagree
([`DECISIONS.md` `ARC-394`](../../docs/DECISIONS.md)).

```sh
cargo test -p mineworld-presence
cargo doc -p mineworld-presence --open      # the crate docs are the reference
```

Read [`src/lib.rs`](src/lib.rs) first, then [`src/interaction.rs`](src/interaction.rs) for the seam
and [`src/observe.rs`](src/observe.rs) for what an observer is and is not told.
