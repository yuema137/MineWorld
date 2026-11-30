# systems/naming/

**`mineworld-naming`**: what people and places are called.

```text
section     name                 a person's or place's `name: Alice Moreau`, or
                                 `name: { default: The Copper Kettle, forms: { zh_Hans: … } }`
emits       named, place-named   at genesis, from that section
owns        DisplayName          component `display-name`, payload { "name": …, "forms": { … } }
discloses   DisplayName          to everybody who perceives the subject — names are public
            DoorNames            `door-names`: about a place, the name of each place its doorways lead to
reads       Passages             movement's public component, to build door names
```

Before this pack, nothing owned a name, so no client could show one and Alice said "Earlier, person
4 said …". Now a client reads the name from the observation, and a controller says "Earlier, Vera
Lindgren said …". A place's name reaches the same observers as its tags: whoever stands in it, and
whoever stands beside one of its doorways. A client picks the form for its language; it never translates.

It is called `naming` because "identity" is the kernel's word for an entity's id.

```sh
cargo test -p mineworld-naming
```

The decisions are [`ARC-31`](../../docs/decisions/ARC-31.md) and
[`ARC-363`](../../docs/decisions/ARC-363.md). The section format is
[`MODULE_SPEC.md`](../../docs/MODULE_SPEC.md) §4.1. Designs and evidence:
[`step-09-social.md`](../../.structured-coding/plans/mvp0/step-09-social.md) §4.3 (C2–C4) and
[`pr-pdn-place-display-names.md`](../../.structured-coding/plans/mvp0/pr-pdn-place-display-names.md).
