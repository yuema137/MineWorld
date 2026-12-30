import subprocess,sys
p="cognition/motivated/src/score.rs"; s=open(p).read(); a="band_floor(best(|choice| *choice == Choice::Stay), top_band)"; assert s.count(a)==1
bad=0
for n,b in (("must beat staying outright","{ let _ = top_band; 2 * u64::from(best(|choice| *choice == Choice::Stay)) }"),("must reach staying, no band","{ let _ = top_band; u64::from(best(|choice| *choice == Choice::Stay)) }")):
    open(p,"w").write(s.replace(a,b)); r=subprocess.run("cargo test --locked --no-fail-fast -p mineworld-motivated",shell=True,capture_output=True,text=True); open(p,"w").write(s)
    f=[l for l in r.stdout.splitlines() if l.startswith("test ") and l.endswith("FAILED")]; print("MUTANT",n,"CAUGHT" if f else "SURVIVED",f,r.stderr[-400:] if not f else "",flush=True); bad|=not f
sys.exit(bad)
