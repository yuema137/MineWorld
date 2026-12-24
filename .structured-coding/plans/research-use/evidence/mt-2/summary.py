"""What eleven residents did, read from the facts alone. usage: summary.py DAYS SAVE...
time lonely is recomputed from the contact facts by MT-1's published rule (alone: to +1000, half-life 378 min;
in contact: to -1000, 90 min; lonely from 600, awake). A save whose path holds "traits" or "town2" is read with the half-lives of EI."""
import sqlite3,json,sys,re,statistics as st
from collections import Counter,defaultdict
DAY=86400
def facts(save):
    for (b,) in sqlite3.connect(save+'/world.sqlite').execute("select fact from facts order by event_id"):
        f=json.loads(b); yield f["at"],f["event_type"],[int(s) for s in f["subjects"]],json.loads(bytes(f["payload"]["payload"])),f
ent=lambda v:int(v["entity"])
EI=dict(zip(['Alice','Bob','Carol','Dev','Erin','Felix','Grace','Hana','Ivan','Vera','Wes'],[(o-5)/5 for o in [5,0,8,3,10,1,6,9,2,7,4]]))
def lonely(contact,begin,end,nights=(),ei=0):
    """seconds at company>=600 and >=300, stepping between episodes"""
    lvl,at,n=0.0,begin,0; lone=want=0
    trace=[]
    for t,delta in sorted(contact)+[(end,0)]:
        tgt,h=(-1000,round(5400*2**ei)) if n>0 else (1000,round(22680*2**-ei))
        for s in range(at,t,60):
            x=tgt+(lvl-tgt)*2**(-(s-at)/h)
            if not any(a<=s<b for a,b in nights): lone+=min(60,t-s)*(x>=600); want+=min(60,t-s)*(x>=300)
            trace.append((s,x>=300 and n==0 and not any(a<=s<b for a,b in nights)))
        lvl=tgt+(lvl-tgt)*2**(-(t-at)/h); at=t; n+=delta
    return lone,want,trace
def one(save,days):
    names={};place={};kcal={};seats=set();begin=None;end=None
    entered=[];sleep=defaultdict(list);bed={};eat=defaultdict(list);meals=Counter();talk=0;lines=0;acts=[];open_={}
    contact=defaultdict(list);conv={};member=defaultdict(set);home={};invited=accepted=0;reasons=Counter();sold=worked=0; parts={};athome=0;tags={}
    first={};at_place={};since={};spent=defaultdict(Counter);talkers=set();actsec=Counter();talksec=Counter();start={}
    for t,k,s,p,f in facts(save):
        begin=t if begin is None else begin; end=t
        if k=="named": names[ent(p["person"])]=p["name"]
        elif k=="place-named": place[ent(p["place"])]=p["name"]
        elif k=="nourishment-assigned": kcal[ent(p["item"])]=p["nourishment"].get("food-energy",{}).get("energy_kcal",0)
        elif k=="housed": home[ent(p["person"])]=ent(p["place"])
        elif k in("person-entered-place","arrived"):
            w=ent(p["person"]); x=ent(p["place"] if k!="arrived" else p["location"]["place"])
            if at_place.get(w)!=x:
                if w in at_place: spent[w][at_place[w]]+=t-since[w]; entered.append((t,w,x))
                first.setdefault(w,x); at_place[w]=x; since[w]=t
        elif k=="fell-asleep": bed[ent(p["person"])]=(t,ent(p["place"]))
        elif k=="woke":
            w=ent(p["person"]); b,x=bed.pop(w); sleep[w].append((b,t)); reasons[p["reason"]if isinstance(p["reason"],str) else json.dumps(p["reason"])]+=1; athome+=home.get(w)==x
        elif k=="items-consumed": eat[int(p["holder"])].append((t,kcal.get(ent(p["item"]),0)*p["count"]/parts.get(ent(p["item"]),1)))
        elif k=="portion-used": parts[ent(p["item"])]=p["of"]; eat[int(p["holder"])].append((t,kcal.get(ent(p["item"]),0)/p["of"]))
        elif k=="meal-ended": meals[ent(p["person"])]+=1
        elif k=="sold": sold+=1
        elif k=="shift-ended": worked+=p["worked"]
        elif k=="spoke": lines+=1
        elif k=="invited": invited+=1
        elif k=="invitation-accepted": accepted+=1
        elif k=="conversation-started":
            talk+=1; who=tuple(s[:2]); conv[frozenset(who)]=t
            for w in who: contact[w].append((t,1))
        elif k=="conversation-ended":
            who=frozenset(s[:2]); b=conv.pop(who,None)
            if b is not None:
                for w in who: contact[w].append((t,-1)); talksec[w]+=t-b
        elif k=="group-activity-started":
            for m in p["members"]: w=ent(m); member[p["activity"]].add(w); contact[w].append((t,1)); start[(p["activity"],w)]=t
            acts.append(t)
        elif k=="joined-group-activity": w=ent(p["person"]); member[p["activity"]].add(w); contact[w].append((t,1)); start[(p["activity"],w)]=t
        elif k in("left-group-activity","group-activity-ended"):
            for w in ([ent(p["person"])] if k[0]=="l" else [ent(m) for m in p["members"]]):
                if w in member[p["activity"]]: member[p["activity"]].discard(w); contact[w].append((t,-1)); actsec[w]+=t-start[(p["activity"],w)]
    end=begin+days*DAY
    who=[w for w,n in names.items() if n!="Otto Lindqvist" and not n.startswith("Otto") and w in at_place]
    for w in who: spent[w][at_place[w]]+=end-since[w]
    for w,(b,x) in bed.items(): sleep[w].append((b,end))
    pd=len(who)*days
    slept={w:sum(b-a for a,b in sleep[w])/3600/days for w in who}
    lone={w:lonely(contact[w],begin,end,sleep[w],EI.get(names[w].split()[0],0) if 'traits' in save or 'town2' in save else 0) for w in who}
    def where(w,t):
        x=None
        for a,v,y in entered:
            if v==w and a<=t: x=y
            elif a>t: break
        return x if x is not None else first[w]
    miss=0
    for t in range(begin,end,600):
        wanting=Counter()
        for w in who:
            if any(b for s,b in lone[w][2] if t<=s<t+60): wanting[where(w,t)]+=1
        miss+=sum(n*600 for x,n in wanting.items() if n>=2)
    fed=sum(1 for w in who for d in range(days) if any(begin+d*DAY<=t<begin+(d+1)*DAY and e>0 for t,e in eat[w]))
    out=Counter(); 
    for w in who:
        for x,sec in spent[w].items(): out[place.get(x,str(x))]+=sec/3600/pd
    vis=Counter(place.get(x,str(x)) for t,w,x in entered if w in who)
    r={"people":len(who),"meals/person-day":sum(meals[w] for w in who)/pd,"kcal/person-day":sum(e for w in who for _,e in eat[w])/pd,
     "person-days with food %":100*fed/pd,"sleep h/person-day":st.mean(slept.values()),"sleep min..max":"%.1f..%.1f"%(min(slept.values()),max(slept.values())),
     "sleeps at home %":100*athome/max(1,sum(reasons.values())),"woke by":dict(reasons),"talks/person-day":2*talk/pd,"lines/person-day":lines/pd,
     "activities (town/day)":len(acts)/days,"h together in activities/person-day":sum(actsec[w] for w in who)/3600/pd,"h in talk/person-day":sum(talksec[w] for w in who)/3600/pd,
     "wanting it beside another who does, h/person-day":miss/3600/pd,"bedtime (h) median":st.median([a%DAY/3600 for w in who for a,b in sleep[w]] or [0]),"nights without sleep":[names[w].split()[0] for w in who if not sleep[w]],"shift hours worked":worked/3600,
     "invited":invited,"accepted":accepted,"awake lonely h/person-day":sum(lone[w][0] for w in who)/3600/pd,"awake wanting company h/person-day":sum(lone[w][1] for w in who)/3600/pd,
     "places entered/person-day":sum(vis.values())/pd,"visits":dict(vis.most_common()),"hours by place":{k:round(v,1) for k,v in out.most_common()},
     "lonely by person":{names[w].split()[0]:round(lone[w][0]/3600/days,1) for w in who}}
    return r
