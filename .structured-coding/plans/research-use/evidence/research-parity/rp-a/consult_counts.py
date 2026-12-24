"""Where a headless run's consults come from, counted from its save: SAVE_DIR SEATS PACE_S CONSULTS [WALK_STEPS].

Every seat is consulted once a pace (the lattice), and once more when a line or an invitation to it is complete
(`max(at + 1, until)`), unless that falls on its own lattice instant or on another reply consult of its own. Before
RP-a a walking seat was also consulted at every stride; what is left over is those.

Give it a copy of the save: a cleanly closed save has no `-shm` file, and some SQLite builds cannot open one read-only.
"""

import json
import sqlite3
import sys
from pathlib import Path

save, seats, pace, printed = Path(sys.argv[1]), *map(int, sys.argv[2:5])
steps = int(sys.argv[5]) if len(sys.argv) > 5 else 0
con = sqlite3.connect(f"file:{save / 'world.sqlite'}?mode=rw", uri=True)
facts = [
    json.loads(raw)
    for (raw,) in con.execute("select fact from facts order by event_id")
]
genesis = facts[0]["at"]
actors = set()
owed, lines, invited = set(), 0, 0
for fact in facts:
    kind = fact["event_type"]
    if kind == "walk-started":
        actors.update(fact["participants"])
    if kind not in ("spoke", "invited"):
        continue
    payload = json.loads(bytes(fact["payload"]["payload"]))
    if kind == "spoke":
        lines += 1
        to, at = payload["listener"]["entity"], max(fact["at"] + 1, payload["until"])
    else:
        invited += 1
        to, at = payload["invitee"]["entity"], fact["at"] + 1
    owed.add((to, at))
days = -(-(facts[-1]["at"] - genesis) // 86_400)
end = genesis + days * 86_400
# People are created in roster order, so a seat's index is its rank by entity id. A person who never walks has no
# seat (the World Pack gives it none) and is not consulted, whoever speaks to it.
rank = {entity: k for k, entity in enumerate(sorted(actors, key=int))}
assert len(rank) == seats, f"{len(rank)} people walked, not the {seats} seats"
seatless = {to for to, _ in owed} - set(rank)
owed = {(to, at) for to, at in owed if at < end and to in rank}
on_lattice = sum((at - genesis - rank[to]) % pace == 0 for to, at in owed)
lattice = seats * days * 86_400 // pace
extra = len(owed) - on_lattice
print(
    f"lines {lines} + invitations {invited} = {lines + invited}; distinct reply consults {len(owed)}, "
    f"{on_lattice} on the lattice, {extra} of their own; addressed without a seat: {sorted(seatless)}"
)
print(
    f"lattice {lattice} + replies {extra} = {lattice + extra}; printed {printed}; "
    f"left over {printed - lattice - extra} (walk-step requests {steps})"
)
