"""usage: refusals.py DAYS SAVE...  What a refusal changes, and whether somebody else there would have said yes.
Asks, answers, places and sleep are read from the facts; who wants company (balance from +300) is recomputed from contact."""
import sys,statistics as st
from collections import Counter,defaultdict
from pathlib import Path
HERE=Path(__file__).parent
exec((HERE/"summary.py").read_text().split("days=int(sys.argv[1])")[0])
exec("def level("+(HERE/"asks.py").read_text().split("def level(")[1].split("def run(")[0])
def run(save,days):
    n={};c=defaultdict(list);mem=defaultdict(set);begin=None;asks=[];ans={};at=defaultdict(list);bed=defaultdict(list)
    for t,k,s,p,f in facts(save):
        begin=t if begin is None else begin
        if k=="named": n[ent(p["person"])]=p["name"].split()[0]
        elif k=="invited": asks.append((t,ent(p["inviter"]),ent(p["invitee"])))
        elif k in("invitation-accepted","invitation-declined"): ans[ent(p["inviter"]),ent(p["invitee"]),t]=k[11:]
        elif k=="group-activity-started":
            for m in p["members"]: c[ent(m)].append((t,1)); mem[p["activity"]].add(ent(m))
        elif k=="joined-group-activity": c[ent(p["person"])].append((t,1)); mem[p["activity"]].add(ent(p["person"]))
        elif k in("left-group-activity","group-activity-ended"):
            for w in ([ent(p["person"])] if k[0]=="l" else [ent(m) for m in p["members"]]):
                if w in mem[p["activity"]]: mem[p["activity"]].discard(w); c[w].append((t,-1))
        elif k in("person-entered-place","arrived"): at[ent(p["person"])].append((t,ent(p["place"] if k!="arrived" else p["location"]["place"])))
        elif k=="fell-asleep": bed[ent(p["person"])].append([t,10**9])
        elif k=="woke": bed[ent(p["person"])][-1][1]=t
    end=begin+days*DAY; f={w:level(c[w],begin,EI.get(n[w],0)) for w in n}; who=[w for w in n if n[w] in EI]
    up=lambda w,t:not any(x<=t<y for x,y in bed[w])
    place=lambda w,t:([y for x,y in at[w] if x<=t] or [None])[-1]
    rows=[(t,a,b,*next(((ans[a,b,t+d],t+d) for d in range(1801) if (a,b,t+d) in ans),("ignored",None))) for t,a,b in asks]
    share=[sum(up(w,t) and f[w](t)[0]>=300 for w in who)/max(1,sum(up(w,t) for w in who)) for t in range(begin,end,600)]
    awake=[sum(up(w,t) for w in who) for t in range(begin,end,600)]
    wanting=100*sum(s*a for s,a in zip(share,awake))/sum(awake)
    prev={};back=[];again=Counter();nxt=Counter();other=[];had=Counter();said={}
    byin=defaultdict(list)
    for r in rows: byin[r[1]].append(r)
    for a,l in byin.items():
        for x,y in zip(l,l[1:]):
            if x[3]=="declined": nxt["the same person" if x[2]==y[2] else "somebody else"]+=1; other.append(y[0]-x[4])
        for t,_,b,r,_e in l:
            if b in prev.get(a,{}): 
                pt,pr=prev[a][b]
                if pr=="declined": back.append(t-pt); again[r]+=1
            prev.setdefault(a,{})[b]=(t,r)
    for t,a,b,r,_e in rows:
        if r!="declined": continue
        near=[w for w in who if w not in(a,b) and up(w,t) and place(w,t)==place(a,t)]
        yes=[w for w in near if f[w](t)[0]>=300 and f[w](t)[1]==0]
        had["somebody else at the place wanted company" if yes else "nobody else at the place wanted company"]+=1
    bursts=[]
    for a,l in byin.items():
        cur=[l[0]]
        for x in l[1:]:
            if x[0]-cur[0][0]<=60: cur.append(x)
            else: bursts.append(cur); cur=[x]
        bursts.append(cur)
    size=Counter(len({x[2] for x in b}) for b in bursts); many=[b for b in bursts if len({x[2] for x in b})>=3]
    print("==",save)
    print("  sent, answers",len(rows),dict(Counter(r[3] for r in rows)))
    print("  awake people who want company, share of awake time: %.0f %%"%wanting)
    print("  refuser's balance, median and quartiles",[round(q) for q in st.quantiles([f[b](e)[0] for t,a,b,r,e in rows if r=="declined"],n=4)])
    print("  after a refusal the next invitation goes to",dict(nxt),"after median %d s"%st.median(other))
    print("  asked again after a refusal: %d, soonest %d s, median %d min, within 40 min of it %d; then"%(len(back),min(back),st.median(back)/60,sum(x<=2400 for x in back)),dict(again))
    print("  at a refusal:",dict(had))
    print("  different people asked within one minute, number of minutes:",dict(sorted(size.items())),"; invitations in minutes with 3 or more: %d %%"%(100*sum(map(len,many))/len(rows)))
for s in sys.argv[2:]: run(s,int(sys.argv[1]))
