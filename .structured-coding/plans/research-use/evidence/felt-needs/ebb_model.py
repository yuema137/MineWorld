"""Word changes a day under `pr-fn-felt-needs.md` D-FN-1 and D-FN-2. Standalone arithmetic; no world, no model call.

Usage: python3 ebb_model.py

The felt value is read every GRID seconds counted from the person's last eating act of any size, and at that act; every
second is scanned. Usual meals start empty and are learned only from acts of MEAL kcal or more."""

import random

GRID, DAY = 900, 86_400
WORDS = ("fine", "peckish", "hungry", "famished")
THRESHOLDS = (400, 600, 900)
CAPACITY = 2_000 * DAY  # kcal-seconds, so that the drain is an integer
EBB, EBB_MAX, SIDE, LEARN, MATCH, FLOOR, MEAL = 300, 400, 7_200, 140, 5_400, 50, 200


def gap(a, b):
    """Signed seconds from b to a on the 24 h circle."""
    return (a - b + DAY // 2) % DAY - DAY // 2


class Body:
    def __init__(self, at, usual=()):
        self.fold, self.reserve, self.usual = at, CAPACITY, [list(u) for u in usual]  # [clock second, strength]

    def level(self, t):
        reserve = max(0, self.reserve - 2_000 * (t - self.fold))
        return (CAPACITY - reserve) * 1_000 // CAPACITY

    def felt(self, t, ebb):
        at = self.fold + (t - self.fold) // GRID * GRID
        level = self.level(at)
        relief = 0
        if self.usual:
            habit = max(s for _, s in self.usual)
            swell = max(s * max(0, 1_000 - 1_000 * abs(gap(at, m)) // SIDE) // 1_000 for m, s in self.usual)
            relief = ebb * (habit - min(habit, swell)) // 1_000
        return level * (1_000 - relief) // 1_000

    def eat(self, t, kcal):
        self.reserve = min(CAPACITY, max(0, self.reserve - 2_000 * (t - self.fold)) + kcal * DAY)
        self.fold = t
        if kcal < MEAL:
            return
        near = min(self.usual, key=lambda u: abs(gap(t, u[0])), default=None)
        if near is not None and abs(gap(t, near[0])) <= MATCH:
            near[0] = (near[0] + gap(t, near[0]) * LEARN // 1_000) % DAY
            near[1] += (1_000 - near[1]) * LEARN // 1_000
        else:
            self.usual.append([t % DAY, LEARN])

    def forget(self, t, eaten):
        """Once a day per usual time, MATCH after it: weaker when no meal came near it, gone below FLOOR."""
        for u in list(self.usual):
            if (t - u[0] - MATCH) % DAY == 0 and not any(abs(e - (t - MATCH)) <= MATCH for e in eaten):
                u[1] -= u[1] * LEARN // 1_000
                if u[1] < FLOOR:
                    self.usual.remove(u)


def run(meals, days, ebb, body=None, start=0):
    """`meals(day)` gives (clock second, kcal). Returns changes a day awake 07:00 to 23:00, the shortest spell, the body."""
    body = body or Body(start)
    plan = {start + d * DAY + s: k for d in range(days) for s, k in meals(d)}
    eaten, changes, last, since, shortest = [], [[0, 0] for _ in range(days)], None, start, DAY
    for t in range(start, start + days * DAY):
        if t in plan:
            body.eat(t, plan[t])
            eaten = [e for e in eaten if t - e < 2 * DAY] + [t] * (plan[t] >= MEAL)
        if body.usual:
            body.forget(t, eaten)
        if (t - body.fold) % GRID and last is not None:
            continue  # constant between grid instants: checked by `exact`
        now = sum(body.felt(t, ebb) >= x for x in THRESHOLDS)
        if last is not None and now != last:
            if t not in plan and since not in plan:
                shortest = min(shortest, t - since)
            since = t
            if 7 * 3_600 <= t % DAY < 23 * 3_600:
                changes[(t - start) // DAY][now < last] += 1
        last = now
    return changes, shortest, body


def exact(states):
    """In random states with one 50 kcal snack: word changes off the grid, and the shortest time between two changes without eating."""
    draw, off, shortest = random.Random(1), 0, DAY
    for _ in range(states):
        body = Body(draw.randrange(DAY), [(draw.randrange(DAY), draw.randrange(50, 1_001)) for _ in range(draw.randrange(5))])
        body.reserve = draw.randrange(CAPACITY + 1)
        ebb, last, since, snack = draw.randrange(0, EBB_MAX + 1), None, None, body.fold + draw.randrange(DAY)
        for t in range(body.fold, body.fold + DAY):
            if t == snack:
                body.eat(t, 50)
                since = None
            now = sum(body.felt(t, ebb) >= x for x in THRESHOLDS)
            if last is not None and now != last:
                off += (t - body.fold) % GRID != 0
                if since is not None:
                    shortest = min(shortest, t - since)
                since = t
            last = now
    return off, shortest


def three(day, jitter=random.Random(7)):
    return [(m + jitter.randrange(-1_800, 1_801), 667) for m in (27_000, 45_000, 66_600)]


if __name__ == "__main__":
    *_, learned = run(three, 14, EBB)
    print("usual meals after 14 days at three times:", [(f"{m // 3600:02d}:{m % 3600 // 60:02d}", s) for m, s in learned.usual])
    for name, meals in (("three full meals", three), ("nothing eaten", lambda d: []), ("500 kcal at 12:30", lambda d: [(45_000, 500)]), ("500 kcal at 12:30, snack of 50 at 16:07", lambda d: [(45_000, 500), (58_020, 50)])):
        for ebb in (0, EBB):
            body = Body(0, learned.usual)
            changes, shortest, after = run(meals, 4, ebb, body)
            print(f"{name}; ebb {ebb}: [rises, falls] by day {changes}; shortest spell without a meal {shortest} s; strengths after {[s for _, s in after.usual]}")
    changes, *_ = run(lambda d: [], 4, EBB)
    print("nobody's habit, nothing eaten:", changes)
    for ebb in (0, EBB, EBB_MAX, EBB_MAX + 1):
        body = Body(0, [(0, 1_000)])
        between = next((t for t in range(3 * SIDE, DAY - SIDE, GRID) if body.felt(t, ebb) >= 600), None)
        empty = Body(0, [(0, 1_000)]).level(DAY) * (1_000 - ebb) // 1_000
        print(f"ebb {ebb}: between swells `hungry` first after {'never within the day' if between is None else f'{between / 3600:.2f} h'}; empty reserve feels {empty}")
    print("random states: changes off the grid, shortest spell in seconds:", exact(120))
