"""The proposed rule on the three-process body: arithmetic, decisions every 15 minutes, nobody disturbed. Nothing is run."""
from body import *
def tenths(x): return int(x*10+.5)
ready=lambda s,t,b: tenths(kss(awake(s,b-t)+cu(b)))>=56
def days(wake,free=lambda b:True,n=14,shift=None):
    """`free(b)`: at home and allowed to lie down; `shift`: hour at which work begins, and nobody sleeps past it."""
    s,t,out=HA,7.0,[]                                   # t in hours from midnight of day 1; rested at 07:00
    while t<24*n:
        b=t
        while not (free(b) and ready(s,t,b)): b+=.25
        S=awake(s,b-t); w=wake(S,b)
        if shift is not None: w=min(w,b+((shift-b)%24))
        out.append((b,w)); s=asleep(S,w-b); t=w
    return out
night=lambda b: (b-22)%24<8
def body(S,b):
    """The hour at which the body wakes by itself (#937)."""
    k=1
    while asleep(S,k/60)+cu(b+k/60)<11.38 and k<840: k+=1
    return b+k/60
usual=lambda S,b: b+8
def rule(offset): return lambda S,b: b+((6-b)%24)+offset/60 if night(b) else b+8
def with_body(f): return lambda S,b: min(f(S,b),body(S,b))
def show(name,o):
    L=[w-b for b,w in o]; d=(o[-1][1]-7)/24
    print(f"{name:50} first {hm(o[0][0])} to {hm(o[0][1])} | last {hm(o[-1][0])} to {hm(o[-1][1])}, {L[-1]:.1f} h | {sum(L)/d:.1f} h a day | sleeps {len(o)}")
home=lambda b: 6<=b%24<21.75                            # a night worker: works 22:00 to 06:00
for title,f in (("As proposed, without #937",lambda g:g),("With #937: the body wakes them if that is earlier",with_body)):
    print(title)
    for wk in (0,90,180): show(f"  rule, up {wk} min after 06:00",days(f(rule(wk))))
    show("  rule, alarm 05:15",days(f(rule(0)),shift=5.25))
    show("  rule, works 22:00 to 06:00",days(f(rule(0)),home,shift=21.75))
    show("  motivated",days(f(usual)))
    show("  motivated, alarm 05:15",days(f(usual),shift=5.25))
    show("  motivated, works 22:00 to 06:00",days(f(usual),home,shift=21.75))
print("Ready again (KSS without inertia 5.6), in bed at 23:00 after a usual day, by hours slept:")
for h in (2,3,4,5,6,7,8):
    s=asleep(awake(13.82,16),h); w=23+h; r=first(lambda b:tenths(kss(awake(s,b-w)+cu(b)))>=56,w,w+40); print(f"  {h} h, up at {hm(w)}: ready at {hm(r)}, after {r-w:.1f} h")
