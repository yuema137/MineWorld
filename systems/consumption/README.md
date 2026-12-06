# systems/consumption/

**`mineworld-consumption`**: eating the food and drinking the drinks a person carries.

```text
provides    eat { item }       a held kind of category `food`
            drink { item }     a held kind of category `drink`
states      items-consumed     inventory's fact, through `consume` (whole units)
            portion-used       inventory's fact, through `use_portion` (a bite of a bigger kind)
emits       meal-ended         { person, items, started }: to the eater alone
process     meal               the eater's meal: 20 min after food, 10 min after a drink, extended
                               by every further eat or drink
offers      one complete eat or drink per edible or drinkable kind held, no target
owns        nothing
depends on  inventory          (and reads item's category)
```

A person eats what they carry, wherever they are. Goods — a mug, a pen — are never consumed. This
is the interaction, not a need: nobody gets hungry. Removing this pack removes `eat` and `drink`
and nothing else.

A meal takes world time. Each bite or sip still takes effect at its own instant; the `meal`
Process only records how long the meal lasted, so history can say "ate from 12:30 to 12:50".
Others are not told that someone is eating.

```sh
cargo test -p mineworld-consumption
```

The decision is [`ARC-38`](../../docs/DECISIONS.md). Design and evidence:
[`step-10-market.md`](../../.structured-coding/plans/mvp0/step-10-market.md) §4.5 (E-C5); the meal
Process: [`action-duration/overall.md`](../../.structured-coding/plans/action-duration/overall.md) D-AD-2.
