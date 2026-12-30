# one line of JSON for a save: food, walks and sleep of everybody in the days run
import sqlite3,json,sys,collections,re
save,seed,days=sys.argv[1],int(sys.argv[2]),int(sys.argv[3])
P=lambda f: json.loads(bytes(f["payload"]["payload"])); E=lambda v: v["entity"] if isinstance(v,dict) else str(v)
rows=[json.loads(f) for _,f in sqlite3.connect(save+"/world.sqlite").execute("select event_id,fact from facts order by event_id")]
t0=rows[0]["at"]; t1=t0+days*86400; CAP=2000.0; USE=2000/86400
num=lambda p,k: float(m.group(1)) if (m:=re.search(r'"%s": (\d+)'%k,json.dumps(p))) else None
by=collections.defaultdict(list)
for f in rows: by[f["event_type"]].append((f["at"],P(f)))
food={E(p["item"]):num(p,"energy_kcal") or 0 for _,p in by["nourishment-assigned"]}
name={E(p["item"]):p["name"] for _,p in by["item-kind-declared"]}
people={E(p["person"]) for _,p in by["needs-assigned"]}
shelf=collections.Counter(); listed=set(); sold=[]; small=worse=0; day=collections.Counter(); unit=collections.Counter(); shop=collections.Counter(); hands=collections.Counter(); spent=0
out=collections.Counter(); since={}
for f in rows:
    k,p=f["event_type"],P(f)
    if k=="listed": listed.add((E(p["seller"]),E(p["item"])))
    if k in("stocked","items-produced"): shelf[(E(p["holder"]),E(p["item"]))]+=p["count"]
    if k=="items-consumed": shelf[(E(p["holder"]),E(p["item"]))]-=p["count"]
    # the last portion of a unit is the unit's end: no items-consumed is stated for it
    if k=="portion-used" and p["left"]==0: shelf[(E(p["holder"]),E(p["item"]))]-=1
    if k=="sold" and food.get(E(p["item"]),0)>0 and E(p["buyer"]) in people:
        s,i,b=E(p["seller"]),E(p["item"]),E(p["buyer"])
        better=[j for (q,j) in listed if q==s and food.get(j,0)>food[i] and shelf[(s,j)]>0]
        small+=food[i]<200; worse+=bool(better); unit[name[i]]+=p["count"]; day[(b,(f["at"]-t0)//86400)]+=1; shop[E(p["place"])]+=1; spent+=p["price"]*p["count"]
    if k=="items-transferred":
        i=E(p["item"]); shelf[(E(p["from"]),i)]-=p["count"]; shelf[(E(p["to"]),i)]+=p["count"]
    if k in("stocked","items-produced","items-transferred"):
        for (s,i) in listed:
            if food.get(i,0)>0:
                if shelf[(s,i)]<=0: since.setdefault((s,i),f["at"])
                elif (s,i) in since: out[name[i]]+=f["at"]-since.pop((s,i))
for (s,i),a in since.items(): out[name[i]]+=t1-a
bites=collections.defaultdict(list); part=set()
for t,p in by["portion-used"]:
    bites[E(p["holder"])].append((t,food.get(E(p["item"]),0)/(p["of"] if isinstance(p["of"],int) else 1))); part.add((t,E(p["holder"]),E(p["item"])))
for t,p in by["items-consumed"]:
    if (t,E(p["holder"]),E(p["item"])) not in part: bites[E(p["holder"])].append((t,food.get(E(p["item"]),0)*p["count"]))
very=0.0; n=0; eaten=0.0
for _,p in by["needs-assigned"]:
    who=E(p["person"]); r=num(p,"initial_kcal")
    if r is None: continue
    n+=1; at=t0; eaten+=sum(k for _,k in bites[who])
    for t,k in sorted(bites[who])+[(t1,0)]:
        d=t-at; very+=min(d,max(0,d-max(0,(r-200)/USE))); r=min(CAP,max(0,r-USE*d)+k); at=t
sleep=0.0; on={}
for f in rows:
    if f["event_type"] in("fell-asleep","woke"):
        who=E(P(f)["person"])
        if f["event_type"]=="fell-asleep": on.setdefault(who,f["at"])
        elif who in on: sleep+=f["at"]-on.pop(who)
sleep+=sum(t1-a for a in on.values())
left=sum(c for (h,i),c in shelf.items() if h in people and food.get(i,0)>0)
units=sum(day.values())
print("ROW",json.dumps(dict(seed=seed,people=n,units=units,small=small,worse=worse,most_day=max(day.values(),default=0),kcal=round(eaten/n/days),spent=round(spent/100/n/days,2),walks=len(by["walk-started"]),very_h=round(very/3600,1),sleep_h=round(sleep/3600,1),left=left,shops=dict(shop),kinds=dict(unit),out_h={k:round(v/3600,1) for k,v in out.items()})))
# What is left at the end, unit by unit: whose, which food, how and when it came, how much of it was eaten, how full its owner is.
# Units of one kind in one pair of hands are eaten in the order they came.
sales={(f["at"],E(P(f)["buyer"]),E(P(f)["item"])) for f in rows if f["event_type"]=="sold"}
start_kcal={E(p["person"]):num(p,"initial_kcal") for _,p in by["needs-assigned"]}
def reserve(who,t):
    r,at=start_kcal[who],t0
    for b,k in sorted(bites[who]):
        if b>t: break
        r=min(CAP,max(0,r-USE*(b-at))+k); at=b
    return max(0,r-USE*(t-at))
units_=collections.defaultdict(list); begun={}
for f in rows:
    k,p,t=f["event_type"],P(f),f["at"]
    if k in("stocked","items-produced") and E(p["holder"]) in people:
        units_[(E(p["holder"]),E(p["item"]))]+=[("start" if t==t0 else "made",t)]*p["count"]
    if k=="items-transferred":
        i,a,b=E(p["item"]),E(p["from"]),E(p["to"])
        if a in people: del units_[(a,i)][:p["count"]]
        if b in people: units_[(b,i)]+=[("bought" if (t,b,i) in sales else "given or picked up",t)]*p["count"]
    if k=="items-consumed" and E(p["holder"]) in people:
        del units_[(E(p["holder"]),E(p["item"]))][:p["count"]]; begun.pop((E(p["holder"]),E(p["item"])),None)
    if k=="portion-used" and p["left"]==0 and E(p["holder"]) in people:
        del units_[(E(p["holder"]),E(p["item"]))][:1]; begun.pop((E(p["holder"]),E(p["item"])),None)
    if k=="portion-used" and p["left"]>0: begun[(E(p["holder"]),E(p["item"]))]=(p["left"],p["of"],t)
clock=lambda t:"%dd%02d:%02d"%((t-t0+25200)//86400+1,(t-t0+25200)//3600%24,(t-t0)//60%60)
asleep=set(on); total=0
for (who,i),held in sorted(units_.items()):
    if food.get(i,0)<=0: continue
    for n_,(how,t) in enumerate(held):
        part_=begun.get((who,i)) if n_==0 else None
        whole=food[i]; of=part_[1] if part_ and isinstance(part_[1],int) else None
        rest=whole*part_[0]/of if of else whole
        total+=1
        print("UNIT",json.dumps(dict(seed=seed,who=who,food=name[i],kcal=whole,rest=round(rest),how=how,at=clock(t),hours_before_end=round((t1-t)/3600,1),begun=(clock(part_[2]) if part_ else None),of=(part_[1] if part_ else None),reserve_when_got=round(reserve(who,t)),reserve_at_end=round(reserve(who,t1)),asleep=who in asleep,lives=sum(1 for b,_ in bites[who] if b>t))))
kc=sum(food.get(i,0)*n for (h,i),n in shelf.items() if h in people and n>0)
came=sum(food.get(i,0)*len(v) for (h,i),v in units_.items())
print("UNITS",seed,total,"counted before",left,"kcal",round(came))
