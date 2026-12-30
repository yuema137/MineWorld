import subprocess,pathlib,sys,os,shutil
job=sys.argv[1]; os.makedirs("out",exist_ok=True); rows=[]
G='"${GODOT:-godot}" --headless --path clients/3d-spike '; F="clients/3d-spike/scripts/foot_grounding.gd"; P="clients/3d-spike/scripts/checks/step_walk_check.gd"
probe=pathlib.Path(P).read_text(); V={p.stem:p.read_text() for p in pathlib.Path("v").glob("*.gd")}
def sh(c):
    p=subprocess.run(c,shell=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True); print("+",c,"\n",p.stdout[-20000:],flush=True); return p
def put(v):
    sh("git checkout -q HEAD -- clients")
    if v=="base": sh("git checkout -q 8a4cf4e1e -- clients"); pathlib.Path(P).write_text(probe)
    if v=="prior": sh("git checkout -q 2c2e2e591 -- clients"); pathlib.Path(P).write_text(probe)
    if v in V: pathlib.Path(F).write_text(V[v])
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
elif job.startswith("cfilm-"):
    v=job[6:]; put(v); sh(G+"--import"); sh("python3 cfilm.py"); os.makedirs(f"out/{v}",exist_ok=True)
    p=sh(f'export FILM="{open("frames.txt").read().strip()}" FILM_OUT="$PWD/out/{v}"; cd tools/character_pipeline && uv run --locked python cast.py feet --run /tmp/f --scene course'); rows.append(f"{v}: exit {p.returncode} "+str(len(os.listdir(f"out/{v}")))+" pictures")
elif job.startswith("film-"):
    p=sh(f"python3 film.py {job[5:]}"); rows.append(f"exit {p.returncode} {job}"); print(p.stdout[-3000:])
elif job.startswith("ramp-"):
    v=job[5:]; put(v if v!="new" else "new"); t=probe
    A="			off += dt if _seen[\"off\"] and z > 1.5 else 0.0\n"; assert t.count(A)==1
    t=t.replace(A,A+"""			if z > 1.5:
				var fg: FootGrounding = h._feet
				var line := "RT %.0f %s z%.3f %s ease %.0f lift %.0f" % [deg, "b" if back else "f", at, "OFF" if _seen["off"] else "ok", h._ground.ease * 1000, h._ground.last_lift * 1000]
				for side: String in ["left", "right"]:
					var x: Dictionary = fg.feet[side]
					var lo := INF
					for pt: Vector3 in h._ground.points_by_side()[side]:
						lo = minf(lo, (h.global_transform * pt).y - _ground((h.global_transform * pt).z))
					line += " | %s low %.0f y %.0f raise %.0f need %.0f inf %.2f %s%s" % [side[0], lo * 1000, x["y"] * 1000, x["raise"] * 1000, x["need"] * 1000, x["influence"], "P" if x["planted"] else "-", "U" if x["unreached"] else ""]
				print(line)
""")
    pathlib.Path(P).write_text(t); sh(G+"--import")
    for fps in (60,144):
        q=subprocess.run(f"timeout 900 {G}--fixed-fps {fps} --script res://scripts/checks/step_walk_check.gd",shell=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True); pathlib.Path(f"out/ramp-{fps}.txt").write_text(q.stdout); rows.append(f"## {v} {fps}"); keep(q,("WALK","HIPS","PUT","  put","RAMP","[FAIL"))
    pathlib.Path(P).write_text(probe)
elif job=="putbase":
    A="	await _put_case(stage)\n"; assert probe.count(A)==1
    B="	h.queue_free()\n	h = _person(stage, SMALL_M)\n	await _walk_case(h, false)\n	h.queue_free()\n	h = _person(stage)\n"
    put("base"); pathlib.Path(P).write_text(probe.replace(A,B+A)); sh(G+"--import"); rows.append("## 8a4cf4e1e, the short person first"); keep(sh(f"timeout 900 {G}--fixed-fps 144 --script res://scripts/checks/step_walk_check.gd"),("PUT","  put"))
elif job=="probe":
    sh(G+"--import")
    for v in ["new"]:
        put(v)
        if False: sh(G+"--import")
        rows.append("## "+v)
        for fps in (60,144): rows.append(f"   {fps}"); keep(sh(f"timeout 900 {G}--fixed-fps {fps} --script res://scripts/checks/step_walk_check.gd"),("WALK","HIGH","HIPS","PUT","RAMP","[FAIL"))
        t=probe; A="	await _put_case(stage)\n"; assert t.count(A)==1
        t=t.replace(A,"	h.queue_free()\n	h = _person(stage, SMALL_M)\n	await _walk_case(h, false)\n	h.queue_free()\n	h = _person(stage)\n"+A)
        B="				if _by[put][\"off\"] and not _by[came][\"off\"]:\n"; assert t.count(B)==1
        t=t.replace(B,"""				for q: Human in [put, came]:
					var fg: FootGrounding = q._feet
					for side: String in ["left", "right"]:
						var x: Dictionary = fg.feet[side]
						var lo := INF
						for pt: Vector3 in q._ground.points_by_side()[side]:
							lo = minf(lo, (q.global_transform * pt).y - _ground((q.global_transform * pt).z))
						print("TR %s %s k%d i%d %s low %.0f y %.0f ease %.0f lift %.0f raise %.0f need %.0f ahead %.0f inf %.2f %s%s hit %s behind %.0f" % ["put" if q == put else "came", "walk" if walks else "stand", k, i, side[0], lo * 1000, x["y"] * 1000, q._ground.ease * 1000, q._ground.last_lift * 1000, x["raise"] * 1000, x["need"] * 1000, x.get("need_ahead", 0.0) * 1000, x["influence"], "P" if x["planted"] else "-", "M" if x.get("meets", false) else "-", x["hit"], rad_to_deg(fg.behind[side])])
"""+B)
        pathlib.Path(P).write_text(t); q=sh(f"timeout 900 {G}--fixed-fps 144 --script res://scripts/checks/step_walk_check.gd"); pathlib.Path(f"out/put-{v}.txt").write_text(q.stdout); keep(q,("PUT","  put","[FAIL")); pathlib.Path(P).write_text(probe)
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
