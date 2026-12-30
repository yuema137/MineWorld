"""usage: plants.py NAME: one fault planted in the checked-out tree, for seat_exit_check."""
import pathlib, sys
F = "clients/3d-spike/scripts/slice/figures.gd"
C = "clients/3d-spike/scripts/checks/seat_exit_check.gd"
P = {
    "stays": (F, '		s["goes"] = s["cut"]\n		print("[figures] STAND_UP', '		s["goes"] = false\n		print("[figures] STAND_UP'),
    "door": (F, "			if _seated.has(id):\n				_shift(n, _seated[id])\n", ""),
    "limit": (C, "const STOOD_M := 0.025", "const STOOD_M := 0.0"),
}
f, old, new = P[sys.argv[1]]
p = pathlib.Path(f)
t = p.read_text()
assert t.count(old) == 1, (sys.argv[1], t.count(old))
p.write_text(t.replace(old, new))
