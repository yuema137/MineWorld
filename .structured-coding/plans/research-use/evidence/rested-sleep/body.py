"""What waking by oneself would do: a sleep ends when S+C+U (three-process model, no inertia) reaches LEVEL, and nobody falls asleep at or over it.
1 ordinary nights; 2 the laboratory's long nights (Klerman 2021: 14 h a night gives 8.6 h, 12 h + 4 h gives 8.9 h); 3 somebody who lies down whenever they can;
4 the recorded sleeps replayed. Minute steps; nothing of the repository is run. A replay is arithmetic: awake longer, people would have chosen differently."""
import sys; from pathlib import Path; sys.path[:0]=[str(Path(__file__).parent)]
from count import awake, asleep, cu, load, q, B
M=1/60
def run(level,wants,days,s=14.3,start=7*3600,gap=0):
    """`wants(clock seconds, minutes awake)`: is the person in bed wanting sleep now? Returns [(a,z)]."""
    t=start; end=start+days*86400; on=False; out=[]; a=None; w=0
    while t<end:
        v=s+cu(t)
        if on:
            if v>=level or not wants(t,w): on=False; out.append((a,t)); w=0
        elif wants(t,w) and v<level and w>=gap: on=True; a=t
        s=asleep(s,M) if on else awake(s,M); w+=not on; t+=60
    if on: out.append((a,t))
    return out
def perday(out,days,last=1): z=7*3600+days*86400; return sum(max(0,b-max(a,z-last*86400)) for a,b in out)/3600/last
def inbed(a,b): return lambda t,w: (a<=t%86400/3600<b) if a<b else (t%86400/3600>=a or t%86400/3600<b)
hm=lambda t: f"{int(t%86400//3600):02d}:{int(t%3600//60):02d}"
L=[99,11.38,12.0,12.5,13.0]
def main():
    print("1. One ordinary night after waking at 07:00 fully rested; bed at the hour given, no alarm: wakes at, hours slept")
    for lv in L[1:]:
        r=[]
        for b in (21,22,23,0,1,3):
            x=[o for o in run(lv,lambda t,w,b=b: t>=7*3600+((b-7)%24)*3600,1.9) if o[1]-o[0]>3600]
            r.append(f"{b:02d} h -> {hm(x[0][1])} {(x[0][1]-x[0][0])/3600:.1f} h" if x else f"{b:02d} h -> none")
        print(f"  level {lv}: "+"  ".join(r))
    print("   after a night awake, bed at 07:00")
    for lv in L[1:]:
        s=awake(14.0,24); t=7*3600; a=t
        while s+cu(t)<lv: s=asleep(s,M); t+=60
        print(f"  level {lv}: wakes {hm(t)}, {(t-a)/3600:.1f} h")
    print("2. Long nights, hours a day: first day, last of 28")
    for name,w in (("14 h, 18-08",inbed(18,8)),("12 h + 4 h",lambda t,w: inbed(21,9)(t,w) or inbed(13,17)(t,w))):
        for lv in L:
            o=run(lv,w,28); d=[sum(max(0,min(b,7*3600+(i+1)*86400)-max(a,7*3600+i*86400)) for a,b in o)/3600 for i in range(28)]
            print(f"  {name:12s} level {lv}: {d[0]:.1f}  {d[-1]:.1f}")
    print("3. Lies down whenever the body allows, 14 days; the last 7")
    for lv in L[1:]:
        for gap in (0,120):
            o=run(lv,lambda t,w:True,14,gap=gap); z=[x for x in o if x[0]>=7*3600+7*86400]
            print(f"  level {lv}, at least {gap} min awake: {perday(o,14,7):.1f} h a day, {len(z)/7:.1f} sleeps a day, longest {max(b-a for a,b in z)/3600:.1f} h")
    print("4. The recorded sleeps replayed: same lying down, same alarm; one refused is not tried again. Least/quarter/middle/three quarters/most hours a day")
    X="_evidence/exp-v2/sessions/"
    def replay(save,level,skip=()):
        out,name,_,a0,z0=load(Path(B+save)); per=[]; k=[0,0,0]
        for w,b in out.items():
            if name.get(w,"").split(" ")[0] in skip: continue
            s=14.3; t=a0; tot=0; busy=a0
            for e in b:
                end=e["z"] or z0
                if e["a"]<busy: continue
                s=awake(s,(e["a"]-t)/3600); t=e["a"]; k[0]+=1
                if s+cu(t)>=level: k[1]+=1; continue
                u=t
                while u<end and s+cu(u)<level: s=asleep(s,M); u+=60
                u=min(u,end); k[2]+=u<end; tot+=u-t; busy=t=u
            per.append(tot/3600/((z0-a0)/86400))
        return per,k
    for title,saves,skip in (("Larkfield v23-lf30",[X+f"v23-lf30-s{s}/save" for s in (101,102)],()),("Market Town v23-mt",[X+f"v23-mt-s{s}/save" for s in range(101,106)],("Otto",)),("drive, Market Town",[f"_scratch/mt2/town/town2-drive-{s}" for s in (1,2,3)],("Otto",))):
        for lv in L:
            P=[];K=[0,0,0]
            for sv in saves:
                p,k=replay(sv,lv,skip); P+=p; K=[x+y for x,y in zip(K,k)]
            print(f"  {title:20s} level {lv}: {q(P)}  mean {sum(P)/len(P):.1f}; over 10 h {sum(x>10 for x in P)}, over 12 h {sum(x>12 for x in P)}, under 6 h {sum(x<6 for x in P)} of {len(P)}; lay down {K[0]}, not able to sleep {K[1]}, woke by themselves {K[2]}")
if __name__=="__main__": main()
