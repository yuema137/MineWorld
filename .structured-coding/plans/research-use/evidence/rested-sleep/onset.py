"""Falling asleep needs more tiredness than staying asleep: which onset level under the published waking level 11.38? No tuning to our people; the
published pair is 8.38 (sleep comes by itself) and 11.38. Columns: long nights in the laboratory, somebody who tries all day, first bedtime, naps."""
import sys; from pathlib import Path; sys.path[:0]=[str(Path(__file__).parent)]
from count import awake, asleep, cu; from body import inbed, hm, M
W=11.38
def sim(on,wants,days,wake=W):
    s=14.3; t=7*3600; end=t+days*86400; z=None; out=[]
    while t<end:
        v=s+cu(t); want=wants(t)
        if z is not None:
            if v>=wake or not want: out.append((z,t)); z=None
        elif want and v<on: z=t
        s=asleep(s,M) if z is not None else awake(s,M); t+=60
    if z is not None: out.append((z,t))
    return out
def last7(o,days): a=7*3600+(days-7)*86400; x=[(max(p,a),q) for p,q in o if q>a]; return sum(q-p for p,q in x)/3600/7,len(x)/7
def first(on,up,slept):
    """woke at `up` h after `slept` h of sleep begun with a normal day's pressure: first time the body can fall asleep; and at 14:00."""
    s=asleep(awake(14.0,24-slept),slept); t=up*3600; can=None; nap="no"
    while t<(up+30)*3600:
        v=s+cu(t)
        if v<on and can is None: can=hm(t)
        if t%86400==14*3600 and v<on:
            x,u=s,t
            while x+cu(u)<W: x=asleep(x,M); u+=60
            nap=f"{(u-t)//60} min"
        s=awake(s,M); t+=60
    return can,nap
if __name__=="__main__":
    print("on     14h night  12+4 h   tries all day: h, sleeps   first able after 8 / 6 / 4.5 h of sleep, up at 07:00      nap possible at 14:00")
    for on in (11.38,11,10.5,10,9.5,9,8.38):
        a=last7(sim(on,lambda t:inbed(18,8)(t,0),14),14); b=last7(sim(on,lambda t:inbed(21,9)(t,0) or inbed(13,17)(t,0),14),14); c=last7(sim(on,lambda t:True,14),14); f=[first(on,7,h) for h in (8,6,4.5)]
        print(f"{on:5}  {a[0]:.1f}        {b[0]:.1f}      {c[0]:.1f} h, {c[1]:.1f}               "+" / ".join(x[0] for x in f)+"                 "+" / ".join(x[1] for x in f))
