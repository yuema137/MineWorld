"""Reference table for T-3 (pr-mt2-drive-occasions.md §4), independent of the Rust code: when do two people who
only ever want company, or quiet, meet and part?

Ivy and Ed live alone, a doorway from the café, and nothing else moves them: no food, no sleep, no third person.
The world is written here a second time, from the specifications, and stepped second by second:

  balance     (pr-mt1-traits-social.md D-MT1-4 to D-MT1-6) starts at 0 at 07:00. Alone it goes to +1000 with
              half-life 378 min x 2^(-ei), in contact to -1000 with half-life 90 min x 2^(ei), each half-life
              rounded to whole seconds. The distance still to go is truncated to whole points; a change of
              situation starts again from that whole number.
  company     wanted from a balance of +300, quiet from -300 (the first thresholds of the two motives)
  choice      (docs/MODULE_SPEC.md §5.1) wanting company: accept an invitation I hold, else, unless I await an
              answer, invite the other when they are free in the same place, else walk to the café, and stay there.
              Wanting quiet: leave the activity.
  occasions   (docs/decisions/ARC-398.md) a person decides one second after a fact they perceive, and at the second
              their own band turns or an invitation of theirs lapses; the second kind is put off a second when they
              have perceived a fact at that very second. Ivy is asked before Ed.
  invitation  open for 1800 s, gone a second later. Whoever holds one, does not want company and has nothing else to
              do declines it; it can then no longer be accepted, and the inviter asks nobody they see an entry for
  activity    (`activity_length`, group-activity's default) over 3600 s after it started, if nobody left before
  walk        (ARC-391) a stride of at most 1340 mm each second after the start, and one second for the doorway;
              each stride is a fact its walker perceives, so whoever enters the café is asked in that second
  order       (ARC-392) who is asked in the same second goes in roster order, which is by name: ed, then ivy; whoever is
              owed a consult that second sees what the earlier one just did

Run: python3 cognition/drive/tests/reference/interval.py > cognition/drive/tests/reference/interval.csv
"""

from __future__ import annotations

from decimal import ROUND_HALF_UP, Decimal, getcontext
from math import ceil, hypot

getcontext().prec = 40
LN2 = Decimal(2).ln()
BEGINS = 7 * 3600
ENDS = BEGINS + 4 * 86400
WALK = ceil(hypot(3000 - 2000, 3000 - 0) / 1340) + 1
OPEN_FOR = 1800
LASTS = 3600
CASES = {
    "reserved": ("-0.8", "-0.8"),
    "between": ("0", "0"),
    "outgoing": ("0.8", "0.8"),
    "mixed": ("-0.8", "0.8"),
}


def pow2(x: Decimal) -> Decimal:
    return (x * LN2).exp()


def half_life(minutes: int, exponent: Decimal) -> int:
    return int(
        (Decimal(minutes * 60) * pow2(exponent)).to_integral_value(ROUND_HALF_UP)
    )


class Person:
    def __init__(self, name: str, ei: str) -> None:
        self.name = name
        self.alone, self.contact = (
            half_life(378, -Decimal(ei)),
            half_life(90, Decimal(ei)),
        )
        self.level, self.since, self.together = 0, BEGINS, False
        self.at_cafe = False
        self.arrives: int | None = None
        self.asked: int | None = None  # when I invited the other, while that stands
        self.declined = False  # whether the other said no to it
        self.band = 0
        self.saw = BEGINS - 1  # the last second at which I perceived a fact

    def balance(self, now: int) -> int:
        target, life = (-1000, self.contact) if self.together else (1000, self.alone)
        left = abs(self.level - target) * 2.0 ** (-(now - self.since) / life)
        if (
            abs(left - round(left)) < 1e-6
        ):  # too close to a whole point for binary floating point
            left = abs(self.level - target) * pow2(-Decimal(now - self.since) / life)
        whole = int(left)
        return target + whole if self.level > target else target - whole

    def turn(self, now: int, together: bool) -> None:
        self.level, self.since, self.together = self.balance(now), now, together


def run(case: str, ivy: str, ed: str) -> None:
    pair = [Person("ed", ed), Person("ivy", ivy)]
    over: int | None = None  # when the activity they are in ends by itself

    def fact(now: int, who: Person, kind: str | None) -> None:
        for person in pair:
            if person is who or person.at_cafe and who.at_cafe:
                person.saw = now
        if kind is not None:
            print(f"{case},{now},{kind},{who.name}")

    for now in range(BEGINS, ENDS):
        owed = [person.saw == now - 1 for person in pair]
        for person in pair:
            if person.arrives == now:
                person.at_cafe, person.arrives = True, None
                fact(now, person, None)
            elif person.arrives is not None:
                fact(now, person, None)
        if over == now:
            over = None
            for person in pair:
                person.turn(now, False)
            fact(now, pair[0], "group-activity-ended")
        for me, other, told in zip(pair, reversed(pair), owed):
            balance = me.balance(now)
            band = 1 if balance >= 300 else -1 if balance <= -300 else 0
            changed, me.band = band != me.band, band
            if me.asked is not None and now > me.asked + OPEN_FOR:
                me.asked, me.declined, changed = None, False, True
            if not told and (not changed or me.saw == now):
                continue
            open_still = other.asked is not None and now <= other.asked + OPEN_FOR
            held = open_still and not other.declined and me.at_cafe and other.at_cafe
            wants = band == 1 and not me.together
            if wants and held:
                other.asked, over = None, now + LASTS
                for person in pair:
                    person.turn(now, True)
                fact(now, me, "group-activity-started")
            elif wants and me.at_cafe and other.at_cafe and me.asked is None:
                me.asked = now
                fact(now, me, "invited")
            elif wants and not me.at_cafe and me.arrives is None:
                me.arrives = now + WALK
                fact(now, me, None)
            elif band == -1 and me.together:
                over = None
                for person in pair:
                    person.turn(now, False)
                fact(now, me, "group-activity-ended")
            elif held:
                other.declined = True
                fact(now, me, "invitation-declined")


print("case,at,fact,who")
for name, (first, second) in CASES.items():
    run(name, first, second)
