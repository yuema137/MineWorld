import sys,types,json; from pathlib import Path
OUT=Path(sys.argv[1]).resolve(); sys.path[:0]=[str(Path.cwd()/"tools/character_pipeline"),str(Path(__file__).parent)]
import numpy as np
from mwcast import seated_arms as A
C={}
def B(b):
    if b not in C:
        z=np.load(OUT/"posed"/f"{b}.npz"); s=A.read(OUT/"dump",b); C[b]={"F":z["faces"],"thigh":z["points"],"game":s.seated().points}
    return C[b]
m=types.ModuleType("p2"); m.B=B; m.P=lambda d,v:d[v]; m.G=lambda mm:np.array([mm/1000,0,0]); sys.modules["p2"]=m
sys.argv=["x"]
import pic
left=[(p["right"],p["left"]) for p in json.loads((OUT/"pairs.json").read_text())["pairs"]]
six=[("alba-ferreira","celia-okafor"),("hugo-marchetti","ivan-petrov"),("dev-raman","grace-liu"),("hana-sato","otto-brandt"),("vera-lindgren","wes-calloway"),("elin-berg","greta-novak")]
pic.overview(six,OUT/"six.png",per=3)
if left: pic.overview(left[:12],OUT/"left.png",per=4)
