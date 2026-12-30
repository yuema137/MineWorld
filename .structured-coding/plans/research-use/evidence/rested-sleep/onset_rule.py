"""Rule H: falling asleep is refused at S+C+U >= 11.38, or within 2 h of waking while it is >= 10.0; nobody wakes by themselves in the first 60 minutes. Beside
it: H without that hour (r2), one level of 11.38, one of 10.0, and the published 8.38 with two hours and the hour. Waking is always 11.38. Minute steps, arithmetic only; nothing of the repository is run."""
import sys; from pathlib import Path; sys.path[:0]=[str(Path(__file__).parent)]
from count import awake, asleep, cu
from body import inbed, hm, M
WAKE=11.38
class Rule:
    """`near` holds for `wait` minutes after waking, `far` at any other time; nobody wakes by themselves in the `first` minutes."""
    def __init__(self,far,near,wait=120,first=0): self.far,self.near,self.wait,self.first=far,near,wait,first
    def can(self,v,up): return v<(self.far if up is None or up>=self.wait else self.near)
H=Rule(WAKE,10.0,first=60); H0=Rule(WAKE,10.0); FLAT=Rule(10.0,10.0); ONE=Rule(WAKE,WAKE); PUB=Rule(8.38,-99,first=60)
NAMES=(("one level, 11.38",ONE),("one level, 10.0 (r1)",FLAT),("H without the hour (r2)",H0),("H",H),("published: 8.38, 2 h, 1 h",PUB))
def sim(r,wants,days,wake=WAKE):
    """Each sleep as (from, to). Starts at 07:00, fully rested, nobody just woken."""
    s=14.3; t=7*3600; end=t+days*86400; z=None; up=None; out=[]
    while t<end:
        v=s+cu(t); want=wants(t)
        if z is not None:
            if (v>=wake and t-z>=r.first*60) or not want: out.append((z,t)); z=None; up=0
        elif want and r.can(v,up): z=t
        s=asleep(s,M) if z is not None else awake(s,M); up=None if up is None else up+1; t+=60
    if z is not None: out.append((z,t))
    return out
def last7(o,days):
    a=7*3600+(days-7)*86400; x=[(max(p,a),e) for p,e in o if e>a]; return sum(e-p for p,e in x)/3600/7,len(x)/7,max(e-p for p,e in x)/3600
def morning(slept): return asleep(awake(14.0,24-slept),slept)   # S at waking after `slept` h that follow a normal day (as onset.py)
def lie(r,s,up_at,at):
    """Woke at up_at (seconds) with pressure s, lies down at `at`: S+C+U then, and hours slept, or None when refused."""
    s=awake(s,(at-up_at)/3600); v=s+cu(at)
    if not r.can(v,(at-up_at)/60): return v,None
    u=at
    while s+cu(u)<WAKE or u-at<r.first*60: s=asleep(s,M); u+=60
    return v,(u-at)/3600
def spans(r,s,up_at,hours=30):
    """When falling asleep is possible, from waking on."""
    out=[]; a=None; t=up_at
    while t<up_at+hours*3600:
        ok=r.can(s+cu(t),(t-up_at)/60)
        if ok and a is None: a=t
        if not ok and a is not None: out.append(f"{hm(a)}-{hm(t)}"); a=None
        s=awake(s,M); t+=60
    return " ".join(out+([f"from {hm(a)}"] if a is not None else []))
def main():
    n14=lambda t:inbed(18,8)(t,0); n124=lambda t:inbed(21,9)(t,0) or inbed(13,17)(t,0); allday=lambda t:True
    f=lambda o:"%.1f h in %.1f, longest %.1f h"%last7(o,14)
    print("1. 14 days, the last 7: hours a day in how many sleeps a day")
    for name,r in NAMES:
        a,b=sim(r,n14,14),sim(r,n124,14); day=sum(max(0,min(e,(d*24+17)*3600)-max(p,(d*24+13)*3600)) for d in range(7,14) for p,e in b)/3600/7
        bed=(13*24+18)*3600; first=min(x[0] for x in a if x[0]>=bed)
        print(f"  {name:27s} in bed 18-08: {f(a)}; asleep after {(first-bed)/60:.0f} min, {hm(first)}\n{'':30s}21-09 and 13-17: {f(b)}; between 13 and 17: {day:.1f} h\n{'':30s}whenever possible: {f(sim(r,allday,14))}")
    print("2. Up at 07:00 after so many hours of sleep: when falling asleep is possible; lying down at 14:00")
    for h in (8,7,6,5.5,5,4.5,4):
        for name,r in NAMES[1:4]:
            v,z=lie(r,morning(h),7*3600,14*3600); print(f"  {h:3} h  {name:22s} {spans(r,morning(h),7*3600):32s} at 14:00 {v:.2f}: {'refused' if z is None else '%.0f min'%(z*60)}")
    print("3. A night worker: awake since 07:00 the day before, bed at 07:30, up at 12:42 (5.2 h)")
    s=asleep(awake(14.0,24.5),5.2); up=12*3600+42*60
    for name,r in NAMES[1:4]:
        v,z=lie(r,s,up,19*3600+1800); print(f"  {name:22s} possible {spans(r,s,up)}; at 19:30 {v:.2f}: {'refused' if z is None else '%.1f h'%z}")
    print("4. Bed at 23:00 after a normal day, woken by somebody: possible again five minutes later? H: when else")
    s0=awake(14.0,16)
    for name,r in NAMES[1:]: print(f"  {name:27s}"+"  ".join(f"{h:02d}:00 {'yes' if r.can(awake(asleep(s0,h+1),1/12)+cu(h*3600+300),5) else 'no'}" for h in range(7)))
    print("  H, possible: "+"; ".join(f"woken {h:02d}:00: {spans(H,asleep(s0,h+1),h*3600)}" for h in (4,5,6)))
    print("5. Rested, up at 07:00 (8 h of sleep): asks at 07:04, 14:00, 19:00, 20:30, 21:30: "+"  ".join(f"{hm(t)} {'yes' if lie(H,morning(8),7*3600,t)[1] else 'no'}" for t in (7*3600+240,14*3600,19*3600,20*3600+1800,21*3600+1800)))
    print("6. The numbers moved, H: in bed 18-08; 21-09 and 13-17; whenever possible (h a day)")
    for w in (10.88,11.38,11.88):
        for near in (9.5,10.0,10.5): print(f"  wakes and refuses at {w}, just woken {near}: "+"  ".join("%.1f"%last7(sim(Rule(w,near,first=60),x,14,w),14)[0] for x in (n14,n124,allday)))
if __name__=="__main__": main()
