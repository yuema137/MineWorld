"""How long people wait before they set out for a part of their day, under each variant of the ARC-392 amendment.

Computed, not measured on built code. LENGTHS are the lengths, in minutes, of the 195 parts that began while somebody
awake was elsewhere: main a66b44637, Market Town, seed 1, 7 days, one consult every 120 s. A part begins at an instant
of the consult lattice; a person goes at the first consult at or after the instant the variant gives.

    python3 waits.py > waits.txt
"""
import random
import statistics

LENGTHS = [
    300, 30, 60, 240, 60, 300, 60, 120, 330, 420, 240, 300, 420, 240, 360, 240, 240, 300,
    240, 240, 240, 240, 240, 900, 240, 240, 900, 240, 780, 690, 810, 690, 780, 660, 660, 720,
    720, 240, 420, 300, 360, 240, 240, 240, 300, 240, 240, 240, 240, 240, 900, 240, 240, 900,
    240, 780, 690, 810, 690, 780, 660, 660, 720, 720, 240, 420, 300, 360, 240, 240, 240, 300,
    240, 240, 240, 240, 240, 900, 240, 240, 900, 240, 780, 690, 810, 690, 780, 660, 660, 720,
    720, 240, 420, 300, 360, 240, 240, 240, 300, 240, 240, 240, 240, 240, 900, 240, 240, 900,
    240, 780, 690, 810, 690, 780, 660, 660, 720, 720, 240, 420, 300, 360, 240, 240, 240, 300,
    240, 240, 240, 240, 240, 900, 240, 240, 900, 240, 780, 690, 810, 690, 780, 660, 660, 720,
    720, 240, 240, 420, 300, 360, 240, 240, 240, 300, 240, 240, 240, 240, 240, 900, 240, 240,
    900, 240, 780, 690, 810, 690, 780, 660, 660, 720, 720, 240, 420, 300, 360, 240, 240, 240,
    300, 240, 240, 240, 240, 240, 900, 240, 240, 240, 780, 690, 690, 660, 660,
]
DRAWS = 200
SPREAD = 30


def consult(minute, pace):
    return -(-minute // pace) * pace


def rate(length, pace, start=0):
    """3.6 an hour, as ARC-392 converts it: 0.9 at a consult every 15 minutes."""
    at = start
    while at < length:
        if random.random() < 0.9 * pace / 15:
            return at
        at += pace
    return None


def delay(length, pace):
    """B: the first consult at or after the delay; None when the part is over by then."""
    at = consult(random.randint(0, SPREAD), pace)
    return at if at < length else None


VARIANTS = {
    "today: the rate": rate,
    "SD as frozen: delay, then rate": lambda length, pace: rate(length, pace, consult(random.randint(0, SPREAD), pace)),
    "A: a condition": lambda length, pace: 0,
    "B: the delay alone": delay,
}

random.seed(1)
for name, wait in VARIANTS.items():
    for pace in (2, 15):
        waits = [wait(length, pace) for length in LENGTHS for _ in range(DRAWS)]
        gone = sorted(w for w in waits if w is not None)
        print(
            f"{name:31} every {pace * 60:3} s: mean {statistics.mean(gone):4.1f}  median {statistics.median(gone):4.1f}"
            f"  p95 {gone[int(len(gone) * 0.95)]:3}  longest {gone[-1]:3}  at the first consult {gone.count(0) / len(waits):4.0%}"
            f"  never {1 - len(gone) / len(waits):.2%}"
        )
