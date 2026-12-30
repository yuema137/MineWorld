"""AC-14: what a made-up world with other values must show, from the published formulas alone. Each of the four values is changed alone, then all together, beside the
defaults. Minute steps, arithmetic only; nothing of the repository is run. A minute that does not differ from the default's proves nothing about that value."""
import sys; from pathlib import Path; sys.path[:0]=[str(Path(__file__).parent)]
from count import awake, asleep, cu
from body import hm, M
from onset_rule import morning
D=dict(wakes=11.38,near=10.0,wait=120,first=60); F=dict(wakes=10.9,near=9.6,wait=60,first=30)
def sleep(r,s,at):
    """Asleep at `at` with pressure s: the second they wake by themselves, and S then."""
    t=at
    while s+cu(t)<r["wakes"] or t-at<r["first"]*60: s=asleep(s,M); t+=60
    return t,s
def can(r,v,up): return v<(r["wakes"] if up>=r["wait"] else r["near"])
def possible(r,s,up_at):
    """The first minute at which somebody who woke at up_at with pressure s can fall asleep."""
    t=up_at
    while not can(r,s+cu(t),(t-up_at)/60): s=awake(s,M); t+=60
    return t
def nap(r,s,up_at,at):
    s=awake(s,(at-up_at)/3600)
    if not can(r,s+cu(at),(at-up_at)/60): return "refused"
    return f"{(sleep(r,s,at)[0]-at)/60:.0f} min"
def line(r):
    night=sleep(r,awake(14.0,16),23*3600)[0]
    woken=possible(r,asleep(awake(14.0,16),W),(23+W)*3600)
    return hm(night),hm(woken),hm(possible(r,morning(SHORT),7*3600)),nap(r,morning(4.5),7*3600,14*3600)
SHORT=5.0
W=next(h/60 for h in range(1,600) if 9.7<asleep(awake(14.0,16),h/60)+cu((23+h/60)*3600)<9.9)
if __name__=="__main__":
    print(f"A normal day, bed at 23:00: wakes by themselves | the same, woken by somebody at {hm((23+W)*3600)}: can sleep again from | up at 07:00 after {SHORT:.0f} h: can sleep from | up at 07:00 after 4.5 h: a nap at 14:00 lasts")
    for name,r in (("defaults",D),*((f"only {k} = {F[k]}",{**D,k:F[k]}) for k in F),("all four",F)): print(f"  {name:22s}"+" | ".join(line(r)))
