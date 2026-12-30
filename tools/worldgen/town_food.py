"""The first groceries: what each resident has to eat on the first morning (pr-day-one-residents.md §4.1, D1-a).

```text
target       per household: the sum over its adults of energy a day x `at_home`, x days drawn evenly from
             `days_least` ... `days_most`
main food    one a town: of the foods on sale whose energy covers `days_least` at home for the town's hungriest
             adult, the one with the least energy; if none does, the one with the most
how many     target / its energy, to the nearest whole item; each adult at least as many as cover `days_least`
small things the other foods on sale, drawn in the shops' proportions, each only while it brings the household
             nearer to its target
dealt        each adult their own least first, the rest in turn, at most `items_most` a person
```

Which limit wins: the household's money, then `items_most`, then `days_least`, then the drawn days. A household too
poor for `days_least` gets what its money buys and is named in the report; food too small to cover `days_least`
within `items_most` refuses the town. Money is a ceiling only: nothing is taken from a wallet.

The numbers are settings (`data/groceries.yaml`, or the spec's own `first_food`), the foods the town's shops'.
Nothing is refilled after the world begins.
"""

from __future__ import annotations

import math
import random
from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from typing import cast

from town_data import Node, Spec, Table, TownRefused
from town_people import Economy
from town_plan import Workplace

SETTINGS = ("at_home", "days_least", "days_most", "items_most")


@dataclass(frozen=True)
class FirstFood:
    """The settings, each with its unit in `data/groceries.yaml`."""

    at_home: float
    days_least: float
    days_most: float
    items_most: int


@dataclass(frozen=True)
class Food:
    kind: str
    kcal: int
    price: int
    weight: int
    """How much of it the shops make, against the others: their proportion."""


@dataclass(frozen=True)
class Adult:
    key: str
    kcal_per_day: int


@dataclass(frozen=True)
class Dealt:
    holdings: Mapping[str, dict[str, int]]
    """By adult: how many of each kind."""
    days: float
    """The days drawn for the household."""
    capped: bool
    """`items_most` kept the household below the days drawn."""
    short: tuple[str, ...]
    """The adults whose household could not pay for `days_least`."""


def read_settings(table: Table, spec: Spec) -> FirstFood:
    """The table's settings, each replaced by the spec's own `first_food` entry where it has one."""
    stated = {**table.section("first_food")}
    for name in cast(Node, spec.get("first_food") or {}):
        if name in SETTINGS:
            stated[name] = {"value": spec.number("first_food", name)}
    values = {name: float(cast(float, cast(Node, stated[name])["value"])) for name in SETTINGS}
    holds = int(table.value("person_holds"))
    at_home, least, most = values["at_home"], values["days_least"], values["days_most"]
    items = values["items_most"]
    if not 0 < at_home <= 1:
        raise TownRefused("first_food.at_home", f"{at_home} is not a share above 0 and at most 1")
    if not 0 < least <= most:
        raise TownRefused(
            "first_food.days_least", f"{least} is not above 0 and at most days_most ({most})"
        )
    if items != int(items) or not 1 <= items <= holds:
        raise TownRefused(
            "first_food.items_most",
            f"{items:g} is not a whole number from 1 to {holds}, all a person can hold",
        )
    return FirstFood(at_home, least, most, int(items))


def foods_on_sale(spec: Spec, workplaces: Sequence[Workplace], economy: Economy) -> list[Food]:
    """What nourishes in the shops the spec names in `first_food.shops`, by kind: the cheapest price, the summed make."""
    named = cast(list[str], cast(Node, spec.get("first_food") or {}).get("shops") or [])
    if not named:
        raise TownRefused("spec: first_food.shops", "names no shop to buy the first groceries in")
    made = cast(Node, cast(Node, spec.get("food"))["production"])
    foods: dict[str, Food] = {}
    for key in named:
        shop = next((w for w in workplaces if w.key == key), None)
        if shop is None:
            raise TownRefused("spec: first_food.shops", f"{key!r} is no place of this town")
        sold = [(org, k) for org, ks in shop.shop for k in ks if economy.kcal.get(k, 0) > 0]
        if not sold:
            raise TownRefused(
                f"shop {key}", "sells no food; first_food.shops must name shops that do"
            )
        for org, kind in sold:
            price = economy.prices[org][kind]
            weight = int(cast(int, cast(Node, cast(Node, made[org])["produces"])[kind]))
            seen = foods.get(kind)
            if seen is not None:
                price, weight = min(price, seen.price), weight + seen.weight
            foods[kind] = Food(kind, economy.kcal[kind], price, weight)
    return [foods[kind] for kind in sorted(foods)]


def _least(adult: Adult, settings: FirstFood) -> float:
    """The energy that covers `days_least` at home for `adult`."""
    return adult.kcal_per_day * settings.at_home * settings.days_least


def main_food(foods: Sequence[Food], adults: Sequence[Adult], settings: FirstFood) -> Food:
    """The town's one main food, or `TownRefused` if `items_most` of it cannot cover `days_least`."""
    least = max(_least(adult, settings) for adult in adults)
    covering = [food for food in foods if food.kcal >= least]
    main = (
        min(covering, key=lambda food: (food.kcal, food.kind))
        if covering
        else max(foods, key=lambda food: (food.kcal, food.kind))
    )
    if main.kcal * settings.items_most < least:
        raise TownRefused(
            f"first food {main.kind}",
            f"{settings.items_most} a person at {main.kcal} kcal do not cover {settings.days_least:g} days at home "
            f"({least:.0f} kcal); lower first_food.days_least, raise first_food.items_most, or sell a food with more energy",
        )
    return main


def deal(
    adults: Sequence[Adult],
    money: int,
    foods: Sequence[Food],
    main: Food,
    settings: FirstFood,
    rng: random.Random,
) -> Dealt:
    """One household's groceries, by the rule in this module's header."""
    days = rng.uniform(settings.days_least, settings.days_most)
    target = sum(adult.kcal_per_day for adult in adults) * settings.at_home * days
    hands: dict[str, dict[str, int]] = {adult.key: {} for adult in adults}
    total, left = 0, money

    def items(key: str) -> int:
        return sum(hands[key].values())

    def give(key: str, food: Food) -> None:
        nonlocal total, left
        hands[key][food.kind] = hands[key].get(food.kind, 0) + 1
        total += food.kcal
        left -= food.price

    need = {adult.key: math.ceil(_least(adult, settings) / main.kcal) for adult in adults}
    asked = round(target / main.kcal)
    count = min(max(asked, sum(need.values())), len(adults) * settings.items_most)
    for _ in range(count):
        if main.price > left:
            break
        # Whoever still lacks their own least comes first; then whoever has the fewest.
        key = min(hands, key=lambda k: (items(k) >= need[k], items(k)))
        give(key, main)

    small = [food for food in foods if food.kind != main.kind]
    while small and (key := min(hands, key=items)) and items(key) < settings.items_most:
        food = rng.choices(small, [f.weight for f in small])[0]
        if food.price <= left and abs(total + food.kcal - target) < abs(total - target):
            give(key, food)
        else:
            # The gap and the money only shrink, so what does not fit now never will.
            small.remove(food)

    kcal = {food.kind: food.kcal for food in foods}
    short = tuple(
        adult.key
        for adult in adults
        if sum(kcal[k] * n for k, n in hands[adult.key].items()) < _least(adult, settings)
    )
    return Dealt(
        holdings={key: dict(sorted(held.items())) for key, held in hands.items()},
        days=days,
        capped=asked > len(adults) * settings.items_most,
        short=short,
    )