def invitations(save):
    """what became of every invitation, the longest run of one person asking another, and the walks up to somebody"""
    names={};open_={};c=Counter();run={};longest=(0,"");pairs=Counter();again=0;last={};up=Counter();beds=defaultdict(list);place={}
    for t,k,s,p,f in facts(save):
        if k=="named": names[ent(p["person"])]=p["name"].split()[0]
        elif k=="place-named": place[ent(p["place"])]=p["name"]
        elif k=="invited":
            a,b=ent(p["inviter"]),ent(p["invitee"]); c["sent"]+=1; pairs[a,b]+=1
            if (a,b) in open_: c["ignored"]+=1
            open_[a,b]=t; run[a]=(b,run[a][1]+1) if run.get(a,(0,0))[0]==b else (b,1)
            if last.get((a,b)): c["sent again after "+last[a,b]]+=1
            longest=max(longest,(run[a][1],names[a]+" asking "+names[b]))
        elif k in("invitation-accepted","invitation-declined"):
            a,b=ent(p["inviter"]),ent(p["invitee"]); open_.pop((a,b),None); c[k[11:]]+=1; last[a,b]="a "+k[11:].replace("accepted","yes").replace("declined","no")
            if k[11:]=="accepted": run.pop(a,None)
        elif k=="walk-ended" and "person" in p["destination"]: up[p["outcome"]]+=1
        elif k=="fell-asleep": beds[names[ent(p["person"])]].append("%05.2f %s%s"%(t%DAY/3600,place[ent(p["place"])]," overcome" if p.get("how") else ""))
    c["ignored"]+=len(open_)
    return {"invitations":dict(c),"longest run, no yes between":longest,"most by one to one":[(names[a]+" to "+names[b],n) for (a,b),n in pairs.most_common(3)],"walks up to somebody":dict(up),"bedtimes":dict(beds)}
days=int(sys.argv[1])
for save in sys.argv[2:]:
    print("==",save)
    for k,v in {**one(save,days),**invitations(save)}.items(): print("  %-38s %s"%(k,round(v,2) if isinstance(v,float) else v))
