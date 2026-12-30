import sys
from pathlib import Path
w=Path("t/market-town/world.yaml"); s=w.read_text(); assert s.count("\n  - needs\n\n")==1
w.write_text(s.replace("\n  - needs\n\n","\n  - needs\n  - motivation\n\n"))
Path("t/market-town/configure/motivation.yaml").write_text("parameters:\n  - felt_margin: %s\n"%sys.argv[1])
