"""price.py TREE OUT: the test's own session kept, and where each price Alice told stands on her page outside the section"""
import sys,json,collections as C,re
from pathlib import Path
tree,out=sys.argv[1],Path(sys.argv[2]); sys.path.insert(0,tree+"/cognition/lm-controller/tests")
import test_inspect_recollected_run as T
class S:
    def __init__(s,root): s.root=root; s.logs={x:sorted((root).rglob(f"{x}.decisions.jsonl*"),reverse=True) for x in("alice","bob")}
if not (out/"alice.jsonl").exists():
    out.mkdir(parents=True,exist_ok=True); s=T._lived(out,1,2,settings="think_every_minutes = 60\n")
s=S(out); raw=T.Session(out,s.logs,{}).raw("alice")
told=[(e,w) for e in raw if (w:=T._telling(e)) is not None]
where=C.Counter(); combos=C.Counter(); ex={}; own=0; days=C.Counter()
for e,w in told:
    what,price=w.removeprefix("The ").removesuffix(".").split(" costs "); first=what.split()[0].lower(); hit=set()
    own+=not e["record"]["proposal"]["recalls"]; days[T._day(e)]+=1
    g=e["input"]
    for src,texts in(("memory",[(l["level"],l["text"]) for l in g["memory"]["lines"] if l["level"]!="recollection"]),("trigger",[("trigger",g["trigger"]["words"])]),("offer",[("offer",o.get("wording") or "") for o in g["situation"]["offers"]])):
        for k,x in texts:
            if price in x and first in x.lower():
                v="I" if re.search(r"(?:^|: |; )I ",x) else "other"; kk=k+(" my own act/words" if v=="I" else " of others") if src=="memory" else k
                hit.add(kk); ex.setdefault(kk,C.Counter())[x[:200]]+=1
    combos[tuple(sorted(hit)) or ("nowhere",)]+=1
print("alice decisions",len(raw),"told",len(told),"by day",dict(days),"own",own,"elsewhere",sum(T._elsewhere(e,w) for e,w in told))
for k,n in combos.most_common(): print("  ",n,k)
for k,c in ex.items(): print(k,[x for x,_ in c.most_common(4)])
print(C.Counter(w for _,w in told).most_common(8))
