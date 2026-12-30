import os,re,subprocess,sys
from concurrent.futures import ThreadPoolExecutor as P
W="worlds/market-town"; D="cognition/motivated/examples/social-cafe-all-motivated.yaml"
def one(a):
    tag,seed,pace=a
    r=subprocess.run([f"bin/{tag}","run",W,"--headless","--seed",str(seed),"--days","1","--pace",str(pace),"--decisions",D],capture_output=True,text=True)
    assert r.returncode==0,r.stderr[-800:]
    n=dict(re.findall(r"^facts +([^ ]+) +([0-9]+)",r.stdout,re.M)); return a,int(n.get("sold",0)),int(n.get("items-consumed",0))
jobs=[(t,s,p) for t in ("base","new") for s in range(1,21) for p in (60,900)]
got={a:(b,c) for a,b,c in P(4).map(one,jobs)}
for t in ("base","new"):
    red=0; tot=[0]*4
    for s in range(1,21):
        (b,c),(d,e)=got[t,s,60],got[t,s,900]; bad=abs(b-d)*100>b*15 or abs(c-e)*100>c*25; red+=bad
        for i,v in enumerate((b,d,c,e)): tot[i]+=v
        print(t,"seed",s,"sold",b,d,"meals",c,e,"RED" if bad else "")
    print("SUM",t,"sold 60/900",tot[0],tot[1],"meals",tot[2],tot[3],"seeds red",red)
