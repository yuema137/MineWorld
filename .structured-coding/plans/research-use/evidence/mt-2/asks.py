"""usage: asks.py DAYS SAVE...  Who asks whom, how fast, and what the refuser was in at that moment.
company bands are recomputed from contact (MT-1's rule, `ei` half-lives); everything else is read from the facts."""
import sys,re,sqlite3,json,statistics as st
from collections import Counter,defaultdict
src=open(__file__.replace('asks.py','summary.py')).read().split("days=int(sys.argv[1])")[0]
exec(src)
def level(contact,begin,ei):
    """a function of time: the company balance"""
    pts=[];lvl,at,n=0.0,begin,0
    def par(n): return (-1000,round(5400*2**ei)) if n>0 else (1000,round(22680*2**-ei))
    for t,d in sorted(contact)+[(10**9,0)]:
        pts.append((at,lvl,n)); tgt,h=par(n); lvl=tgt+(lvl-tgt)*2**(-(t-at)/h); at=t; n+=d
    def f(t):
        a,l,n=[p for p in pts if p[0]<=t][-1]; tgt,h=par(n); return tgt+(l-tgt)*2**(-(t-a)/h),n
    return f
def run(save,days):
    n={};c=defaultdict(list);mem=defaultdict(set);begin=None;asks=[];ans={};walk={};walks=defaultdict(list);bed=defaultdict(list)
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
        elif k=="walk-started": walk[ent(p["person"])]=t
        elif k=="walk-ended": walks[ent(p["person"])].append((walk.pop(ent(p["person"]),t),t))
        elif k=="fell-asleep": bed[ent(p["person"])].append([t,10**9])
        elif k=="woke": bed[ent(p["person"])][-1][1]=t
    end=begin+days*DAY; f={w:level(c[w],begin,EI.get(n[w],0)) for w in n}
    out=Counter();why=Counter();gaps=[];last={};streak=Counter();delay=[];bal=[]
    for t,a,b in asks:
        r=next(((d,ans[a,b,t+d]) for d in range(0,1801) if (a,b,t+d) in ans),(None,"ignored")); out[r[1]]+=1
        if a in last: gaps.append(t-last[a][0]); 
        streak[a]=streak[a]+1 if a in last and t-last[a][0]<=60 and last[a][1]!="accepted" else 1
        last[a]=(t,r[1]); out["longest burst (<=60 s apart)"]=max(out["longest burst (<=60 s apart)"],streak[a])
        if r[1]=="declined":
            at=t+r[0]; delay.append(r[0]); v,m=f[b](at)
            why["wanted solitude" if v<=-300 else "wanted neither company nor solitude"+(", in an activity" if m else ", in none") if v<300 else "wanted company, but "+("was in an activity" if m else "walking" if any(x<=at<=y for x,y in walks[b]) else "something else first")]+=1; bal.append(v)
    awake=sum(days*24-sum(min(y,end)-x for x,y in bed[w])/3600 for w in n if n[w]!="Otto")
    print("==",save,dict(out)); print("  asks per person and waking hour %.2f; busiest"%(len(asks)/awake),[(n[w],k) for w,k in Counter(a for _,a,_ in asks).most_common(4)])
    print("  gap between one person's asks: median %d s; within 5 s %d%%, 60 s %d%%, 30 min %d%%"%(st.median(gaps),*(100*sum(g<=x for g in gaps)/len(gaps) for x in(5,60,1800))))
    print("  declined after median %s s; refusers were:"%st.median(delay) if delay else "  none declined",dict(why)); 
    hours=Counter(int(t%DAY/3600) for t,_,_ in asks); print("  by hour",dict(sorted(hours.items())))
for s in sys.argv[2:]: run(s,int(sys.argv[1]))
