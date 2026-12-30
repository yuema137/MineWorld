"""usage: replay.py DAYS SAVE...  First-order arithmetic on recorded `drive` towns (no run, no model).
sting: a refusal adds K x (1000 - sting)/1000 to the asker, which halves every H minutes. An ask is WITHHELD when the
asker's company band is not above their sting band. A withheld ask hurts nobody; what people would do instead is not
modelled, and an ask that would only come later counts as withheld. So this says how often the rule would act, not what a town would do.
last answer: what the same person said to the same asker the time before."""
import heapq,sys
from collections import Counter,defaultdict
from pathlib import Path
HERE=Path(__file__).resolve().parent.parent/"mt-2"  # summary.py and asks.py, which come with #871
exec((HERE/"summary.py").read_text().split("days=int(sys.argv[1])")[0])
exec("def level("+(HERE/"asks.py").read_text().split("def level(")[1].split("def run(")[0])
def read(save):
    n={};c=defaultdict(list);mem=defaultdict(set);begin=None;asks=[];ans={}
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
    f={w:level(c[w],begin,EI.get(n[w],0)) for w in n}
    rows=[(t,a,b,*next(((ans[a,b,t+d],t+d) for d in range(1801) if (a,b,t+d) in ans),("ignored",None))) for t,a,b in asks]
    return rows,f
band=lambda x,cuts:sum(x>=c for c in cuts)
# People ask in the second the want reaches 300; the recomputation is up to 2 points low there.
wants=lambda f,a,t:f[a](t)[0]+2
def most(ts):
    ts=sorted(ts); return max((sum(t<=u<t+60 for u in ts) for t in ts),default=0)
def sting(rows,f,K,H,cuts=(200,500)):
    st={};kept=[];held=Counter()
    for t,a,b,r,e in rows:
        s,at=st.get(a,(0.0,t)); s*=2**(-(t-at)/(H*60))
        if band(wants(f,a,t),(300,600))<=band(s,cuts): held[r]+=1; continue
        kept.append((t,a,r))
        if r=="declined": s=s*2**(-(e-t)/(H*60)); st[a]=(s+K*(1000-s)/1000,e)
    return kept,held
def retried(rows,f,K,H,cuts=(200,500)):
    """The other end: a withheld ask is made as soon as the feeling allows, if the person still wants company and is in no
    activity until then. The recorded answer is kept; who is where, and asleep, is ignored."""
    st={};kept=[];queue=[(t,i) for i,(t,*_) in enumerate(rows)];heapq.heapify(queue)
    while queue:
        t,i=heapq.heappop(queue); t0,a,b,r,e=rows[i]
        s,at=st.get(a,(0.0,t)); s*=2**(-(t-at)/(H*60)); want=band(wants(f,a,t),(300,600))
        if t>t0 and (want==0 or f[a](t)[1]>0): continue
        if want<=band(s,cuts): heapq.heappush(queue,(t+10,i)); continue
        kept.append((t,a,r))
        if r=="declined": s=s*2**(-(e-t0)/(H*60)); st[a]=(s+K*(1000-s)/1000,t+e-t0)
    return kept
for save in sys.argv[2:]:
    rows,f=read(save); by=lambda k:max(most([t for t,a,_ in k if a==w]) for w in f)
    print("==",save,len(rows),"asks",dict(Counter(r[3] for r in rows)),"| most asks by one person in 60 s:",by([(t,a,r) for t,a,b,r,e in rows]))
    b=Counter(band(wants(f,a,t),(300,600)) for t,a,*_ in rows); print("  asker's company band at the ask",dict(sorted(b.items())))
    last={};tab=defaultdict(Counter)
    for t,a,b_,r,e in rows: tab[last.get((a,b_),"never asked before")][r]+=1; last[a,b_]=r
    for k,v in tab.items(): print("  last answer",k,":",sum(v.values()),"asks, yes to %d %%"%(100*v["accepted"]/sum(v.values())))
    for K in(150,300,600):
        for H in(3,6,45):
            kept,held=sting(rows,f,K,H); y=sum(r=="accepted" for *_,r in kept)
            print("  K %3d H %2d min: asks left %3d (%d %%), yes left %2d, yes withheld %2d, most in 60 s %d"%(K,H,len(kept),100*len(kept)/len(rows),y,held["accepted"],by(kept)))
    for K,H,cuts in((300,6,(200,500)),(300,6,(100,500)),(300,6,(400,700)),(150,6,(200,500)),(300,45,(200,500))):
        kept,_=sting(rows,f,K,H,cuts); again=retried(rows,f,K,H,cuts); y=lambda k:sum(r=="accepted" for *_,r in k)
        print("  K %3d H %2d words from %s: withheld for good %d %%, yes %d | retried %d %%, yes %d, most in 60 s %d"%(K,H,cuts,100*len(kept)/len(rows),y(kept),100*len(again)/len(rows),y(again),by(again)))

# Asking takes T seconds: the recorded asks of each person, pushed apart so that none begins before the last has ended.
for save in sys.argv[2:]:
    rows,f=read(save); by=defaultdict(list)
    for t,a,*_ in rows: by[a].append(t)
    for T in (1,5,10,30):
        shifted=[]; 
        for a,l in by.items():
            free=-1; o=[]
            for t in l: s=max(t,free); o.append(s); free=s+T
            shifted.append(o)
        print(save,"T",T,"s: most asks in 60 s",max(most(o) for o in shifted),"; asks moved later by over a minute",sum(s-t>60 for o,l in zip(shifted,by.values()) for s,t in zip(o,l)))
