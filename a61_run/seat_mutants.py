import subprocess,sys
P="clients/3d-spike/scripts/seated_arms.gd"; src=open(P).read()
M=[("jumps","move_toward(weight[side], goal, step)","goal"),
("no elbow",'float(arm["elbow_deg"]) * share',"0.0"),
("any facing","and here.basis.z.dot(there.basis.z) > SAME_WAY","and true"),
("over own body","minf(wanted(side), allowed(side))","wanted(side)"),
("wrong side",'var facing: String = "Right" if side == "Left" else "Left"',"var facing: String = side"),
("too far",'const BESIDE := 0.85','const BESIDE := 1.85'),
("always all the way","return k * 0.1\n","return 1.0\n"),
("no tie",'GAP + ROUNDED','GAP'),
("hand half way","(leg * (arm[\"place\"] as Vector3), share)","(leg * (arm[\"place\"] as Vector3), share * 0.9)")]
for name,a,b in M:
    if src.count(a)!=1: print("MUTANT",name,"does not apply",src.count(a)); continue
    open(P,"w").write(src.replace(a,b))
    o=subprocess.run(["timeout","900","godot","--headless","--path","clients/3d-spike","--fixed-fps","60","--script","res://scripts/checks/seated_arms_check.gd"],capture_output=True,text=True)
    f=[l for l in o.stdout.splitlines() if "[FAIL]" in l]
    print("MUTANT",name,"exit",o.returncode,"caught" if f else "SURVIVED",len(f),f[:1],flush=True)
open(P,"w").write(src)
