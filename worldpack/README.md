# worldpack

**`mineworld-worldpack` turns a folder of world files into a running world.** A **World Pack** is a
world's own content: its places, its people, its item kinds and organizations, and the list of System
Packs it uses, all in YAML. This crate reads that folder, checks it, and builds the world it describes.

## How it fits

The [kernel](../kernel/README.md) knows nothing about any particular world, and a
[System Pack](../systems/README.md) knows only its own rules. This crate puts them together for one
world. It installs the packs the world names and turns each authored fact (where Alice starts, what
the café sells) into an event that the owning pack records. The `mineworld` command
([`tools/cli`](../tools/cli/README.md)) and the [server](../server/README.md) use it to open a world.

Installing a new System Pack edits nothing here. The loader finds every pack through the build's
installed set, [`systems/installed`](../systems/installed/).

## One example

```rust
let pack = WorldPack::read("worlds/social-cafe")?;   // check it, or say what is wrong and where
let loaded = pack.load(WorldTime::EPOCH)?;           // install its packs, create its people and places
```

From the command line the same check is:

```sh
mineworld validate worlds/social-cafe
```

## Read next

- [`docs/MODULE_SPEC.md`](../docs/MODULE_SPEC.md) §4 and §4.1: what a World Pack may say, and how the
  loader resolves it.
- [`docs/reference/`](../docs/reference/README.md): every field of every file, generated from the code.
- [The guide](../docs/guide/README.md): build a World Pack by hand, step by step.
