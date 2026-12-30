"""Every suspect of the ramp, one after another, each slope from six moments of the stride (scratch, never merged)."""
import subprocess,pathlib,re,os,sys,statistics
os.makedirs("out",exist_ok=True)
F=pathlib.Path("clients/3d-spike/scripts/foot_grounding.gd"); P=pathlib.Path("clients/3d-spike/scripts/checks/ramp_probe.gd")
def sh(c): 
    p=subprocess.run(c,shell=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True); return p.stdout
G='"${GODOT:-godot}" --headless --path clients/3d-spike '
tree=F.read_text(); RISE="			var rise := (pts[low].y - contact.last_lift - float(f[\"prev_own\"][low])) * tall\n			speed = (off + up * (rise - off.dot(up))).length() / delta\n"
assert tree.count(RISE)==1
BODY="_way(side) * _since_cast if feet[side][\"planted\"]\n				else human.global_position - _cast_at"; assert tree.count(BODY)==1
MAIN="			speed = off.length() / delta\n"
MIN=RISE+"			speed = minf(speed, off.length() / delta)\n"
own=lambda s:s.replace(BODY,"_way(side) * _since_cast"); no=lambda s:s.replace(BODY,"Vector3.ZERO")
V={"tree":tree,"drift as main":tree.replace(RISE,MAIN),"drift min":tree.replace(RISE,MIN),"own way":own(tree),"own way, drift as main":own(tree.replace(RISE,MAIN)),"own way, drift min":own(tree.replace(RISE,MIN)),"grounds as main":no(tree),"grounds and drift as main":no(tree.replace(RISE,MAIN)),"main":None}
def probe(src):
    i=src.index("	for back: bool in [false, true]:\n		await _walk_case(h, back)\n"); j=src.index('	print("step_walk_check:')
    body='''	for deg: float in RAMPS_DEG:
		for phase in 6:
			h.set_gait(PACE_MPS)
			await _frames(7 * phase + 1)
			await _ramp_case(stage, h, deg)
'''
    src=src[:i]+body+src[j:]
    A='			off += dt if _seen["off"] and z > 1.5 else 0.0\n'; assert src.count(A)==1
    return src.replace(A,A+'''			if z > 1.5 and deg > 9.0:
				var line := "RT %.0f %s z%.3f %s" % [deg, "b" if back else "f", at, "OFF" if _seen["off"] else "ok"]
				for side: String in ["left", "right"]:
					var x: Dictionary = h._feet.feet[side]
					var lo := INF
					for pt: Vector3 in h._ground.points_by_side()[side]:
						lo = minf(lo, (h.global_transform * pt).y - _ground((h.global_transform * pt).z))
					line += " | %s low %.0f y %.0f raise %.0f need %.0f inf %.2f %s" % [side[0], lo * 1000, x["y"] * 1000, x["raise"] * 1000, x["need"] * 1000, x["influence"], "P" if x["planted"] else "-"]
				print(line)
''')
C=P.with_name("step_walk_check.gd"); P.write_text(probe(C.read_text())); print(sh(G+"--import")[-300:]); rows=[]
for v,text in V.items():
    if text is None:
        print(sh("git fetch -q origin main; git checkout -q FETCH_HEAD -- clients/3d-spike && git diff --stat HEAD | tail -1")); P.write_text(probe(C.read_text())); sh(G+"--import")
    else: F.write_text(text)
    for fps in (60,144):
        o=sh(f"timeout 1200 {G}--fixed-fps {fps} --script res://scripts/checks/ramp_probe.gd"); pathlib.Path(f"out/{v.replace(' ','_').replace(',','')}-{fps}.txt").write_text(o)
        if "Parse Error" in o or "SCRIPT ERROR" in o: rows.append(f"{v} {fps} BROKEN "+o[-300:])
        r={}
        for d,w,ms in re.findall(r"RAMP ([\d.]+) degrees, (.*?): both feet off it for (\d+) ms",o): r.setdefault((d,w),[]).append(int(ms))
        rows.append(f"{v:28s} {fps:3d}  "+"  ".join(f"{d} {w.split()[1]}: {min(x)}-{statistics.mean(x):.0f}-{max(x)}" for (d,w),x in r.items())); print(rows[-1],flush=True)
print("SUMMARY"); print("\n".join(rows))
