# kernel

**`mineworld-kernel` is the small engine at the bottom of every MineWorld world.** It holds who
exists, what state each of them carries, how they are connected, and which system is allowed to
change what. It also keeps simulated time and runs each request through the systems.

It knows nothing about any particular world. There is no job, money, food or sleep in here. Those
are System Packs in [`systems/`](../systems/README.md), and a world with every pack removed is still
a valid, if empty, world.

## How it fits

```text
contracts   the shared vocabulary (ids, actions, events, places)
   ▲
kernel      world state, ownership, time, dispatch          ← this crate
   ▲
systems     the rules: presence, conversation, economy, …
   ▲
worldpack   loads a world's files and installs its systems
   ▲
server/CLI  hosts or runs the world
```

Saving to disk is one layer up, in [`persistence/`](../persistence/), so no storage engine enters the
kernel.

## Three ideas, with one example

**Only the owner writes.** Every piece of state belongs to exactly one system, and the compiler
enforces it:

```rust
world.insert(entity, MyComponent { .. })?;   // fine, inside my own system
world.insert(entity, YourComponent { .. })?; // does not compile
```

A system that needs another system's state changed emits an event, and the owner decides.

**A world is its systems.** Turn a system off and its actions are answered `Unavailable`. Nothing else
needs to change. [`tests/two_systems.rs`](tests/two_systems.rs) shows two worlds that differ by one
boolean.

**Time moves only when told to.** The kernel jumps straight to the next thing that is due, so three
hundred simulated days run in under a second, and they replay exactly from the same seed
([`tests/long_run.rs`](tests/long_run.rs)).

```sh
cargo test -p mineworld-kernel
cargo doc -p mineworld-kernel --open      # the crate docs are the reference
```

## Read next

- The crate docs ([`src/lib.rs`](src/lib.rs)): the module map, and the four rules for anything added here.
- [`docs/ARCHITECTURE.md`](../docs/ARCHITECTURE.md) §2 (what belongs in the kernel), §3 (the action
  pipeline) and §4 (the single-writer rule and how it is enforced).
- [`docs/CORE_CONCEPTS.md`](../docs/CORE_CONCEPTS.md): the words used here.
- [`docs/DECISIONS.md`](../docs/DECISIONS.md) `DEP-1`: why the storage is purpose-built rather than an
  ECS (an entity-component-system library).
