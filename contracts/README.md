# contracts

**`mineworld-contracts` is the shared vocabulary every part of MineWorld speaks.** It defines the
typed values that cross a boundary: identifiers (a Person's id is not a Place's id), entities and
components, an action intent and its answer, an event and its cause, a location, and what an
observer is shown. It is pure data with validation. There is no storage, no scheduling and no
networking here.

## How it fits

Everything depends on this crate, and it depends on nothing of MineWorld's. The
[kernel](../kernel/README.md), the [System Packs](../systems/README.md), the
[server](../server/README.md) and the clients' protocol all use these types. That is why a 2D client,
a 3D client and an AI agent can send the same request and read the same answer.

## One example: a position the simulation can replay

A location is a semantic place, optionally refined by a position in it. The position is whole
millimetres, never floating point:

```rust
// "6 m along and 8 m across the café's floor": whole millimetres (i32)
LocalPosition::on_ground(Millimetres::new(6000), Millimetres::new(8000))
```

Positions reach the event log, and a replay must give exactly the same world, so the crate has no
floating-point type at all (`tests/spatial.rs` checks that). It also has no renderer concept: no mesh,
camera, collider or animation. Each client maps a location onto its own engine.

```sh
cargo test -p mineworld-contracts
cargo doc -p mineworld-contracts --open      # the crate docs are the reference
```

## Read next

- The crate docs ([`src/lib.rs`](src/lib.rs)): the five rules for anything added here, and
  [`src/spatial.rs`](src/spatial.rs) for the spatial rules.
- [`tests/compile_fail/`](tests/compile_fail/): mistakes that must not compile, such as a Place
  used where a Person is required.
- [`docs/CORE_CONCEPTS.md`](../docs/CORE_CONCEPTS.md): what each term means.
- [`docs/ARCHITECTURE.md`](../docs/ARCHITECTURE.md): what may and may not leak into this layer.
