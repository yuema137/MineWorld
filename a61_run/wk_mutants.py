import subprocess
from pathlib import Path
S,W=Path("systems/sleep/src/system.rs"),Path("systems/sleep/src/wording.rs")
M=[("asleep not ended at once",S,"            end_sleep(world, shoved.person().entity_id())?;\n",""),
("shoved said as acted",S,"shoved.person(), WokeReason::Shoved","shoved.person(), WokeReason::Acted"),
("the shover wakes",S,"wakes.add(&world.read(), shoved.person()","wakes.add(&world.read(), shoved.by()"),
("not heard",S,"                .subscribing_to::<PersonShoved>()\n",""),
("process left running",S,"        world.end_process::<SleepProcess>(asleep.process())?;\n    }\n    Ok(())","        let _ = asleep;\n    }\n    Ok(())"),
("own walk no longer wakes",S,"wakes.add(&world.read(), arrived.person(), WokeReason::Acted);","")]
assert subprocess.run(["cargo","test","--locked","-p","mineworld-sleep"]).returncode==0,"CONTROL FAILS"
print("CONTROL PASSES",flush=True)
for n,p,a,b in M:
    s=p.read_text(); assert s.count(a)==1,(n,s.count(a))
    p.write_text(s.replace(a,b)); r=subprocess.run(["cargo","test","--locked","--no-fail-fast","-p","mineworld-sleep"],capture_output=True,text=True); p.write_text(s); o=r.stdout+r.stderr
    print("MUTANT",n,"DOES NOT COMPILE" if "could not compile" in o else "caught" if r.returncode else "SURVIVED",[l for l in o.splitlines() if l.endswith("FAILED")][:3],flush=True)
