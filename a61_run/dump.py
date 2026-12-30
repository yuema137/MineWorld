import os,sys
from pathlib import Path
R=Path.cwd(); sys.path.insert(0,str(R/"tools/character_pipeline"))
from mwcast import ground, seated_arms as A
out=Path(sys.argv[1]).resolve(); out.mkdir(exist_ok=True)
print(A.dump(R,out,ground.bodies(R),os.environ))
