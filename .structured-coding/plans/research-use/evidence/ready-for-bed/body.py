"""The two tiredness models beside the controllers' thresholds. Arithmetic only; nothing is run."""
import math
LA,HA,D,G,BL=2.4,14.3,-.0353,-.381356,12.2
W0,WD=-5.72,-1.51
awake=lambda s,h: LA+(s-LA)*math.exp(D*h)
def asleep(s,h):
    if s<BL:
        t=(BL-s)/(G*(BL-HA))
        if h<=t: return s+h*G*(BL-HA)
        h-=t; s=BL
    return HA-(HA-s)*math.exp(G*h)
cu=lambda c: 2.5*math.cos(2*math.pi/24*(c-16.8))-.5+.5*math.cos(2*math.pi/12*(c-19.8))
T=lambda s:1000*(HA-s)/(HA-LA)
kss=lambda a:10.6-.6*a
hm=lambda h:f"{int(h*60+.5)//60%24:02}:{int(h*60+.5)%60:02}"
def first(f,a,b):
    h=a
    while h<b:
        if f(h): return h
        h+=1/60
    return None
if __name__=="__main__":
    print("Up from 07:00. Three-process rested at 07:00 as the town starts (tiredness 0)")
    print("clock  tiredness: linear  three-process   motivated's threshold   S+C+U  KSS without inertia")
    for h in (12,18,21,22,23,24,26,28,30,31,32,46):
        s=awake(HA,h-7); th=960+140*math.cos(2*math.pi/24*(h-15))
        print(f"{hm(h)}{'+1' if h>=24 else '  '}  {min(1000,60*(h-7)):6}  {T(s):6.0f}  {min(1000,th):6.0f}  {s+cu(h):6.2f}  {kss(s+cu(h)):5.2f}")
    for name,level in (("tired_from 600",600),("motivated's lowest threshold 820",820),("exhausted_from 1000",999.5)):
        h=first(lambda h:T(awake(HA,h-7))>=level,7,400); print(name,"reached after",f"{h-7:.1f} h awake" if h else "never", "| linear", f"{level/60:.1f} h")
    print("a usual day later (woken at 07:00 at tiredness 40):", f"tiredness at 23:00 {T(awake(HA-40*11.9/1000,16)):.0f}; 600 after {first(lambda h:T(awake(HA-.476,h))>=600,0,99):.1f} h awake")
    print("KSS at the published levels: falls asleep below 8.38 =",round(kss(8.38),2),"; wakes above 11.38 =",round(kss(11.38),2))
    print("first minute at or below 8.38, up from 07:00, rested:",hm(first(lambda h:awake(HA,h-7)+cu(h)<=8.38,12,40)))
    for t0 in (13.82,):
        print("  the same, woken at 07:00 after a usual night:",hm(first(lambda h:awake(t0,h-7)+cu(h)<=8.38,12,40)))
    print("Sleep begun at 23:00 at tiredness 454: until 50, by the world's three-process model and by the controllers' formula")
    s=HA-.454*11.9; a=first(lambda h:T(asleep(s,h))<=50,0,24); b=first(lambda h:454*math.exp(-h*125/300)<=50,0,24); print(f"  {a:.1f} h and {b:.1f} h")
    print("hours before 8.38 on an ordinary evening, KSS without inertia (from 07:00, usual night):")
    r=first(lambda h:awake(13.82,h-7)+cu(h)<=8.38,12,40)
    for k in (5,100/60,1,0): print(f"  {k:.2f} h before: {kss(awake(13.82,r-k-7)+cu(r-k)):.2f}")
    print("tiredness at which S+C+U is 8.38 / 11.38, by whole hour (motivated sleep_from / wake_at):")
    H=[(h*60,max(0,min(1000,round(T(8.38-cu(h)))))) for h in range(23)]+[(1439,max(0,min(1000,round(T(8.38-cu(24))))))]
    L=[(h*60,max(0,min(1000,round(T(11.38-cu(h)))))) for h in range(23)]+[(1439,max(0,min(1000,round(T(11.38-cu(24))))))]
    f=lambda c:"["+", ".join(f"[{a}, {b}]" for a,b in c)+"]"
    print(f(H)); print(f(L))
