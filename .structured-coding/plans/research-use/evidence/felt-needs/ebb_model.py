"""Word changes a day under the ebb of `pr-fn-felt-needs.md` D-FN-1 to D-FN-3. Standalone arithmetic; no world, no model call.

Usage: python3 ebb_model.py"""

GRID, DAY = 60, 86_400
WORDS = ("fine", "peckish", "hungry", "famished")
MEALS = (8 * 3600, 12 * 3600 + 1800, 18 * 3600 + 1800)


def pulse(distance, rise, fall):
    """0 … 1000 at `distance` seconds from the peak (negative: before it)."""
    side = rise if distance <= 0 else fall
    return max(0, 1000 - 1000 * abs(distance) // side)


def felt(level, height, depth):
    return level * (1000 - depth * (1000 - height) // 1000) // 1000


def band(value, thresholds):
    return sum(value >= t for t in thresholds)


def hunger(depth, meals, days=4, capacity=2000):
    """Rises and falls of the hunger word, awake 07:00 to 23:00, from a full reserve at 18:30."""
    reserve, start, last = capacity, MEALS[2], None
    rises, falls, log = [0] * days, [0] * days, []
    for t in range(start, start + days * DAY, GRID):
        clock = t % DAY
        reserve = max(0, reserve - capacity * GRID / DAY)
        reserve = min(capacity, reserve + sum(kcal for at, kcal in meals if at == clock))
        height = max(pulse((clock - m + DAY // 2) % DAY - DAY // 2, 7200, 7200) for m in MEALS)
        now = band(felt(int(1000 * (capacity - reserve) / capacity), height, depth), (400, 600, 900))
        if last is not None and now != last and 7 * 3600 <= clock < 23 * 3600:
            (rises if now > last else falls)[(t - start) // DAY] += 1
            log.append(f"{clock // 3600:02d}:{clock % 3600 // 60:02d} {WORDS[now]}")
        last = now
    return rises, falls, log


def company(period, depth=500, side=2400, awake=16 * 3600):
    """Rises and falls of the company word in 16 waking hours of a person alone since the day before."""
    counts, last = [0, 0], None
    for t in range(0, awake, GRID):
        level = int(1000 - 1000 * 0.5 ** ((t + awake) / (378 * 60)))
        phase = t % period
        now = band(felt(level, pulse(phase - period if phase > period // 2 else phase, side, side), depth), (300, 600))
        if last is not None and now != last:
            counts[now < last] += 1
        last = now
    return counts


if __name__ == "__main__":
    for name, meals in (("no food", ()), ("three meals of 667 kcal", tuple((m, 667) for m in MEALS)), ("500 kcal at lunch", ((MEALS[1], 500),))):
        for depth in (0, 300, 400):
            rises, falls, log = hunger(depth, meals)
            print(f"{name}; ebb {depth}: rises by day {rises}, falls by day {falls}")
        print("   last 6 at ebb 400:", ", ".join(log[-6:]))
    for hours in (2, 4, 8):
        print(f"company every {hours} h: rises {company(hours * 3600)[0]}, falls {company(hours * 3600)[1]} a day")
