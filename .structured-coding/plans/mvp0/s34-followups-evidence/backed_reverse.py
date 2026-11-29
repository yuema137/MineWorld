"""bench_backed_reverse.svg: bench.svg seen from its other side (S34-c2 follow-up).

bench.svg draws the backed bench with its back on the seat's near (south) edge, in front of the seat. Seen
from the other side the back stands on the far edge instead, behind the seat. This moves bench.svg's three
back slats and two back posts by the seat's depth, the offset from its near edge to its far edge (+26, -10;
the seat plank `35,125 ... 61,115`), and draws them before the seat planks, so the seat covers their foot.
Every other element is unchanged. Each moved element is matched exactly once. Standard library only.
Input pinned: svg/bench.svg at git blob 5d20c799ae780c50f7bd011096bbbfc31298d0fa; the script refuses any other input.
Usage: backed_reverse.py <bench.svg> <bench_backed_reverse.svg>"""
import hashlib
import re
import sys

DX, DY = 26, -10
BACK = [
    '<polygon points="35,115 265,205 265,194 35,104" fill="#C48C52" stroke="#9C7040" stroke-width="1.7" stroke-linejoin="round"/>',
    '<polygon points="35,100 265,190 265,179 35,89" fill="#DCAE74" stroke="#9C7040" stroke-width="1.7" stroke-linejoin="round"/>',
    '<polygon points="35,85 265,175 265,164 35,74" fill="#C48C52" stroke="#9C7040" stroke-width="1.7" stroke-linejoin="round"/>',
    '<rect x="42.8" y="72.4" width="12" height="58" rx="4" fill="#2E3742"/>',
    '<rect x="245.2" y="151.6" width="12" height="58" rx="4" fill="#2E3742"/>',
]
FIRST_SEAT_PLANK = '<polygon points="35,125 265,215 291,205 61,115"'


def num(v: float) -> str:
    return ("%.1f" % v).rstrip("0").rstrip(".")


def moved(element: str) -> str:
    if element.startswith("<polygon"):
        def shift(m: re.Match) -> str:
            pairs = [p.split(",") for p in m.group(1).split()]
            return 'points="%s"' % " ".join("%s,%s" % (num(float(x) + DX), num(float(y) + DY)) for x, y in pairs)
        return re.sub(r'points="([^"]+)"', shift, element)
    element = re.sub(r'x="([^"]+)"', lambda m: 'x="%s"' % num(float(m.group(1)) + DX), element, count=1)
    return re.sub(r' y="([^"]+)"', lambda m: ' y="%s"' % num(float(m.group(1)) + DY), element, count=1)


src, dst = sys.argv[1], sys.argv[2]
text = open(src).read()
BLOB = "5d20c799ae780c50f7bd011096bbbfc31298d0fa"
raw = open(src, "rb").read()
assert hashlib.sha1(b"blob %d\0" % len(raw) + raw).hexdigest() == BLOB, "bench.svg changed: re-derive and re-pin"
for element in BACK:
    assert text.count(element) == 1, element
    text = text.replace(element, "")
assert text.count(FIRST_SEAT_PLANK) == 1
text = text.replace(FIRST_SEAT_PLANK, "".join(moved(e) for e in BACK) + FIRST_SEAT_PLANK)
open(dst, "w").write(text)
