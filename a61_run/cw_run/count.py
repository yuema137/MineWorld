# one line of JSON for a save: what everybody did together in the days run
import sqlite3,json,sys,collections,re
save,seed,days=sys.argv[1],int(sys.argv[2]),int(sys.argv[3])
P=lambda f: json.loads(bytes(f["payload"]["payload"])); E=lambda v: v["entity"] if isinstance(v,dict) else v
rows=[json.loads(f) for _,f in sqlite3.connect(save+"/world.sqlite").execute("select event_id,fact from facts order by event_id")]
by=collections.defaultdict(list)
for f in rows: by[f["event_type"]].append((f["at"],P(f)))
t0=rows[0]["at"]; t1=t0+days*86400; CAP=2000.0; USE=2000/86400
num=lambda p,k: float(m.group(1)) if (m:=re.search(r'"%s": (\d+)'%k,json.dumps(p))) else None
food={E(p["item"]):num(p,"energy_kcal") or 0 for _,p in by["nourishment-assigned"]}
bites=collections.defaultdict(list); part=set()
for t,p in by["portion-used"]:
    bites[E(p["holder"])].append((t,food.get(E(p["item"]),0)/(p["of"] if isinstance(p["of"],int) else 1))); part.add((t,E(p["holder"]),E(p["item"])))
for t,p in by["items-consumed"]:
    if (t,E(p["holder"]),E(p["item"])) not in part: bites[E(p["holder"])].append((t,food.get(E(p["item"]),0)*p["count"]))
very=0.0; n=0
for _,p in by["needs-assigned"]:
    who=E(p["person"]); r=num(p,"initial_kcal"); 
    if r is None: continue
    n+=1; at=t0
    for t,k in sorted(bites[who])+[(t1,0)]:
        d=t-at; very+=min(d,max(0,d-max(0,(r-200)/USE))); r=min(CAP,max(0,r-USE*d)+k); at=t
sleep=0.0; on={}
for f in rows:
    if f["event_type"] in("fell-asleep","woke"):
        who=E(P(f)["person"])
        if f["event_type"]=="fell-asleep": on.setdefault(who,f["at"])
        elif who in on: sleep+=f["at"]-on.pop(who)
sleep+=sum(t1-a for a in on.values())
c=lambda k: len(by[k])
print("ROW",json.dumps(dict(seed=seed,people=n,invited=c("invited"),accepted=c("invitation-accepted"),started=c("group-activity-started"),joined=c("joined-group-activity"),walks=c("walk-started"),meals=c("meal-ended"),talks=c("conversation-started"),very_h=round(very/3600,1),sleep_h=round(sleep/3600,1))))
