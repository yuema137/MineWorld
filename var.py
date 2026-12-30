import subprocess,pathlib,sys,os,shutil
job=sys.argv[1]; os.makedirs("out",exist_ok=True); rows=[]
G='"${GODOT:-godot}" --headless --path clients/3d-spike '; F="clients/3d-spike/scripts/foot_grounding.gd"; P="clients/3d-spike/scripts/checks/step_walk_check.gd"
probe=pathlib.Path(P).read_text(); V={p.stem:p.read_text() for p in pathlib.Path("v").glob("*.gd")}
def sh(c):
    p=subprocess.run(c,shell=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True); print("+",c,"\n",p.stdout[-20000:],flush=True); return p
def put(v):
    sh("git checkout -q HEAD -- clients")
    if v=="base": sh("git checkout -q 8a4cf4e1e -- clients"); pathlib.Path(P).write_text(probe)
    J="clients/3d-spike/assets/characters/foot_grounding.json"; s=pathlib.Path(J).read_text()
    if v=="nopace": s=s.replace('"value": 1397','"value": 1000000'); assert "1000000" in s; pathlib.Path(J).write_text(s)
    if v.startswith("rate"): assert s.count('"value": 20,')==1; pathlib.Path(J).write_text(s.replace('"value": 20,','"value": '+v[4:]+","))
def keep(p,pre): rows.extend("      "+l[:230] for l in p.stdout.splitlines() if l.startswith(pre) or "SCRIPT ERROR" in l or "Parse Error" in l)
if job.startswith("back-"):
    v=job[5:]
    if v=="main": sh("git checkout -q origin/main -- clients")
    else: put(v)
    shutil.copy("back_film.gd","clients/3d-spike/scripts/checks/back_film.gd"); os.makedirs(f"out/{v}",exist_ok=True); sh(G+"--import")
    p=sh('KERB_OUT="$PWD/out/%s" timeout 1500 "${GODOT:-godot}" --path clients/3d-spike --fixed-fps 60 --disable-vsync --resolution 640x480 --script res://scripts/checks/back_film.gd'%v)
    pathlib.Path(f"out/{v}/back.log").write_text(p.stdout); keep(p,("WALK","[FAIL"))
elif job.startswith("film-"):
    p=sh(f"python3 film.py {job[5:]}"); rows.append(f"exit {p.returncode} {job}"); print(p.stdout[-3000:])
elif job=="probe":
    sh(G+"--import")
    for v in ["new","rate30"]:
        put(v)
        if False: sh(G+"--import")
        rows.append("## "+v)
        for fps in (60,144): rows.append(f"   {fps}"); keep(sh(f"timeout 900 {G}--fixed-fps {fps} --script res://scripts/checks/step_walk_check.gd"),("WALK","HIGH","HIPS","PUT","RAMP","[FAIL"))
        shutil.copy("gait_trace.gd","clients/3d-spike/scripts/checks/gait_order_check.gd"); os.makedirs("out",exist_ok=True)
        for fps in (60,144):
            p=sh(f"timeout 900 {G}--fixed-fps {fps} --script res://scripts/checks/gait_order_check.gd"); pathlib.Path(f"out/gait-{v}-{fps}.txt").write_text(p.stdout); keep(p,("[FAIL","gait_order_check:","KNOWN"))
        for fps in (60,144):
            if v!="base": keep(sh(f"timeout 900 {G}--fixed-fps {fps} --script res://scripts/checks/joint_speed_check.gd"),("[FAIL","joint_speed_check:","HELD"))
else:
    put(job); sh(G+"--import")
    for sub in ("course","street"):
        p=sh(f"cd tools/character_pipeline && uv run --locked python cast.py feet --run /tmp/f-{sub} --scene {sub}"); sh(f"cp /tmp/f-{sub}/feet.json out/{sub}.json; gzip -f out/{sub}.json")
        rows.append(f"## {job} {sub}"); rows.extend("      "+l[:220] for l in p.stdout.splitlines() if "by stretch" in l or "hops," in l or l.startswith("feet:") or "greta-novak" in l and "recorded" in l)
print("SUMMARY"); print("\n".join(rows))
