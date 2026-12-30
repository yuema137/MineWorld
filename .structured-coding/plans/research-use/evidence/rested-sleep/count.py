"""How every kind of person sleeps, from stored saves (nothing is run). `SAVES` names the folder that holds the session evidence, which is not in the repository. Per person: hours asleep per day, how many sleeps, length, start, what ended them,
and the body at lying down and at waking: S+C+U, the alertness of the Three-Process Model without waking inertia, recomputed from the facts.
Ingre et al. 2014 (PLOS ONE 9:e108679) wake a sleeper above 11.38. The world begins at 07:00 (25200)."""
import sys, math, json; import os; B=os.environ.get("SAVES","")+"/"; sys.path[:0]=[B+"_evidence/exp-v2/scripts"]
from pathlib import Path; from collections import Counter, defaultdict
LA,HA,D,G,BL=2.4,14.3,-.0353,-.381356,12.2
def awake(s,h): return LA+(s-LA)*math.exp(D*h)
def asleep(s,h):
    if s<BL:
        t=(BL-s)/(G*(BL-HA))
        if h<=t: return s+h*G*(BL-HA)
        h-=t; s=BL
    return HA-(HA-s)*math.exp(G*h)
def cu(at): c=at/3600; return 2.5*math.cos(2*math.pi/24*(c-16.8))-.5+.5*math.cos(2*math.pi/12*(c-19.8))
def q(v,d=1):
    v=sorted(v)
    if not v: return "-"
    f=lambda p: v[min(len(v)-1,int(p*(len(v)-1)+.5))]
    return " / ".join(f"{f(p):.{d}f}" for p in (0,.25,.5,.75,1))
def load(save):
    """{person: [sleep]}, each sleep = dict(a, z or None, why, how, down: S+C+U lying down, up: at waking)."""
    from savefile import facts  # reads a save without the program; kept with the session evidence
    S={}; since={}; out=defaultdict(list); name={}; tpm=True; end=0; first=None
    for _,f in facts(save):
        p=f["payload"]; t=f["at"]; end=t; first=t if first is None else first; k=f["event_type"]
        if k=="needs-interactions-configured": tpm=p["base"]["parameters"].get("tiredness_model")=="three-process"
        elif k=="named": name[str(p["person"]["entity"])]=p["name"]
        elif k=="needs-assigned": w=str(p["person"]["entity"]); S[w]=HA-p["tiredness"]/1000*(HA-LA); since[w]=t; out[w]
        elif k=="fell-asleep":
            w=str(p["person"]["entity"]); s=awake(S[w],(t-since[w])/3600); out[w].append(dict(a=t,z=None,why=None,how=p.get("how"),down=s+cu(t),S=s)); S[w]=s; since[w]=t
        elif k=="woke":
            w=str(p["person"]["entity"]); s=asleep(S[w],(t-since[w])/3600); b=out[w][-1]; b.update(z=t,why=p["reason"],up=s+cu(t)); S[w]=s; since[w]=t
    return out,name,tpm,first,end
def hours(b,x,y): return sum(max(0,min(e["z"] or y,y)-max(e["a"],x)) for e in b)/3600
def group(title,saves,skip=()):
    print(f"\n## {title}  ({len(saves)} saves)"); per=[]; L=[]; H=Counter(); why=Counter(); down=[]; up=[]; rested=0; n=0; nap=[]; over=0; people=0; dd=defaultdict(list)
    for save in saves:
        out,name,tpm,a,z=load(Path(B+save))
        for w,b in out.items():
            if name.get(w,"").split(" ")[0] in skip: continue
            people+=1; days=(z-a)/86400; per.append(hours(b,a,z)/days)
            for d in range(int(days+.01)): dd[d+1].append(hours(b,a+d*86400,a+(d+1)*86400))
            k=0
            for e in b:
                n+=1; H[e["a"]%86400//3600]+=1; c=e["a"]%86400/3600; k+=8<=c<20
                over+=e["how"]=="overcome"
                if e["z"]: L.append((e["z"]-e["a"])/3600); why[e["why"]]+=1
                else: why["still asleep"]+=1
                if tpm:
                    down.append(e["down"]); rested+=e["down"]>=11.38
                    if e["z"]: up.append(e["up"])
            nap.append(k/days)
    print(f"model {'three-process' if tpm else 'linear'}; {people} people, {days:.0f} days, {n} sleeps, {over} by collapse")
    print("  hours a day per person, least/quarter/middle/three quarters/most:",q(per),f"  mean {sum(per)/len(per):.1f}; under 6 h {sum(x<6 for x in per)}, over 10 h {sum(x>10 for x in per)}, over 12 h {sum(x>12 for x in per)}")
    if days<5: print("  middle hours by day (07 to 07):",{d:round(sorted(v)[len(v)//2],1) for d,v in dd.items()})
    print("  length of a finished sleep, h:",q(L)); print("  begun 08-20 h, per person and day:",q(nap,2),f" mean {sum(nap)/len(nap):.2f}"); print("  began at hour:",dict(sorted(H.items()))); print("  ended by:",dict(why))
    if tpm: print("  S+C+U lying down:",q(down),f"  at or over 11.38 (the body would be awake): {rested} of {n}"); print("  S+C+U at waking:",q(up),f"  over 11.38: {sum(x>11.38 for x in up)} of {len(up)}")
if __name__=="__main__":
    X="_evidence/exp-v2/sessions/"; T="_scratch/mt2/town/"
    group("model-controlled, Market Town, v23-mt",[X+f"v23-mt-s{s}/save" for s in range(101,106)],("Otto",))
    group("model-controlled, Larkfield, v23-lf30",[X+f"v23-lf30-s{s}/save" for s in (101,102)])
    group("model-controlled, Larkfield, mt1-lf30",[X+f"mt1-lf30-s{s}/save" for s in (101,102)])
    group("rule, Market Town, three-process",[T+f"town2-rule-{s}" for s in (1,2,3)],("Otto",))
    group("rule, Market Town, linear, 40 days",[f"_scratch/person-memory/measure/s{s}" for s in (101,102,103)],("Otto",))
    group("motivated, Market Town, three-process",[T+f"town2-motivated-{s}" for s in (1,2,3)],("Otto",))
    group("drive, Market Town, three-process",[T+f"town2-drive-{s}" for s in (1,2,3)],("Otto",))
