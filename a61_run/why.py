import sys; from pathlib import Path
R=Path(sys.argv[2]); sys.path.insert(0,str(R/"tools/character_pipeline"))
import numpy as np
from mwcast import seated_arms as A, arm_bake
c=.005
for spec in sys.argv[3:]:
    b,side=spec.split(":"); s=A.read(Path(sys.argv[1]),b); m=s.seated(); a=A.Arm(s,m,side); core=s.core(m)
    palm=a.points[a.palm]; print(b,side,"recorded gap mm",round(1000*float(arm_bake.signed_m(core,palm).min())),flush=True)
    stop={"no lie":0,"no leg under":0,"unsolved":0,"wrist":0,"flex":0,"deep":0,"ok":0}; best=[]; part=np.zeros(3,int)
    for fw in A.FORWARD_M:
        for inw in A.INWARD_M:
            asd=np.array([-a.out*inw,0,fw]); st=np.vstack([palm+asd+(0,u,0) for u in A.DOWN_M]); low=arm_bake.signed_m(core,st).reshape(len(A.DOWN_M),-1).min(1); hit=False
            for k in range(1,len(A.DOWN_M)):
                if low[k]<-c<=low[k-1]<=A.LIES_WITHIN_M:
                    hit=True; mv=asd+(0,float(A.DOWN_M[k-1]),0); un=float((arm_bake.signed_m(core,palm+mv-(0,A.LEG_UNDER_M,0))<0).mean())
                    if un<.5: stop["no leg under"]+=1; continue
                    for e in (0,10,20,30):
                        q=a.solve(A.Move(np.eye(3),mv),e,1.)
                        if q is None: stop["unsolved"]+=1; continue
                        if A.angle_deg(q.lower)>=A.WRIST_MAX_DEG: stop["wrist"]+=1; continue
                        if q.flexion_deg>arm_bake.ELBOW_FLEXION_MAX_DEG: stop["flex"]+=1; continue
                        fl=A.floor_m(a,core,c,a.look)-1e-4; d=arm_bake.signed_m(core,a.drawn(q,a.look)); bad=d<fl
                        if bad.any():
                            stop["deep"]+=1; w=np.array([a.parts[i][a.look] for i in range(3)]).argmax(0)
                            for i in range(3): part[i]+=int((bad&(w==i)).any())
                            best.append((round(1000*float((fl-d).max()),1),[int((bad&(w==i)).sum()) for i in range(3)],fw,inw,round(mv[1],2),e))
                        else: stop["ok"]+=1
            if not hit: stop["no lie"]+=1
    print(stop,"deep part upper/lower/hand",part.tolist(),sorted(best,key=lambda x:x[0])[:4],flush=True)
