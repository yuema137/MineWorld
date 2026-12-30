"""What became of every line somebody said to a person (ARC-429, #888), from the facts of a save alone.

usage: count.py once|open LABEL=SAVE ...
  once   a line has one instant: its end (before ARC-429)
  open   it has another one second after each end of a line of the listener's own, while it is the latest of its conversation,
         if the conversation in which the listener said that line still runs then; in the second in which a line of the listener's own
         ends, whoever it was said to has the first turn, and nothing is decided about the others
Reads `world.sqlite` and writes nothing; older history is in zstd blocks, so the `zstd` program is needed.
"""

import json
import sqlite3
import struct
import subprocess
import sys
from bisect import bisect_left, bisect_right
from collections import Counter, defaultdict
from pathlib import Path

# Facts that are somebody's own act, and the field that says whose. An act not listed here counts as "looked at".
ACTS = {
    "voted": "voter",
    "items-consumed": "holder",
    "portion-used": "holder",
    "meal-ended": "person",
    "invitation-accepted": "invitee",
    "invitation-declined": "invitee",
}


def facts(save):
    file = sqlite3.connect(Path(save) / "world.sqlite")
    for (block,) in file.execute("select facts from sealed order by first_revision"):
        run = subprocess.run(
            ["zstd", "-dcq"], input=block, capture_output=True, check=True
        )
        at = 0
        while at < len(run.stdout):
            _, _, size = struct.unpack_from("<QQI", run.stdout, at)
            yield json.loads(run.stdout[at + 20 : at + 20 + size])
            at += 20 + size
    for (fact,) in file.execute("select fact from facts order by event_id"):
        yield json.loads(fact)


def who(value):
    return int(value["entity"]) if isinstance(value, dict) else int(value)


def read(save):
    lines, ends, acts, longest = [], defaultdict(list), set(), 0
    for fact in facts(save):
        kind = fact["event_type"]
        if kind not in ACTS and kind not in ("spoke", "conversation-ended"):
            continue
        said = json.loads(bytes(fact["payload"]["payload"]))
        if kind == "spoke":
            lines.append(
                (fact["at"], said["until"], who(said["speaker"]), who(said["listener"]))
            )
        elif kind == "conversation-ended":
            pair = frozenset((who(said["speaker"]), who(said["listener"])))
            ends[pair].append(fact["at"])
            longest = max(longest, said["lines"])
        elif ACTS[kind] in said:
            acts.add((fact["at"], who(said[ACTS[kind]])))
    return lines, ends, acts, longest


def speaking(own, at):
    """Whether one of `own`, in order of time and never overlapping, is being said at `at`; its first instant is not."""
    before = bisect_left(own, (at,)) - 1
    return before >= 0 and own[before][1] > at


def count(rule, label, save):
    lines, ends, acts, longest = read(save)
    own, heard, between = defaultdict(list), defaultdict(list), defaultdict(list)
    for at, until, speaker, listener in lines:
        own[speaker].append((at, until, listener))
        heard[listener].append((at, until, speaker))
        between[frozenset((speaker, listener))].append(at)
    total, third, lost, lost_third, looks = Counter(), 0, Counter(), 0, Counter()
    for at, until, speaker, listener in lines:
        pair = frozenset((speaker, listener))
        mine = own[listener]
        first = max(at + 1, until)
        later = between[pair]
        k = bisect_right(later, at)
        closes = min(
            later[k] + 1 if k < len(later) else 1 << 60,
            next((end for end in ends[pair] if end > at), 1 << 60),
        )
        instants, untold = [first], False
        if rule == "open":
            k = max(0, bisect_left(mine, (first,)) - 1)
            while k < len(mine) and mine[k][1] + 1 < closes:
                begun, done, other = mine[k]
                if done + 1 > first:
                    # The listener is told of the end of their line only while that conversation runs.
                    over = ends[frozenset((listener, other))]
                    if any(begun < end <= done + 1 for end in over):
                        untold = True
                    else:
                        instants.append(done + 1)
                k += 1
        said = mine[max(0, bisect_left(mine, (at,)) - 1) : bisect_left(mine, (until,))]
        busy = any(to != speaker and done > at for _, done, to in said) or any(
            by != speaker and done > at
            for _, done, by in around(heard[listener], at, until)
        )
        third += busy
        verdict, reasons = None, []
        for look, now in enumerate(instants):
            answered = [m for m in mine[bisect_left(mine, (now,)) :][:1] if m[0] == now]
            if answered and answered[0][2] == speaker:
                verdict = "answered"
                if look and "looked at" in reasons:
                    looks["a no that became a yes"] += 1
                break
            if speaking(mine, now):
                reasons.append("the listener was talking")
            elif answered:
                reasons.append("the listener spoke to somebody else")
            elif speaking(own[speaker], now):
                reasons.append("the speaker was talking")
            elif (now, listener) in acts:
                reasons.append("the listener did something else")
            elif rule == "open" and first_turn(mine, speaker, now):
                reasons.append("whoever the listener had spoken to had the first turn")
            else:
                reasons.append("looked at")
        if verdict is None and "looked at" in reasons:
            verdict = "let pass"
        if verdict is None:
            verdict = "never considered"
            lost["my own conversation was over" if untold else reasons[-1]] += 1
            lost_third += busy
        total[verdict] += 1
    print(
        f"{label}: {len(lines)} lines, longest exchange {longest}; {dict(total)}; {dict(looks)}"
    )
    print(f"  never considered, by the last cause: {dict(lost)}")
    print(
        f"  said during an exchange with a third person: {third}, never considered {lost_third}"
    )


def first_turn(mine, speaker, now):
    """Whether a line of `mine` to somebody else ends at `now`: the rule leaves them the first turn, so a yes to `speaker` one
    second later is no change of mind. If they begin to answer in this very second the rule may look at `speaker`'s line at once;
    the facts do not show which came first, so such a look is counted one second later."""
    k = bisect_left(mine, (now,)) - 1
    return k >= 0 and mine[k][1] == now and mine[k][2] != speaker


def around(lines, at, until):
    """Those of `lines` that could overlap `at … until`: no line is as long as five minutes."""
    return lines[bisect_left(lines, (at - 300,)) : bisect_left(lines, (until,))]


if __name__ == "__main__":
    for argument in sys.argv[2:]:
        name, _, path = argument.partition("=")
        count(sys.argv[1], name, path)
