import os,shutil
from pathlib import Path
src=Path("worlds/market-town"); d=Path("t/market-town"); shutil.rmtree("t",ignore_errors=True); shutil.copytree(src,d)
w=d/"world.yaml"; s=w.read_text(); assert s.count("\n  - home\n")==1; w.write_text(s.replace("\n  - home\n","\n  - home\n  - motivation\n"))
(d/"decisions.yaml").write_text("default: drive\n")
if os.environ.get("M_PLANT"):  # the planted harm: everybody wants company at half the usual mark
    s=w.read_text(); assert s.count("\n  - needs\n\n")==1; w.write_text(s.replace("\n  - needs\n\n","\n  - needs\n  - motivation\n\n"))
    (d/"configure/motivation.yaml").write_text("parameters:\n  - company_thresholds: [150, 300]\n")
