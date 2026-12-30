import json,sys
from pathlib import Path
for f in sorted(Path(sys.argv[1]).glob("*.json")):
    for side,r in json.loads(f.read_text())["arms"].items():
        if r["kind"]=="free": print(f"{f.stem}:{side}")
