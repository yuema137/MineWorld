# check.py SAVE LOG CASE SWITCH COMPANY SEED DAYS : gates G-1 to G-6 of one run, worked out from other facts than goods-seen
import sqlite3,json,sys,collections,re
save,log,case,switch,company,seed,days=sys.argv[1:]; days=int(days)
P=lambda f: json.loads(bytes(f["payload"]["payload"])); E=lambda v: str(v["entity"]) if isinstance(v,dict) and "entity" in v else str(v)
rows=[json.loads(f) for _,f in sqlite3.connect(save+"/world.sqlite").execute("select event_id,fact from facts order by event_id")]
t0=rows[0]["at"]; t1=t0+days*86400; CAP=2000.0; USE=2000/86400; ACT=800
num=lambda p,k: float(m.group(1)) if (m:=re.search(r'"%s": (\d+)'%k,json.dumps(p))) else None
sec=lambda s:int(s[:2])*3600+int(s[3:5])*60
by=collections.defaultdict(list)
for f in rows: by[f["event_type"]].append((f["at"],P(f)))
name={E(p["person"]):p["name"].split()[0] for _,p in by["named"] if "person" in p}
food={E(p["item"]):num(p,"energy_kcal") or 0 for _,p in by["nourishment-assigned"]}
iname={E(p["item"]):p["name"] for _,p in by["item-kind-declared"]}
start={E(p["person"]):num(p,"initial_kcal") for _,p in by["needs-assigned"]}
drive={w for w,n in name.items() if (w in start if case.startswith("every") else n in("Erin","Felix"))}
shops={}
GOODS={"cafe":14*3600,"store":13*3600,"news":12*3600}
for _,p in by["shop-opened"]:
    h=[(sec(o["from"]),sec(o["until"])) for o in p["hours"]]; shops[E(p["place"])]=dict(op=E(p["operator"]),hours=h)
