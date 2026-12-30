import sys,io,contextlib,json
a=sys.argv; case,seed=a[1],a[2]; d=f"dl-shopf4/{case}-{seed}"
src=open("shopfree/check.py").read(); sys.argv=["x",d,f"{d}/{case}-{seed}.log",case,"on","cafe",seed,"2"]
with contextlib.redirect_stdout(io.StringIO()): exec(compile(src,"check","exec"),globals())
h=lambda t:"d%d %02d:%02d:%02d"%((t-t0)//86400+1,t%86400//3600,t%3600//60,t%60)
print("t0",h(t0),{shops[s]["kind"]:(s,shops[s]["hours"],shops[s]["goods"]) for s in shops})
for w in drive:
    runs=[]
    for t in range(t0+30,t1,60):
        r=value(told[w],t,False); p=(asleep(w,t),reserve(w,t)>=ACT,bool(value(held[w],t,False)),all(nothing(w,s,t) for s in(CAFE,STORE) if is_open(s,t)))
        m=not any(p[:3]) and p[3]
        if r!=m:
            if runs and t-runs[-1][1]==60 and runs[-1][2]==r: runs[-1][1]=t
            else: runs.append([t,t,r])
    for x,y,r in runs:
        print(name[w],h(x),"to",h(y),"run says nowhere:",r,"purse",value(purses[w],x,0),"reserve",round(reserve(w,x)))
        for s in(CAFE,STORE):
            l=last_look(w,s,x)
            print("   ",shops[s]["kind"],"open",is_open(s,x),"last look",l and h(l),"posted since",[h(q) for q in posted(s,l,x)] if l else None,"cheapest then",l and cheapest(s,l),"now",cheapest(s,x),"| script: nothing there",nothing(w,s,x),"| inside",[(h(a_),h(b_)) for q,a_,b_ in inside[w] if q==s and a_<=y and b_>=x-7200])
            print("      looks",[(h(L[0]),len(L[3]),min([v for i,v in L[3].items() if food.get(i,0)>0],default=None),L[4]) for L in looks if L[1]==w and L[2]==s][-6:])
        print("    told changes",[(h(a_),b_) for (a_,b_),(c_,e_) in zip(told[w][1:],told[w]) if b_!=e_ and x-1800<=a_<=y+1800])
        print("    purse",[(h(a_),b_) for a_,b_ in purses[w]][-8:])
for b in bad: print("BAD",h(b[1]),b)
al=[w for w in name if name[w]=="Alice"][0]
print("Alice naps",[(h(a_),h(b_)) for a_,b_ in naps[al]]); print("Alice in cafe",[(h(a_),h(b_)) for q,a_,b_ in inside[al] if q==CAFE])
print("Alice looks",[(h(L[0]),shops[L[2]]["kind"]) for L in looks if L[1]==al])
