"""The proposed pair (falls asleep below 10.0, wakes at 11.38) on the recorded sleeps, on collapses, and after being woken at night; and the first night."""
import sys; from pathlib import Path; sys.path[:0]=[str(Path(__file__).parent)]
from count import awake, asleep, cu, load, q, B, HA
from body import M, hm
X="_evidence/exp-v2/sessions/"; WAKE=11.38
LF=[X+f"v23-lf30-s{s}/save" for s in (101,102)]; MT=[X+f"v23-mt-s{s}/save" for s in range(101,106)]
def people(saves,skip=()):
    for sv in saves:
        out,name,_,a,z=load(Path(B+sv))
        for w,b in out.items():
            if name.get(w,"").split(" ")[0] not in skip: yield name.get(w,w),b,a,z
print("1. Lying down (chosen), by S+C+U then")
for t,sv,sk in (("Larkfield",LF,()),("Market Town",MT,("Otto",))):
    d=[e["down"] for _,b,_,_ in people(sv,sk) for e in b if e["how"]!="overcome"]
    print(f"  {t}: {len(d)}; under 8.38 {sum(x<8.38 for x in d)}, 8.38 to 10 {sum(8.38<=x<10 for x in d)}, 10 to 11.38 {sum(10<=x<11.38 for x in d)}, 11.38 and over {sum(x>=11.38 for x in d)}")
print("2. Recorded sleeps replayed with onset levels; a refused one is tried again only where the person really lay down again")
for t,sv,sk in (("Larkfield",LF,()),("Market Town",MT,("Otto",))):
    for on in (8.38,9,10,11):
        P=[];k=[0,0,0]
        for _,b,a0,z0 in people(sv,sk):
            s=HA; t0=a0; tot=0
            for e in b:
                end=e["z"] or z0
                if e["a"]<t0: continue
                s=awake(s,(e["a"]-t0)/3600); t0=e["a"]; k[0]+=1
                if s+cu(t0)>=on: k[1]+=1; continue
                u=t0
                while u<end and s+cu(u)<WAKE: s=asleep(s,M); u+=60
                u=min(u,end); k[2]+=u<end; tot+=u-t0; t0=u
            P.append(tot/3600/((z0-a0)/86400))
        print(f"  {t} onset {on}: {q(P)} mean {sum(P)/len(P):.1f}; over 10 h {sum(x>10 for x in P)}; lay down {k[0]}, refused {k[1]}, woke before the alarm {k[2]}")
print("3. Collapses: hours to the alarm the world set (or to the end recorded) and hours until the body would wake")
c=[]
for sv,sk in ((LF,()),(MT,("Otto",))):
    for n,b,a0,z0 in people(sv,sk):
        for e in b:
            if e["how"]=="overcome":
                s=e["S"]; u=e["a"]
                r=s; v=u
                while (HA-r)/11.9>.150: r=asleep(r,M); v+=60
                while s+cu(u)<WAKE: s=asleep(s,M); u+=60
                c.append(((v-e["a"])/3600,(u-e["a"])/3600,e["a"]%86400/3600))
print(f"  {len(c)} collapses; at 150 of 1000: {q([x[0] for x in c])}; the body: {q([x[1] for x in c])}; body earlier in {sum(x[1]<x[0] for x in c)}; began at hour {q([x[2] for x in c])}")
print("4. Bed at 23:00 after a normal day, woken by somebody at the hour given: can they fall asleep again (S+C+U)?")
s0=awake(14.0,16); print("  "+"  ".join(f"{h:02d}:00 {(v:=asleep(s0,(h+1))+cu(h*3600)):.1f} {'yes' if v<10 else 'no'}" for h in (0,1,2,3,4,5,6)))
print("5. People who did not sleep at all in the first 24 hours")
for t,sv,sk in (("Larkfield",LF,()),("Market Town",MT,("Otto",))):
    r=[(any(e["a"]<a+86400 for e in b)) for _,b,a,_ in people(sv,sk)]; print(f"  {t}: {r.count(False)} of {len(r)}")
