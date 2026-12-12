# systems/home/

**`mineworld-home`**: where each person lives.

```text
section     home        a person's `home: { place: apartments }`
emits       housed      at genesis, from that section; system-internal
owns        Home        component `home`, payload { "place": <PlaceId> }
discloses   Home        to that person and nobody else
reads       nothing     no system dependency
```

A person's home is one place, their usual residence. People who name the same place are housemates; a
person with no `home:` section simply has no home here (a visitor, a passer-by). A home is set when the
world begins and does not change while it runs.

Other packs ask through `home_of(world, person)` and `residents_of(world, place)`. Neither says whether
the person is alive or present.

```sh
cargo test -p mineworld-home
cargo test -p mineworld-cli --test home
```

The decision is [`ARC-388`](../../docs/decisions/ARC-388.md). The section format is
[`MODULE_SPEC.md`](../../docs/MODULE_SPEC.md) §4.1. Design and evidence:
[`pr-home-pack.md`](../../.structured-coding/plans/research-use/pr-home-pack.md).
