"""Offline: luna's recorded usage for the first 4 requests of the first seat group (as haiku_smoke_cache.py picks)."""
import json
import sys
from collections import defaultdict

groups = defaultdict(list)
order = []
for line in open(sys.argv[1], encoding="utf-8"):
    e = json.loads(line)
    if "request" not in e:
        continue
    s = "".join(m["text"] for m in e["request"]["messages"] if m["role"] == "system")
    if s not in groups:
        order.append(s)
    groups[s].append(e["completion"]["usage"])
for s in order:
    if len(groups[s]) >= 4:
        for i, u in enumerate(groups[s][:4], 1):
            c = u["input_tokens"] * 0.20e-6 + u["output_tokens"] * 1.20e-6
            print(f"luna call {i}: in={u['input_tokens']} out={u['output_tokens']} cost={c:.6f}")
        break
