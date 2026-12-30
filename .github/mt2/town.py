import shutil
from pathlib import Path
src=Path("worlds/market-town"); d=Path("t/market-town"); shutil.rmtree("t",ignore_errors=True); shutil.copytree(src,d)
w=d/"world.yaml"; s=w.read_text(); assert s.count("\n  - home\n")==1; w.write_text(s.replace("\n  - home\n","\n  - home\n  - motivation\n"))
(d/"decisions.yaml").write_text("""default: drive
models:
  drive:
    parameters:
      choice:
        serves:
          food: [eat, drink, { pick-up: { nourishes: true } }, { buy: { nourishes: true } }, make-room, { walk-to: { shop: open, tags: [cafe, shop] } }]
""")
