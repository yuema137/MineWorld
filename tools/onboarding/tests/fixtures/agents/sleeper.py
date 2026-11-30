"""A scripted agent that starts a long-lived child and then hangs (ON-b C1, B-6): the wall-clock kill must take
both. It writes the child's pid to SANDBOX/work/child.pid. It calls no model.

    python sleeper.py SANDBOX          the agent
    python sleeper.py --child          the child: sleeps
"""

from __future__ import annotations

import subprocess
import sys
import time
from pathlib import Path


def main(arguments: list[str]) -> int:
    if arguments[:1] == ["--child"]:
        time.sleep(600)
        return 0
    sys.stdin.read()
    child = subprocess.Popen([sys.executable, __file__, "--child"])
    work = Path(arguments[0]) / "work"
    work.mkdir(parents=True, exist_ok=True)
    (work / "child.pid").write_text(str(child.pid), encoding="utf-8")
    print('{"type": "system", "subtype": "init", "model": "scripted-sleeper"}', flush=True)
    time.sleep(600)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
