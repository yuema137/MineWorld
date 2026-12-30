# storm.py SAVE NAME : hours in which one person begins 30 walks or more (the definition of storms.py), and what became of the food
import collections,json,re,sqlite3,struct,subprocess,sys
save,name=sys.argv[1:]; E=lambda v:str(v["entity"]) if isinstance(v,dict) and "entity" in v else str(v)
c=sqlite3.connect(f"file:{save}/world.sqlite?mode=ro",uri=True)
KEEP={"walk-started","walk-ended","sold","stocked","items-produced","items-consumed","portion-used","items-transferred","nourishment-assigned","item-kind-declared","shop-opened","named","shift-started","shift-missed","meal-ended","needs-assigned","goods-seen","woke","fell-asleep","fell-ill","died"}
def keep(b):
    i=b.find(b'"event_type":"')+14; return b[i:b.find(b'"',i)].decode() in KEEP
def facts():
    for b,want in c.execute("select facts,last_event_id-first_event_id+1 from sealed order by first_revision").fetchall():
        s=subprocess.run(["zstd","-dc"],input=b,capture_output=True,check=True).stdout; at=n=0
        while at<len(s): _,_,k=struct.unpack_from("<QQI",s,at); at+=20; r=s[at:at+k]; at+=k; n+=1; yield from [json.loads(r)] if keep(r) else []
        assert n==want,(n,want)
    for (f,) in c.execute("select fact from facts order by event_id"):
        f=f if isinstance(f,bytes) else f.encode(); yield from [json.loads(f)] if keep(f) else []
people={}; food={}; shop={}; ends=collections.defaultdict(collections.Counter); begun=collections.Counter(); perday=collections.Counter(); at30={}
stock=collections.Counter(); empty=[]; last={}; meals=collections.Counter(); kcal=collections.Counter(); visits=collections.Counter(); shifts=collections.Counter(); looks=0; t0=None; bare=None; part=set(); eaten=[]
def shelf(): return sum(v for (o,i),v in stock.items() if o in shop and food.get(i,0)>0 and v>0)
for f in facts():
    t=f["at"]; t0=t if t0 is None else t0; k=f["event_type"]; end=t
    if k not in KEEP: continue
    p=json.loads(bytes(f["payload"]["payload"])); day=t//86400+1
    if k=="named" and "person" in p: people[E(p["person"])]=p["name"].split()[0]
    elif k=="nourishment-assigned": food[E(p["item"])]=float(m.group(1)) if (m:=re.search(r'"energy_kcal": (\d+)',json.dumps(p))) else 0
    elif k=="shop-opened": shop[E(p["operator"])]=E(p["place"])
    elif k in("shift-started","shift-missed"): shifts[k]+=1
    elif k=="goods-seen": looks+=1
    elif k=="meal-ended": meals[day]+=1
    elif k=="walk-started":
        w=E(p["person"]); begun[w,t//3600]+=1; perday[day]+=1
        if begun[w,t//3600]==30: at30[w,t//3600]=t
    elif k=="walk-ended":
        d=p["destination"]; to=E(d["place"].get("place",d["place"])) if isinstance(d,dict) and isinstance(d.get("place"),dict) else E(d.get("place","")) if isinstance(d,dict) else ""
        ends[E(p["person"]),t//3600][p["outcome"]]+=1
        if to in shop.values(): visits[day]+=1
    elif k=="sold" and food.get(E(p["item"]),0)>0: last[E(p["seller"])]=t
    if k in("stocked","items-produced"): stock[E(p["holder"]),E(p["item"])]+=p["count"]
    if k=="items-consumed":
        h,i=E(p["holder"]),E(p["item"]); stock[h,i]-=p["count"]
        if (t,h,i) not in part: kcal[day]+=food.get(i,0)*p["count"]
    if k=="portion-used":
        h,i=E(p["holder"]),E(p["item"]); part.add((t,h,i)); kcal[day]+=food.get(i,0)/p["of"]
        if p["left"]==0: stock[h,i]-=1
    if k=="items-transferred": stock[E(p["from"]),E(p["item"])]-=p["count"]; stock[E(p["to"]),E(p["item"])]+=p["count"]
    if t>t0:
        n=shelf()
        if n==0 and bare is None: bare=t
        if n>0 and bare is not None: empty.append((bare,t)); bare=None
if bare is not None: empty.append((bare,end))
kind=lambda x:"jammed" if ends[x]["stalled"]*2>sum(ends[x].values()) else "bare shelves"
storm=collections.Counter(kind(x) for x in at30); first=min(at30.values(),default=None)
print("ROW",json.dumps(dict(name=name,storm_hours=storm,first_storm_day=first and round(first/86400,2),stormers=sorted({people.get(w,w) for w,_ in at30}),most_walks_in_an_hour=max(begun.values(),default=0),walks_by_day=[perday[d] for d in range(1,16)],shop_walks_by_day=[visits[d] for d in range(1,16)],meals_by_day=[meals[d] for d in range(1,16)],kcal_by_day=[round(kcal[d]) for d in range(1,16)],last_food_sale={o:round(t/86400,2) for o,t in last.items()},no_food_on_any_shelf_from_to=[(round(a/86400,2),round(b/86400,2)) for a,b in empty][:12],shifts=shifts,looks=looks,food_kinds=sum(v>0 for v in food.values()),people=len(people))))
