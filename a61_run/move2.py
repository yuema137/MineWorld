"""Every moving moment beside a seated or moving neighbour, with the tracked module, at two rates."""
import json, multiprocessing as mp, random, sys
from pathlib import Path
import numpy as np
ROOT=Path.cwd(); sys.path.insert(0,str(ROOT/"tools/character_pipeline"))
from mwcast import seated_arms as A
DUMP=Path(sys.argv[1]); OUT=Path(sys.argv[2]); RATES=[float(x) for x in sys.argv[3].split(",")]; OUT.mkdir(exist_ok=True)
def bake(b):
    s=A.read(DUMP,b); d={"game":np.stack([m.points for m in s.moments]).astype(np.float32),"F":s.faces,"ph":np.array([m.phase for m in s.moments]),"at":np.array([m.at for m in s.moments])}; row={}
    for r in RATES:
        A.RATE_DEG_PER_S=r; P=d["game"].astype(float).copy()
        for side in A.SIDES:
            row[f"{r:.0f}{side}"],mv=A.solve_arm(s,side,.005)
            for k,v in mv.items(): P[k]+=v
        d[f"r{r:.0f}"]=P.astype(np.float32)
    np.savez(OUT/f"{b}.npz",**d); (OUT/f"{b}.json").write_text(json.dumps(row)); 
    for side in A.SIDES: x=row[f"{RATES[0]:.0f}{side}"]; print(b,side,x["kind"],"elbow",x["elbow_deg"],"turned",x["correction_deg"],"reach",x["reach_m"][0],"->",x["reach_m"][-1],flush=True)
N={}
def B(b):
    if b not in N: z=np.load(OUT/f"{b}.npz"); N[b]={k:z[k] for k in z.files}
    return N[b]
def idle(b): return int(np.flatnonzero(B(b)["ph"]=="idle")[0])
KEYS=["game"]+[f"r{r:.0f}" for r in RATES]
def moving(job):
    a,b,sd,ph,off=job; x,y=B(a),B(b); o={}
    ka=np.flatnonzero(x["ph"]==ph); kb=np.flatnonzero(y["ph"]==ph)
    for n,k in enumerate(ka):
        if n%2: continue
        for key in KEYS:
            q=y[key][idle(b)] if off is None else y[key][kb[min(max(n+off,0),len(kb)-1)]]
            o[f"{n}|{key}"]=A.depth_mm((x[key][k].astype(float),x["F"]),(q.astype(float)+[.6*sd,0,0],y["F"]))
    return a,b,sd,ph,off,o
def seat(ab): a,b=ab; return {k:A.depth_mm((B(a)[k][idle(a)].astype(float),B(a)["F"]),(B(b)[k][idle(b)].astype(float)+[.6,0,0],B(b)["F"])) for k in KEYS[:2]}
if __name__=="__main__":
    ids=sorted(p.stem for p in DUMP.glob("*.json")); rng=random.Random(1159)
    with mp.get_context("fork").Pool(4) as p:
        p.map(bake,ids,chunksize=1)
        mov=[i for i in ids if "down" in B(i)["ph"]]; N.clear()
    with mp.get_context("fork").Pool(4) as p:
        pr=[(a,b) for a in ids for b in ids if a!=b]; s=p.map(seat,pr,chunksize=4)
        for k in KEYS[:2]: v=[x[k] for x in s]; print("seated",k,sum(d>5 for d in v),"/",len(v),"deepest",round(max(v)),flush=True)
        print([(a,b,round(x[KEYS[1]])) for (a,b),x in zip(pr,s) if x[KEYS[1]]>5],flush=True)
        jobs=[(a,b,sd,ph,None) for a in mov for sd in (1,-1) for b in rng.sample([i for i in ids if i!=a],2) for ph in ("down","up")]+[(a,rng.choice([i for i in mov if i!=a]),sd,ph,rng.choice([-2,0,2])) for a in mov for sd in (1,-1) for ph in ("down","up")]
        m=p.map(moving,jobs,chunksize=1); (OUT/"moving.json").write_text(json.dumps(m))
    for both in (False,True):
        for ph in ("down","up"):
            q=[x[5] for x in m if (x[4] is not None)==both and x[3]==ph]
            for key in KEYS:
                w=[max(d for k,d in o.items() if k.endswith("|"+key)) for o in q]; t=sum(d>5 for o in q for k,d in o.items() if k.endswith("|"+key))*.2/len(q)
                print(ph,"both move" if both else "one moves",key,sum(d>5 for d in w),"/",len(w),"deepest",round(max(w)),"over 20 mm",sum(d>20 for d in w),f"in each other {t:.2f} s on average",flush=True)
