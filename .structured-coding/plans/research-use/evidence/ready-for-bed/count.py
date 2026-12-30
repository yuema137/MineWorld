"""Counts sleep in the saves of free runs. Usage: python3 count.py FOLDER [SEED...], with saves named run2-CONTROLLER-WAY-SEED.
Reads each save's `world.sqlite` read-only (older history is in zstd blocks, so the `zstd` program is needed).
Otto has no controller and is left out; Grace, who works 22:00 to 06:00 in this copy of the town, is counted apart."""
import json, sqlite3, struct, subprocess, sys
from collections import defaultdict
from pathlib import Path
ATUS=[868,924,944,949,914,843,659,425,250,136,72,46,35,40,48,45,44,34,29,35,76,211,471,728]  # cognition/motivated/data/atus-a3-2025.tsv, sleeping
def facts(save):
    if (save/"world.sqlite-wal").exists(): raise SystemExit(f"{save}: not closed cleanly")
    c=sqlite3.connect(f"file:{save/'world.sqlite'}?immutable=1",uri=True)
    for (block,) in c.execute("select facts from sealed order by first_revision"):
        b=subprocess.run(["zstd","-dcq"],input=block,capture_output=True,check=True).stdout; at=0
        while at<len(b):
            n=struct.unpack_from("<QQI",b,at)[2]; at+=20; yield json.loads(b[at:at+n]); at+=n
    for (raw,) in c.execute("select fact from facts order by event_id"): yield json.loads(raw)
def load(save):
    """{name: [[from, to or None, how]]}, first and last second."""
    out=defaultdict(list); name={}; first=None
    for f in facts(save):
        t=f["at"]; first=t if first is None else first; k=f["event_type"]
        if k not in ("named","needs-assigned","fell-asleep","woke"): continue
        p=json.loads(bytes(f["payload"]["payload"])); w=p["person"]["entity"]
        if k=="named": name[w]=p["name"]
        elif k=="needs-assigned": out[w]
        elif k=="fell-asleep": out[w].append([t,None,p.get("how")])
        else: out[w][-1][1]=t
    return {name[w].split()[0]:b for w,b in out.items()},first,t
hours=lambda b,x,y: sum(max(0,min(e[1] or y,y)-max(e[0],x)) for e in b)/3600
clock=lambda t:f"{t%86400//3600:02}:{t%3600//60:02}"
def middle(v): return sorted(v)[len(v)//2]
if __name__=="__main__":
    here=Path(sys.argv[1]); seeds=sys.argv[2:] or ["1","2","3"]; print("The ten residents with a controller and no night work, seeds"," ".join(seeds)); by_hour={}; nights=[]
    for who in ("rule","motivated"):
        for way in ("today","changed"):
            per=[];night1=0;day={d:[] for d in (1,2,3,7,14)};share=[[0,0] for _ in range(24)];fell=0;daytime=0;length=[];down=[]
            for seed in seeds:
                people,a,z=load(here/f"run2-{who}-{way}-{seed}"); days=(z-a)/86400
                for n,b in people.items():
                    if n=="Otto": continue
                    if n=="Grace":
                        nights.append(f"  {who:9} {way:7} seed {seed}: {hours(b,a,z)/days:4.1f} h a day; first five sleeps "+", ".join(f"day {(e[0]-a)//86400+1} {clock(e[0])} to {clock(e[1]) if e[1] else 'end'}" for e in b[:5])+f"; collapses {sum(e[2]=='overcome' for e in b)}"); continue
                    length+=[(e[1]-e[0])//60 for e in b if e[1]]; down+=[(e[0]-43200)%86400 for e in b]
                    per.append(hours(b,a,z)/days); night1+=any(e[0]<a+82800 for e in b); fell+=sum(e[2]=="overcome" for e in b); daytime+=sum(8<=e[0]%86400/3600<20 for e in b)
                    for d in day: day[d].append(hours(b,a+(d-1)*86400,a+d*86400))
                    t=a+86400
                    while t<z:
                        s=share[t%86400//3600]; s[1]+=1; s[0]+=any(e[0]<=t<(e[1] or z+1) for e in b); t+=900
            v=by_hour[who,way]=[1000*x//n for x,n in share]
            print(f"  {who:9} {way:7}: {len(per)} people; slept in the first night {night1}; middle hours on day 1 2 3 7 14: "+" ".join(f"{middle(x):.1f}" for x in day.values())+f"; hours a day {min(per):.1f} least, {sum(per)/len(per):.1f} average, {max(per):.1f} most; begun 08-20 h {daytime}; collapses {fell}")
            down.sort(); at=lambda q:clock(down[int(q*(len(down)-1)+.5)]+43200); print(f"{'':20}lies down: one in ten before {at(.1)}, middle {at(.5)}, nine in ten before {at(.9)}; finished sleeps {len(length)}: {sum(x==480 for x in length)} of 480 minutes, {sum(x<300 for x in length)} under 5 h, {sum(300<=x<480 for x in length)} from 5 to 8 h, {sum(x>480 for x in length)} longer")
    print("The night worker"); print("\n".join(nights))
    print("Asleep, of 1,000, by hour from 00, days 2 to 14; ATUS is Table A-3, 2025"); print("  "+" "*17," ".join(f"{h:4}" for h in range(24))); print(f"  {'ATUS':17}"," ".join(f"{x:4}" for x in ATUS),f"  hours a day {sum(ATUS)/1000:.1f}")
    for (who,way),v in by_hour.items(): print(f"  {who:9} {way:7}"," ".join(f"{x:4}" for x in v),f"  mean distance {sum(abs(x-y) for x,y in zip(v,ATUS))//24}, hours a day {sum(v)/1000:.1f}")
