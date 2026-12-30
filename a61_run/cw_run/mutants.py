import subprocess,sys
D="systems/motivation/src/derived.rs"; I="systems/motivation/src/interactions.rs"; Y="systems/motivation/src/system.rs"; C="systems/motivation/src/component.rs"
R="world.insert(person, folded%s)?;\n    Ok(())\n}\n\n/// Every balance refolded"
L=[("ease at the mark itself",I,"intensity.saturating_add(margin)","intensity"),
("margin on the rise too",I,"self.band(intensity).max(lasting.min(kept))","{ let _ = kept; lasting }"),
("only the lowest mark eases",I,"lasting.min(kept)","lasting.min(kept).min(1)"),
("kept band not saved",C,'#[serde(default, skip_serializing_if = "Option::is_none")]\n    felt','#[serde(skip)]\n    felt'),
("kept band dropped at a refold",C,"            felt: Some(felt),","            felt: { let _ = felt; None },"),
("kept band never renewed",C,"            felt: Some(felt),","            felt: self.felt.or(Some(felt)),"),
("solitude has no margin",D,".eased_band(solitude, kept.solitude, margin)",".eased_band(solitude, kept.solitude, 0)"),
("too wide a margin is taken",I,"if base.felt_margin < narrowest {","if base.felt_margin <= narrowest {"),
("only company's marks are checked",I,".min(base.solitude_thresholds.narrowest())",""),
("one person may have a margin",I,'("felt_margin", BASE)','("felt_margin", PERSON)'),
("25 written into the code",D,"let margin = found.felt_margin;","let margin = if found.felt_margin > 0 { 25 } else { 0 };")]
bad=0
r=subprocess.run("cargo test --locked --no-fail-fast -p mineworld-motivation",shell=True)
if r.returncode: sys.exit("CONTROL FAILS: no fault planted, nothing below would prove anything")
print("CONTROL PASSES",flush=True)
for name,f,a,b in L:
    s=open(f).read()
    if s.count(a)!=1: print("NOT PLANTED",name,s.count(a)); bad=1; continue
    open(f,"w").write(s.replace(a,b))
    r=subprocess.run("cargo test --locked --no-fail-fast -p mineworld-motivation",shell=True,capture_output=True,text=True); o=r.stdout+r.stderr
    fails=sorted({l.split()[1] for l in o.splitlines() if l.startswith("test ") and l.endswith("FAILED")})
    v="CAUGHT" if fails else ("BUILD ERROR" if "error" in o and r.returncode else "SURVIVED")
    if v!="CAUGHT": bad=1; print(o[-1500:] if v=="BUILD ERROR" else "")
    print(v,name,fails,flush=True); open(f,"w").write(s)
sys.exit(bad)
