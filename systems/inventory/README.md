# inventory

**`mineworld-inventory` records what each person and organization holds**, and it is the only pack
that changes it. Kinds of things come from [`item`](../item/README.md).

## How it fits

Other packs decide *why* things move: a gift (`item-transfer`), a purchase (`economy`), a shift's
production (`employment`), a meal (`consumption`). None of them touches holdings directly. Each asks
inventory whether the change is allowed and states the fact through inventory's checked
constructor. Inventory checks it again before it writes anything. So holdings can never be changed by
a pack that does not own them.

## One example

Bob's person file in Market Town says what he starts with:

```yaml
holdings: { apple: 1, newspaper: 1 }
```

At genesis that becomes a `stocked` fact, visible to Bob. When he gives Vera the apple, `item-transfer`
states `items-transferred` through inventory, and both of them see it. A person carries at most six
items in all (`PERSON_CAPACITY`), so a person nobody drives cannot soak up the town's goods. An
organization has no limit.

```text
section     holdings             a person's or organization's `holdings:` section
emits       stocked              at genesis; visible to the holder
            items-transferred    through `transfer`; visible to both sides
            items-produced       through `produce`; visible to the holder
            items-consumed       through `consume`; visible to the holder
owns        Holdings             component `holdings`, in item order, never zero
discloses   Holdings             to the holder only
depends on  item                 only a declared kind can be held
```

The admission functions are `admit_transfer`, `admit_production` and `admit_consumption`.

```sh
cargo test -p mineworld-inventory
```

## Read next

- [`docs/MODULE_SPEC.md`](../../docs/MODULE_SPEC.md) §4.1: the `holdings:` section format.
- [`docs/DECISIONS.md`](../../docs/DECISIONS.md) `ARC-26` (a fact stated in another pack's
  vocabulary), `ARC-37` and `ARC-38` (this pack and the market, with their design records).