order=sorted(shops,key=lambda s:shops[s]["hours"])   # cafe opens 05:30; of the two that open 06:00 the newsstand closes first
for s,k in zip(order,("cafe","news","store")): shops[s].update(kind=k,goods=GOODS[k])
CAFE=next(s for s in shops if shops[s]["kind"]=="cafe"); STORE=next(s for s in shops if shops[s]["kind"]=="store")
is_open=lambda s,t:any(a<=t%86400<b for a,b in shops[s]["hours"])
# opening hours with minutes in them: read once as seconds, which held a closed shop for open (2026-12-29)
shops["trial"]=dict(hours=[(sec("05:30"),sec("21:45"))])
assert [is_open("trial",3*86400+h*3600+m*60+x) for h,m,x in((5,0,30),(5,15,0),(5,29,59),(5,30,0),(21,44,59),(21,45,0))]==[False,False,False,True,True,False],"an opening hour is read wrongly"
del shops["trial"]
def posted(s,a,b,what=("open","goods")):   # the sign's instants in (a, b]
    r=[]
    for d in range(a//86400,b//86400+1):
        for k,at in [("open",h[0]) for h in shops[s]["hours"]]+[("goods",shops[s]["goods"])]:
            if k in what and a<d*86400+at<=b: r.append(d*86400+at)
    return sorted(r)
assert not by["prices-adjusted"],"a price modifier in these days"
# replay: shelves, prices, purses, hands, places, at the end of every second in which something happened
stock=collections.Counter(); price={}; purse=collections.Counter(); hands=collections.Counter(); at_={}; looks=[]
hist=[]; purses=collections.defaultdict(list); inside=collections.defaultdict(list); held=collections.defaultdict(list)
shelf=lambda s:{i:price[(shops[s]["op"],i)] for (o,i) in price if o==shops[s]["op"] and stock[(o,i)]>0}
shelves=collections.defaultdict(list)
def close(t):
    for s in shops:
        now=shelf(s)
        if not shelves[s] or shelves[s][-1][1]!=now: shelves[s].append((t,now))
last=t0; during=collections.defaultdict(list)   # every shelf there was within the second of `last`, fact by fact
for f in rows:
    k,p,t=f["event_type"],P(f),f["at"]
    if t!=last:
        close(last); last=t; during=collections.defaultdict(list)
        for s in shops: during[s].append(shelf(s))
    if k in("stocked","items-produced"): stock[(E(p["holder"]),E(p["item"]))]+=p["count"]
    if k=="items-consumed": stock[(E(p["holder"]),E(p["item"]))]-=p["count"]
    # the last portion of a unit is its end: no items-consumed is stated for it
    if k=="portion-used" and p["left"]==0: stock[(E(p["holder"]),E(p["item"]))]-=1
    if k=="items-transferred": stock[(E(p["from"]),E(p["item"]))]-=p["count"]; stock[(E(p["to"]),E(p["item"]))]+=p["count"]
    if k in("listed",): price[(E(p["seller"]),E(p["item"]))]=p["price"]
    if k=="price-set": price[(E(p["seller"]),E(p["item"]))]=p["to"]
    if k=="withdrawn": price.pop((E(p["seller"]),E(p["item"])),None)
    if k=="funded": purse[E(p["holder"])]=p["balance"]; purses[E(p["holder"])].append((t,p["balance"]))
    if k=="money-transferred":
        for w,s in((E(p["from"]),-1),(E(p["to"]),1)): purse[w]+=s*p["amount"]; purses[w].append((t,purse[w]))
    if k in("stocked","items-produced","items-consumed","portion-used","items-transferred"):
        for w in drive: held[w].append((t,any(stock[(w,i)]>0 for i in food if food[i]>0)))
    if k=="arrived":
        w,pl=E(p["person"]),E(p["location"]["place"])
        if at_.get(w)!=pl:
            if w in at_ and at_[w] in shops: inside[w][-1][2]=t
            at_[w]=pl
            if pl in shops: inside[w].append([pl,t,t1+1])
    if k=="goods-seen":
        who=[str(x) for x in f["visibility"]["entities"]]; assert len(who)==1 and who[0] in name,f
        looks.append((t,who[0],E(p["place"]),{E(o["item"]):o["price"] for o in p["on_sale"]},p["more"],during[E(p["place"])]))
    if k in("stocked","items-produced","items-consumed","portion-used","items-transferred","listed","price-set","withdrawn"):
        for s in shops: during[s].append(shelf(s))
close(last)
def value(L,t,none=None):
    v=none
    for a,x in L:
        if a>t: break
        v=x
    return v
naps=collections.defaultdict(list); on={}
for f in rows:
    if f["event_type"]=="fell-asleep": on.setdefault(E(P(f)["person"]),f["at"])
    if f["event_type"]=="woke" and E(P(f)["person"]) in on: w=E(P(f)["person"]); naps[w].append((on.pop(w),f["at"]))
for w,a in on.items(): naps[w].append((a,t1+1))
asleep=lambda w,t:any(a<=t<b for a,b in naps[w])
bites=collections.defaultdict(list); part=set()
for t,p in by["portion-used"]: bites[E(p["holder"])].append((t,food.get(E(p["item"]),0)/p["of"])); part.add((t,E(p["holder"]),E(p["item"])))
for t,p in by["items-consumed"]:
    if (t,E(p["holder"]),E(p["item"])) not in part: bites[E(p["holder"])].append((t,food.get(E(p["item"]),0)*p["count"]))
curve={}
for w in drive:
    r,a,c=start[w],t0,[(t0,start[w])]
    for t,k in sorted(bites[w]): r=min(CAP,max(0,r-USE*(t-a))+k); a=t; c.append((t,r))
    curve[w]=c
def reserve(w,t):
    a,r=t0,start[w]
    for x,y in curve[w]:
        if x>t: break
        a,r=x,y
    return max(0,r-USE*(t-a))
def cheapest(s,t):
    c=[v for i,v in value(shelves[s],t,{}).items() if food.get(i,0)>0]; return min(c) if c else None
def last_look(w,s,t):   # the last instant at or before t at which w stood in the open shop s, awake
    best=None
    for pl,a,b in inside[w]:
        if pl!=s or a>t: continue
        e=min(b-1 if b<=t else t,t)
        while e>=a and (not is_open(s,e) or asleep(w,e)):
            ends=[(e//86400)*86400+h[1]-1 for h in shops[s]["hours"]]; ends=[x for x in ends if a<=x<e and is_open(s,x)]
            naps_=[n[0]-1 for n in naps[w] if a<=n[0]-1<e]
            c=[x for x in ends+naps_]
            if not c: e=None; break
            e=max(c)
        if e is not None and e>=a: best=e if best is None else max(best,e)
    return best
def nothing(w,s,t):   # w knows that s has nothing for them at t
    l=last_look(w,s,t)
    if l is None or posted(s,l,t): return False
    c=cheapest(s,l); return c is None or c>value(purses[w],t,0)
# G-1
bad=[]; visits=0
final={(t,w,s):n for n,(t,w,s,*_) in enumerate(looks)}
for n,(t,w,s,seen,more,sh) in enumerate(looks):
    end=value(shelves[s],t,{})
    if more or seen not in sh+[end] or (final[(t,w,s)]==n and seen!=end): bad.append(("look",t,name.get(w),shops[s]["kind"],seen,end))
if switch=="on":
    have=collections.defaultdict(list)
    for t,w,s,*_ in looks: have[(w,s)].append(t)
    for w in inside:
        for s,a,b in inside[w]:
            opens=[a if a>t0 else t0+1]*(is_open(s,a))+[o for o in posted(s,a,min(b-1,t1),("open",))]
            for o in opens:
                if asleep(w,o) or o>t1: continue
                visits+=1
                if not any(o<=x<=o+1 for x in have[(w,s)]): bad.append(("unseen",o,name.get(w),shops[s]["kind"]))
# walks for food
walks=[]
for l in open(log,errors="replace"):
    v=l.split(" ",5)
    if v[0]!="WALK" or v[2] not in drive: continue
    t,w,band,comp=int(v[1]),v[2],int(v[3]),int(v[4]); to=json.loads(v[5]); m=re.search(r'"place": \{"entity": "?(\d+)',json.dumps(to))
    if m and m.group(1) in(CAFE,STORE): walks.append((t,w,m.group(1),band,comp))
g2=[];g3=collections.Counter(); apart=0; differ=0; forfood=0
sales=[(t,E(p["buyer"]),E(p["place"])) for t,p in by["sold"] if food.get(E(p["item"]),0)>0]
for n,(t,w,s,band,comp) in enumerate(walks):
    hungry=reserve(w,t)<ACT; differ+=hungry!=(band>=2)
    if not hungry: continue
    if comp>=1: apart+=1; continue
    forfood+=1
    if nothing(w,s,t): g2.append((name[w],shops[s]["kind"],t-t0))
    nxt=min([x[0] for x in walks[n+1:] if x[1]==w],default=t1+1)
    if not any(b==w and pl==s and t<=x<=nxt for x,b,pl in sales): g3[(w,s)]+=1
g3over=[]
for (w,s),c in g3.items():
    pays=0
    for (a,x),(b,y) in zip(purses[w],purses[w][1:]):
        l=last_look(w,s,b)
        if y>x and l is not None and (m:=cheapest(s,l)) is not None and x<m<=y: pays+=1
    lim=len(posted(s,t0,t1))+pays
    if c>lim: g3over.append((name[w],shops[s]["kind"],c,lim))
# meals, purchases, hours with nowhere to turn
meals=collections.Counter(name[E(p["person"])] for _,p in by["meal-ended"] if E(p["person"]) in drive)
buys=[(name[b],shops[s]["kind"],(t-t0)//60) for t,b,s in sales if b in drive]
hours={}
for w in drive:
    n=0
    for t in range(t0+30,t1,60):
        if asleep(w,t) or reserve(w,t)>=ACT or value(held[w],t,False): continue
        n+=all(nothing(w,s,t) for s in(CAFE,STORE) if is_open(s,t))
    hours[name[w]]=round(n/60/days,2)
told=collections.defaultdict(list); apartmin={}
for l in open(log,errors="replace"):
    if l.startswith("NOWHERE "):
        v=l.split(); told[v[2]].append((int(v[1]),"true" in v[3]))
if switch=="on":
    for w in drive:   # the minutes in which the run and the script disagree, and what each of the script's conditions says then
        c=collections.Counter()
        for t in range(t0+30,t1,60):
            r=value(told[w],t,False); parts=(asleep(w,t),reserve(w,t)>=ACT,bool(value(held[w],t,False)),all(nothing(w,s,t) for s in(CAFE,STORE) if is_open(s,t)))
            mine=not any(parts[:3]) and parts[3]
            if r!=mine: c["run %s: asleep %d, fed %d, holds %d, nothing %d, reserve %d"%(("yes" if r else "no",)+tuple(map(int,parts))+(round(reserve(w,t),-1),))]+=1
        apartmin[name[w]]=c.most_common(6)
line=next((l for l in open(log,errors="replace") if l.startswith("no food")),"")
said={k.capitalize():float(v) for k,v in re.findall(r"(\w+) (\d+\.\d)",line)}
print("ROW",json.dumps(dict(case=case,switch=switch,company=company,seed=int(seed),g1=bad[:4],g1n=len(bad),visits=visits,looks=len(looks),food_walks=forfood,apart=apart,band_differs=differ,g2=g2[:5],g2n=len(g2),g3=g3over,unfed={f"{name[w]} {shops[s]['kind']}":c for (w,s),c in g3.items()},walks={n:sum(E(p.get('person',p.get('walker','')))==w for _,p in by["walk-started"]) for w,n in name.items() if w in drive},meals=dict(meals),buys=buys,nowhere=hours,said=said,differ=apartmin)))
