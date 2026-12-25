# item

**`mineworld-item` says what kinds of things exist in a world**: coffee, bread, a scarf. It does not
track who holds them. That is [`inventory`](../inventory/README.md). A shop's prices are
[`economy`](../economy/README.md).

## How it fits

An item file in a World Pack declares a *kind*, not one object. This pack records that the kind
exists, so every other pack (inventory, economy, consumption) uses the same vocabulary. An item file
without an `item:` section is an inert thing that nobody trades.

## One example

`worlds/market-town/items/coffee.yaml` contains:

```yaml
item: { category: drink, name: "Coffee (black)" }
```

At genesis this becomes a public `item-kind-declared` fact. Anyone who perceives a place is shown the
catalogue of kinds, with each kind's category and name.

```text
section     item                 an item file's `item:` section
emits       item-kind-declared   at genesis, from that section; public
owns        ItemKind             component `item-kind`
discloses   item-catalogue       on a place, to whoever perceives it
depends on  nothing
```

Other packs ask `is_declared(world, item)`.

```sh
cargo test -p mineworld-item
```

## Read next

- [`docs/MODULE_SPEC.md`](../../docs/MODULE_SPEC.md) §4.1: the item file format.
- [`docs/DECISIONS.md`](../../docs/DECISIONS.md) `ARC-36` (an item file is a kind) and `ARC-37`
  (this pack, with its design record).
