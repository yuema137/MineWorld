"""The recorded sleeps replayed with rule H beside one level of 10.0: same lying down, same alarm; a refused one is tried again only where the person really lay
down again. Arithmetic on stored saves; awake longer, people would have chosen differently."""
import sys; from pathlib import Path; sys.path[:0]=[str(Path(__file__).parent)]
from count import awake, asleep, cu, q, load, B, HA
from body import M
from onset_rule import NAMES, WAKE
X="_evidence/exp-v2/sessions/"
def main():
    for title,saves,skip in (("generated town, LM",[X+f"v23-lf30-s{s}/save" for s in (101,102)],()),("Market Town, LM",[X+f"v23-mt-s{s}/save" for s in range(101,106)],("Otto",)),("Market Town, drive",[f"_scratch/mt2/town/town2-drive-{s}" for s in (1,2,3)],("Otto",))):
        for name,r in NAMES[1:4]:
            P=[]; k=[0,0,0,0]
            for sv in saves:
                out,who,_,a0,z0=load(Path(B+sv))
                for w,b in out.items():
                    if who.get(w,"").split(" ")[0] in skip: continue
                    s=HA; t=a0; tot=0; up=None
                    for e in b:
                        end=e["z"] or z0
                        if e["a"]<t: continue
                        s=awake(s,(e["a"]-t)/3600); t=e["a"]; k[0]+=1; v=s+cu(t)
                        if e["how"]!="overcome" and not r.can(v,None if up is None else (t-up)/60): k[1]+=1; k[3]+=v<WAKE; continue
                        u=t
                        while u<end and (s+cu(u)<WAKE or u-t<r.first*60): s=asleep(s,M); u+=60
                        u=min(u,end); k[2]+=u<end; tot+=u-t; t=up=u
                    P.append(tot/3600/((z0-a0)/86400))
            print(f"{title:20s} {name:22s} {q(P)} mean {sum(P)/len(P):.1f}; over 10 h {sum(x>10 for x in P)}, under 6 h {sum(x<6 for x in P)} of {len(P)}; lay down {k[0]}, refused {k[1]} (of them below 11.38: {k[3]}), woke before the alarm {k[2]}")
if __name__=="__main__": main()
