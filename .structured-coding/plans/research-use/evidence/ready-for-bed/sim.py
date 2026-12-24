"""The proposed rule on the three-process body: arithmetic, consults every 15 minutes, nobody disturbed. Nothing is run."""
from body import *
def tenths(x): return int(x*10+.5)
def days(bed,wake,n=14,early=None):
    s,t,out=HA,7.0,[]                                   # t in hours from midnight of day 1
    while t<24*n:
        b=t
        while not bed(s,t,b): b+=.25
        S=awake(s,b-t); w=wake(S,b); out.append((b,w)); s=asleep(S,w-b); t=w
    return out
ready=lambda s,t,b: tenths(kss(awake(s,b-t)+cu(b)))>=56
fight=lambda s,t,b: tenths(kss(awake(s,b-t)+cu(b)))>=85
def rested(S,b):
    k=1
    while asleep(S,k/60)+cu(b+k/60)<11.38 and k<840: k+=1
    return b+k/60
def show(name,o):
    L=[w-b for b,w in o]; print(f"{name:52} night 1 {hm(o[0][0])} to {hm(o[0][1])} | last of 14 {hm(o[-1][0])} to {hm(o[-1][1])}, {L[-1]:.1f} h | mean {sum(L)/len(L):.1f} h | sleeps {len(o)}")
for off,wk in ((0,0),(30,90),(60,180)):
    night=lambda b,off=off: (b-22-off/60)%24<8-off/60
    show(f"rule, bed offset {off}, wake offset {wk} min",days(lambda s,t,b:(ready(s,t,b) and night(b)) or fight(s,t,b),lambda S,b,wk=wk:b+((6-b)%24)+wk/60))
show("rule, shift at 05:30 (alarm 05:15)",days(lambda s,t,b:(ready(s,t,b) and (b-22.5)%24<7.5),lambda S,b:b+((5.25-b)%24)))
show("motivated, no alarm",days(ready,rested))
show("motivated, alarm 05:15",days(lambda s,t,b:ready(s,t,b) and (b%24>=20 or b%24<4),lambda S,b:min(rested(S,b),b+((5.25-b)%24))))
