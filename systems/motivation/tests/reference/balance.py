"""Reference company intensities for T-1 (pr-mt1-traits-social.md §4), independent of the Rust code.

The pair world: the balance starts at 0 on arrival (07:00), alone, target +1000. The alone half-life is
378 min x 2^(e/1000) with e = -1000 x ei (the PAIR binding), rounded to whole seconds. Alone, the balance is
x(t) = 1000 (1 - 2^(-t/h)); company = max(0, x). Computed with 50-digit decimals and written with six decimal
places; the Rust closed form must agree to within one point.

Run: python3 systems/motivation/tests/reference/balance.py > systems/motivation/tests/reference/balance.csv
"""

from decimal import Decimal, getcontext

getcontext().prec = 50
LN2 = Decimal(2).ln()


def pow2(x: Decimal) -> Decimal:
    return (x * LN2).exp()


BASE_ALONE = Decimal(378 * 60)
BASE_CONTACT = Decimal(90 * 60)
PEOPLE = {"ivy": Decimal("-0.8"), "ed": Decimal("0.8"), "bo": Decimal(0)}

print("person,hours,alone_half_life_seconds,company")
for person, ei in PEOPLE.items():
    e = Decimal(-1000) * ei
    half_life = (BASE_ALONE * pow2(e / 1000)).to_integral_value()
    for hours in (1, 4, 8, 9, 12):
        t = Decimal(hours * 3600)
        company = Decimal(1000) * (1 - pow2(-t / half_life))
        print(f"{person},{hours},{half_life},{company:.6f}")

# T-2: alone from 07:00 to 13:00, then in contact (target -1000). Seconds after 13:00 until the balance
# reaches -300, the `had-enough-company` threshold of the solitude urge.
print("person,contact_half_life_seconds,level_at_contact,seconds_to_had_enough")
for person, ei in list(PEOPLE.items())[:2]:
    alone = (BASE_ALONE * pow2(Decimal(-1000) * ei / 1000)).to_integral_value()
    contact = (BASE_CONTACT * pow2(Decimal(1000) * ei / 1000)).to_integral_value()
    start = Decimal(1000) * (1 - pow2(Decimal(-6 * 3600) / alone))
    # -1000 + (start + 1000) 2^(-s/h) = -300  =>  s = h log2((start + 1000) / 700)
    seconds = contact * ((start + 1000) / 700).ln() / LN2
    print(f"{person},{contact},{start:.6f},{seconds:.3f}")
